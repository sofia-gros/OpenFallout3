// WV-D3 bundle A continued: the two message-menu builders
// (0x00668xxx-0x00669xxx). String contents are model data: premise
// string ids are resolved by the caller's `strings` table, and the
// accumulated button/hotkey text is kept as real Rust strings so the
// find/erase/compare traces match the canon std::string operations.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT};

pub const HEAP_ALLOC: u32 = 0x0086_b930;
/// Name id lookup (returns an id whose string is the name).
pub const NAME_ID: u32 = 0x00be_a9e0;
/// Tile string/float setters and getters.
pub const TILE_SET_STR: u32 = 0x00bf_11a0;
pub const TILE_SET_FLOAT: u32 = 0x00be_e190;
pub const TILE_GET_FLOAT: u32 = 0x00be_cf40;
pub const TILE_GET_STR: u32 = 0x00be_cf60;
/// Tile child lookup by name.
pub const TILE_CHILD: u32 = 0x00be_abd0;
/// Font measure (fills the scratch with x at +0x00 and z at +0x08).
pub const FONT_MEASURE: u32 = 0x00bf_4890;
/// Button tile creation in the list.
pub const LIST_CREATE_TILE: u32 = 0x0063_e040;
/// Button list finalise.
pub const LIST_FINALISE: u32 = 0x0063_df40;
/// snprintf-style buffer fill.
pub const STR_FORMAT: u32 = 0x00c0_07fc;
/// Reference kind / extra / state queries.
pub const REF_KIND: u32 = 0x004e_f470;
pub const REF_EXTRA: u32 = 0x004e_75f0;
pub const REF_STATE_A: u32 = 0x004f_3b80;
pub const REF_STATE_B: u32 = 0x004f_3990;
pub const REF_OPEN_STATE: u32 = 0x0044_df30;
pub const REF_CHECK: u32 = 0x004b_7ce0;
/// Array next-slot for the record/entry arrays.
pub const ARRAY_NEXT_SLOT: u32 = 0x005e_5350;
/// Menu show calls.
pub const MENU_SHOW_A: u32 = 0x0061_d5a0;
pub const MENU_SHOW_B: u32 = 0x0066_9700;
/// Result callback address stored into the entry.
pub const RESULT_CALLBACK: i64 = 0x0066_8440;

/// Premise string ids for 0x00669d30's constant strings.
pub struct LabelConsts {
    pub msg_default: i64,
    pub kind1_a: i64,
    pub kind1_b: i64,
    pub kind2: i64,
    pub kind8_special: i64,
    pub kind8_open: i64,
    pub kind0: i64,
    pub sep: char,
}

/// Accumulated text of a message entry (model strings).
#[derive(Default)]
pub struct EntryText {
    pub hotkeys: String,
    pub buttons: String,
}

/// The shared ampersand handling of 0x00669d30: when the buffer is
/// non-empty, find '&': when present, append the following single
/// character to the hotkeys and erase the '&'; when the result is
/// not exactly one space, append it and then ';' to the buttons
/// text.
fn process_button_text(buffer: &str, text: &mut EntryText) {
    if buffer.is_empty() {
        return;
    }
    let mut s = buffer.to_string();
    if let Some(pos) = s.find('&') {
        let hot: String = s.chars().nth(pos + 1).into_iter().collect();
        text.hotkeys.push_str(&hot);
        s.remove(pos);
    }
    if s != " " {
        text.buttons.push_str(&s);
        text.buttons.push(';');
    }
}

