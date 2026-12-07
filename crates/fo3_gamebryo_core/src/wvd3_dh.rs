// WV-D3 bundle B batch 18: six routines (0x0079e0a0, 0x0079e180,
// 0x0079e240, 0x0079e310, 0x0079e380, 0x0079e480).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const SAVE_REF: u32 = 0x006e_17e0;
pub const SAVE_CALL2: u32 = 0x006e_1830;
pub const MEMBER_SAVE: u32 = 0x004c_0f20;
pub const MEMBER_SAVE2: u32 = 0x007b_7650;
pub const LOAD_HEAD: u32 = 0x006e_06d0;
pub const LOAD_CALL2: u32 = 0x006e_0750;
pub const MEMBER_LOAD: u32 = 0x004c_0f50;
pub const MEMBER_LOAD2: u32 = 0x007b_76a0;
pub const DIST_CALL2: u32 = 0x004c_0dc0;

/// 0x0079e0a0 - merge the other record in (computed for real):
/// the word at +0x04 takes the larger; for each float field
/// (+0x50, +0x4c, +0x54, +0x58, +0x60): when the other's is
/// larger, take it - and for +0x50 also copy +0x18, +0x1c,
/// +0x20, +0x24; for +0x4c copy +0x28, +0x2c, +0x30, +0x34; for
/// +0x60 copy +0x38, +0x3c, +0x40, +0x44. The short at +0x4a
/// and the bytes at +0x64 and +0x65 accumulate.
pub fn und_79e0a0(this: &mut Obj, other: &Obj) {
    if this.word(0x04) < other.word(0x04) {
        let v = other.word(0x04);
        this.set_word(0x04, v);
    }
    if this.f32_at(0x50) < other.f32_at(0x50) {
        for off in [0x50usize, 0x18, 0x1c, 0x20, 0x24] {
            let v = other.word(off);
            this.set_word(off, v);
        }
    }
    if this.f32_at(0x4c) < other.f32_at(0x4c) {
        for off in [0x4cusize, 0x28, 0x2c, 0x30, 0x34] {
            let v = other.word(off);
            this.set_word(off, v);
        }
    }
    if this.f32_at(0x54) < other.f32_at(0x54) {
        let v = other.word(0x54);
        this.set_word(0x54, v);
    }
    if this.f32_at(0x58) < other.f32_at(0x58) {
        let v = other.word(0x58);
        this.set_word(0x58, v);
    }
    if this.f32_at(0x60) < other.f32_at(0x60) {
        for off in [0x60usize, 0x38, 0x3c, 0x40, 0x44] {
            let v = other.word(off);
            this.set_word(off, v);
        }
    }
    let s = this.u16_at(0x4a) + other.u16_at(0x4a);
    this.set_u16(0x4a, s);
    let b = this.byte(0x64) + other.byte(0x64);
    this.set_byte(0x64, b);
    let b = this.byte(0x65) + other.byte(0x65);
    this.set_byte(0x65, b);
}

/// 0x0079e180 - save the actor state: the buffer writes the
/// actor (0x006e17e0 with (actor, 0); the actor id is a
/// premise), then the fields (0x006e1830 with (offset, size,
/// 0)): +0x04 size 4, +0x48 size 2, +0x4a size 2, +0x64 size 1,
/// +0x65 size 1. Then the member saves: 0x004c0f20 folded with
/// offsets 0x08, 0x18, 0x28, 0x38; 0x007b7650 folded with
/// offsets 0x50, 0x54, 0x58, 0x4c, 0x5c, 0x60 (in the written
/// order).
pub fn und_79e180(seam: Seam, this: &mut Obj, buffer: &mut Obj, actor: i64) {
    seam_call(seam, SAVE_REF, buffer, &[actor, 0]);
    for (off, size) in [(0x04i64, 4i64), (0x48, 2), (0x4a, 2), (0x64, 1), (0x65, 1)] {
        seam_call(seam, SAVE_CALL2, buffer, &[off, size, 0]);
    }
    for off in [0x08i64, 0x18, 0x28, 0x38] {
        seam_call(seam, MEMBER_SAVE, this, &[off]);
    }
    for off in [0x50i64, 0x54, 0x58, 0x4c, 0x5c, 0x60] {
        seam_call(seam, MEMBER_SAVE2, this, &[off]);
    }
}

