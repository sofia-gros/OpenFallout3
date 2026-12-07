//! m26: description building, default fallback, resets, ANAM save, creature copy.
use crate::common::*;

// ---- 00546ca0: description text build ----

/// Format the header (two globals and member byte 0x15). Then walk the
/// collection with canon's index walk — get(0), then get(1), get(3),
/// get(5), ... (the index advances both in the body and the loop
/// tail). A visited item with word 08 == 0x1EF whose field 0C is not
/// 0x17 and resolves through the global lookup contributes a formatted
/// line (after its own call and the counter call). Finally append the
/// suffix, the footer line (global and byte 0x16), and the virtual
/// description string.
pub fn build_description(
    items: &[(u16, i32, bool)],
    byte15: u8,
    byte16: u8,
    trace: &mut Trace,
) -> Vec<String> {
    let mut out = vec![format!("header:{}:{}", byte15, items.len())];
    let mut visited: Vec<usize> = Vec::new();
    if !items.is_empty() {
        visited.push(0);
        let mut i = 0usize;
        loop {
            i += 1; // ++i inside the body
            if i >= items.len() {
                break;
            }
            visited.push(i);
            i += 1; // ++i in the loop tail
            if i >= items.len() {
                // canon fetches get(i) which returns null past the end
                break;
            }
        }
    }
    for idx in visited {
        let (w, v, resolves) = items[idx];
        if w == 0x1ef && v != 0x17 && resolves {
            ev(trace, format!("desc-line:{}", idx));
            out.push(format!("line:{}", idx));
        }
    }
    out.push("suffix".into());
    out.push(format!("footer:{}", byte16));
    out.push("desc-string".into());
    out
}

// ---- 0054e910: pointer fallback ----

/// Field 0x144 when set, else the global default pointer.
pub fn pointer_or_default(field: Option<u32>, global_default: u32) -> u32 {
    field.unwrap_or(global_default)
}

// ---- 0055fa30: owner reset ----

/// Destroy both lists; reset the 2x8 big/small grid (big then small
/// per cell); then per row the 2x3 smallB/bigB pairs and the extra big.
pub fn reset_owner(trace: &mut Trace) {
    ev(trace, "destroy-list:8c".into());
    ev(trace, "destroy-list:a8".into());
    for i in 0..2 {
        for j in 0..8 {
            ev(trace, format!("reset-big:{}:{}", i, j));
            ev(trace, format!("reset-small:{}:{}", i, j));
        }
    }
    for i in 0..2 {
        for j in 0..3 {
            ev(trace, format!("reset-small-b:{}:{}", i, j));
            ev(trace, format!("reset-big-b:{}:{}", i, j));
        }
        ev(trace, format!("reset-extra:{}", i));
    }
}

// ---- 00552920: ANAM pair save ----

/// Save prologue; model save with MODL/MODT; component call. The pair
/// starts zeroed: first is the linked form's id; when this form lacks
/// flag bit 5, second is the first chain form also lacking bit 5.
/// With the endian flag both words swap before the ANAM write and swap
/// back after (with the data word's low half swapping too); the data
/// block writes 8 bytes; the word swaps back; close call.
pub fn save_anam_pair(
    swap_endian: bool,
    linked_id: Option<u32>,
    own_bit5: bool,
    chain: &[(u32, bool)],
    trace: &mut Trace,
) -> (u32, u32) {
    ev(trace, "save-prologue".into());
    ev(trace, "save-model:MODL:MODT".into());
    ev(trace, "component-call".into());
    let mut first = linked_id.unwrap_or(0);
    let mut second = 0u32;
    if !own_bit5 {
        for (id, bit5) in chain {
            if !bit5 {
                second = *id;
                break;
            }
        }
    }
    if swap_endian {
        first = first.swap_bytes();
        second = second.swap_bytes();
    }
    ev(trace, format!("write-anam:{}:{}", first, second));
    if swap_endian {
        first = first.swap_bytes();
        second = second.swap_bytes();
        ev(trace, "swap-data-word".into());
    }
    ev(trace, "write-data:8".into());
    if swap_endian {
        ev(trace, "swap-data-word".into());
    }
    ev(trace, "close-save".into());
    (first, second)
}

// ---- 00558520: creature copy-from ----

/// Other's type byte must be 0x2A. Member copies run in 90, 7c, 70,
/// 10c, 30, b0, b8, d0, dc, f4, 64, c4, 104 order; then a 0x1C-byte
/// block copy at 0x114, field 130, the combat-style setter from the
/// other's getter, the sub-object pointer transfer, the tail copy
/// call, and the two floats.
pub fn copy_creature(other_type: u8, trace: &mut Trace) {
    if other_type != 0x2a {
        return;
    }
    for name in ["90", "7c", "70", "10c", "30", "b0", "b8", "d0", "dc", "f4", "64", "c4", "104"] {
        ev(trace, format!("copy-member:{}", name));
    }
    ev(trace, "memcpy:0x114:0x1c".into());
    ev(trace, "copy-field:130".into());
    ev(trace, "set-combat-style".into());
    ev(trace, "transfer-sub-pointer".into());
    ev(trace, "tail-copy".into());
    ev(trace, "copy-floats:1d4:1d8".into());
}
