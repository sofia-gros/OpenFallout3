// WV-D3 bundle B batch 27 (part 3): the target load 0x007b3320
// and the sensor query 0x007b42e0.

use crate::wvd_model::{seam_call, Obj, Seam};

pub const LOAD_CALL6: u32 = 0x006e_0750;
pub const FORM_READ6: u32 = 0x006e_0670;
pub const COUNT_READ6: u32 = 0x006e_08a0;
pub const ID_READ6: u32 = 0x006e_06d0;
pub const CAST_CALL6: u32 = 0x0045_5190;
pub const MEMBER_LOAD6: u32 = 0x007b_76a0;
pub const MEMBER_LOAD7: u32 = 0x007b_7600;
pub const EXTRA_LOAD6: u32 = 0x007a_cab0;
pub const EXTRA_LOAD7: u32 = 0x004c_0f50;
pub const MEMBER_LOAD8: u32 = 0x007b_1060;
pub const MGR_CALL_Y: u32 = 0x0079_c9a0;
pub const RESIZE_CALL_Y: u32 = 0x007a_dff0;
pub const RESIZE_CALL_Y2: u32 = 0x007a_e0f0;

/// 0x007b3320 - load the target from a reader (the mirror of
/// the save in wvd3_dt.rs). Loads use the load call (0x006e0750
/// on the reader with (offset, size), returning the value);
/// loads into another object's fields use the reader with
/// (object, offset, size, 0). Form references read a raw id
/// (0x006e0670) resolved by the cast call (0x00455190). Id
/// fields read through 0x006e06d0. Member loads fold onto this
/// (0x007b76a0 / 0x007b7600 with the member offset), counts
/// through 0x006e08a0. Trace: byte +0x00, word +0x04 (a -1
/// becomes 0); the five weapon references (+0x08..+0x1c); the
/// +0x20 list (premise vector) resized to the count, each a
/// form reference; the +0x30 reference; +0x34, the six +0x38
/// words, +0x50, +0x54, +0x5c, +0x60, +0x64; the eight +0x68
/// bytes; the +0x70 reference; +0x74, +0x78, +0x7c (12), +0x88,
/// +0xc0, +0xc1, +0xc4, +0xc8, +0xcc, +0x08, +0xd0 bytes/words
/// as in the save; the +0xd4 id; the member loads at +0x8c,
/// +0x90, +0x94, +0x98, +0x9c (76a0) and +0xa0, +0xa8 (7600)
/// and +0xb8 (76a0); when the premise version is at least 20,
/// also +0xb0 (7600) and +0xd8 (76a0). The flags byte: bit 0
/// creates the +0xdc extra (premise fresh id), loads it
/// (0x007acab0 with the reader folded as argument 0); when its
/// byte at +0x01 was set it clears and the manager (premise)
/// registers it (0x0079c9a0 with (this word at +0x1bc, the
/// extra)); bit 2 likewise for +0xe0; bit 4 creates the +0x184
/// extra: its head load (0x004c0f50 at +0x00 folded), field
/// loads +0x14, +0x18, +0x1c and the +0x10 id; bit 5 creates
/// the +0xbc extra: byte loads +0x00, +0x01, word loads +0x18,
/// +0x1c, the +0x04 id and its member load (0x004c0f50 at
/// +0x08 folded). Bits 1 and 3 run the member loads
/// (0x007b1060 folded at +0xe4 and +0x120). The +0x15c list:
/// the count, the resize sibling (0x007adff0 folded with the
/// member offset, count, 1), then per premise item its key
/// load and value member load (0x007b76a0 at a premise offset).
/// The +0x16c list likewise with the resize sibling
/// (0x007ae0f0) and per item the point load (0x004c0f50 at a
/// premise offset) and value load. The +0x17c member load;
/// the +0x180 byte; the mask byte: per set bit a new extra
/// (premise fresh ids) at +0x188.., its id load and its +0x04
/// form reference. The two references at +0x19c/+0x1a0 with
/// the member loads (7600) at +0x1a4/+0x1ac. The +0x1b4 word,
/// the +0x1b8 id, the +0x1c0 byte; when the version is at
/// least 15, the +0x220 word. Finally the member loads (7600)
/// at +0x1c4, +0x1cc, +0x1d4, +0x1dc, +0x1e4, +0x1ec, +0x1f4,
/// +0x204, +0x1fc, +0x20c, +0x214.
#[allow(clippy::too_many_arguments)]
pub fn und_7b3320(
    seam: Seam,
    this: &mut Obj,
    reader: &mut Obj,
    heap: &mut Obj,
    mgr: &mut Obj,
    extras: &mut [Obj],
    items: &mut [Obj],
    list20: &mut Vec<i64>,
    list15c: &[i64],
    list16c: &[i64],
    fresh: &[i64],
    version: i64,
    item_value_off: i64,
    item_point_off: i64,
) {
    let ld = |seam: Seam, reader: &mut Obj, this: &Obj, off: usize, size: i64| -> i64 {
        let v = seam_call(seam, LOAD_CALL6, reader, &[off as i64, size]);
        let _ = this;
        v
    };
    let set = |seam: Seam, reader: &mut Obj, this: &mut Obj, off: usize, size: i64| {
        let v = seam_call(seam, LOAD_CALL6, reader, &[off as i64, size]);
        if size == 1 {
            this.set_byte(off, v as u8);
        } else if size == 12 {
            this.set_word(off, v as u32);
        } else {
            this.set_word(off, v as u32);
        }
    };
    let form = |seam: Seam, reader: &mut Obj, heap: &mut Obj| -> i64 {
        let raw = seam_call(seam, FORM_READ6, reader, &[]);
        seam_call(seam, CAST_CALL6, heap, &[raw])
    };
    set(seam, reader, this, 0x00, 1);
    set(seam, reader, this, 0x04, 4);
    if this.word(0x04) as i32 == -1 {
        this.set_word(0x04, 0);
    }
    for i in 0..5usize {
        let v = form(seam, reader, heap);
        this.set_word(0x08 + 4 * i, v as u32);
    }
    let n = seam_call(seam, COUNT_READ6, reader, &[]);
    list20.clear();
    for _ in 0..n {
        let v = form(seam, reader, heap);
        list20.push(v);
    }
    let v = form(seam, reader, heap);
    this.set_word(0x30, v as u32);
    for off in [0x34usize, 0x38, 0x3c, 0x40, 0x44, 0x48, 0x4c, 0x50, 0x54, 0x5c, 0x60, 0x64] {
        set(seam, reader, this, off, 4);
    }
    for off in 0x68usize..0x70 {
        set(seam, reader, this, off, 1);
    }
    let v = form(seam, reader, heap);
    this.set_word(0x70, v as u32);
    set(seam, reader, this, 0x74, 4);
    set(seam, reader, this, 0x78, 4);
    set(seam, reader, this, 0x7c, 12);
    set(seam, reader, this, 0x88, 4);
    set(seam, reader, this, 0xc0, 1);
    set(seam, reader, this, 0xc1, 1);
    set(seam, reader, this, 0xc4, 4);
    set(seam, reader, this, 0xc8, 4);
    set(seam, reader, this, 0xcc, 4);
    set(seam, reader, this, 0x08, 4);
    set(seam, reader, this, 0xd0, 1);
    let v = seam_call(seam, ID_READ6, reader, &[]);
    this.set_word(0xd4, v as u32);
    for off in [0x8ci64, 0x90, 0x94, 0x98, 0x9c] {
        seam_call(seam, MEMBER_LOAD6, this, &[off]);
    }
    for off in [0xa0i64, 0xa8] {
        seam_call(seam, MEMBER_LOAD7, this, &[off]);
    }
    seam_call(seam, MEMBER_LOAD6, this, &[0xb8]);
    if version >= 20 {
        seam_call(seam, MEMBER_LOAD7, this, &[0xb0]);
        seam_call(seam, MEMBER_LOAD6, this, &[0xd8]);
    }
    let flags = seam_call(seam, LOAD_CALL6, reader, &[-2, 1]);
    let mut fi = 0usize;
    let mut fresh_id = |fresh: &[i64], fi: &mut usize| -> i64 {
        let v = fresh[*fi];
        *fi += 1;
        v
    };
    if flags & 1 != 0 {
        let e = fresh_id(fresh, &mut fi);
        this.set_word(0xdc, e as u32);
        seam_call(seam, EXTRA_LOAD6, &mut extras[(e - 1) as usize], &[0]);
        if extras[(e - 1) as usize].byte(0x01) != 0 {
            extras[(e - 1) as usize].set_byte(0x01, 0);
            let id = this.word(0x1bc) as i64;
            seam_call(seam, MGR_CALL_Y, mgr, &[id, e]);
        }
    }
    if flags & 4 != 0 {
        let e = fresh_id(fresh, &mut fi);
        this.set_word(0xe0, e as u32);
        seam_call(seam, EXTRA_LOAD6, &mut extras[(e - 1) as usize], &[0]);
        if extras[(e - 1) as usize].byte(0x01) != 0 {
            extras[(e - 1) as usize].set_byte(0x01, 0);
            let id = this.word(0x1bc) as i64;
            seam_call(seam, MGR_CALL_Y, mgr, &[id, e]);
        }
    }
    if flags & 16 != 0 {
        let e = fresh_id(fresh, &mut fi);
        this.set_word(0x184, e as u32);
        seam_call(seam, EXTRA_LOAD7, &mut extras[(e - 1) as usize], &[0x00]);
        for off in [0x14i64, 0x18, 0x1c] {
            let v = seam_call(seam, LOAD_CALL6, reader, &[e, off, 4, 0]);
            extras[(e - 1) as usize].set_word(off as usize, v as u32);
        }
        let v = seam_call(seam, ID_READ6, reader, &[e, 0x10]);
        extras[(e - 1) as usize].set_word(0x10, v as u32);
    }
    if flags & 32 != 0 {
        let e = fresh_id(fresh, &mut fi);
        this.set_word(0xbc, e as u32);
        for (off, size) in [(0x00i64, 1i64), (0x01, 1), (0x18, 4), (0x1c, 4)] {
            let v = seam_call(seam, LOAD_CALL6, reader, &[e, off, size, 0]);
            if size == 1 {
                extras[(e - 1) as usize].set_byte(off as usize, v as u8);
            } else {
                extras[(e - 1) as usize].set_word(off as usize, v as u32);
            }
        }
        let v = seam_call(seam, ID_READ6, reader, &[e, 0x04]);
        extras[(e - 1) as usize].set_word(0x04, v as u32);
        seam_call(seam, EXTRA_LOAD7, &mut extras[(e - 1) as usize], &[0x08]);
    }
    if flags & 2 != 0 {
        seam_call(seam, MEMBER_LOAD8, this, &[0xe4]);
    }
    if flags & 8 != 0 {
        seam_call(seam, MEMBER_LOAD8, this, &[0x120]);
    }
    let n = seam_call(seam, COUNT_READ6, reader, &[]);
    seam_call(seam, RESIZE_CALL_Y, this, &[0x15c, n, 1]);
    for &it in list15c.iter().take(n.max(0) as usize) {
        let v = seam_call(seam, LOAD_CALL6, reader, &[it, 0x00, 4, 0]);
        items[(it - 1) as usize].set_word(0x00, v as u32);
        seam_call(seam, MEMBER_LOAD6, &mut items[(it - 1) as usize], &[item_value_off]);
    }
    let n = seam_call(seam, COUNT_READ6, reader, &[]);
    seam_call(seam, RESIZE_CALL_Y2, this, &[0x16c, n, 1]);
    for &it in list16c.iter().take(n.max(0) as usize) {
        seam_call(seam, EXTRA_LOAD7, &mut items[(it - 1) as usize], &[item_point_off]);
        seam_call(seam, MEMBER_LOAD6, &mut items[(it - 1) as usize], &[item_value_off]);
    }
    seam_call(seam, MEMBER_LOAD6, this, &[0x17c]);
    set(seam, reader, this, 0x180, 1);
    let mask = seam_call(seam, LOAD_CALL6, reader, &[-2, 1]);
    for i in 0..5usize {
        if mask & (1 << i) != 0 {
            let e = fresh_id(fresh, &mut fi);
            this.set_word(0x188 + 4 * i, e as u32);
            let v = seam_call(seam, ID_READ6, reader, &[e]);
            extras[(e - 1) as usize].set_word(0x00, v as u32);
            let v = form(seam, reader, heap);
            extras[(e - 1) as usize].set_word(0x04, v as u32);
        }
    }
    for i in 0..2usize {
        let v = form(seam, reader, heap);
        this.set_word(0x19c + 4 * i, v as u32);
        seam_call(seam, MEMBER_LOAD7, this, &[(0x1a4 + 8 * i) as i64]);
    }
    set(seam, reader, this, 0x1b4, 4);
    let v = seam_call(seam, ID_READ6, reader, &[]);
    this.set_word(0x1b8, v as u32);
    set(seam, reader, this, 0x1c0, 1);
    if version >= 15 {
        set(seam, reader, this, 0x220, 4);
    }
    for off in [0x1c4i64, 0x1cc, 0x1d4, 0x1dc, 0x1e4, 0x1ec, 0x1f4, 0x204, 0x1fc, 0x20c, 0x214] {
        seam_call(seam, MEMBER_LOAD7, this, &[off]);
    }
    let _ = ld;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_runs() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut reader = Obj::new(None);
        let mut heap = Obj::new(None);
        let mut mgr = Obj::new(None);
        let mut list20: Vec<i64> = Vec::new();
        und_7b3320(
            &mut seam, &mut this, &mut reader, &mut heap, &mut mgr, &mut [], &mut [],
            &mut list20, &[], &[], &[], 0, 0x04, 0x00,
        );
    }
}
