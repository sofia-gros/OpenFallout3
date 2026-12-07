// WV-D3 bundle B batch 26 (part 2): the large target save
// 0x007ad900 alone.

use crate::wvd_model::{seam_call, Obj, Seam};

pub const SAVE_CALL5: u32 = 0x006e_1830;
pub const SAVE_REF5: u32 = 0x006e_17e0;
pub const SAVE_COUNT5: u32 = 0x006e_18e0;
pub const SAVE_VAL5: u32 = 0x006e_17a0;
pub const MEMBER_SAVE5: u32 = 0x007b_7650;
pub const MEMBER_SAVE6: u32 = 0x007b_75a0;
pub const EXTRA_SAVE: u32 = 0x004c_0f20;
pub const MEMBER_CALL_W: u32 = 0x007a_ca20;
pub const MEMBER_CALL_W2: u32 = 0x007a_d380;

/// 0x007ad900 - save the target to a stream. All writes go
/// through the stream object (a premise): field saves use the
/// save call (0x006e1830 with (offset, size, 0)); reference
/// saves use 0x006e17e0 with (value, 0); count saves use
/// 0x006e18e0 with the count; computed bytes (the flags and
/// the mask) use the save call with offset -2 and the computed
/// value first. The order is exactly the source order:
/// byte +0x00 (1), word +0x04 (4); the five weapon references
/// (words at +0x08..+0x1c); the +0x20 list (premise ids): its
/// count, then each reference; the +0x30 reference; words
/// +0x34, the six words +0x38..+0x4c, +0x50, +0x54, +0x5c,
/// +0x60, +0x64 (all 4); the eight bytes +0x68..+0x6f (1); the
/// +0x70 reference; +0x74, +0x78 (4), +0x7c (12), +0x88 (4),
/// +0xc0 (1), +0xc1 (1), +0xc4, +0xc8, +0xcc (4), +0x08 again
/// (4, as written), +0xd0 (1); the +0xd4 value save
/// (0x006e17a0); the member saves folded onto this: 0x007b7650
/// at +0x8c, +0x90, +0x94, +0x98, 0x007b75a0 at +0xa0, +0xa8,
/// 0x007b7650 at +0xb8, 0x007b75a0 at +0xb0, 0x007b7650 at
/// +0xd8. The flags byte: bit 0 the +0xdc word, bit 1 the
/// first extra differs (premise), bit 2 the +0xe0 word, bit 3
/// the second extra differs (premise), bit 4 the +0x184 word,
/// bit 5 the +0xbc word. Then, per set flag: the +0xdc and
/// +0xe0 objects run 0x007aca20 with the stream; the +0x184
/// extra runs its head member save (0x004c0f20 at its +0x00,
/// folded onto it), its words +0x14, +0x18, +0x1c (field saves
/// addressed by (object, offset, size, 0)) and its +0x10
/// reference; the +0xbc extra runs its bytes +0x00 and +0x01,
/// words +0x18 and +0x1c, its +0x04 reference and its member
/// save (0x004c0f20 at +0x08, folded); the differing extras run
/// 0x007ad380 folded onto this at +0xe4 and +0x120. The +0x15c
/// list (premise items): count, then per item its key (a field
/// save addressed by (item, 0, 4, 0)) and its value member
/// save (0x007b7650 folded onto the item at a premise offset).
/// The +0x16c list: count, then per item its point member
/// save (0x004c0f20 folded at a premise offset) and its value
/// member save. The +0x17c member save; the +0x180 byte. The
/// mask byte from the five words at +0x188..+0x198; per set
/// bit, the item's words +0x00 and +0x04 as references
/// (premise pool). The two references at +0x19c and +0x1a0
/// with the member saves 0x007b75a0 folded at +0x1a4 and
/// +0x1ac. Finally +0x1b4 (4), the +0x1b8 reference, +0x1c0
/// (1), +0x220 (4), and the member saves 0x007b75a0 folded at
/// +0x1c4, +0x1cc, +0x1d4, +0x1dc, +0x1e4, +0x1ec, +0x1f4,
/// +0x204, +0x1fc, +0x20c, +0x214 (in the written order).
#[allow(clippy::too_many_arguments)]
pub fn und_7ad900(
    seam: Seam,
    this: &mut Obj,
    stream: &mut Obj,
    extras: &mut [Obj],
    items: &mut [Obj],
    list20: &[i64],
    list15c: &[i64],
    list16c: &[i64],
    ptr188: &[i64],
    e4_diff: bool,
    e120_diff: bool,
    item_value_off: i64,
    item_point_off: i64,
) {
    let sv = |seam: Seam, stream: &mut Obj, off: i64, size: i64| {
        seam_call(seam, SAVE_CALL5, stream, &[off, size, 0]);
    };
    let sr = |seam: Seam, stream: &mut Obj, value: i64| {
        seam_call(seam, SAVE_REF5, stream, &[value, 0]);
    };
    sv(seam, stream, 0x00, 1);
    sv(seam, stream, 0x04, 4);
    for i in 0..5usize {
        let w = this.word(0x08 + 4 * i) as i64;
        sr(seam, stream, w);
    }
    seam_call(seam, SAVE_COUNT5, stream, &[list20.len() as i64]);
    for &v in list20 {
        sr(seam, stream, v);
    }
    let w = this.word(0x30) as i64;
    sr(seam, stream, w);
    for off in [0x34i64, 0x38, 0x3c, 0x40, 0x44, 0x48, 0x4c, 0x50, 0x54, 0x5c, 0x60, 0x64] {
        sv(seam, stream, off, 4);
    }
    for off in 0x68i64..0x70 {
        sv(seam, stream, off, 1);
    }
    let w = this.word(0x70) as i64;
    sr(seam, stream, w);
    sv(seam, stream, 0x74, 4);
    sv(seam, stream, 0x78, 4);
    sv(seam, stream, 0x7c, 12);
    sv(seam, stream, 0x88, 4);
    sv(seam, stream, 0xc0, 1);
    sv(seam, stream, 0xc1, 1);
    sv(seam, stream, 0xc4, 4);
    sv(seam, stream, 0xc8, 4);
    sv(seam, stream, 0xcc, 4);
    sv(seam, stream, 0x08, 4);
    sv(seam, stream, 0xd0, 1);
    let w = this.word(0xd4) as i64;
    seam_call(seam, SAVE_VAL5, stream, &[w, 0]);
    for off in [0x8ci64, 0x90, 0x94, 0x98] {
        seam_call(seam, MEMBER_SAVE5, this, &[off]);
    }
    for off in [0xa0i64, 0xa8] {
        seam_call(seam, MEMBER_SAVE6, this, &[off]);
    }
    seam_call(seam, MEMBER_SAVE5, this, &[0xb8]);
    seam_call(seam, MEMBER_SAVE6, this, &[0xb0]);
    seam_call(seam, MEMBER_SAVE5, this, &[0xd8]);
    let mut flags = 0i64;
    if this.word(0xdc) != 0 {
        flags |= 1;
    }
    if e4_diff {
        flags |= 2;
    }
    if this.word(0xe0) != 0 {
        flags |= 4;
    }
    if e120_diff {
        flags |= 8;
    }
    if this.word(0x184) != 0 {
        flags |= 16;
    }
    if this.word(0xbc) != 0 {
        flags |= 32;
    }
    seam_call(seam, SAVE_CALL5, stream, &[flags, 1, 0]);
    let dc = this.word(0xdc) as i64;
    if dc != 0 {
        seam_call(seam, MEMBER_CALL_W, &mut extras[(dc - 1) as usize], &[0]);
    }
    let e0 = this.word(0xe0) as i64;
    if e0 != 0 {
        seam_call(seam, MEMBER_CALL_W, &mut extras[(e0 - 1) as usize], &[0]);
    }
    let e184 = this.word(0x184) as i64;
    if e184 != 0 {
        seam_call(seam, EXTRA_SAVE, &mut extras[(e184 - 1) as usize], &[0x00]);
        for off in [0x14i64, 0x18, 0x1c] {
            seam_call(seam, SAVE_CALL5, stream, &[e184, off, 4, 0]);
        }
        let w = extras[(e184 - 1) as usize].word(0x10) as i64;
        sr(seam, stream, w);
    }
    let bc = this.word(0xbc) as i64;
    if bc != 0 {
        seam_call(seam, SAVE_CALL5, stream, &[bc, 0x00, 1, 0]);
        seam_call(seam, SAVE_CALL5, stream, &[bc, 0x01, 1, 0]);
        seam_call(seam, SAVE_CALL5, stream, &[bc, 0x18, 4, 0]);
        seam_call(seam, SAVE_CALL5, stream, &[bc, 0x1c, 4, 0]);
        let w = extras[(bc - 1) as usize].word(0x04) as i64;
        sr(seam, stream, w);
        seam_call(seam, EXTRA_SAVE, &mut extras[(bc - 1) as usize], &[0x08]);
    }
    if e4_diff {
        seam_call(seam, MEMBER_CALL_W2, this, &[0xe4]);
    }
    if e120_diff {
        seam_call(seam, MEMBER_CALL_W2, this, &[0x120]);
    }
    seam_call(seam, SAVE_COUNT5, stream, &[list15c.len() as i64]);
    for &it in list15c {
        seam_call(seam, SAVE_CALL5, stream, &[it, 0x00, 4, 0]);
        seam_call(seam, MEMBER_SAVE5, &mut items[(it - 1) as usize], &[item_value_off]);
    }
    seam_call(seam, SAVE_COUNT5, stream, &[list16c.len() as i64]);
    for &it in list16c {
        seam_call(seam, EXTRA_SAVE, &mut items[(it - 1) as usize], &[item_point_off]);
        seam_call(seam, MEMBER_SAVE5, &mut items[(it - 1) as usize], &[item_value_off]);
    }
    seam_call(seam, MEMBER_SAVE5, this, &[0x17c]);
    sv(seam, stream, 0x180, 1);
    let mut mask = 0i64;
    for i in 0..5usize {
        if ptr188[i] != 0 {
            mask |= 1 << i;
        }
    }
    seam_call(seam, SAVE_CALL5, stream, &[mask, 1, 0]);
    for (i, &it) in ptr188.iter().enumerate() {
        if it != 0 {
            let _ = i;
            let w = items[(it - 1) as usize].word(0x00) as i64;
            sr(seam, stream, w);
            let w = items[(it - 1) as usize].word(0x04) as i64;
            sr(seam, stream, w);
        }
    }
    for i in 0..2usize {
        let w = this.word(0x19c + 4 * i) as i64;
        sr(seam, stream, w);
        seam_call(seam, MEMBER_SAVE6, this, &[(0x1a4 + 8 * i) as i64]);
    }
    sv(seam, stream, 0x1b4, 4);
    let w = this.word(0x1b8) as i64;
    sr(seam, stream, w);
    sv(seam, stream, 0x1c0, 1);
    sv(seam, stream, 0x220, 4);
    for off in [0x1c4i64, 0x1cc, 0x1d4, 0x1dc, 0x1e4, 0x1ec, 0x1f4, 0x204, 0x1fc, 0x20c, 0x214] {
        seam_call(seam, MEMBER_SAVE6, this, &[off]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_runs() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut stream = Obj::new(None);
        und_7ad900(
            &mut seam, &mut this, &mut stream, &mut [], &mut [], &[], &[], &[], &[0; 5],
            false, false, 0x04, 0x00,
        );
    }
}
