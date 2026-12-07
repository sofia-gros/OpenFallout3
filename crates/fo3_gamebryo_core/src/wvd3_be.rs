// WV-D3 continuation: two routines (0x0078db00, 0x00723670).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const REF_CHECK: u32 = 0x005a_49a0;
pub const MGR_QUERY: u32 = 0x0082_57f0;
pub const MGR_DISPOSE: u32 = 0x006d_cf30;
pub const DELETE_OBJ: u32 = 0xFFFF_0115;

/// 0x0078db00 - process two target ranges: for pass i in 0..2
/// the range index k is 3 then 2 (the canon's switch). The
/// ranges are the word arrays at +0x14 (starts) and +0x24
/// (ends), four entries each. For each target in range k of the
/// premise array: when its virtual (index 64, byte offset
/// 0x100) passes and its virtual (index 139, byte offset 0x22c,
/// with 0) fails, call its virtual (index 130, byte offset
/// 0x208) with 1.
pub fn und_78db00(seam: Seam, this: &Obj, targets: &mut [Obj], array: &[i64]) {
    for k in [3usize, 2] {
        let start = this.word(0x14 + k * 4) as i64;
        let end = this.word(0x24 + k * 4) as i64;
        let mut j = start;
        while j < end {
            let o_id = array[j as usize];
            j += 1;
            if o_id == 0 {
                continue;
            }
            let o = &mut targets[(o_id - 1) as usize];
            if vdispatch(seam, o, 0x100, &[]) != 0 && vdispatch(seam, o, 0x22c, &[0]) == 0 {
                vdispatch(seam, o, 0x208, &[1]);
            }
        }
    }
}

/// 0x00723670 - release the owner's references: when the ref
/// field (+0x00) is set: when it equals the player's current
/// reference (premise cell), clear that. Release the reference
/// (its inline trace: decrement its count word at +0x7c and take
/// the result): when the result is zero (the release test
/// fails) and the check call (0x005a49a0) passes: the reference
/// is doomed - clear the field, then either dispose of it
/// through the manager (0x006dcf30, when the manager query
/// 0x008257f0 passes) or delete it (modelled seam). Otherwise
/// just clear the field. When the extra field (+0x04) is set,
/// delete it (modelled seam) and clear it. Finally: the value
/// float (+0x10) becomes -1.0, the word at +0x0c becomes -1, and
/// the words at +0x14 and +0x08 clear.
pub fn und_723670(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    manager: &mut Obj,
    refs: &mut [Obj],
    player_current: &mut i64,
) {
    let rf = this.word(0x00) as i64;
    if rf != 0 {
        if rf == *player_current {
            *player_current = 0;
        }
        let r = &mut refs[(rf - 1) as usize];
        let remaining = r.word(0x7c).wrapping_sub(1);
        r.set_word(0x7c, remaining);
        if remaining == 0 && seam_call(seam, REF_CHECK, r, &[]) != 0 {
            this.set_word(0x00, 0);
            if seam_call(seam, MGR_QUERY, manager, &[]) != 0 {
                seam_call(seam, MGR_DISPOSE, manager, &[rf]);
            } else {
                seam_call(seam, DELETE_OBJ, heap, &[rf]);
            }
        } else {
            this.set_word(0x00, 0);
        }
    }
    let extra = this.word(0x04) as i64;
    if extra != 0 {
        seam_call(seam, DELETE_OBJ, heap, &[extra]);
        this.set_word(0x04, 0);
    }
    this.set_f32(0x10, -1.0);
    this.set_word(0x0c, -1i32 as u32);
    this.set_word(0x14, 0);
    this.set_word(0x08, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_empty() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut heap = Obj::new(None);
        let mut manager = Obj::new(None);
        let mut refs: Vec<Obj> = Vec::new();
        let mut cur = 0i64;
        und_723670(&mut seam, &mut this, &mut heap, &mut manager, &mut refs, &mut cur);
        assert_eq!(this.f32_at(0x10), -1.0);
    }
}
