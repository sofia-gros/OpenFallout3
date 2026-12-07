// WV-D3 bundle B batch 20: six routines (0x0079ed30, 0x0079edc0,
// 0x0079ee50, 0x0079ef00, 0x0079f040, 0x0079f0d0).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const SAVE_REF2: u32 = 0x006e_17e0;
pub const SAVE_CALL3: u32 = 0x006e_1830;
pub const LOAD_HEAD2: u32 = 0x006e_06d0;
pub const LOAD_CALL3: u32 = 0x006e_0750;
pub const MGR_CALL_O1: u32 = 0x007a_8340;
pub const MGR_CALL_O2: u32 = 0x0063_4f80;
pub const FREE_CALL_O1: u32 = 0x0047_88d0;
pub const DIST_CALL4: u32 = 0x004c_0dc0;
pub const FIND_S: u32 = 0xFFFF_01c6;
pub const GET_THING_S: u32 = 0xFFFF_01c7;
pub const ALLOWED_S: u32 = 0xFFFF_01c8;

/// 0x0079ed30 - save the object: the buffer writes the word at
/// +0x00 (0x006e17e0 with (value, 0)), then the words at +0x04,
/// +0x08, +0x0c (0x006e1830 with (offset, 4, 0)); the index
/// byte is the table find of the word at +0x10 (modelled seam)
/// when set, else -1, and is written with size 1.
pub fn und_79ed30(seam: Seam, this: &Obj, buffer: &mut Obj, tables: &mut [Obj], table: i64) {
    let head = this.word(0x00) as i64;
    seam_call(seam, SAVE_REF2, buffer, &[head, 0]);
    for off in [0x04i64, 0x08, 0x0c] {
        seam_call(seam, SAVE_CALL3, buffer, &[off, 4, 0]);
    }
    let w = this.word(0x10) as i64;
    let index = if w != 0 {
        seam_call(seam, FIND_S, &mut tables[(table - 1) as usize], &[w])
    } else {
        -1
    };
    seam_call(seam, SAVE_CALL3, buffer, &[index, 1, 0]);
}

/// 0x0079edc0 - load the object: the reader head call
/// (0x006e06d0) runs, then the word loads at +0x04, +0x08,
/// +0x0c (0x006e0750 with (offset, 4)); the visibility byte is
/// read (the byte value is the seam result in this model):
/// when it is not -1, the word at +0x10 becomes 0 when the
/// byte is negative, else the premise table's entry at that
/// index; when it is -1, the word becomes 0.
pub fn und_79edc0(
    seam: Seam,
    this: &mut Obj,
    reader: &mut Obj,
    table: &[i64],
) {
    seam_call(seam, LOAD_HEAD2, reader, &[0]);
    for off in [0x04i64, 0x08, 0x0c] {
        seam_call(seam, LOAD_CALL3, reader, &[off, 4]);
    }
    let vis = seam_call(seam, LOAD_CALL3, reader, &[0x10, 1]);
    if vis != -1 {
        if vis < 0 {
            this.set_word(0x10, 0);
        } else {
            this.set_word(0x10, table[vis as usize] as u32);
        }
    } else {
        this.set_word(0x10, 0);
    }
}

/// 0x0079ee50 - drop an item by index: the manager call
/// (0x007a8340 with (this, the item entry's form word at a
/// premise offset)) runs, then the item is erased fast
/// (modelled vector removal).
pub fn und_79ee50(
    seam: Seam,
    this: &mut Obj,
    mgr: &mut Obj,
    items: &[Obj],
    items_vec: &mut Vec<i64>,
    index: i64,
    form_off: usize,
    this_id: i64,
) {
    let entry = items_vec[index as usize];
    let form = items[(entry - 1) as usize].word(form_off) as i64;
    seam_call(seam, MGR_CALL_O1, mgr, &[this_id, form]);
    items_vec.remove(index as usize);
    let _ = this;
}

/// 0x0079ef00 - remove an item from the list (entries are a
/// modelled vector of entry ids; an entry's item word is at
/// +0x00): on a match, the manager call (0x00634f80 with
/// (this, item)) runs, the entry is removed, the current item
/// (modelled state) clears when it was this item, and - when
/// the premise global flag is set and the item has a thing
/// (modelled seam) - the free call (0x004788d0 with the thing)
/// runs; then return.
pub fn und_79ef00(
    seam: Seam,
    this: &mut Obj,
    mgr: &mut Obj,
    heap: &mut Obj,
    entries: &[Obj],
    items: &mut [Obj],
    list: &mut Vec<i64>,
    current: &mut i64,
    item: i64,
    global_flag: bool,
    this_id: i64,
) {
    let mut i = 0usize;
    while i < list.len() {
        let e = list[i];
        if entries[(e - 1) as usize].word(0x00) as i64 == item {
            seam_call(seam, MGR_CALL_O2, mgr, &[this_id, item]);
            list.remove(i);
            if *current == item {
                *current = 0;
            }
            if global_flag {
                let thing = seam_call(seam, GET_THING_S, &mut items[(item - 1) as usize], &[]);
                if thing != 0 {
                    seam_call(seam, FREE_CALL_O1, heap, &[thing]);
                }
            }
            return;
        }
        i += 1;
    }
    let _ = this;
}

/// 0x0079f040 - clear all entries: for each entry (premise
/// pool), the manager call (0x00634f80 with (this, the entry's
/// key word at a premise offset)) runs; when the entries exist
/// (premise flag), the count word (premise offset) is zeroed.
pub fn und_79f040(
    seam: Seam,
    this: &mut Obj,
    mgr: &mut Obj,
    entries: &[Obj],
    key_off: usize,
    count_off: usize,
    has_entries: bool,
    this_id: i64,
) {
    for e in entries {
        let key = e.word(key_off) as i64;
        seam_call(seam, MGR_CALL_O2, mgr, &[this_id, key]);
    }
    if has_entries {
        this.set_word(count_off, 0);
    }
}

/// 0x0079f0d0 - the first entry within radius: the square is
/// the radius squared (computed for real). For each entry
/// (premise pool; its reference word at a premise offset):
/// when the check flag is clear or the entry is allowed
/// (modelled seam), take its reference's position (premise id
/// per entry); when the point's distance call (0x004c0dc0 with
/// the position; the point object is a premise) is below the
/// square, return the reference. Otherwise return 0.
pub fn und_79f0d0(
    seam: Seam,
    points: &mut [Obj],
    entries: &mut [Obj],
    point: i64,
    radius: f32,
    check: bool,
    ref_off: usize,
    pos_of: &[i64],
) -> i64 {
    let square = radius * radius;
    for (i, e) in entries.iter_mut().enumerate() {
        if !check || seam_call(seam, ALLOWED_S, e, &[]) != 0 {
            let r = e.word(ref_off) as i64;
            let pos = pos_of[i];
            let d = seam_call(seam, DIST_CALL4, &mut points[(point - 1) as usize], &[pos]);
            if f32::from_bits(d as u32) < square {
                return r;
            }
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f0d0_empty() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        assert_eq!(und_79f0d0(&mut seam, &mut [], &mut [], 1, 1.0, false, 0x00, &[]), 0);
    }
}
