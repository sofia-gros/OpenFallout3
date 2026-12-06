//! m30: quest size, derived value dispatch, part setter, grab-IK copy.
use crate::common::*;

// ---- 0055cc00: quest size computation ----

/// Start from the base size. Framing adds 6; flag 2 adds 1; the sign
/// flag adds 1 plus, per stage, 2 and count + count * 4 + 1 where count
/// is the stage's target count. Flag 0x40000000 adds the extra member's
/// size. (The debug log reports size - base.)
pub fn compute_quest_size(
    base: u16,
    framed: bool,
    flags: u32,
    stage_target_counts: &[u16],
    extra_size: u16,
) -> u16 {
    let mut size = base;
    if framed {
        size += 6;
    }
    if flags & 2 != 0 {
        size += 1;
    }
    if flags & 0x8000_0000 != 0 {
        size += 1;
        for count in stage_target_counts {
            size += 2;
            size += count + count * 4 + 1;
        }
    }
    if flags & 0x4000_0000 != 0 {
        size += extra_size;
    }
    size
}

// ---- 005554d0: derived value (limb range) ----

/// Indices 0x20..=0x2D map through the index table: the value is the
/// byte at a14[i], plus a22[i] when the outer object's predicate is
/// false. All other indices delegate to the main derived-value switch.
pub fn derived_value_limb(
    index: i32,
    mapped: usize,
    a14: &[u8; 14],
    a22: &[u8; 14],
    outer_pred: bool,
    fallback: i32,
) -> i32 {
    if (index.wrapping_sub(0x20) as u32) <= 0xd {
        let mut v = a14[mapped] as i32;
        if !outer_pred {
            v += a22[mapped] as i32;
        }
        return v;
    }
    fallback
}

// ---- 00555530: part value setter ----

/// Indices 0x20..=0x2D write the truncated byte into the mapped part
/// slot and call v48(0x200); anything else delegates to the sibling
/// setter.
pub fn set_part_value(
    index: i32,
    value: i32,
    mapped: usize,
    parts: &mut [i8; 14],
    trace: &mut Trace,
) {
    if (0x20..=0x2d).contains(&index) {
        parts[mapped] = value as i8;
        ev(trace, "v48:0x200".into());
    } else {
        ev(trace, format!("delegate-set:{}:{}", index, value));
    }
}

// ---- 005496b0: grab-IK data copy ----

/// Clear the element array; free every string in the string array and
/// clear it; resize both arrays to the source's counts (shrinking
/// allowed); copy the elements; deep-copy each string (alloc len + 1,
/// copy); copy the head byte last.
pub fn copy_grab_ik(
    own_strings: usize,
    other_elements: usize,
    other_strings: &[usize],
    trace: &mut Trace,
) {
    ev(trace, "clear-elements".into());
    for i in 0..own_strings {
        ev(trace, format!("heap-free-string:{}", i));
    }
    ev(trace, "clear-strings".into());
    ev(trace, format!("resize-elements:{}", other_elements));
    ev(trace, format!("resize-strings:{}", other_strings.len()));
    for i in 0..other_elements {
        ev(trace, format!("copy-element:{}", i));
    }
    for (i, len) in other_strings.iter().enumerate() {
        ev(trace, format!("dup-string:{}:{}", i, len + 1));
    }
    ev(trace, "copy-head-byte".into());
}
