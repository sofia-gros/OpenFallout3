//! m07: flag predicates, string writes, random range and save walks.
use crate::common::*;

// ---- 0054a910: type 0x2B bit-23 predicate ----

pub fn flag_bit23_if_type2b(record_type: u8, flags: u32) -> bool {
    if record_type == 0x2b {
        return ((flags >> 23) as u8) & 1 != 0;
    }
    false
}

// ---- 0054d490: byte flag bit 1 ----

pub fn byte_flag_bit1(byte: u8) -> bool {
    byte & 2 != 0
}

// ---- 0054d4d0: extra-flag four-value load ----

/// Base load first; the stream's extra flag (bit 1 of the flag word)
/// gates four dword reads into the value array, in order. (The canon
/// loop condition is the constant `remaining` post-decrement pattern
/// that runs exactly four times.)
pub fn load_four_values(extra: bool, trace: &mut Trace) {
    ev(trace, "base-load".into());
    if extra {
        for i in 0..4 {
            ev(trace, format!("read-value:{}", i));
        }
    }
}

// ---- 0054dea0: field bit 0x19 ----

pub fn field_bit25(word: u32) -> bool {
    ((word >> 0x19) & 1) != 0
}

// ---- 0054eaa0: three-way global selection ----

pub fn select_by_mode(mode: i32, values: [i32; 3]) -> i32 {
    let mut result = 0;
    match mode {
        0 => result = values[2],
        1 => result = values[1],
        2 => result = values[0],
        _ => {}
    }
    result
}

// ---- 00551040: eyes flag copy ----

/// Cast first. On success: base load, then copy the three eye flags —
/// flag 1 straight, flags 2 and 4 through the inverted setter (set when
/// the source bit is set, with the setter's own inversion cancelling
/// out to a plain copy in effect but a distinct call path).
pub fn copy_eye_flags(cast_flags: Option<u8>, own: &mut u8, trace: &mut Trace) {
    if let Some(other) = cast_flags {
        ev(trace, "base-load".into());
        if other & 1 != 0 {
            *own |= 1;
        } else {
            *own &= !1;
        }
        ev(trace, "set-flag-inv:2".into());
        if other & 2 != 0 {
            *own |= 2;
        } else {
            *own &= !2;
        }
        ev(trace, "set-flag-inv:4".into());
        if other & 4 != 0 {
            *own |= 4;
        } else {
            *own &= !4;
        }
    }
}

// ---- 005513f0: composite size ----

/// u16 sum: base callee + component callee + (flag 2 ? 4 : 0), wrapping
/// at u16 width.
pub fn composite_size(flags: u32, base: u16, component: u16) -> u16 {
    let mut result = base;
    result = result.wrapping_add(component);
    if flags & 2 != 0 {
        result = result.wrapping_add(4);
    }
    result
}

// ---- 00552490: race difference chain ----

pub fn race_differs(cast: Option<(bool, u8)>, own_flags: u8) -> bool {
    let (base_differs, other_flags) = match cast {
        None => return true,
        Some(p) => p,
    };
    if base_differs {
        return true;
    }
    if other_flags != own_flags {
        return true;
    }
    false
}

// ---- 00544d90: unset-action sub-call ----

pub fn sub_call_if_unset(flags: u32, trace: &mut Trace) {
    if ((flags >> 3) as u8) & 1 != 0 {
        return;
    }
    ev(trace, "sub-init".into());
    ev(trace, "set-flag:1".into());
}

// ---- 00547e60: equivalence record equality ----

/// All eleven members compare in one AND chain in canon order: the two
/// shorts, then floats 1C, 20, 24, 10, 14, 18, 04, 08, 0C.
pub fn record_equivalent(a: &[f32; 9], a_shorts: [i16; 2], b: &[f32; 9], b_shorts: [i16; 2]) -> bool {
    let mut equal = false;
    if a_shorts[0] == b_shorts[0]
        && a_shorts[1] == b_shorts[1]
        && a[6] == b[6]
        && a[7] == b[7]
        && a[8] == b[8]
        && a[3] == b[3]
        && a[4] == b[4]
        && a[5] == b[5]
        && a[0] == b[0]
        && a[1] == b[1]
        && a[2] == b[2]
    {
        equal = true;
    }
    equal
}

// ---- 0054d850: block write with length-prefixed strings ----

/// The 28-byte header block writes first. Each string then writes as a
/// length byte (the measured length of the string's text — the raw
/// pointer test has identical arms in canon) followed by that many
/// characters when non-zero; a null text pointer reads as the shared
/// default string.
pub fn write_block_with_strings(
    first: Option<&str>,
    second: Option<&str>,
    default_text: &str,
    trace: &mut Trace,
) {
    ev(trace, "write-block:28".into());
    for text in [first, second] {
        let s = text.unwrap_or(default_text);
        let len = s.len() as u8;
        ev(trace, format!("write-len:{}", len));
        if len != 0 {
            ev(trace, format!("write-text:{}", len));
        }
    }
}

// ---- 00552450: hair byte copy ----

