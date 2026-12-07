// WV-D3 bundle B batch 30 (part 1): five routines (0x007bba00,
// 0x007bbb00, 0x007bbb40, 0x007bbcb0, 0x007bbf60). The large
// 0x007bb350 lives in wvd3_ec.rs.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const INIT_CALL5: u32 = 0x0093_02a0;
pub const APPLY_CALL5: u32 = 0x0040_dc20;
pub const SYNC_CALL5: u32 = 0x00c2_4b70;
pub const PREP_CALL5: u32 = 0x0090_b500;
pub const GLOBAL_INC_S: u32 = 0xFFFF_01e6;

/// 0x007bba00 - the constructor: the floats at +0x14, +0x18,
/// +0x1c and +0x20 take 0, the word at +0x10 takes 0, the
/// vtable word at +0x00 takes the premise table id, the
/// triples at +0x24 and +0x30 take the premise zero point, the
/// word at +0x3c takes 1; the init call (0x009302a0 with the
/// value) runs on this and the premise global counter
/// increments (modelled seam).
pub fn und_7bba00(seam: Seam, this: &mut Obj, heap: &mut Obj, value: i64, table_id: i64, zero: [f32; 3]) {
    this.set_f32(0x14, 0.0);
    this.set_word(0x10, 0);
    this.set_f32(0x18, 0.0);
    this.set_word(0x00, table_id as u32);
    this.set_f32(0x1c, 0.0);
    this.set_f32(0x20, 0.0);
    for i in 0..3 {
        this.set_f32(0x24 + 4 * i, zero[i]);
        this.set_f32(0x30 + 4 * i, zero[i]);
    }
    this.set_word(0x3c, 1);
    seam_call(seam, INIT_CALL5, this, &[value]);
    seam_call(seam, GLOBAL_INC_S, heap, &[]);
}

/// 0x007bbb00 - add the premise global amount: the virtual at
/// byte offset 0x2f8 runs with it and the float at +0x80
/// accumulates it.
pub fn und_7bbb00(seam: Seam, this: &mut Obj, amount: f32) {
    vdispatch(seam, this, 0x2f8, &[amount.to_bits() as i64]);
    let v = this.f32_at(0x80) + amount;
    this.set_f32(0x80, v);
}

/// 0x007bbb40 - apply to the object's target: with an object
/// (premise id): its target (word at +0x60): when present and
/// t exceeds the premise constant, the target's apply virtual
/// (byte offset 0x414) runs with (the object, this position -
/// this virtual at byte offset 0x1f4, premise triple - and
/// 0.0).
pub fn und_7bbb40(
    seam: Seam,
    objects: &mut [Obj],
    object: i64,
    t: f32,
    limit: f32,
    position: [f32; 3],
) {
    if object != 0 {
        let target = objects[(object - 1) as usize].word(0x60) as i64;
        if target != 0 && t > limit {
            vdispatch(
                seam,
                &mut objects[(target - 1) as usize],
                0x414,
                &[
                    object,
                    position[0].to_bits() as i64,
                    position[1].to_bits() as i64,
                    position[2].to_bits() as i64,
                    0.0f32.to_bits() as i64,
                ],
            );
        }
    }
}

/// 0x007bbcb0 - the ratio update: with the data object's
/// floats (premise offsets +0x98 and +0x9c) both positive:
/// r is a times (1 minus this float at +0x80 over b), floored
/// at 0.01 when non-positive; the member at +0x40 runs its
/// call (0x0040dc20 folded with r) and the virtual 24 (byte
/// offset 0x60) runs with 0x40000000 (2.0).
pub fn und_7bbcb0(seam: Seam, this: &mut Obj, datas: &[Obj], data: i64) {
    let a = datas[(data - 1) as usize].f32_at(0x98);
    let b = datas[(data - 1) as usize].f32_at(0x9c);
    if a > 0.0 && b > 0.0 {
        let mut r = a * (1.0 - this.f32_at(0x80) / b);
        if r <= 0.0 {
            r = 0.01;
        }
        seam_call(seam, APPLY_CALL5, this, &[0x40, r.to_bits() as i64]);
        vdispatch(seam, this, 0x60, &[0x4000_0000]);
    }
}

/// 0x007bbf60 - push the scaled vector: the triple is scaled
/// by the premise constant; with the inner object (this word
/// at +0x08): the sync call (0x00c24b70 on this) runs, the
/// inner prepare (0x0090b500) runs, the inner member at +0xd0
/// runs its virtual 24 (byte offset 0x60, folded onto the
/// inner with the offset) with the scaled triple, and the
/// sync call runs again.
pub fn und_7bbf60(seam: Seam, this: &mut Obj, objects: &mut [Obj], v: [f32; 3], scale: f32) {
    let s = [v[0] * scale, v[1] * scale, v[2] * scale];
    let p = this.word(0x08) as i64;
    if p != 0 {
        seam_call(seam, SYNC_CALL5, this, &[]);
        seam_call(seam, PREP_CALL5, &mut objects[(p - 1) as usize], &[]);
        vdispatch(
            seam,
            &mut objects[(p - 1) as usize],
            0x60,
            &[0xd0, s[0].to_bits() as i64, s[1].to_bits() as i64, s[2].to_bits() as i64],
        );
        seam_call(seam, SYNC_CALL5, this, &[]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ba00_inits() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        und_7bba00(&mut seam, &mut this, &mut Obj::new(None), 3, 7, [0.0; 3]);
        assert_eq!(this.word(0x3c), 1);
        assert_eq!(this.word(0x00), 7);
    }
}
