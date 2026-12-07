// WV-D3 bundle B batch 35: six routines (0x00949aa0,
// 0x0094b810, 0x0094b8c0, 0x0094bb80, 0x0094cda0, 0x0094cea0).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const BASE_CALL13: u32 = 0x008f_c4a0;
pub const ROOT_S13: u32 = 0xFFFF_01fb;
pub const GLOBAL_INC13: u32 = 0xFFFF_01e6;

/// 0x00949aa0 - the factory: a new reference object (the
/// fresh id is a premise). Returns the id.
pub fn und_949aa0(fresh: i64) -> i64 {
    fresh
}

/// 0x0094b810 - the constructor chain (the row's canon body
/// in the Havok block): the root constructor runs its callee
/// (modelled seam) and zeroes the word at +0x0c; the two
/// intermediate constructors each increment a premise global
/// counter (modelled seams); the body runs the init call
/// (0x008fc4a0 on this with the argument adjusted to its
/// +0x04 field when present, else 0) and increments the
/// third premise counter.
pub fn und_94b810(seam: Seam, this: &mut Obj, heap: &mut Obj, arg: i64) {
    seam_call(seam, ROOT_S13, this, &[]);
    this.set_word(0x0c, 0);
    seam_call(seam, GLOBAL_INC13, heap, &[1]);
    seam_call(seam, GLOBAL_INC13, heap, &[2]);
    let adjusted = if arg != 0 { arg + 0x04 } else { 0 };
    seam_call(seam, BASE_CALL13, this, &[adjusted]);
    seam_call(seam, GLOBAL_INC13, heap, &[3]);
}

/// 0x0094b8c0 - the factory: a new reference object (the
/// fresh id is a premise). Returns the id.
pub fn und_94b8c0(fresh: i64) -> i64 {
    fresh
}

/// 0x0094bb80 - the constructor: the words at +0x04, +0x0c
/// and +0x10 take 0, the word at +0x08 takes 1 and the vtable
/// word takes the premise table id.
pub fn und_94bb80(this: &mut Obj, table_id: i64) {
    this.set_word(0x04, 0);
    this.set_word(0x0c, 0);
    this.set_word(0x10, 0);
    this.set_word(0x08, 1);
    this.set_word(0x00, table_id as u32);
}

/// 0x0094cda0 - scale the four floats: with an object and a
/// scale other than 1.0, its four floats (premise base
/// offset) are each multiplied by the scale.
pub fn und_94cda0(objs: &mut [Obj], object: i64, scale: f32, base_off: usize) {
    if object != 0 && scale != 1.0 {
        for i in 0..4usize {
            let o = &mut objs[(object - 1) as usize];
            let v = o.f32_at(base_off + 4 * i) * scale;
            o.set_f32(base_off + 4 * i, v);
        }
    }
}

/// 0x0094cea0 - the factory: a new constraint object (the
/// fresh id is a premise). Returns the id.
pub fn und_94cea0(fresh: i64) -> i64 {
    fresh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bb80_sets() {
        let mut this = Obj::new(None);
        und_94bb80(&mut this, 9);
        assert_eq!(this.word(0x08), 1);
        assert_eq!(this.word(0x00), 9);
    }
}
