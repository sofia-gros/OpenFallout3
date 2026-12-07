// WV-D3 bundle A continued: six more small routines (0x0072a420,
// 0x00728c60, 0x0072a450, 0x0072f050, 0x007337b0, 0x0078d410).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

/// Writer / reader calls for the entry state.
pub const ENTRY_WRITE: u32 = 0x0045_4330;
pub const ENTRY_READ: u32 = 0x0045_4340;
/// Character base initialiser.
pub const CHAR_INIT: u32 = 0x0070_c750;
/// Info count for the visit routine.
pub const INFO_COUNT: u32 = 0x0054_a860;
/// The wrapped call of the tiny forwarding routine.
pub const FORWARD_CALL: u32 = 0x0072_edf0;

/// 0x0072a420 - write the owner's entry through the writer
/// (0x00454330): the state byte at entry +0x00 (1 byte), then the
/// float value at entry +0x04 (4 bytes).
pub fn und_72a420(seam: Seam, writer: &mut Obj, entry: &Obj) {
    let state = entry.byte(0x00) as i64;
    seam_call(seam, ENTRY_WRITE, writer, &[state, 1]);
    let value = entry.word(0x04) as i64;
    seam_call(seam, ENTRY_WRITE, writer, &[value, 4]);
}

/// 0x00728c60 - construct a character: initialise the base
/// (0x0070c750 with true); clear/set in order: word +0x1a0 = 0,
/// float +0x1a4 = -1.0, float +0x1ac = -1.0, byte +0x1a9 = 0,
/// byte +0x1a8 = 0, byte +0x128 = 0, word +0x12c = 0, word +0x130
/// = 0, word +0x134 = 0, byte +0x138 = 0; install the six premise
/// method-table ids at +0x00, +0x18, +0x80, +0x8c, +0x9c, +0xa0;
/// set the form type byte at +0x04 to 0x3b.
pub fn und_728c60(seam: Seam, this: &mut Obj, tables: [i64; 6]) {
    seam_call(seam, CHAR_INIT, this, &[1]);
    this.set_word(0x1a0, 0);
    this.set_word(0x1a4, (-1.0f32).to_bits());
    this.set_word(0x1ac, (-1.0f32).to_bits());
    this.set_byte(0x1a9, 0);
    this.set_byte(0x1a8, 0);
    this.set_byte(0x128, 0);
    this.set_word(0x12c, 0);
    this.set_word(0x130, 0);
    this.set_word(0x134, 0);
    this.set_byte(0x138, 0);
    this.set_word(0x00, tables[0] as u32);
    this.set_word(0x18, tables[1] as u32);
    this.set_word(0x80, tables[2] as u32);
    this.set_word(0x8c, tables[3] as u32);
    this.set_word(0x9c, tables[4] as u32);
    this.set_word(0xa0, tables[5] as u32);
    this.set_byte(0x04, 0x3b);
}

/// 0x0072a450 - read the owner's tagged value from the stream
/// (0x00454340): 1 byte into data +0x00, then 4 bytes into data
/// +0x04; read-backs come from the stream's word +0x00.
pub fn und_72a450(seam: Seam, stream: &mut Obj, data: &mut Obj) {
    seam_call(seam, ENTRY_READ, stream, &[1]);
    let b = stream.byte(0x00);
    data.set_byte(0x00, b);
    seam_call(seam, ENTRY_READ, stream, &[4]);
    let v = stream.word(0x00);
    data.set_word(0x04, v);
}

/// 0x0072f050 - try to act with an item: get the handle (the
/// object's virtual at byte offset 0x278); when it exists, set the
/// item (virtual at byte offset 0x284); when the handle's act
/// (virtual at byte offset 0x13c, with (item, 0, -1.0, 0)) returns
/// true or the item's type (virtual at byte offset 0x210) is 9,
/// notify (virtual at byte offset 0x118, with 1); otherwise clear
/// (virtual at byte offset 0x280, with 0). Always returns false.
pub fn und_72f050(seam: Seam, this: &mut Obj, handles: &mut [Obj], item: &mut Obj, item_id: i64) -> bool {
    let h = vdispatch(seam, this, 0x278, &[]);
    if h != 0 {
        vdispatch(seam, this, 0x284, &[item_id]);
        let acted = vdispatch(seam, &mut handles[(h - 1) as usize], 0x13c, &[item_id, 0, (-1.0f32).to_bits() as i64, 0]);
        if acted != 0 || vdispatch(seam, item, 0x210, &[]) == 9 {
            vdispatch(seam, this, 0x118, &[1]);
        } else {
            vdispatch(seam, this, 0x280, &[0]);
        }
    }
    false
}

/// 0x007337b0 - forward to 0x0072edf0 with (a, b, 1).
pub fn und_7337b0(seam: Seam, host: &mut Obj, a: i64, b: f32) {
    seam_call(seam, FORWARD_CALL, host, &[a, b.to_bits() as i64, 1]);
}

/// 0x0078d410 - visit the object's items: for each of the count
/// (word at +0x24) item ids in the premise array: when the item
/// exists and its active virtual (byte offset 0x100) is true, its
/// eligible virtual (byte offset 0x22c, with 0) is true, its info
/// count (info at item +0x1c; 0x0054a860) is above zero, and its
/// blocked virtual (byte offset 0x9c) is false, notify its owner
/// (item word at +0x60) through the owner's virtual at byte
/// offset 0x4c4 with the item.
pub fn und_78d410(seam: Seam, object: &Obj, items: &mut [Obj], infos: &mut [Obj], owners: &mut [Obj], array: &[i64]) {
    let count = object.word(0x24) as i64;
    for i in 0..count {
        let item_id = array[i as usize];
        if item_id == 0 {
            continue;
        }
        let item = &mut items[(item_id - 1) as usize];
        if vdispatch(seam, item, 0x100, &[]) == 0 {
            continue;
        }
        if vdispatch(seam, item, 0x22c, &[0]) == 0 {
            continue;
        }
        let info = item.word(0x1c) as i64;
        if info == 0 || seam_call(seam, INFO_COUNT, &mut infos[(info - 1) as usize], &[]) <= 0 {
            continue;
        }
        if vdispatch(seam, item, 0x9c, &[]) != 0 {
            continue;
        }
        let owner_id = item.word(0x60) as i64;
        if owner_id != 0 {
            vdispatch(seam, &mut owners[(owner_id - 1) as usize], 0x4c4, &[item_id]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn char_ctor() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        und_728c60(&mut seam, &mut this, [1, 2, 3, 4, 5, 6]);
        assert_eq!(this.byte(0x04), 0x3b);
        assert_eq!(this.word(0x8c), 4);
    }
}
