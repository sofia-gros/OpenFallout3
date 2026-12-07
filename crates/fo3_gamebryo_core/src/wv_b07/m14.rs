//! m14: form copies, script tokens, texture fetch and guarded walks.
use crate::common::*;
use crate::m13::{resize_item_array, ItemArrayState};

// ---- 00544980: race copy with list rebuild ----

/// Cast first; failure returns. Base load on the source, copy the byte
/// at 0x44, clear this list, then walk the source list from its head:
/// each item is taken before advancing and added at this list's head —
/// so the rebuilt list is in reverse source order.
pub fn copy_race_list(
    cast: Option<(u8, Vec<u32>)>,
    own_byte: &mut u8,
    own_list: &mut Vec<u32>,
    trace: &mut Trace,
) {
    let (byte, items) = match cast {
        None => return,
        Some(p) => p,
    };
    ev(trace, "base-load".into());
    *own_byte = byte;
    ev(trace, "clear-list".into());
    own_list.clear();
    for item in items {
        own_list.insert(0, item);
    }
}

// ---- 00553360: lazy children array ----

pub fn children_array(created: &mut bool, trace: &mut Trace) -> bool {
    if !*created {
        ev(trace, "create-array:0:1".into());
        *created = true;
    }
    *created
}

// ---- 00555c70: actor texture fetch ----

/// When the global flag is clear and this is not the player's actor:
/// parts >= 1 take the shared default texture; otherwise build the
/// part path — a failed build clears the output, a successful one
/// loads the texture through the manager and assigns it. In all other
/// cases the output is simply cleared.
pub fn fetch_texture(
    global_flag: bool,
    is_player_actor: bool,
    part: i32,
    path_ok: bool,
    trace: &mut Trace,
) {
    if !global_flag && !is_player_actor {
        if part >= 1 {
            ev(trace, "assign-default-texture".into());
            return;
        }
        if !path_ok {
            ev(trace, "clear-output".into());
            return;
        }
        ev(trace, "load-texture".into());
        ev(trace, "assign-texture".into());
        return;
    }
    ev(trace, "clear-output".into());
}

// ---- 0055a180: NPC construction ----

/// Type 0x2A, the init call, the four AI setter calls in order
/// (50, 0, 2, 50 — all with false), and the topic flags zeroed last.
pub fn construct_npc(trace: &mut Trace) -> u8 {
    ev(trace, "init-npc".into());
    ev(trace, "ai-set:50".into());
    ev(trace, "ai-set:0".into());
    ev(trace, "ai-set:2".into());
    ev(trace, "ai-set:50".into());
    ev(trace, "zero-topic-flags".into());
    0x2a
}

// ---- 005400f0: script token reader ----

pub struct TokenRead {
    pub kind: i32,
    pub offset: u32,
    pub length: u32,
    pub has_ref: bool,
    pub ref_value: Option<u32>,
}

/// *len starts 0. kind is the i16 at the current offset (offset += 2).
/// Kind 0x1C reads a slot i16 (offset += 2); unless skipped, the slot's
/// variable entry is fetched: hasRef is its count field > 0, and a
/// present form casts into the ref out-param. Then kind re-reads at the
/// new offset (offset += 2); when not skipped and there is no ref and
/// no hasRef, the error routine fires (with the function name when its
/// info exists) and the read fails. Other kinds zero the ref. Finally
/// *len is the i16 at the offset (offset += 2) and the read succeeds.
#[allow(clippy::too_many_arguments)]
pub fn read_script_token(
    words: &[i16],
    offset: &mut u32,
    skip: bool,
    entry: Option<(bool, Option<Option<u32>>)>,
    initial_ref: Option<u32>,
    func_name: Option<&str>,
    trace: &mut Trace,
) -> Option<TokenRead> {
    let mut length = 0u32;
    let at = |o: u32| words[o as usize / 2] as i32;
    let mut kind = at(*offset);
    *offset += 2;
    let mut has_ref = false;
    // Canon: for non-0x1C kinds *ref is zeroed unconditionally; for 0x1C
    // it is written only when the entry exists and its form is non-null,
    // otherwise it keeps its incoming value.
    let mut ref_value = initial_ref;
    if kind == 0x1c {
        let _slot = at(*offset);
        *offset += 2;
        if !skip {
            if let Some((entry_has_ref, form_cast)) = entry {
                has_ref = entry_has_ref;
                if let Some(cast_result) = form_cast {
                    ref_value = cast_result;
                }
            }
        }
        kind = at(*offset);
        *offset += 2;
        if !skip && ref_value.is_none() && !has_ref {
            match func_name {
                Some(name) => ev(trace, format!("script-error:unknown-ref:{}", name)),
                None => ev(trace, "script-error:unknown-ref".into()),
            }
            return None;
        }
    } else {
        ref_value = None;
    }
    length = at(*offset) as u32;
    *offset += 2;
    Some(TokenRead { kind, offset: *offset, length, has_ref, ref_value })
}

