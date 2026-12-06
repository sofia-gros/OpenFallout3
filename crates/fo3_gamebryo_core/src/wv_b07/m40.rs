//! m40: stage-item collection, biped slot variant, scalar read.
use crate::common::*;

// ---- 0055dff0: quest stage item collection ----

pub struct CollectItem {
    pub y: Option<u32>,
    pub y_bit1: bool,
    pub has_field68: bool,
    pub text_ok: bool,
}

/// Null output returns. Clear the output; walk the global list: an
/// item needs its field-6C object; with an `only` filter it must equal
/// it, otherwise the bit-1 must match the flag (unless `any`) and the
/// object must not be in the seen list (it is head-added when new).
/// Field 68 must be set and the item's stage-text call must succeed;
/// then the item is tail- or head-added per addTail. The seen list
/// clears at the end.
pub fn collect_stage_items(
    has_out: bool,
    only: Option<u32>,
    flag: bool,
    add_tail: bool,
    any: bool,
    items: &[CollectItem],
    trace: &mut Trace,
) -> Vec<usize> {
    let mut out = Vec::new();
    if !has_out {
        return out;
    }
    ev(trace, "clear-out".into());
    let mut seen: Vec<u32> = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let y = match item.y {
            None => continue,
            Some(v) => v,
        };
        if let Some(want) = only {
            if y != want {
                continue;
            }
        } else {
            if flag != item.y_bit1 && !any {
                continue;
            }
            if seen.contains(&y) {
                continue;
            }
            seen.insert(0, y);
        }
        if !item.has_field68 {
            continue;
        }
        if !item.text_ok {
            continue;
        }
        if add_tail {
            out.push(i);
        } else {
            out.insert(0, i);
        }
    }
    ev(trace, "clear-seen".into());
    out
}

// ---- 00542e10: biped slot processing (false-flag variant) ----

/// Same walk as the sibling routine; differences: the no-node
/// geometry fallback requires the kind-of test on the object, and
/// attachments apply with (slot, false) and no slot bound check.
pub fn process_biped_slots_false(
    excluded: i32,
    has_node: bool,
    slots: &[crate::m39::SlotInput],
    object_is_geometry: bool,
    trace: &mut Trace,
) {
    for (slot, input) in slots.iter().enumerate().take(15) {
        if slot as i32 == excluded || !input.present {
            continue;
        }
        if input.found_state != 1 {
            continue;
        }
        if has_node {
            for (gi, has_attachment) in input.geometries.iter().enumerate() {
                if *has_attachment {
                    ev(trace, format!("apply-attachment:{}:{}:false", slot, gi));
                }
            }
        } else if object_is_geometry && input.geometries.first().copied().unwrap_or(false) {
            ev(trace, format!("apply-attachment:{}:0:false", slot));
        }
    }
}

// ---- 00543b90: scalar value read ----

/// The file size must be exactly 4. Read the value; byte-swap when the
/// file is swapped; store and return true.
pub fn read_scalar_value(file_size: u32, raw: u32, swapped: bool, value: &mut u32) -> bool {
    if file_size != 4 {
        return false;
    }
    *value = if swapped { raw.swap_bytes() } else { raw };
    true
}
