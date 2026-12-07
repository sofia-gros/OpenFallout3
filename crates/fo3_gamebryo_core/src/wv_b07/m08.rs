//! m08: pair dispatches, clones, equality chains and broadcasts.
use crate::common::*;

// ---- 00551360 / 00551390 / 005513c0: pair call plus change mark ----

pub fn pair_call_mark_a(a: i32, b: i32, trace: &mut Trace) {
    ev(trace, format!("member-pair-a:{}:{}", a, b));
    ev(trace, "mark-changed:4".into());
}

pub fn pair_call_mark_b(a: i32, b: i32, trace: &mut Trace) {
    ev(trace, format!("member-pair-b:{}:{}", a, b));
    ev(trace, "mark-changed:4".into());
}

pub fn pair_call_mark_c(first: u32, second: u32, trace: &mut Trace) {
    ev(trace, format!("component-pair:{}:{}", first, second));
    ev(trace, "mark-changed:4".into());
}

// ---- 00551460: pair propagation with conditional dword ----

pub fn propagate_pair(first: u32, second: u32, trace: &mut Trace) {
    ev(trace, format!("base-pair:{}:{}", first, second));
    ev(trace, format!("component-pair:{}:{}", first, second));
    if first & 2 != 0 {
        ev(trace, "write-dword:34".into());
    }
}

// ---- 00541650: constant field reset ----

#[derive(Default)]
pub struct ConstantReset {
    pub f48: u32,
    pub b45: u8,
    pub b44: u8,
    pub b46: u8,
    pub w4c: u16,
    pub b47: u8,
    pub w4e: u16,
    pub w50: u16,
    pub w52: u16,
    pub w54: u16,
    pub w56: u16,
    pub w58: u16,
    pub w5a: u16,
    pub f60: u32,
    pub f64: u32,
    pub f5c: u32,
}

/// Canon store order preserved exactly, constants included.
pub fn reset_constants(state: &mut ConstantReset) {
    state.f48 = 0;
    state.b45 = 0;
    state.b44 = 0;
    state.b46 = 0;
    state.w4c = 0;
    state.b47 = 0;
    state.w4e = 0;
    state.w50 = 100;
    state.w52 = 50;
    state.w54 = 20;
    state.w56 = 5;
    state.w58 = 0;
    state.w5a = 80;
    state.f60 = 0;
    state.f64 = 0;
    state.f5c = 128;
}

// ---- 00546070: quest entry clone ----

/// Same allocation protocol as the ability clone; copies the data
/// pointer and the flag byte before the base copy. Allocation failure
/// leaves canon storing through null (undefined behaviour, recorded).
pub fn clone_quest_entry(
    alloc_ok: bool,
    data: u32,
    flag0c: u8,
    trace: &mut Trace,
) -> Option<(u32, u8)> {
    ev(trace, "heap-alloc".into());
    if !alloc_ok {
        ev(trace, "alloc-failed:null-store-not-reproduced".into());
        return None;
    }
    ev(trace, "copy-data-and-flag".into());
    ev(trace, "base-copy-from".into());
    Some((data, flag0c))
}

// ---- 00547d50: lighting data equality ----

/// Sixteen members in one AND chain: shorts 00/02/04, byte 06, then the
/// twelve floats 08 through 34 in offset order.
pub fn lighting_equal(
    a_shorts: [i16; 3],
    a_byte: u8,
    a_floats: &[f32; 12],
    b_shorts: [i16; 3],
    b_byte: u8,
    b_floats: &[f32; 12],
) -> bool {
    let mut result = false;
    if a_shorts[0] == b_shorts[0]
        && a_shorts[1] == b_shorts[1]
        && a_shorts[2] == b_shorts[2]
        && a_byte == b_byte
        && a_floats == b_floats
    {
        result = true;
    }
    result
}

// ---- 00549840: spectator package copy ----

#[derive(Clone, Copy, Default)]
pub struct SpectatorFields {
    pub b00: u8,
    pub w0c: u16,
    pub w0e: u16,
    pub w10: u16,
    pub b12: u8,
    pub f14: f32,
    pub f18: f32,
    pub f1c: f32,
    pub f20: f32,
}

