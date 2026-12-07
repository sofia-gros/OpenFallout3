//! m33: clamped value setter, condition subject check, IK copies, ragdoll copy.
use crate::common::*;

// ---- 0054e880: value setter with byte path and clamp ----

/// When the global table entry for the index uses a byte: store the
/// truncated byte and fire the changed callback with 0x200. Other
/// indices except 0x38 delegate to the sibling setter. Index 0x38
/// clamps: below 0 stores 0, above 0xFFFF stores 0xFFFF, else the
/// value.
pub fn set_value_clamped(
    index: u32,
    value: i32,
    uses_byte: bool,
    byte_value: &mut u8,
    stored: &mut i32,
    trace: &mut Trace,
) {
    if uses_byte {
        *byte_value = value as u8;
        ev(trace, "changed:0x200".into());
        return;
    }
    if index != 0x38 {
        ev(trace, format!("delegate-set:{}:{}", index, value));
        return;
    }
    if value < 0 {
        *stored = 0;
        return;
    }
    if value > 0xffff {
        *stored = 0xffff;
        return;
    }
    *stored = value;
}

// ---- 005464c0: condition subject check ----

pub enum SubjectKind {
    Temporary,
    Direct,
    None,
}

/// A count mismatch logs and fails. Per subject a temporary is built
/// and initialised: v57 subjects fill it from the form (reference =
/// temporary); else v60 subjects reference themselves. With a
/// reference, the condition call runs — its false *return* fails the
/// whole check (the produced result value is ignored). With no
/// reference canon dereferences the null reference to log — undefined
/// behaviour, recorded here, not reproduced.
pub fn check_condition_subjects(
    expected_count: u8,
    subjects: &[SubjectKind],
    condition_returns: &[bool],
    trace: &mut Trace,
) -> bool {
    if subjects.len() as u8 != expected_count {
        ev(trace, "log:subject-count-mismatch".into());
        return false;
    }
    for (i, subject) in subjects.iter().enumerate() {
        ev(trace, "build-temporary".into());
        match subject {
            SubjectKind::Temporary => {
                ev(trace, format!("fill-temporary:{}", i));
                if !condition_returns[i] {
                    return false;
                }
            }
            SubjectKind::Direct => {
                if !condition_returns[i] {
                    return false;
                }
            }
            SubjectKind::None => {
                ev(trace, "null-reference-log-not-reproduced".into());
            }
        }
    }
    true
}

// ---- 00549520: look-IK data copy ----

/// Identical protocol to the grab-IK copy: clear elements, free and
/// clear strings, resize both, copy elements, deep-copy strings, copy
/// the head byte.
pub fn copy_look_ik(
    own_strings: usize,
    other_elements: usize,
    other_strings: &[usize],
    trace: &mut Trace,
) {
    crate::m30::copy_grab_ik(own_strings, other_elements, other_strings, trace);
}

// ---- 00549e90: ragdoll copy ----

/// Cast failure returns. Base copy, then the three pointer/int fields,
/// then the five embedded sub-object copies at 0x40, 0x90 (foot IK),
/// 0xD0 (look IK), 0xF4 (grab IK) and 0x118 (feedback profile).
pub fn copy_ragdoll(cast_ok: bool, trace: &mut Trace) {
    if !cast_ok {
        return;
    }
    ev(trace, "base-copy".into());
    ev(trace, "copy-fields:actor-base:body-part:type".into());
    ev(trace, "copy-sub:0x40".into());
    ev(trace, "copy-sub:0x90:foot".into());
    ev(trace, "copy-sub:0xd0:look".into());
    ev(trace, "copy-sub:0xf4:grab".into());
    ev(trace, "copy-sub:0x118:feedback".into());
}
