//! m38: NPC tail copy, conditional NPC write, idle attach.
use crate::common::*;

// ---- 005579a0: NPC tail copy ----

/// Destroy the own item list; take the derived 198 from the other,
/// copy 19C, 1A0 and 1B8; add every item of the other's list; copy the
/// face data block; and — unless this is the player's form — store the
/// other pointer at 1D0.
pub fn copy_npc_tail(
    other_items: &[u32],
    is_player_form: bool,
    field1d0: &mut Option<u32>,
    trace: &mut Trace,
) {
    ev(trace, "destroy-list".into());
    ev(trace, "copy-derived-198".into());
    ev(trace, "copy:19c:1a0:1b8".into());
    for item in other_items {
        ev(trace, format!("add-item:{}", item));
    }
    ev(trace, "copy-face-data".into());
    if !is_player_form {
        *field1d0 = Some(1);
        ev(trace, "store-other:1d0".into());
    }
}

// ---- 00558db0: conditional NPC write ----

/// Base (load-shaped) member call first. Stream flag bit 9 writes the
/// 0x1C block at 114; bit 10 writes the string at 130; bit 25 writes
/// strings 110 and 1CC; bit 11 writes the has-custom byte (custom data
/// when present, else the embedded block), every float of the 2x2
/// matrices row-major, strings 198 and 1A0, fields 19C and 1B8, and
/// the item list under a count mark (each item as a string write);
/// bit 24 writes the low bit of field 34 as one byte.
pub fn write_npc_conditional(
    flags: u32,
    has_custom: bool,
    matrix_sizes: [(u32, u32); 4],
    items: usize,
    trace: &mut Trace,
) {
    ev(trace, "base-call".into());
    if (flags >> 9) & 1 == 1 {
        ev(trace, "write:114:0x1c".into());
    }
    if (flags >> 10) & 1 == 1 {
        ev(trace, "write-string:130".into());
    }
    if (flags >> 25) & 1 == 1 {
        ev(trace, "write-string:110".into());
        ev(trace, "write-string:1cc".into());
    }
    if (flags >> 11) & 1 == 1 {
        ev(trace, format!("write-has-custom:{}", has_custom));
        for (mi, (rows, cols)) in matrix_sizes.iter().enumerate() {
            for r in 0..*rows {
                for c in 0..*cols {
                    ev(trace, format!("write-float:{}:{}:{}", mi, r, c));
                }
            }
        }
        ev(trace, "write-string:198".into());
        ev(trace, "write-string:1a0".into());
        ev(trace, "write:19c:4".into());
        ev(trace, "write:1b8:4".into());
        ev(trace, "mark-items".into());
        for i in 0..items {
            ev(trace, format!("write-item-string:{}", i));
        }
        ev(trace, format!("patch-item-count:{}", items));
    }
    if (flags >> 24) & 1 == 1 {
        ev(trace, "write-bit:34".into());
    }
}

// ---- 00553710: idle attach ----

/// Flag 0x40 path: take the manager's loose list, refreshing it
/// through the manager call when missing; append self at its count
/// and return true; total failure logs and returns false. Normal path:
/// the array is the parent's children or the manager's; the insert
/// index follows the previous sibling (found + 1, or -1 when absent),
/// and -1 or the disabled bit forces count + 1. Insert, then run the
/// reorder. A missing array logs and returns false.
pub fn attach_idle(
    flag40: bool,
    loose_found_first: bool,
    loose_found_after_refresh: bool,
    has_parent: bool,
    array_found: bool,
    sibling_index: Option<i32>,
    disabled: bool,
    array_count: u32,
    trace: &mut Trace,
) -> bool {
    if flag40 {
        let found = loose_found_first || loose_found_after_refresh;
        if !loose_found_first {
            ev(trace, "manager-refresh".into());
        }
        if found {
            ev(trace, format!("insert-at:{}", array_count));
            return true;
        }
        ev(trace, "log:loose-array-missing".into());
        return false;
    }
    if !array_found {
        ev(trace, "log:parent-array-missing".into());
        return false;
    }
    let mut index: i32 = 0;
    if let Some(found) = sibling_index {
        index = if found != -1 { found + 1 } else { -1 };
    }
    if index == -1 || disabled {
        index = array_count as i32 + 1;
    }
    ev(trace, format!("insert-at:{}", index));
    ev(trace, "reorder-list".into());
    true
}
