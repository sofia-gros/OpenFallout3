// WV-D3 bundle B batch 36: six routines (0x0094d4e0,
// 0x0094df30, 0x0094e320, 0x0094e610, 0x0094edd0, 0x0094f130).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const BASE_CALL14: u32 = 0x0091_0dc0;
pub const BASE_CALL15: u32 = 0x0090_c4a0;
pub const HELPER_CALL14: u32 = 0x008f_75b0;
pub const HEAP_FREE14: u32 = 0x0086_ba60;
pub const BASE_CALL16: u32 = 0x0096_ab80;
pub const ALIGNED_FREE_S: u32 = 0xFFFF_01fc;

/// 0x0094d4e0 - fill the output value: the base call
/// (0x00910dc0 with the out marker) runs; the out's first
/// word takes the B-of-D getter result (premise id). With the
/// data (premise id) and its point word (premise offset) set,
/// and the B getter (premise id) nonzero: the out's value
/// float (premise offset) is the A getter object's float over
/// the B getter object's float (premise offsets).
#[allow(clippy::too_many_arguments)]
pub fn und_94d4e0(
    seam: Seam,
    heap: &mut Obj,
    objs: &[Obj],
    out: &mut Obj,
    b_of_d: i64,
    data: i64,
    a_obj: i64,
    point_off: usize,
    f_off: usize,
    out_v_off: usize,
    out_f_off: usize,
) {
    seam_call(seam, BASE_CALL14, heap, &[]);
    out.set_word(out_v_off, b_of_d as u32);
    if data != 0 && objs[(data - 1) as usize].word(point_off) != 0 && b_of_d != 0 {
        let a = objs[(a_obj - 1) as usize].f32_at(f_off);
        let b = objs[(b_of_d - 1) as usize].f32_at(f_off);
        out.set_f32(out_f_off, a / b);
    }
}

/// 0x0094df30 - fill the rotation: the base call (0x0090c4a0
/// with the out marker) runs; without a rotation (premise
/// flag), return; the twelve matrix floats (premise) copy
/// into the out at +0x10..+0x3c.
pub fn und_94df30(seam: Seam, heap: &mut Obj, out: &mut Obj, matrix: Option<[f32; 12]>) {
    seam_call(seam, BASE_CALL15, heap, &[]);
    let m = match matrix {
        Some(m) => m,
        None => return,
    };
    for i in 0..12usize {
        out.set_f32(0x10 + 4 * i, m[i]);
    }
}

/// 0x0094e320 - the constructor: the object word (premise
/// offset) takes 0, the scalar float (premise offset) takes
/// the premise global value and the twelve matrix floats
/// (premise base offset) zero.
pub fn und_94e320(this: &mut Obj, obj_off: usize, scalar_off: usize, matrix_off: usize, global: f32) {
    this.set_word(obj_off, 0);
    this.set_f32(scalar_off, global);
    for i in 0..12usize {
        this.set_f32(matrix_off + 4 * i, 0.0);
    }
}

/// 0x0094e610 - copy the parent's transform into the child:
/// the helper call (0x008f75b0 on this with the child) runs;
/// the parent (this word at +0x08): without it, return. The
/// child's floats take the parent's with the block swap:
/// +0x30..+0x3c from +0x20..+0x2c, +0x20..+0x2c from
/// +0x30..+0x3c, and +0x10..+0x1c straight.
pub fn und_94e610(seam: Seam, this: &mut Obj, objs: &mut [Obj], child: i64) {
    seam_call(seam, HELPER_CALL14, this, &[child]);
    let p = this.word(0x08) as i64;
    if p == 0 {
        return;
    }
    let src: Vec<f32> = (0..12).map(|i| objs[(p - 1) as usize].f32_at(0x10 + 4 * i)).collect();
    let c = &mut objs[(child - 1) as usize];
    for i in 0..4usize {
        c.set_f32(0x30 + 4 * i, src[i]);
        c.set_f32(0x20 + 4 * i, src[4 + i]);
        c.set_f32(0x10 + 4 * i, src[8 + i]);
    }
}

/// 0x0094edd0 - release the members: the words at the two
/// premise offsets are freed (0x0086ba60) when set; the
/// aligned block (premise offset) goes to the aligned free
/// (modelled seam).
pub fn und_94edd0(seam: Seam, this: &Obj, heap: &mut Obj, a_off: usize, b_off: usize, aligned_off: usize) {
    let a = this.word(a_off) as i64;
    if a != 0 {
        seam_call(seam, HEAP_FREE14, heap, &[a]);
    }
    let b = this.word(b_off) as i64;
    if b != 0 {
        seam_call(seam, HEAP_FREE14, heap, &[b]);
    }
    let al = this.word(aligned_off) as i64;
    seam_call(seam, ALIGNED_FREE_S, heap, &[al]);
}

/// 0x0094f130 - fill the out block: the base call (0x0096ab80
/// with the out marker) runs; the out's sp word takes this sp
/// word (premise offsets); the five data words (premise
/// offsets) copy from the data object (this word at a premise
/// offset) to the out at the same offsets.
pub fn und_94f130(
    seam: Seam,
    heap: &mut Obj,
    objs: &[Obj],
    this: &Obj,
    out: &mut Obj,
    data_off: usize,
    sp_off: usize,
    field_offs: &[usize],
) {
    seam_call(seam, BASE_CALL16, heap, &[]);
    let sp = this.word(sp_off);
    out.set_word(sp_off, sp);
    let d = this.word(data_off) as i64;
    for &off in field_offs {
        let v = objs[(d - 1) as usize].word(off);
        out.set_word(off, v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e610_no_parent() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        und_94e610(&mut seam, &mut this, &mut [Obj::new(None)], 1);
    }
}
