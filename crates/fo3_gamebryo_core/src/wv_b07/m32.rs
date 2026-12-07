//! m32: note save, quest-stage init, idle init.
use crate::common::*;

// ---- 00545380: note save ----

/// Prologue; full-name save; model save; icon save under ICON; pickup
/// call; the type byte written under DATA. Each owner quest's id goes
/// under ONAM. By type: 0 writes the sound id under SNAM; 1 writes the
/// text under TNAM; 2 writes the texture name (length + 1) under XNAM;
/// 3 writes topic id under TNAM and speaker id under SNAM. Close call.
pub fn save_note(
    note_type: i8,
    owner_quests: &[u32],
    payload: &[Option<u32>],
    texture_name_len: usize,
    trace: &mut Trace,
) {
    ev(trace, "save-prologue".into());
    ev(trace, "save-full-name".into());
    ev(trace, "save-model:MODL:MODT".into());
    ev(trace, "save-icon:ICON".into());
    ev(trace, "pickup-call".into());
    ev(trace, format!("write-data-byte:{}", note_type));
    for id in owner_quests {
        ev(trace, format!("write-onam:{}", id));
    }
    match note_type {
        0 => {
            if let Some(id) = payload.first().copied().flatten() {
                ev(trace, format!("write-snam:{}", id));
            }
        }
        1 => {
            if payload.first().copied().flatten().is_some() {
                ev(trace, "write-text:TNAM".into());
            }
        }
        2 => {
            if payload.first().copied().flatten().is_some() {
                ev(trace, format!("write-xnam:{}", texture_name_len + 1));
            }
        }
        3 => {
            if let Some(id) = payload.first().copied().flatten() {
                ev(trace, format!("write-tnam:{}", id));
            }
            if let Some(id) = payload.get(1).copied().flatten() {
                ev(trace, format!("write-snam:{}", id));
            }
        }
        _ => {}
    }
    ev(trace, "close-save".into());
}

// ---- 0055c840: quest stage init ----

/// Deleted flag returns. Member 18 init; when member 1C exists: create
/// its object into field 5C, back-link it to this, run the flags call
/// when created, and — with the global byte set — set byte 3C bit 1
/// and call v12(2). Member 54 init runs. Every node-44 item gets call
/// A, every node-4C item call B. Byte 3C bit 1 then sets or clears bit
/// 0x10 accordingly. Final call with 1.
pub fn init_quest_stage(
    deleted: bool,
    has_member1c: bool,
    created: bool,
    global_byte: bool,
    items_a: usize,
    items_b: usize,
    byte3c: &mut u8,
    trace: &mut Trace,
) {
    if deleted {
        return;
    }
    ev(trace, "member18-init".into());
    if has_member1c {
        ev(trace, "create-member-object".into());
        ev(trace, "back-link".into());
        if created {
            ev(trace, "flags-call:0x40000000".into());
        }
        if global_byte {
            *byte3c |= 1;
            ev(trace, "v12:2".into());
        }
    }
    ev(trace, "member54-init".into());
    for i in 0..items_a {
        ev(trace, format!("item-call-a:{}", i));
    }
    for i in 0..items_b {
        ev(trace, format!("item-call-b:{}", i));
    }
    if *byte3c & 1 != 0 {
        *byte3c |= 0x10;
    } else {
        *byte3c &= 0xef;
    }
    ev(trace, "final-call:1".into());
}

// ---- 00552fd0: idle init ----

/// Deleted flag returns. The sub-30 init runs. The anim group section
/// (byte 38 & 0x3F) is invalid when >= 8 and outside 0x14..=0x15: log
/// and reset it to 7 preserving the other bits ((b & 0xC7) | 7). The
/// parent (44) and previous (48) idles resolve, each logging its own
/// "could not find" message on failure. Final call with 1.
pub fn init_idle(
    deleted: bool,
    byte38: &mut u8,
    parent: Option<u32>,
    parent_found: bool,
    previous: Option<u32>,
    previous_found: bool,
    trace: &mut Trace,
) {
    if deleted {
        return;
    }
    ev(trace, "sub30-init".into());
    let group = *byte38 & 0x3f;
    if group >= 8 && !(0x14..=0x15).contains(&group) {
        ev(trace, "log:invalid-anim-group".into());
        *byte38 = (*byte38 & 0xc7) | 7;
    }
    if let Some(id) = parent {
        ev(trace, format!("resolve-parent:{}", id));
        if !parent_found {
            ev(trace, format!("log:parent-not-found:{}", id));
        }
    }
    if let Some(id) = previous {
        ev(trace, format!("resolve-previous:{}", id));
        if !previous_found {
            ev(trace, format!("log:previous-not-found:{}", id));
        }
    }
    ev(trace, "final-call:1".into());
}
