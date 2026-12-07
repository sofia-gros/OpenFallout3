// WV-D3 bundle B batch 43: six routines (0x0095a690,
// 0x0095a6f0, 0x0095b160, 0x0095b1b0, 0x0095b1e0, 0x0095b310).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const SIBLING_CALL24: u32 = 0x0095_9c90;
pub const BRIDGE_CALL24: u32 = 0x009a_1a00;
pub const EVAL_CALL24: u32 = 0x00a0_29e0;
pub const BRIDGE_S24: u32 = 0x00d2_1ce0;
pub const IDENTITY_S: u32 = 0xFFFF_0202;
pub const CLEARREV_S: u32 = 0xFFFF_0203;
pub const REMOVEREF_S: u32 = 0xFFFF_0204;

/// 0x0095a690 - set the flags and clear the chained block:
/// this byte at +0xa2 takes b and +0xf2 takes !b. With the
/// argument object: its word at +0x28, then that object's
/// word at +0x1c - when both are nonzero, the twelve floats
/// at the final object's +0x00..+0x2c zero (the source zeroes
/// six floats at +0x18 and the six before them).
pub fn und_95a690(this: &mut Obj, objs: &mut [Obj], a: i64, b: i64) {
    this.set_byte(0xa2, b as u8);
    this.set_byte(0xf2, (b == 0) as u8);
    if a != 0 {
        let mid = objs[(a - 1) as usize].word(0x28) as i64;
        if mid != 0 {
            let fin = objs[(mid - 1) as usize].word(0x1c) as i64;
            if fin != 0 {
                for i in 0..12usize {
                    objs[(fin - 1) as usize].set_f32(4 * i, 0.0);
                }
            }
        }
    }
}

/// Premise globals for 0x0095a6f0.
pub struct GlobalsA6f0 {
    pub g104: i64,
    pub g118: i64,
    pub g12c: i64,
    pub g130: i64,
    pub twist: f64,
}

/// 0x0095a6f0 - the constraint constructor: on the atoms
/// block (premise base offset on this): two identity sets and
/// a clear-reverse (modelled seams folded with their member
/// markers), then the scalar inits in source order: word
/// +0xf8 = 0, byte +0xf3 = 0, byte +0xf4 = 3, byte +0xa2 = 0,
/// u16 +0xa4 = 0x60, u16 +0xa6 = 0x64; another identity set;
/// word +0xe0 = 0, word +0x104 = the premise global, word
/// +0xe4 = 0, word +0xe8 = 0; byte +0xff = 0, byte +0x100 =
/// 1, the double at +0x108 = the premise twist (written as
/// two words), then the float at +0x10c = 0.8 (overwriting
/// the double's high word, as written); byte +0x113 = 0, word
/// +0x118 = the premise global, byte +0x114 = 0, byte +0x115
/// = 0, float +0x11c = 1.0, float +0x120 = 0.8; the sibling
/// (0x00959c90 with true) runs on this; word +0x12c = the
/// premise global, byte +0x127 = 0, word +0x130 = the premise
/// global, byte +0x128 = 1, byte +0x129 = 1, float +0x134 =
/// 0.8.
pub fn und_95a6f0(seam: Seam, this: &mut Obj, base: usize, g: &GlobalsA6f0) {
    seam_call(seam, IDENTITY_S, this, &[(base + 0x00) as i64]);
    seam_call(seam, CLEARREV_S, this, &[(base + 0x10) as i64]);
    seam_call(seam, IDENTITY_S, this, &[(base + 0x20) as i64]);
    seam_call(seam, CLEARREV_S, this, &[(base + 0x30) as i64]);
    let t = this;
    t.set_word(base + 0xf8, 0);
    t.set_byte(base + 0xf3, 0);
    t.set_byte(base + 0xf4, 3);
    t.set_byte(base + 0xa2, 0);
    t.set_u16(base + 0xa4, 0x60);
    t.set_u16(base + 0xa6, 0x64);
    seam_call(seam, IDENTITY_S, t, &[(base + 0x40) as i64]);
    t.set_word(base + 0xe0, 0);
    t.set_word(base + 0x104, g.g104 as u32);
    t.set_word(base + 0xe4, 0);
    t.set_word(base + 0xe8, 0);
    t.set_byte(base + 0xff, 0);
    t.set_byte(base + 0x100, 1);
    let bits = g.twist.to_bits();
    t.set_word(base + 0x108, bits as u32);
    t.set_word(base + 0x10c, (bits >> 32) as u32);
    t.set_f32(base + 0x10c, 0.8);
    t.set_byte(base + 0x113, 0);
    t.set_word(base + 0x118, g.g118 as u32);
    t.set_byte(base + 0x114, 0);
    t.set_byte(base + 0x115, 0);
    t.set_f32(base + 0x11c, 1.0);
    t.set_f32(base + 0x120, 0.8);
    seam_call(seam, SIBLING_CALL24, t, &[1]);
    t.set_word(base + 0x12c, g.g12c as u32);
    t.set_byte(base + 0x127, 0);
    t.set_word(base + 0x130, g.g130 as u32);
    t.set_byte(base + 0x128, 1);
    t.set_byte(base + 0x129, 1);
    t.set_f32(base + 0x134, 0.8);
}

