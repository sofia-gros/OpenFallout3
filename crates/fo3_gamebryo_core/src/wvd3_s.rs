// WV-D3 bundle A continued: the message-box layout routine
// (0x00668e80). Premise string ids are resolved through the caller's
// string table; the buttons string is modelled as a real Rust string
// so the find/substring trace matches.

use crate::wvd_model::{seam_call, Obj, Seam};

pub const NAME_ID: u32 = 0x00be_a9e0;
pub const TILE_SET_STR: u32 = 0x00bf_11a0;
pub const TILE_SET_FLOAT: u32 = 0x00be_e190;
pub const TILE_GET_FLOAT: u32 = 0x00be_cf40;
pub const TILE_GET_STRID: u32 = 0x00be_cf60;
pub const TILE_CHILD: u32 = 0x00be_abd0;
pub const FONT_MEASURE: u32 = 0x00bf_4890;
pub const LIST_CREATE_TILE: u32 = 0x0063_e040;
pub const LIST_FINALISE: u32 = 0x0063_df40;
/// Button list clear: a virtual call (vtable byte offset 0x1c) on the
/// owner's embedded button list, modelled as a named seam.
pub const LIST_CLEAR: u32 = 0xFFFF_0301;

/// Record fields (premise layout from the canon asserts): title
/// string at +0x00, icon string id at +0x08, text string at +0x0c,
/// buttons string at +0x14, button base byte at +0x1c, type word at
/// +0x2c. Text strings carry (data id at +0x00, length u16 at +0x04)
/// in this model; a length of 0xffff means strlen of the resolved
/// string.
#[allow(clippy::too_many_arguments)]
pub fn und_668e80(
    seam: Seam,
    owner: &mut Obj,
    tiles: &mut [Obj],
    record: &Obj,
    font: &mut Obj,
    scratch: &mut Obj,
    globals: &mut Obj,
    strings: &dyn Fn(i64) -> String,
    str_ids: &dyn Fn(&str) -> i64,
    consts: &[i64; 7],
) {
    // consts layout: [0] = horizontal-buffer trait name id, [1] = button
    // text child name id, [2] = the 0xfaa trait value (a float, 6.0 in
    // the binary), [3] = minimum-width trait name id, [4] = button
    // separator string id, [5] = icon measure size constant,
    // [6] = maximum-width trait name id. [2] and [6] are distinct
    // canon objects (a float constant vs a name string) and must not
    // share a slot.
    // globals: word0 = current index, word1 = record count limit,
    // word2 = the message-type flag written at the end
    if globals.word(0x00) >= globals.word(0x04) {
        return;
    }
    if record.word(0x00) == 0 && record.word(0x0c) == 0 && record.word(0x14) == 0 {
        // record pointer itself is modelled by presence of any field;
        // a fully-zero record models the null record
        return;
    }
    let text_of = |off: usize| -> (i64, usize) {
        let id = record.word(off) as i64;
        let len = record.u16_at(off + 4) as usize;
        (id, len)
    };
    let resolved_len = |off: usize| -> usize {
        let (id, len) = text_of(off);
        if len == 0xffff {
            strings(id).len()
        } else {
            len
        }
    };
    let mut icon_extent = 0.0f32;
    let mut text_extent = 0.0f32;
    let root = owner.word(0x04);
    let _ = root;
    let hor_key = seam_call(seam, NAME_ID, owner, &[consts[0]]);
    let hor_buf = {
        let t = &mut tiles[0];
        f32::from_bits(seam_call(seam, TILE_GET_FLOAT, t, &[hor_key]) as u32)
    };
    let (text_id, _) = text_of(0x0c);
    seam_call(seam, TILE_SET_STR, &mut tiles[3], &[0xfc4, text_id, 1]);
    let icon_id = record.word(0x08) as i64;
    if icon_id != 0 {
        seam_call(seam, TILE_SET_STR, &mut tiles[1], &[0xfc4, icon_id, 1]);
        seam_call(seam, TILE_SET_FLOAT, &mut tiles[1], &[0xfa3, 1, 1]);
        let _ = font;
        seam_call(seam, FONT_MEASURE, scratch, &[icon_id, 6, consts[5], 0]);
        icon_extent = scratch.f32_at(0x00) + 100.0;
    } else {
        seam_call(seam, TILE_SET_FLOAT, &mut tiles[1], &[0xfa3, 0, 1]);
    }
    // buttons
    let mut max_width = 0i64;
    let mut list_height = 0.0f32;
    // The canon clears the button list before the button loop.
    seam_call(seam, LIST_CLEAR, owner, &[]);
    let (buttons_id, _) = text_of(0x14);
    if buttons_id != 0 {
        let buttons = strings(buttons_id);
        let sep = strings(consts[4]);
        let blen = buttons.len() as i64;
        let mut pos = 0i64;
        let mut index = 0i64;
        while pos < blen - 1 {
            let find = buttons[pos as usize..].find(&sep).map(|p| (pos as usize + p) as i64).unwrap_or(-1);
            let part_len = find - pos;
            let part = if find >= 0 {
                buttons[pos as usize..find as usize].to_string()
            } else {
                String::new()
            };
            if !part.is_empty() {
                let part_id = str_ids(&part);
                let base = record.byte(0x1c) as i64 + index;
                let item = seam_call(seam, LIST_CREATE_TILE, owner, &[base, part_id, 0, 0]);
                let (text_tile, h) = {
                    let item_tile = &mut tiles[(item - 1) as usize];
                    let text_tile = seam_call(seam, TILE_CHILD, item_tile, &[consts[1]]);
                    seam_call(seam, TILE_SET_FLOAT, item_tile, &[0xfaa, consts[2], 1]);
                    let h = seam_call(seam, TILE_GET_FLOAT, item_tile, &[0xfb0]);
                    (text_tile, h)
                };
                if text_tile != 0 {
                    let tt = &mut tiles[(text_tile - 1) as usize];
                    let s = seam_call(seam, TILE_GET_STRID, tt, &[0xfc4]);
                    let f = seam_call(seam, TILE_GET_FLOAT, tt, &[0xfba]);
                    seam_call(seam, FONT_MEASURE, scratch, &[s, 2, f, 0]);
                    let w = scratch.f32_at(0x00) as i64;
                    if w > max_width {
                        max_width = w;
                    }
                }
                list_height += f32::from_bits(h as u32);
            }
            let find2 = buttons[pos as usize..].find(&sep).map(|p| (pos as usize + p) as i64).unwrap_or(-1);
            pos = find2;
            if pos < blen - 1 {
                pos += 1;
            }
            index += 1;
        }
    }
    if resolved_len(0x00) > 0 {
        let (title_id, _) = text_of(0x00);
        seam_call(seam, TILE_SET_STR, &mut tiles[2], &[0xfcc, title_id, 1]);
        seam_call(seam, TILE_SET_FLOAT, &mut tiles[2], &[0xfa3, 1, 1]);
        text_extent += 120.0;
    } else {
        seam_call(seam, TILE_SET_FLOAT, &mut tiles[2], &[0xfa3, 0, 1]);
    }
    let mut buttons_width = max_width as f32 + 80.0;
    seam_call(seam, TILE_SET_FLOAT, &mut tiles[4], &[0xfb0, list_height.to_bits() as i64, 0]);
    seam_call(seam, TILE_SET_FLOAT, &mut tiles[4], &[0xfb1, buttons_width.to_bits() as i64, 0]);
    seam_call(seam, LIST_FINALISE, owner, &[]);
    buttons_width = hor_buf * 2.0 + buttons_width;
    let fba = seam_call(seam, TILE_GET_FLOAT, &mut tiles[3], &[0xfba]);
    seam_call(seam, FONT_MEASURE, scratch, &[text_id, 2, fba, 0]);
    let size_x = scratch.f32_at(0x00);
    let size_z = scratch.f32_at(0x08);
    text_extent = hor_buf * 2.0 + size_x + text_extent;
    let fb7 = if size_z > 1.0 { 1 } else { 2 };
    seam_call(seam, TILE_SET_FLOAT, &mut tiles[1], &[0xfb7, fb7, 1]);
    seam_call(seam, TILE_SET_FLOAT, &mut tiles[3], &[0xfb7, fb7, 1]);
    let mut width = icon_extent.max(text_extent);
    width = width.max(buttons_width);
    let max_key = seam_call(seam, NAME_ID, owner, &[consts[6]]);
    let max_w = f32::from_bits(seam_call(seam, TILE_GET_FLOAT, &mut tiles[0], &[max_key]) as u32);
    width = width.min(max_w);
    let min_key = seam_call(seam, NAME_ID, owner, &[consts[3]]);
    let min_w = f32::from_bits(seam_call(seam, TILE_GET_FLOAT, &mut tiles[0], &[min_key]) as u32);
    width = width.max(min_w);
    seam_call(seam, TILE_SET_FLOAT, &mut tiles[0], &[0xfb1, width.to_bits() as i64, 1]);
    globals.set_word(0x08, (record.word(0x2c) == 0x17) as u32);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn early_outs() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut owner = Obj::new(None);
        let mut tiles = vec![Obj::new(None); 5];
        let record = Obj::new(None);
        let (mut font, mut scratch, mut globals) = (Obj::new(None), Obj::new(None), Obj::new(None));
        globals.set_word(0x00, 5);
        globals.set_word(0x04, 5);
        let strings = |_: i64| String::new();
        let ids = |_: &str| 0i64;
        und_668e80(
            &mut seam,
            &mut owner,
            &mut tiles,
            &record,
            &mut font,
            &mut scratch,
            &mut globals,
            &strings,
            &ids,
            &[0; 7],
        );
        assert_eq!(globals.word(0x08), 0);
    }

    #[test]
    fn clear_called_and_max_name_uses_own_slot() {
        use std::cell::RefCell;
        let calls: RefCell<Vec<(u32, Vec<i64>)>> = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 {
            calls.borrow_mut().push((c, a.to_vec()));
            0
        };
        let mut owner = Obj::new(None);
        let mut tiles = vec![Obj::new(None); 5];
        let mut record = Obj::new(None);
        record.set_word(0x0c, 1);
        let (mut font, mut scratch, mut globals) = (Obj::new(None), Obj::new(None), Obj::new(None));
        globals.set_word(0x00, 0);
        globals.set_word(0x04, 1);
        let strings = |_: i64| String::new();
        let ids = |_: &str| 0i64;
        und_668e80(
            &mut seam,
            &mut owner,
            &mut tiles,
            &record,
            &mut font,
            &mut scratch,
            &mut globals,
            &strings,
            &ids,
            &[10, 11, 666, 12, 13, 14, 777],
        );
        let calls = calls.borrow();
        assert_eq!(calls.iter().filter(|(c, _)| *c == LIST_CLEAR).count(), 1);
        let name_args: Vec<i64> = calls
            .iter()
            .filter(|(c, _)| *c == NAME_ID)
            .map(|(_, a)| a[0])
            .collect();
        assert_eq!(name_args, vec![10, 777, 12]);
    }
}
