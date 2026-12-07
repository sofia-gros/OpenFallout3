// WV-D3 bundle B batch 37: six routines (0x009501f0,
// 0x00950440, 0x00951700, 0x00951bb0, 0x009527b0, 0x00953070).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const BASE_CALL17: u32 = 0x0090_c4a0;
pub const COPY_CALL17: u32 = 0x008f_da60;
pub const VALUE_S17: u32 = 0xFFFF_01fd;
pub const DESTROY_S17: u32 = 0xFFFF_01fe;
pub const DELETE_S17: u32 = 0xFFFF_01e9;

/// 0x009501f0 - fill the hinge output: the base call
/// (0x0090c4a0 with the out marker) runs; the out's two
/// vectors copy the data's (premise quads) or the premise
/// default quad without data (the copy calls are folded as
/// writes at premise offsets); the out's value (premise
/// offset) takes the value getter (modelled seam, float
/// bits).
pub fn und_9501f0(
    seam: Seam,
    heap: &mut Obj,
    out: &mut Obj,
    data: i64,
    quad_a: [f32; 4],
    quad_b: [f32; 4],
    default: [f32; 4],
    a_off: usize,
    b_off: usize,
    value_off: usize,
) {
    seam_call(seam, BASE_CALL17, heap, &[]);
    let (a, b) = if data != 0 {
        (quad_a, quad_b)
    } else {
        (default, default)
    };
    for i in 0..4usize {
        out.set_f32(a_off + 4 * i, a[i]);
        out.set_f32(b_off + 4 * i, b[i]);
    }
    let v = seam_call(seam, VALUE_S17, heap, &[]);
    out.set_f32(value_off, f32::from_bits(v as u32));
}

/// 0x00950440 - the constructor: the object word (premise
/// offset) takes 0, the scalar float (premise offset) takes
/// the premise global value and the eight matrix floats
/// (premise base offset) take (0, 0, 0, 0, 1, 0, 0, 0).
pub fn und_950440(this: &mut Obj, obj_off: usize, scalar_off: usize, matrix_off: usize, global: f32) {
    this.set_word(obj_off, 0);
    this.set_f32(scalar_off, global);
    let m = [0.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
    for i in 0..8usize {
        this.set_f32(matrix_off + 4 * i, m[i]);
    }
}

/// 0x00951700 - fill the destination: the base call
/// (0x0090c4a0 with the destination marker) runs; the
/// destination word (premise offset) takes the member's word
/// (premise offsets) or 0 without the member (this word at a
/// premise offset); the destination's member (premise offset)
/// runs its copy call (0x008fda60 folded with the source
/// marker: the member's sub-object or the premise global).
pub fn und_951700(
    seam: Seam,
    heap: &mut Obj,
    objs: &[Obj],
    this: &Obj,
    dst: &mut Obj,
    p8_off: usize,
    v18_off: usize,
    dst_v_off: usize,
    dst_s_off: usize,
    global_s: i64,
) {
    seam_call(seam, BASE_CALL17, heap, &[]);
    let p8 = this.word(p8_off) as i64;
    let v = if p8 != 0 {
        objs[(p8 - 1) as usize].word(v18_off)
    } else {
        0
    };
    dst.set_word(dst_v_off, v);
    let s = if p8 != 0 { p8 } else { global_s };
    seam_call(seam, COPY_CALL17, dst, &[dst_s_off as i64, s]);
}

/// 0x00951bb0 - the constructor: the word at +0x00 takes 0,
/// +0x04 takes the premise global word and +0x08 takes 0; the
/// twelve floats at +0x10..+0x3c zero; then the floats at
/// +0x38, +0x24 and +0x10 take 1.0; the floats at +0x40..+0x4c
/// zero.
pub fn und_951bb0(this: &mut Obj, global: i64) {
    this.set_word(0x00, 0);
    this.set_word(0x04, global as u32);
    this.set_word(0x08, 0);
    for i in 0..12usize {
        this.set_f32(0x10 + 4 * i, 0.0);
    }
    this.set_f32(0x38, 1.0);
    this.set_f32(0x24, 1.0);
    this.set_f32(0x10, 1.0);
    for i in 0..4usize {
        this.set_f32(0x40 + 4 * i, 0.0);
    }
}

/// 0x009527b0 - release the holder's collection: the holder
/// (premise id); its count (premise) is walked downward: each
/// node (premise ids in index order): with a node, its object
/// (premise word offset): when present, its reference count
/// (a word on the object, decremented for real as the
/// interlocked decrement) reaching 0 destroys it (modelled
/// seam).
pub fn und_9527b0(
    seam: Seam,
    heap: &mut Obj,
    objs: &mut [Obj],
    nodes: &[i64],
    obj_off: usize,
    refs_off: usize,
) {
    let mut count = nodes.len();
    while count > 0 {
        count -= 1;
        let node = nodes[count];
        if node != 0 {
            let object = objs[(node - 1) as usize].word(obj_off) as i64;
            if object != 0 {
                let r = objs[(object - 1) as usize].word(refs_off) as i32 - 1;
                objs[(object - 1) as usize].set_word(refs_off, r as u32);
                if r == 0 {
                    seam_call(seam, DESTROY_S17, heap, &[object]);
                }
            }
        }
    }
}

/// 0x00953070 - erase the pair at the index (the row's canon
/// body in the Havok block): the pair's second, then first,
/// references are released (a reference with a nonzero
/// memory u16 at +0x04 decrements its refs u16 at +0x06 and,
/// when the count reaches 0, is deleted - modelled seam);
/// the count decrements and the last pair copies over the
/// erased one (the pairs are modelled state).
pub fn und_953070(seam: Seam, heap: &mut Obj, objs: &mut [Obj], pairs: &mut Vec<[i64; 2]>, index: usize) {
    let pair = pairs[index];
    for r in [pair[1], pair[0]] {
        if r != 0 {
            let o = &mut objs[(r - 1) as usize];
            if o.u16_at(0x04) != 0 {
                let refs = o.u16_at(0x06).wrapping_sub(1);
                o.set_u16(0x06, refs);
                if refs == 0 {
                    seam_call(seam, DELETE_S17, heap, &[r]);
                }
            }
        }
    }
    let last = pairs[pairs.len() - 1];
    pairs[index] = last;
    pairs.truncate(pairs.len() - 1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn erase_swaps() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut pairs = vec![[0, 0], [0, 0], [7, 0]];
        und_953070(&mut seam, &mut Obj::new(None), &mut [], &mut pairs, 0);
        assert_eq!(pairs.len(), 2);
        assert_eq!(pairs[0], [7, 0]);
    }
}
