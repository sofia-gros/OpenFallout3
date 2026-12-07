// WV-D3 continuation: two routines (0x0078c590, 0x0078d850).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const REF_EXTRA: u32 = 0x0076_5e10;
pub const REF_SET: u32 = 0x006f_ba60;
pub const ITEM_CHECK: u32 = 0x0076_6ef0;

/// 0x0078c590 - update references: for each reference in the
/// range (begin word at +0x14, end word at +0x24) whose virtual
/// at byte offset 0x100 passes: let b be "its data pointer
/// (word at +0xa4) exists and that object's byte at +0x41 is
/// set". When its info virtual (byte offset 0x1d0) returns
/// non-null: when b holds, the info's word at +0x30 has bit 20
/// clear (the info virtual is called again, as written) and
/// the extra call (0x00765e10) fails: run the set call
/// (0x006fba60 with 1) and move on. Otherwise, when b holds,
/// set the data object's byte at +0x50.
pub fn und_78c590(
    seam: Seam,
    this: &Obj,
    refs: &mut [Obj],
    array: &[i64],
    datas: &mut [Obj],
    infos: &mut [Obj],
) {
    let mut i = this.word(0x14) as i64;
    let end = this.word(0x24) as i64;
    while i < end {
        let r_id = array[i as usize];
        i += 1;
        if r_id == 0 {
            continue;
        }
        let r = &mut refs[(r_id - 1) as usize];
        if vdispatch(seam, r, 0x100, &[]) == 0 {
            continue;
        }
        let data = r.word(0xa4) as i64;
        let b = data != 0 && datas[(data - 1) as usize].byte(0x41) != 0;
        if vdispatch(seam, r, 0x1d0, &[]) != 0 {
            let info = vdispatch(seam, r, 0x1d0, &[]);
            let bit20 = if info != 0 {
                (infos[(info - 1) as usize].word(0x30) >> 20) & 1
            } else {
                0
            };
            if b && bit20 == 0 && seam_call(seam, REF_EXTRA, r, &[]) == 0 {
                seam_call(seam, REF_SET, r, &[1]);
                continue;
            }
        }
        if b {
            datas[(data - 1) as usize].set_byte(0x50, 1);
        }
    }
}

/// 0x0078d850 - for each item (count word at +0x24) of the
/// premise array: when its virtual at byte offset 0x100 passes,
/// its check call (0x00766ef0) passes and its virtual at byte
/// offset 0x2c8 does not return the player (premise id): call
/// its virtual at byte offset 0x288.
pub fn und_78d850(seam: Seam, this: &Obj, items: &mut [Obj], array: &[i64], player_id: i64) {
    let count = this.word(0x24) as i64;
    let mut i = 0i64;
    while i < count {
        let item_id = array[i as usize];
        i += 1;
        if item_id == 0 {
            continue;
        }
        let item = &mut items[(item_id - 1) as usize];
        if vdispatch(seam, item, 0x100, &[]) != 0
            && seam_call(seam, ITEM_CHECK, item, &[]) != 0
            && vdispatch(seam, item, 0x2c8, &[]) != player_id
        {
            vdispatch(seam, item, 0x288, &[]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_ranges() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let this = Obj::new(None);
        let mut items: Vec<Obj> = Vec::new();
        und_78d850(&mut seam, &this, &mut items, &[], 1);
    }
}
