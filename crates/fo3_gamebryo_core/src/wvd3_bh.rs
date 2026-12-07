// WV-D3 continuation: two routines (0x0078c640, 0x0078cd10).

use crate::wvd_model::{vdispatch, Obj, Seam};
use crate::wvd_model::seam_call;

pub const HELPER_ID: u32 = 0x0040_d2d0;

/// 0x0078c640 - apply to the qualifying actors: for each actor
/// in the range (begin word at +0x14, end word at +0x24) whose
/// check virtual (byte offset 0x100) passes: when its middle
/// virtual (byte offset 0x1d0) returns non-null, its flags word
/// (+0x08) has neither bit 5 nor bit 11, its base form (word at
/// +0x3c) exists with type byte (+0x26) 6, and its byte at +0xb4
/// is set: run its apply virtual (byte offset 0x268) with 0.0.
pub fn und_78c640(seam: Seam, this: &Obj, actors: &mut [Obj], array: &[i64], forms: &[Obj]) {
    let mut i = this.word(0x14) as i64;
    let end = this.word(0x24) as i64;
    while i < end {
        let a_id = array[i as usize];
        i += 1;
        if a_id == 0 {
            continue;
        }
        let a = &mut actors[(a_id - 1) as usize];
        if vdispatch(seam, a, 0x100, &[]) == 0 {
            continue;
        }
        if vdispatch(seam, a, 0x1d0, &[]) == 0 {
            continue;
        }
        let flags = a.word(0x08);
        if (flags >> 5) & 1 != 0 || (flags >> 11) & 1 != 0 {
            continue;
        }
        let base = a.word(0x3c) as i64;
        if base == 0 || forms[(base - 1) as usize].byte(0x26) != 6 {
            continue;
        }
        if a.byte(0xb4) == 0 {
            continue;
        }
        vdispatch(seam, a, 0x268, &[0]);
    }
}

/// 0x0078cd10 - find an item by key: walk the premise array
/// (count word at +0x24). Once a result is found, later items
/// are skipped entirely (the canon's continue). An item is
/// skipped when its flags word (+0x08) has bit 21 or its
/// virtual at byte offset 0x100 fails. The item matches when
/// its virtual at byte offset 0x218 passes and its word at
/// +0x1c is non-zero and equal to the first argument; failing
/// that, it matches when its helper call (0x0040d2d0, the
/// helper sub-object at +0x40 modelled on the item) returns the
/// first argument. The second argument is unused, as written.
/// Returns the item id or zero.
pub fn und_78cd10(
    seam: Seam,
    this: &Obj,
    items: &mut [Obj],
    array: &[i64],
    first: i64,
    _second: i64,
) -> i64 {
    let count = this.word(0x24) as i64;
    let mut result = 0i64;
    let mut i = 0i64;
    while i < count {
        let item_id = array[i as usize];
        i += 1;
        if item_id == 0 {
            continue;
        }
        if result != 0 {
            continue;
        }
        let item = &mut items[(item_id - 1) as usize];
        if (item.word(0x08) >> 21) & 1 != 0 {
            continue;
        }
        if vdispatch(seam, item, 0x100, &[]) == 0 {
            continue;
        }
        let key = item.word(0x1c) as i64;
        if vdispatch(seam, item, 0x218, &[]) != 0 && key != 0 && first == key {
            result = item_id;
        } else if seam_call(seam, HELPER_ID, item, &[]) == first {
            result = item_id;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_none() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let this = Obj::new(None);
        let mut items: Vec<Obj> = Vec::new();
        assert_eq!(und_78cd10(&mut seam, &this, &mut items, &[], 3, 0), 0);
    }
}