/// 0x00669d30 - build a message menu entry from an item list:
/// allocate and construct the entry (its title, first-result byte,
/// callback and warning context start cleared; then the callback is
/// set to 0x00668440, the icon string cleared, the hotkeys set to the
/// empty string and the message text to the premise default string).
/// Walk the item nodes (while the node exists and has a next or an
/// item): format the item's name into the buffer (0x00c007fc); when
/// the item's type (virtual at byte offset 0x04) is 4 and it has a
/// name, allocate a button record with (name, data-present, ref) and
/// add it to the record array, then process the buffer text. Then
/// choose the action label by the reference kind (0x004ef470), its
/// extra list (0x004e75f0) and base form type byte: kind 1 needs
/// state A (0x004f3b80) else the default label, choosing between two
/// strings by type 42; kind 2 needs type 42 or 43 else default;
/// kind 8 needs type 28 else default, then either the special string
/// (extra flags bit 0 set, state B (0x004f3990 with the player and 1)
/// clear and the check 0x004b7ce0 clear) or the open string / label 8
/// by the open state (0x0044df30 twice: 1 or 2 means open); other
/// kinds below 20 use their label; kind 0 uses its own string. The
/// labels come from the premise settings table (index = kind).
/// For kind >= 20 no label is formatted: the buffer still holds the
/// last item name from the node loop, and that text is processed and
/// used as the final record's text.
/// Process the label buffer the same way. Append a final record with
/// (buffer text, no data, ref) and the entry itself to the two
/// arrays. When neither menu global exists, show the menu (count
/// above 1: 0x0061d5a0 with (7, 0, 0, 0, 1); else 0x00669700).
/// Returns true.
#[allow(clippy::too_many_arguments)]
pub fn und_669d30(
    seam: Seam,
    host: &mut Obj,
    nodes: &[Obj],
    items: &mut [Obj],
    entry: &mut Obj,
    record: &mut Obj,
    refr: &mut Obj,
    base: &Obj,
    extra: &Obj,
    records: &mut Vec<[i64; 3]>,
    entries: &mut Vec<i64>,
    text: &mut EntryText,
    strings: &dyn Fn(i64) -> String,
    consts: &LabelConsts,
    labels: &dyn Fn(i64) -> i64,
    player_id: i64,
    menu_globals: [bool; 2],
    menu_count: i64,
) -> bool {
    let entry_id = seam_call(seam, HEAP_ALLOC, host, &[0x30]);
    seam_call(seam, SEAM_CONSTRUCT, entry, &[]);
    entry.set_word(0x08, 0);
    entry.set_byte(0x1c, 0);
    entry.set_word(0x28, 0);
    entry.set_word(0x2c, 0);
    entry.set_word(0x28, RESULT_CALLBACK as u32);
    entry.set_byte(0x1c, 0);
    entry.set_word(0x2c, 0);
    // icon string clear and hotkey assign are string-model no-ops on
    // the word model; the message text takes the default string id
    entry.set_word(0x0c, consts.msg_default as u32);
    // The canon reuses one 260-byte buffer: the node loop formats each
    // item name into it, and the label selection below overwrites it
    // only on the paths that format a label.
    let mut buffer = String::new();
    let mut buffer_id: i64 = 0;
    let mut idx = if nodes.is_empty() { 0 } else { 1 };
    while idx != 0 {
        let node = &nodes[(idx - 1) as usize];
        let item_id = node.word(0x00) as i64;
        let next = node.word(0x04) as i64;
        if next == 0 && item_id == 0 {
            break;
        }
        if item_id != 0 {
            let item = &mut items[(item_id - 1) as usize];
            let name_id = item.word(0x08) as i64;
            seam_call(seam, STR_FORMAT, host, &[name_id, 260]);
            buffer = strings(name_id);
            buffer_id = name_id;
            let ty = vdispatch(seam, item, 0x04, &[]);
            if ty == 4 && name_id != 0 {
                let rec_id = seam_call(seam, HEAP_ALLOC, host, &[12]);
                seam_call(seam, SEAM_CONSTRUCT, record, &[]);
                record.set_word(0x00, name_id as u32);
                record.set_word(0x04, 1);
                records.push([name_id, 1, rec_id]);
                process_button_text(&buffer, text);
            }
        }
        idx = next;
    }
    let kind = seam_call(seam, REF_KIND, refr, &[]);
    let extra_id = seam_call(seam, REF_EXTRA, refr, &[]);
    let form_type = base.byte(0x04) as i64;
    let label_id: i64;
    if kind == 1 {
        let ok = seam_call(seam, REF_STATE_A, refr, &[]);
        if ok == 0 {
            label_id = labels(kind);
        } else {
            label_id = if form_type == 42 { consts.kind1_a } else { consts.kind1_b };
        }
        seam_call(seam, STR_FORMAT, host, &[label_id, 260]);
    } else if kind == 2 {
        if form_type != 42 && form_type != 43 {
            label_id = labels(kind);
        } else {
            label_id = consts.kind2;
        }
        seam_call(seam, STR_FORMAT, host, &[label_id, 260]);
    } else if kind == 8 {
        if form_type != 28 {
            label_id = labels(kind);
            seam_call(seam, STR_FORMAT, host, &[label_id, 260]);
        } else {
            let s1 = seam_call(seam, REF_OPEN_STATE, refr, &[]);
            let open = if s1 == 1 {
                true
            } else {
                let s2 = seam_call(seam, REF_OPEN_STATE, refr, &[]);
                s2 == 2
            };
            let special = extra_id != 0
                && (extra.byte(0x08) & 1) != 0
                && seam_call(seam, REF_STATE_B, refr, &[player_id, 1]) == 0
                && seam_call(seam, REF_CHECK, refr, &[player_id, 0, 1]) == 0;
            label_id = if special {
                consts.kind8_special
            } else if open {
                consts.kind8_open
            } else {
                labels(8)
            };
            seam_call(seam, STR_FORMAT, host, &[label_id, 260]);
        }
    } else if kind != 0 {
        if kind < 20 {
            label_id = labels(kind);
            seam_call(seam, STR_FORMAT, host, &[label_id, 260]);
        } else {
            label_id = 0;
        }
    } else {
        label_id = consts.kind0;
        seam_call(seam, STR_FORMAT, host, &[label_id, 260]);
    }
    // For kind >= 20 the canon formats no label: the buffer still
    // holds the last item name from the node loop, and that text is
    // processed and becomes the final record's text unconditionally.
    if kind < 20 {
        buffer = strings(label_id);
        buffer_id = label_id;
    }
    process_button_text(&buffer, text);
    let rec_id = seam_call(seam, HEAP_ALLOC, host, &[12]);
    seam_call(seam, SEAM_CONSTRUCT, record, &[]);
    record.set_word(0x00, buffer_id as u32);
    record.set_word(0x04, 0);
    records.push([buffer_id, 0, rec_id]);
    seam_call(seam, ARRAY_NEXT_SLOT, host, &[]);
    entries.push(entry_id);
    seam_call(seam, ARRAY_NEXT_SLOT, host, &[]);
    if !menu_globals[0] && !menu_globals[1] {
        if menu_count > 1 {
            seam_call(seam, MENU_SHOW_A, host, &[7, 0, 0, 0, 1]);
        } else {
            seam_call(seam, MENU_SHOW_B, host, &[]);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_text_ampersand() {
        let mut t = EntryText::default();
        process_button_text("&Open", &mut t);
        assert_eq!(t.hotkeys, "O");
        assert_eq!(t.buttons, "Open;");
        let mut t2 = EntryText::default();
        process_button_text(" ", &mut t2);
        assert_eq!(t2.buttons, "");
    }
}