pub fn copy_hair_byte(cast_byte: Option<u8>, own: &mut u8, trace: &mut Trace) {
    if let Some(value) = cast_byte {
        ev(trace, "base-load".into());
        *own = value;
    }
}

// ---- 0055f010: redirected reference resolution ----

/// With a reference whose redirect flag (bit 5) is set and follow
/// requested, the extra-data resolver runs; its non-null result wins.
/// All other paths return the original reference.
pub fn resolve_reference(
    reference: Option<u32>,
    redirected: bool,
    follow: bool,
    resolved: Option<u32>,
) -> Option<u32> {
    let original = reference;
    if original.is_some() && redirected && follow {
        if resolved.is_some() {
            return resolved;
        }
    }
    original
}

// ---- 00543d70: text entry save ----

/// Type chunk first; a non-null non-empty text writes under the second
/// tag with size strlen + 1; then the u16 chunk; then the member save.
pub fn save_text_entry(type_code: u8, text: Option<&str>, word: u16, trace: &mut Trace) {
    ev(trace, format!("chunk:EFPF:{}", type_code));
    if let Some(t) = text {
        if !t.is_empty() {
            ev(trace, format!("chunk:FE2:{}:{}", t, t.len() + 1));
        }
    }
    ev(trace, format!("chunk:FE3:{}", word));
    ev(trace, "member-save".into());
}

// ---- 005462e0: ability entry clone ----

/// Heap-allocate the entry; placement-construct when allocation
/// succeeded; copy the ability pointer, then run the base copy. (A
/// failed allocation makes canon store through null — undefined
/// behaviour recorded, not reproduced.)
pub fn clone_ability_entry(alloc_ok: bool, trace: &mut Trace) -> Option<u32> {
    ev(trace, "heap-alloc".into());
    if !alloc_ok {
        ev(trace, "alloc-failed:null-store-not-reproduced".into());
        return None;
    }
    ev(trace, "copy-ability".into());
    ev(trace, "base-copy-from".into());
    Some(1)
}

// ---- 0054a210: message construction ----

pub fn construct_message(trace: &mut Trace) -> (bool, u8) {
    ev(trace, "base-construct".into());
    (false, 0x5d)
}

// ---- 00552a80: recursive inner check ----

/// The inner predicate gates everything: with arg3 set and a peer
/// present, recurse into the peer; otherwise a passed inner check is
/// itself the result.
pub fn check_inner(inner_ok: bool, arg3: bool, has_peer: bool, peer_result: bool) -> bool {
    let mut result = false;
    if inner_ok {
        if arg3 && has_peer {
            result = peer_result;
        } else {
            result = true;
        }
    }
    result
}

// ---- 00543700: gated random range addition ----

/// Gate first. On success: draw = random bound-u32; the delta is
/// (double)(high - low) * (float)draw * (1/2^32) + low, computed in
/// that order, and added into the destination.
pub fn gated_random_add(gate_ok: bool, current: f32, low: f32, high: f32, draw: u32) -> f32 {
    if gate_ok {
        let span = high as f64 - low as f64;
        let delta = ((span * draw as f32 as f64) * (1.0 / 4294967296.0) + low as f64) as f32;
        return current + delta;
    }
    current
}

// ---- 00546fa0: component save sequence ----

/// Gate build; components A, B (extra call), C with the NOCI tag, D;
/// the five-byte data block under the data tag; every linked item's
/// virtual save in list order; finish call.
pub fn save_components(item_count: usize, trace: &mut Trace) {
    ev(trace, "build-gate-record".into());
    ev(trace, "comp-a-save".into());
    ev(trace, "comp-b-save".into());
    ev(trace, "comp-c-save:NOCI".into());
    ev(trace, "comp-d-save".into());
    ev(trace, "chunk:ATAD:5".into());
    for i in 0..item_count {
        ev(trace, format!("item-save:{}", i));
    }
    ev(trace, "finish-build".into());
}

// ---- 0054ba30: strict-bounds float store ----

pub fn store_float_strict(
    data: Option<&mut [f32]>,
    count: u32,
    index: u32,
    value: f32,
) {
    if index < count {
        if let Some(table) = data {
            table[index as usize] = value;
        }
    }
}

// ---- 0054bb40: animation time lookup ----

/// Negative action logs "too small" and returns 0; an action at or past
/// the count logs "too big" and returns 0; a null times array returns
/// 0; a NaN entry logs and returns 0; otherwise the stored time.
pub fn anim_time(
    action: i32,
    num_times: u32,
    times: Option<&[f32]>,
    group_id: u16,
    trace: &mut Trace,
) -> f32 {
    if action < 0 {
        ev(trace, format!("log:too-small:{}", action));
        return 0.0;
    }
    if action as u32 >= num_times {
        ev(trace, format!("log:too-big:{}:{}", action, num_times));
        return 0.0;
    }
    let times = match times {
        None => return 0.0,
        Some(t) => t,
    };
    let _ = group_id;
    if times[action as usize].is_nan() {
        ev(trace, format!("log:qnan:{}", action));
        return 0.0;
    }
    times[action as usize]
}