/// The sub-package completeness call runs first (result discarded);
/// then the nine fields copy in canon order: 00, 0C, 0E, 10, 14, 1C,
/// 12, 18, 20.
pub fn copy_spectator(dst: &mut SpectatorFields, src: &SpectatorFields, trace: &mut Trace) {
    ev(trace, "sub-is-complete".into());
    dst.b00 = src.b00;
    dst.w0c = src.w0c;
    dst.w0e = src.w0e;
    dst.w10 = src.w10;
    dst.f14 = src.f14;
    dst.f1c = src.f1c;
    dst.b12 = src.b12;
    dst.f18 = src.f18;
    dst.f20 = src.f20;
}

// ---- 0054a7c0: bucket array clone ----

/// Purge all twelve own lists first (the purge routine of this block).
/// With a source: for each bucket in order, walk its nodes to the
/// terminal node; clone each item (allocation, then id/flag copy when
/// both item and original exist) and insert it into the same bucket.
pub fn clone_buckets(
    source: Option<&[Vec<(u32, u8)>; 12]>,
    trace: &mut Trace,
) {
    for i in 0..12 {
        ev(trace, format!("purge-list:{}", i));
    }
    if let Some(buckets) = source {
        for (i, bucket) in buckets.iter().enumerate() {
            for (id, flag) in bucket {
                ev(trace, format!("clone-item:{}:{}:{}", i, id, flag));
                ev(trace, format!("insert-item:{}", i));
            }
        }
    }
}

// ---- 0055e320: text accessor with global default (third layout) ----

pub fn text_or_default_third<'a>(text: Option<&'a str>, default_text: &'a str) -> &'a str {
    if let Some(t) = text {
        return t;
    }
    default_text
}

// ---- 0055f7b0: entry lookup with kind fallback ----

/// slot = type - 2, clamped to -1 (u32 max) when above 2. kind > 1 or
/// slot > 2 fails at once. The primary lookup's entry must pass its
/// check; otherwise the opposite kind is tried (0<->1) and its entry
/// must pass the same check.
pub fn lookup_entry_fallback(
    kind: u32,
    record_type: u32,
    lookup: &dyn Fn(u32, u32) -> Option<(u32, bool)>,
) -> Option<u32> {
    let mut slot = record_type.wrapping_sub(2);
    if slot > 2 {
        slot = u32::MAX;
    }
    if kind > 1 || slot > 2 {
        return None;
    }
    if let Some((id, ok)) = lookup(kind, slot) {
        if ok {
            return Some(id);
        }
    }
    let swapped = match kind {
        0 => 1,
        1 => 0,
        _ => return None,
    };
    if let Some((id, ok)) = lookup(swapped, slot) {
        if ok {
            return Some(id);
        }
    }
    None
}

// ---- 005422c0: owner item flag broadcast ----

/// For each owner item in count order: resolve its mid object (the
/// item's own getter, or the passed object's when the item is null);
/// skip null mids and null inner pointers; cast the inner through its
/// RTTI parent chain to the target type and skip failures. Each target
/// receives, for k in 0..15: (index+100, 1) when k == index, else
/// (k, 0) and (k+200, 0); and in all cases (k*1000, 0) afterwards.
pub fn broadcast_item_flags(
    index: i32,
    items: &[Option<Option<bool>>],
    fallback: Option<Option<bool>>,
    trace: &mut Trace,
) {
    for item in items {
        let resolved = match item {
            None => &fallback,
            Some(_) => item,
        };
        let is_target = match resolved {
            None => continue,
            Some(t) => match t {
                None => continue,
                Some(b) => *b,
            },
        };
        if !is_target {
            continue;
        }
        for k in 0..15i32 {
            if k == index {
                ev(trace, format!("flag-call:{}:1", index + 100));
            } else {
                ev(trace, format!("flag-call:{}:0", k));
                ev(trace, format!("flag-call:{}:0", k + 200));
            }
            ev(trace, format!("flag-call:{}:0", k * 1000));
        }
    }
}

// ---- 00543ad0: leveled-list entry clone ----

/// Allocate eight bytes, construct (list pointer cleared), copy the
/// source's list pointer in, return the new object.
pub fn clone_leveled_entry(list_pointer: u32, trace: &mut Trace) -> u32 {
    ev(trace, "heap-alloc:8".into());
    ev(trace, "construct".into());
    list_pointer
}