// ---- 0054ae70: form value by type ----

/// Null form yields 0. By type byte: 41 ammo casts to 1.0; 40 weapon
/// needs its reach check, then the damage callee with condition 1.0;
/// 26 clothing reads its value through the callee; 24 armor needs the
/// reach check, then the rating callee on the truncated rating;
/// 30 yields 100.0; everything else 0.
pub fn form_value(
    form_type: Option<u8>,
    cast_ok: bool,
    reach_ok: bool,
    callee_result: f32,
) -> f32 {
    let mut result = 0.0f32;
    let ty = match form_type {
        None => return result,
        Some(t) => t,
    };
    match ty {
        41 => {
            if cast_ok {
                result = 1.0;
            }
        }
        40 => {
            if cast_ok && reach_ok {
                result = callee_result;
            }
        }
        26 => {
            if cast_ok {
                result = callee_result;
            }
        }
        24 => {
            if cast_ok && reach_ok {
                result = callee_result;
            }
        }
        30 => {
            result = 100.0;
        }
        _ => {}
    }
    result
}

// ---- 00552510: membership flag predicate ----

/// All guards must pass: non-null argument, non-null cell at +0x110,
/// and this object found in the cell's list at +0x8C. Then the
/// argument's index callee selects: 0 tests flag byte bit 1 clear,
/// 1 tests bit 2 clear; anything else stays 0.
pub fn membership_predicate(
    found: bool,
    index_result: u32,
    flag_byte: u8,
) -> u8 {
    let mut result = 0u8;
    if found {
        match index_result {
            0 => {
                if flag_byte & 2 == 0 {
                    result = 1;
                }
            }
            1 => {
                if flag_byte & 4 == 0 {
                    result = 1;
                }
            }
            _ => {}
        }
    }
    result
}

// ---- 0055daf0: clear drain ----

pub struct ClearNode {
    pub item: Option<u32>,
    pub next: Option<usize>,
}

/// Do-while drain: stop at an empty head; a present item is cleaned up
/// (its own destructor chain) and freed; absorb the next node or clear
/// the item.
pub fn drain_clear(nodes: &mut Vec<ClearNode>, head: usize, trace: &mut Trace) {
    loop {
        let empty = nodes[head].next.is_none() && nodes[head].item.is_none();
        if empty {
            break;
        }
        if let Some(item) = nodes[head].item {
            ev(trace, format!("cleanup-item:{}", item));
            ev(trace, format!("heap-free-item:{}", item));
        }
        match nodes[head].next {
            Some(next_idx) => {
                nodes[head].next = nodes[next_idx].next;
                nodes[head].item = nodes[next_idx].item;
                nodes[next_idx].next = None;
                ev(trace, format!("destroy-node:{}", next_idx));
                ev(trace, format!("heap-free-node:{}", next_idx));
            }
            None => {
                nodes[head].item = None;
            }
        }
    }
}

// ---- 00545320: payload destruction by type ----

/// The member clear runs first, unconditionally. Then by type byte:
/// 1 frees the raw data, 2 deletes the payload object; both null the
/// pointer afterwards.
pub fn destroy_payload(data_type: u8, has_data: &mut bool, trace: &mut Trace) {
    ev(trace, "member-clear".into());
    match data_type {
        1 => {
            ev(trace, "heap-free-data".into());
            *has_data = false;
        }
        2 => {
            ev(trace, "delete-payload".into());
            *has_data = false;
        }
        _ => {}
    }
}

// ---- 00545e80: leveled-object construction ----

/// Canon store order after base construction: fields 74/78 zero, type
/// 0x31, byte 7C zero, the base-class fields 0C/10 zero, byte 7D zero.
pub fn construct_leveled(trace: &mut Trace) -> u8 {
    ev(trace, "base-construct".into());
    0x31
}

// ---- 00548e30: item-array resize, third variant ----

pub fn resize_item_array_c(state: &mut ItemArrayState, new_size: u32, shrink: bool, trace: &mut Trace) {
    resize_item_array(state, new_size, shrink, trace)
}

// ---- 00547a40: guarded process walk ----

/// Only when the guard field equals 1: walk the list (a null item
/// breaks; the next pointer is taken before processing). An object
/// whose child check passes (against its unresolved reference) is
/// applied globally with its resolved reference, field block and state
/// predicate, then inserted into the context list.
pub fn process_guarded(
    guard: i32,
    items: &[Option<(u32, bool)>],
    trace: &mut Trace,
) {
    if guard != 1 {
        return;
    }
    for item in items {
        let (id, check_ok) = match item {
            None => break,
            Some(p) => *p,
        };
        if check_ok {
            ev(trace, format!("global-apply:{}", id));
            ev(trace, format!("context-insert:{}", id));
        }
    }
}
