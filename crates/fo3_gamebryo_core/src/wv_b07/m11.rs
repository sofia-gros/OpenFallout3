//! m11: archive reads, ref-clearing, flag walks and map flag merge.
use crate::common::*;

// ---- 00549f40: ragdoll construction ----

pub fn construct_ragdoll(trace: &mut Trace) -> u8 {
    ev(trace, "base-construct".into());
    ev(trace, "init-ragdoll".into());
    0x63
}

// ---- 0054d930: archive read with two length-prefixed strings ----

/// Read the 0x1C-byte block; then for each of the two strings: read a
/// length byte, and only when non-zero zero a 0x104 buffer, read that
/// many bytes and assign the string.
pub fn read_archive_strings(len1: u8, len2: u8, trace: &mut Trace) {
    ev(trace, "read-block:28".into());
    for (which, len) in [("first", len1), ("second", len2)] {
        ev(trace, format!("read-len:{}", which));
        if len != 0 {
            ev(trace, format!("read-text:{}:{}", which, len));
            ev(trace, format!("set-string:{}", which));
        }
    }
}

// ---- 005514b0: flagged dword load (read side) ----

pub fn load_flagged_dwords_read(stream_flags: u32, trace: &mut Trace) {
    ev(trace, "base-load".into());
    ev(trace, "sub-load".into());
    if (stream_flags >> 1) & 1 != 0 {
        ev(trace, "read-dword:34".into());
    }
    if stream_flags & 0x8000_0000 != 0 {
        ev(trace, "read-dword:40".into());
        ev(trace, "read-dword:44".into());
    }
}

// ---- 005563f0: smart-pointer clear with process restart ----

/// Clear both ref pointers (decrement-and-maybe-delete each, in order).
/// When both end null and a process exists, run the process call and
/// copy its value word into this object's value field.
pub fn clear_and_restart(
    first_held: &mut bool,
    second_held: &mut bool,
    process_value: Option<u16>,
    own_value: &mut u16,
    trace: &mut Trace,
) {
    if *first_held {
        ev(trace, "dec-ref:first".into());
        *first_held = false;
    }
    if *second_held {
        ev(trace, "dec-ref:second".into());
        *second_held = false;
    }
    if !*first_held && !*second_held {
        if let Some(value) = process_value {
            ev(trace, "process-call:1:0:0".into());
            *own_value = value;
        }
    }
}

// ---- 0055c810: flag update walk ----

/// Walk while nodes and their values last: each object is updated with
/// the argument (its own flag bit 0) OR 2.
pub fn update_flag_walk(objects: &[u8], trace: &mut Trace) {
    for flags in objects {
        ev(trace, format!("update:{}", (flags & 1) | 2));
    }
}

// ---- 0055c690: flag byte set/clear with notification ----

pub fn set_flag_notify(flag: bool, flags: &mut u8, trace: &mut Trace) {
    if flag {
        *flags |= 1;
    } else {
        *flags &= 0xfe;
    }
    ev(trace, "target-call:2".into());
}

// ---- 0055ff20: insert when absent ----

pub fn insert_if_absent(existing_ids: &[u32], item: Option<u32>, trace: &mut Trace) {
    if let Some(id) = item {
        if !existing_ids.contains(&id) {
            ev(trace, format!("insert:{}", id));
        }
    }
}

// ---- 00548800: record difference with nullable names ----

/// Name compare: both present → case-insensitive compare; both absent →
/// equal; otherwise the sign is (other absent ? 1 : -1). Any name
/// mismatch or any field mismatch in the OR chain (byte 00, words 0C,
/// 0E, 10, floats 14, 1C, byte 12, floats 20, 18) makes it different.
#[allow(clippy::too_many_arguments)]
pub fn record_differs_named(
    own_name: Option<&str>,
    other_name: Option<&str>,
    own: (u8, u16, u16, u16, f32, f32, u8, f32, f32),
    other: (u8, u16, u16, u16, f32, f32, u8, f32, f32),
) -> bool {
    let cmp = match (own_name, other_name) {
        (Some(a), Some(b)) => {
            if a.eq_ignore_ascii_case(b) {
                0
            } else {
                1
            }
        }
        (None, None) => 0,
        (Some(_), None) => 1,
        (None, Some(_)) => -1,
    };
    let mut result = false;
    if cmp != 0
        || own.0 != other.0
        || own.1 != other.1
        || own.2 != other.2
        || own.3 != other.3
        || own.4 != other.4
        || own.5 != other.5
        || own.6 != other.6
        || own.7 != other.7
        || own.8 != other.8
    {
        result = true;
    }
    result
}

// ---- 00555870: map slot-zero flag merge ----

/// Ensure slot 0 holds an inner object (allocate and set it when
/// empty, with the array's effective-count bookkeeping). Then merge
/// the argument byte into the flags at bits 8..11: flags =
/// (flags & 0xF0FF) | (arg << 8), and return arg << 8.
pub fn merge_slot_flags(
    slot_present: &mut bool,
    flags: &mut u16,
    arg: u8,
    trace: &mut Trace,
) -> i32 {
    if !*slot_present {
        ev(trace, "alloc-inner".into());
        ev(trace, "set-at:0".into());
        *slot_present = true;
    }
    let hi = (arg as i32) << 8;
    *flags = (*flags & 0xf0ff) | (hi as u16);
    hi
}