/// 0x0095b160 - the malleable data constructor: the child
/// word takes the data (premise offsets); the references word
/// takes 1; the user data word takes 0; the table word takes
/// the premise global id; the bridge member's type word
/// (premise offsets) takes 1; the strength float (premise
/// offset) takes the premise default (a double cast to
/// float); when the child's allocation word (premise offset)
/// is nonzero, its references word (premise offset)
/// increments; the bridge call (0x009a1a00 folded onto this
/// with the bridge offset) runs.
#[allow(clippy::too_many_arguments)]
pub fn und_95b160(
    seam: Seam,
    this: &mut Obj,
    objs: &mut [Obj],
    data: i64,
    table_id: i64,
    default_strength: f64,
    offs: [usize; 8],
) {
    let [child_off, refs_off, user_off, table_off, bridge_off, type_off, strength_off, alloc_off] =
        offs;
    this.set_word(child_off, data as u32);
    this.set_word(refs_off, 1);
    this.set_word(user_off, 0);
    this.set_word(table_off, table_id as u32);
    this.set_word(bridge_off + type_off, 1);
    this.set_f32(strength_off, default_strength as f32);
    if data != 0 && objs[(data - 1) as usize].word(alloc_off) != 0 {
        let r = objs[(data - 1) as usize].word(refs_off) + 1;
        objs[(data - 1) as usize].set_word(refs_off, r);
    }
    seam_call(seam, BRIDGE_CALL24, this, &[bridge_off as i64]);
}

/// 0x0095b1b0 - the finish-loaded constructor (the row's
/// canon body in the Havok block): the referenced-object base
/// sets the ref count (i16 at +0x06) to 1; the bridge atom's
/// constructor runs its setup call (0x00d21ce0 folded onto
/// this with the bridge offset and the uninitialised owner
/// marker 0); the body runs the same call with this (marker
/// 1).
pub fn und_95b1b0(seam: Seam, this: &mut Obj, bridge_off: usize) {
    this.set_u16(0x06, 1);
    seam_call(seam, BRIDGE_S24, this, &[bridge_off as i64, 0]);
    seam_call(seam, BRIDGE_S24, this, &[bridge_off as i64, 1]);
}

/// 0x0095b1e0 - swap the table around the reference release:
/// the child object (premise word offset) is read; the vtable
/// word takes the first premise table id; the child's
/// remove-reference (modelled seam) runs; the vtable word
/// takes the second premise table id.
pub fn und_95b1e0(seam: Seam, this: &mut Obj, objs: &mut [Obj], child_off: usize, table_a: i64, table_b: i64) {
    let object = this.word(child_off) as i64;
    this.set_word(0x00, table_a as u32);
    if object != 0 {
        seam_call(seam, REMOVEREF_S, &mut objs[(object - 1) as usize], &[]);
    }
    this.set_word(0x00, table_b as u32);
}

/// 0x0095b310 - evaluate: returns the call (0x00a029e0 with
/// (this word at a premise offset, this word at a premise
/// offset)).
pub fn und_95b310(seam: Seam, this: &Obj, heap: &mut Obj, sub_off: usize, v_off: usize) -> i64 {
    let sub = this.word(sub_off) as i64;
    let v = this.word(v_off) as i64;
    seam_call(seam, EVAL_CALL24, heap, &[sub, v])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a690_chain() {
        let mut this = Obj::new(None);
        let mut mid = Obj::new(None);
        mid.set_word(0x1c, 3);
        let mut a = Obj::new(None);
        a.set_word(0x28, 2);
        let mut fin = Obj::new(None);
        fin.set_f32(0x00, 5.0);
        let mut objs = vec![a, mid, fin];
        und_95a690(&mut this, &mut objs, 1, 1);
        assert_eq!(this.byte(0xa2), 1);
        assert_eq!(objs[2].f32_at(0x00), 0.0);
    }
}
