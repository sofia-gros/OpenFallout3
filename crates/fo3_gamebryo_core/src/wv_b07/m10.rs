//! m10: chunk saves, listeners, swaps and random selection.
use crate::common::*;

// ---- 00546370: quest perk entry save ----

/// Header record (type 1, the two bytes — stored b first in the struct
/// initialisation order: b, a, type) under the first tag; a present
/// data pointer writes its field 0C under the data tag; closing tag.
pub fn save_quest_entry(byte04: u8, byte05: u8, data_field: Option<i32>, trace: &mut Trace) {
    ev(trace, format!("chunk:EKRP:{}:{}:1", byte04, byte05));
    if let Some(v) = data_field {
        ev(trace, format!("chunk:ATAD:{}", v));
    }
    ev(trace, "chunk:FKRP".into());
}

// ---- 0054be10: animation group construction ----

/// Base construction (with its global counter increment), table reseat,
/// zeroed fields and five false bytes in order, the shared zero point,
/// then the value init call, then the two trailing dwords zeroed.
pub fn construct_anim_group(value: i32, trace: &mut Trace) {
    ev(trace, "base-construct".into());
    ev(trace, "reseat-table".into());
    ev(trace, format!("init-value:{}", value));
    ev(trace, "zero-tail".into());
}

// ---- 00542a20: first part of a kind ----

pub fn first_part_of_kind(items: &[Option<(u32, i8)>], kind: i32) -> Option<u32> {
    let mut result = None;
    for item in items {
        if let Some((id, k)) = item {
            if *k as i32 == kind {
                result = Some(*id);
                break;
            }
        }
    }
    result
}

// ---- 00546f50: unset-owner listener broadcast ----

/// Only when the set bit (flags bit 3) is clear: initialise the
/// sub-object, notify every listener through its table slot in list
/// order, then set the flag with true.
pub fn broadcast_listeners(is_set: bool, listeners: &[Option<u32>], trace: &mut Trace) {
    if !is_set {
        ev(trace, "init-sub".into());
        for l in listeners {
            if let Some(id) = l {
                ev(trace, format!("notify-listener:{}", id));
            }
        }
        ev(trace, "set-flag:true".into());
    }
}

// ---- 0054d290: creature save with record swap ----

/// Gate build; member saves in 18/24/2C order (2C with the NOCI tag);
/// the record (flags word first, then the four values) byte-swaps when
/// the global swap flag is set, writes as 0x1C bytes under the data
/// tag, and swaps back; the seven-byte attribute block then writes
/// under the attribute tag; finish call.
pub fn save_creature_record(swap: bool, record: &mut [u32; 7], trace: &mut Trace) {
    ev(trace, "build-gate-record".into());
    ev(trace, "member18-save".into());
    ev(trace, "member24-save".into());
    ev(trace, "member2c-save:NOCI".into());
    if swap {
        record[4] = record[4].swap_bytes();
        for i in 0..4 {
            record[i] = record[i].swap_bytes();
        }
    }
    ev(trace, "chunk:ATAD:28".into());
    if swap {
        record[4] = record[4].swap_bytes();
        for i in 0..4 {
            record[i] = record[i].swap_bytes();
        }
    }
    ev(trace, "read-attributes".into());
    ev(trace, "chunk:ATTA:7".into());
    ev(trace, "finish-build".into());
}

// ---- 00552b10: effect copy with flag preservation ----

/// Cast first; failure returns. Base load, conditions copy, then the
/// flag word and trailing dword copy from the source — but bit 6 of
/// the destination flag word is preserved from its *pre-copy* value
/// when the form's own bit 14 is clear: it is restored or cleared to
/// match the saved bit after the copy.
pub fn copy_effect(
    cast: Option<(u32, i32, bool)>,
    own_bits: u32,
    dst_flags: &mut u32,
    dst_tail: &mut i32,
    trace: &mut Trace,
) {
    let (src_flags, src_tail, had_bit6) = match cast {
        None => return,
        Some(p) => p,
    };
    ev(trace, "base-load".into());
    ev(trace, "copy-conditions".into());
    *dst_flags = src_flags;
    *dst_tail = src_tail;
    if ((own_bits >> 14) as u8) & 1 != 0 {
        return;
    }
    if had_bit6 {
        *dst_flags |= 0x40;
    } else {
        *dst_flags &= !0x40;
    }
}

// ---- 0055e200: object teardown ----

/// Sub-object call, two member calls in order, then a present resource
/// is released through its call, freed, and nulled.
pub fn teardown_object(has_resource: &mut bool, trace: &mut Trace) {
    ev(trace, "sub-call".into());
    ev(trace, "member-call-a".into());
    ev(trace, "member-call-b".into());
    if *has_resource {
        ev(trace, "resource-release".into());
        ev(trace, "heap-free-resource".into());
        *has_resource = false;
    }
}

// ---- 0054a440: chance-based bucket selection ----

/// Walk the bucket list while nodes remain (with a next or a data) and
/// no result yet: an item with an object draws a random number; when
/// draw % 100 is below the item's chance byte, the object is the
/// result. The walk advances regardless.
pub fn select_by_chance(nodes: &[(Option<(u32, u8)>, bool)], draws: &[u32]) -> Option<u32> {
    let mut result = None;
    let mut draw_iter = draws.iter();
    for (item, has_next) in nodes {
        let terminal = !*has_next && item.is_none();
        if terminal || result.is_some() {
            break;
        }
        if let Some((object, chance)) = item {
            let r = draw_iter.next().copied().unwrap_or(0);
            if r % 100 < *chance as u32 {
                result = Some(*object);
            }
        }
    }
    result
}

// ---- 00542930: body-part data post-load ----

/// The set bit (flags bit 3) returns at once. Each present part of the
/// fifteen is initialised with this owner, in slot order. A stored
/// ragdoll reference is resolved through the id seam and cast; failure
/// logs the "could not find ragdoll" message. The set-flag call with 1
/// closes, on every non-early path.
pub fn post_load_body_parts(
    is_set: bool,
    parts: &[bool; 15],
    ragdoll: Option<u32>,
    resolved_ok: bool,
    trace: &mut Trace,
) {
    if is_set {
        return;
    }
    for (i, present) in parts.iter().enumerate() {
        if *present {
            ev(trace, format!("init-part:{}", i));
        }
    }
    if let Some(id) = ragdoll {
        ev(trace, format!("resolve-ragdoll:{}", id));
        if !resolved_ok {
            ev(trace, format!("log:ragdoll-missing:{}", id));
        }
    }
    ev(trace, "set-flag:1".into());
}