/// 0x0079e240 - load the actor state: the buffer head read
/// (0x006e06d0 on this, folded through the buffer seam), then
/// the field loads (0x006e0750 with (offset, size)): +0x04 size
/// 4, +0x48 size 2, +0x4a size 2, +0x64 size 1, +0x65 size 1.
/// The member loads: 0x004c0f50 folded with offsets 0x08,
/// 0x18, 0x28 - and 0x38 only when the buffer version (premise)
/// is at least 0x0e; 0x007b76a0 folded with offsets 0x50, 0x54,
/// 0x58, 0x4c, 0x5c - and 0x60 only when the version is at
/// least 0x0d.
pub fn und_79e240(seam: Seam, this: &mut Obj, buffer: &mut Obj, version: i64) {
    seam_call(seam, LOAD_HEAD, buffer, &[0]);
    for (off, size) in [(0x04i64, 4i64), (0x48, 2), (0x4a, 2), (0x64, 1), (0x65, 1)] {
        seam_call(seam, LOAD_CALL2, buffer, &[off, size]);
    }
    for off in [0x08i64, 0x18, 0x28] {
        seam_call(seam, MEMBER_LOAD, this, &[off]);
    }
    if version >= 0x0e {
        seam_call(seam, MEMBER_LOAD, this, &[0x38]);
    }
    for off in [0x50i64, 0x54, 0x58, 0x4c, 0x5c] {
        seam_call(seam, MEMBER_LOAD2, this, &[off]);
    }
    if version >= 0x0d {
        seam_call(seam, MEMBER_LOAD2, this, &[0x60]);
    }
}

/// 0x0079e310 - the remaining-time estimate: the age is the
/// premise global float minus the float at +0x10; the partial
/// is the float at +0x18 minus the age; the distance comes
/// from the from-object's call (0x004c0dc0; its float bits are
/// the seam result), clamped so that a value not below
/// 16777216.0 becomes 16777216.0; the partial drops by the
/// distance over the premise divisor, and gains the premise
/// constant when the word at +0x14 is set.
pub fn und_79e310(
    seam: Seam,
    this: &Obj,
    froms: &mut [Obj],
    from: i64,
    global_now: f32,
    divisor: f32,
    bonus: f32,
) -> f32 {
    let age = global_now - this.f32_at(0x10);
    let mut partial = this.f32_at(0x18) - age;
    let raw = seam_call(seam, DIST_CALL2, &mut froms[(from - 1) as usize], &[]);
    let mut distance = f32::from_bits(raw as u32);
    if !(distance < 16777216.0) {
        distance = 16777216.0;
    }
    partial -= distance / divisor;
    if this.word(0x14) != 0 {
        partial += bonus;
    }
    partial
}

/// 0x0079e380 - the age colour (computed for real): t is the
/// float at +0x18 minus (the premise global float minus the
/// float at +0x10); t over 50 gives magenta, over 30 blue,
/// else yellow - all at half alpha.
pub fn und_79e380(this: &Obj, global_now: f32) -> [f32; 4] {
    let d = global_now - this.f32_at(0x10);
    let t = this.f32_at(0x18) - d;
    if t > 50.0 {
        [1.0, 0.0, 1.0, 0.5]
    } else if t > 30.0 {
        [0.0, 0.0, 1.0, 0.5]
    } else {
        [1.0, 1.0, 0.0, 0.5]
    }
}

/// 0x0079e480 - the min/max band values: the exterior flag is
/// 0 when the reference's member (word at +0x0c) exists and its
/// word at +0x04 is 0x39, else 1. The band is whether the word
/// at +0xd0 is at least 2. The low entry of the premise table
/// at index band + exterior * 3 and the high at +1: a present
/// entry gives its float (premise array of optional floats); a
/// missing one gives 0.0 (through the shared scratch global in
/// the original).
pub fn und_79e480(
    this: &Obj,
    refs: &[Obj],
    members: &[Obj],
    ref_id: i64,
    table: &[Option<f32>],
    out_min: &mut f32,
    out_max: &mut f32,
) {
    let mut exterior = 1i64;
    let m = refs[(ref_id - 1) as usize].word(0x0c) as i64;
    if m != 0 && members[(m - 1) as usize].word(0x04) == 0x39 {
        exterior = 0;
    }
    let band = (this.word(0xd0) >= 2) as i64;
    let idx = (band + exterior * 3) as usize;
    *out_min = table[idx].unwrap_or(0.0);
    *out_max = table[idx + 1].unwrap_or(0.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e380_young() {
        let this = Obj::new(None);
        assert_eq!(und_79e380(&this, 0.0), [1.0, 1.0, 0.0, 0.5]);
    }
}
