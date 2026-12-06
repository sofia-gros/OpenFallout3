//! Module group C: nine drafted functions from the 0x005a0000 staging file.
//! Hex addresses in comments are evidence pointers to the canon bodies.

use crate::reatk_b1_5a0000::measured_a_005a1a10::{scaled_value, ScaleSeams};

// ---- 0x005a1b70: item value wrapper around the scale routine --------------
// Trace: index from the item kind (0 when no item); value is the override
// when the item flag bit 0 is set, else the table value for index <= 15
// (unsigned compare), else 0; magnitude is |item magnitude| or 0; then the
// scale routine runs with (index, value, a2, magnitude, a3), result unused.
pub struct ValueItem {
    pub kind: u32,
    pub flags: u32,
    pub override_value: f32,
    pub magnitude: f32,
}

pub fn item_scaled_value<K: Fn(u32) -> u32>(
    item: Option<&ValueItem>,
    a2: i32,
    a3: i32,
    table: &[f32],
    kind_index: K,
    seams: &ScaleSeams,
) {
    // canon maps the kind through an index routine (seam) even for no item (kind 0)
    let index = kind_index(match item {
        Some(it) => it.kind,
        None => 0,
    });
    let value = if let Some(it) = item {
        if it.flags & 1 != 0 {
            it.override_value
        } else if index <= 15 {
            table[index as usize]
        } else {
            0.0
        }
    } else if index <= 15 {
        table[index as usize]
    } else {
        0.0
    };
    let magnitude = match item {
        Some(it) => it.magnitude.abs(),
        None => 0.0f32,
    };
    let _ = scaled_value(index as i32, value, a2 as i8, magnitude, a3 as i8, seams);
}

