// WV-D3 continuation: one routine (0x0066ffc0).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const TILE_GET: u32 = 0x00be_cf40;
pub const TILE_SET: u32 = 0x00be_e190;
pub const GLOBAL_VALUE: u32 = 0x00be_a750;
pub const TILE_CALL3: u32 = 0x00bf_11a0;
pub const UI_CALL: u32 = 0x0061_ed70;
pub const CTRL_CTOR: u32 = 0x0066_c6d0;
pub const CTRL_ADD_SLIDER: u32 = 0x0066_c8c0;
pub const CTRL_LINK: u32 = 0x0066_c7c0;
pub const CTRL_CHAIN: u32 = 0x0066_b050;
pub const CTRL_FINAL: u32 = 0x0066_b600;
pub const NPC_SEX2: u32 = 0x0054_a930;
pub const CHOICE_OK: u32 = 0x0054_4680;
pub const BUILD_SLIDERS: u32 = 0x0066_e7b0;
pub const MENU_LAYOUT: u32 = 0x0066_b9b0;
pub const LANGUAGE: u32 = 0x0047_6910;
pub const PROMPT_SEND: u32 = 0x00c0_4d3e;
pub const CLEAR_PART: u32 = 0x00bd_00c0;
pub const FINISH_MENU: u32 = 0x0066_ce10;
pub const GLOBAL_CALL2: u32 = 0x00bf_d010;
pub const FORMAT_S: u32 = 0xFFFF_016c;
pub const SET_CALLBACK_S: u32 = 0xFFFF_016d;
pub const ADD_TEXT_S: u32 = 0xFFFF_016e;
pub const SET_DATA_S: u32 = 0xFFFF_016f;
pub const SET_MODE_S: u32 = 0xFFFF_0170;
pub const HAIR_NAME_S: u32 = 0xFFFF_0171;

const NAMES_TAIL: [i64; 16] = [
    0x00f6_41ac, 0x00f6_41b8, 0x00f6_41c4, 0x00f6_41d0,
    0x00f6_41dc, 0x00f6_3aec, 0x00f6_4224, 0x00f6_3b4c,
    0x00f6_3b28, 0x00f6_3a74, 0x00f6_3b70, 0x00f6_3b64,
    0x00f6_3b34, 0x00f6_3b58, 0x00f6_3b40, 0x00f6_3af8,
];
const LABEL_IDS: [i64; 4] = [0x00f6_417c, 0x00f6_4188, 0x00f6_4194, 0x00f6_41a0];
const LABEL_FMTS: [i64; 4] = [0x00e0_7444, 0x00e0_743c, 0x00e0_7434, 0x00e0_742c];

/// 0x0066ffc0 - initialise the character menu: when the main
/// tile's value (0x00becf40 with 0xfa7, read twice as written)
/// is 6006.0 or 102.0, set the tile (0x00bee190 with (0xfad,
/// the global value call 0x00bea750 with 1)). Run the UI call
/// (0x0061ed70 with (15, 0x40c, 0x200)) on the premise UI
/// object, and the tile calls (0x00bf11a0 with (0x1005, premise
/// id, true) and (0x1006, premise id, true)). The npc member
/// (+0xd8) is the player's base object word (+0x1c) cast to the
/// npc type (premise npc id). The header tile (word at +0x88)
/// gets its call (0x00bf11a0 with (0xfc4, premise id, true)).
/// The four labels are the plain string ids for modes 2 and 3,
/// else formatted (modelled seam with (format id, string id)).
/// The twenty names are the labels plus the fixed ids above.
/// Create the twenty controls (0x0066c6d0 with (index, name);
/// ids stored in the premise control array). Set callbacks
/// (modelled seam): control 0, 1, 5, 8, 7 with the canon's
/// callback addresses in that order. Add the two texts to
/// control 0 (premise ids with codes 21, 22). Walk the choice
/// list (premise nodes: item at +0x00, next index at +0x04):
/// for items with word +0x70 bit 0, add their text word (+0x1c,
/// or the empty premise 0) to control 1 (modelled seam, code
/// 23) and set the item's data (modelled seam). Build control
/// 2's slider (0x0066c8c0 with (label, 24, 1, 20, the
/// 0x80000001 value, the premise id)), link it (0x0066c7c0 with
/// (name 0, control 4)) and add its text (code 25). Link
/// control 3 to controls 5 and 6, and - when the npc's sex call
/// (0x0054a930) returns 0 - to control 7 with the fourth name,
/// else set control 7's mode (modelled seam with 3). Link
/// control 4 to controls 9, 19 and 8. The colour sliders on
/// control 6 use the npc's colour word (+0x1b8): the palette
/// slider (code 28) whose item's root (word at +0x00) gets the
/// colour-name call (0x00bf11a0 with (0x1009, the colour name
/// id, true)) when both exist, then the three channel sliders
/// (codes 29, 30, 31) with the colour's low, middle (after the
/// first shift) and high (after shifting by 16) bytes, as
/// written. Walk the hair list (premise nodes): for items
/// passing 0x00544680, add their name (modelled seam) to
/// control 7 (code 27) and set the data. Link control 9 to
/// controls 10..18 with names 10..18. Build the sliders
/// (0x0066e7b0 on this). The mode switch sets the header string
/// word (+0x90) and prompt (premise ids), the camera floats
/// (+0xa0, +0xa4, +0xa8, +0xac, +0xb0, +0xb4) and the word at
/// +0x120, chains controls 0-3 (0x0066b050, default mode only)
/// and runs the layout (0x0066b9b0; modes default and 3 only),
/// with the selection 0/1 by mode (default), 2 (mode 3) or 3
/// (mode 2). When the language (0x00476910) is not 1 and a
/// prompt exists, send it (0x00c04d3e with (prompt, its premise
/// length + 1)). Store the formatted footer (modelled seam)
/// into the word at +0x98. Clamp the premise global float
/// between the premise bounds into both float slots (+0xc8,
/// +0xd0). Finalise controls 0, 1, 7 (0x0066b600), clear the
/// two parts (0x00bd00c0 with false; premise offsets +0xf0 and
/// +0xfc as an argument), finish (0x0066ce10 with the
/// selection) and run the global call (0x00bfd010 with 0).
#[allow(clippy::too_many_arguments)]
pub fn und_66ffc0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    ui: &mut Obj,
    player: &Obj,
    controls: &mut [Obj],
    control_ids: &mut [i64],
    items: &mut [Obj],
    nodes: &[Obj],
    choice_head: i64,
    hair_head: i64,
    npc_id: i64,
    mode: i64,
    prompt_len: i64,
    glob_float: f32,
    glob_hi: f32,
    glob_lo: f32,
) {
    let tile = this.word(0x04) as i64;
    let v1 = seam_call(seam, TILE_GET, &mut items[(tile - 1) as usize], &[0xfa7]);
    let v2 = seam_call(seam, TILE_GET, &mut items[(tile - 1) as usize], &[0xfa7]);
    if f32::from_bits(v1 as u32) == 6006.0 || f32::from_bits(v2 as u32) == 102.0 {
        let g = seam_call(seam, GLOBAL_VALUE, heap, &[1]);
        seam_call(seam, TILE_SET, &mut items[(tile - 1) as usize], &[0xfad, g]);
    }
    seam_call(seam, UI_CALL, ui, &[15, 0x40c, 0x200]);
    seam_call(seam, TILE_CALL3, &mut items[(tile - 1) as usize], &[0x1005, 0x00df_a38c, 1]);
    seam_call(seam, TILE_CALL3, &mut items[(tile - 1) as usize], &[0x1006, 0x00df_f2d4, 1]);
    let _base = player.word(0x1c);
    this.set_word(0xd8, npc_id as u32);
    let header = this.word(0x88) as i64;
    seam_call(seam, TILE_CALL3, &mut items[(header - 1) as usize], &[0xfc4, 0x0107_6e84, 1]);
    let mut labels = [0i64; 4];
    for i in 0..4 {
        labels[i] = if mode == 2 || mode == 3 {
            LABEL_IDS[i]
        } else {
            seam_call(seam, FORMAT_S, heap, &[LABEL_FMTS[i], LABEL_IDS[i]])
        };
    }
    let mut names = [0i64; 20];
    names[..4].copy_from_slice(&labels);
    names[4..].copy_from_slice(&NAMES_TAIL);
    for i in 0..20i64 {
        let id = seam_call(seam, CTRL_CTOR, heap, &[i, names[i as usize]]);
        control_ids[i as usize] = id;
    }
    let c = |idx: usize| control_ids[idx];
    seam_call(seam, SET_CALLBACK_S, &mut controls[(c(0) - 1) as usize], &[0x0066_ae80]);
    seam_call(seam, SET_CALLBACK_S, &mut controls[(c(1) - 1) as usize], &[0x0066_adc0]);
    seam_call(seam, SET_CALLBACK_S, &mut controls[(c(5) - 1) as usize], &[0x0066_ae00]);
    seam_call(seam, SET_CALLBACK_S, &mut controls[(c(8) - 1) as usize], &[0x0066_ae40]);
    seam_call(seam, SET_CALLBACK_S, &mut controls[(c(7) - 1) as usize], &[0x0066_b0f0]);
    seam_call(seam, ADD_TEXT_S, &mut controls[(c(0) - 1) as usize], &[0x00f6_39b4, 21]);
    seam_call(seam, ADD_TEXT_S, &mut controls[(c(0) - 1) as usize], &[0x00f6_39c0, 22]);
    let mut node = choice_head;
    while node != 0 {
        let item = nodes[(node - 1) as usize].word(0x00) as i64;
        let next = nodes[(node - 1) as usize].word(0x04) as i64;
        if item == 0 {
            break;
        }
        if items[(item - 1) as usize].word(0x70) & 1 != 0 {
            let text = items[(item - 1) as usize].word(0x1c) as i64;
            let added = seam_call(seam, ADD_TEXT_S, &mut controls[(c(1) - 1) as usize], &[text, 23]);
            if added != 0 {
                seam_call(seam, SET_DATA_S, &mut items[(added - 1) as usize], &[item]);
            }
        }
        node = next;
    }
    seam_call(seam, CTRL_ADD_SLIDER, &mut controls[(c(2) - 1) as usize], &[0x00f6_41e8, 24, 1, 20, -2147483647i64, 0x00db_ea4c]);
    seam_call(seam, CTRL_LINK, &mut controls[(c(2) - 1) as usize], &[names[4], c(4)]);
    seam_call(seam, ADD_TEXT_S, &mut controls[(c(2) - 1) as usize], &[0x00f6_41f4, 25]);
    seam_call(seam, CTRL_LINK, &mut controls[(c(3) - 1) as usize], &[names[5], c(5)]);
    seam_call(seam, CTRL_LINK, &mut controls[(c(3) - 1) as usize], &[names[6], c(6)]);
    if seam_call(seam, NPC_SEX2, &mut items[(npc_id - 1) as usize], &[]) == 0 {
        seam_call(seam, CTRL_LINK, &mut controls[(c(3) - 1) as usize], &[names[7], c(7)]);
    } else {
        seam_call(seam, SET_MODE_S, &mut controls[(c(7) - 1) as usize], &[3]);
    }
    seam_call(seam, CTRL_LINK, &mut controls[(c(4) - 1) as usize], &[names[9], c(9)]);
    seam_call(seam, CTRL_LINK, &mut controls[(c(4) - 1) as usize], &[names[19], c(19)]);
    seam_call(seam, CTRL_LINK, &mut controls[(c(4) - 1) as usize], &[names[8], c(8)]);
    let mut color = items[(npc_id - 1) as usize].word(0x1b8);
    let color_item = seam_call(seam, CTRL_ADD_SLIDER, &mut controls[(c(6) - 1) as usize], &[0x00f6_41e8, 28, 0, 15, -2147483647i64, 0x00db_ea4c]);
    if color_item != 0 {
        let root = items[(color_item - 1) as usize].word(0x00) as i64;
        if root != 0 {
            seam_call(seam, TILE_CALL3, &mut items[(root - 1) as usize], &[0x1009, 0x00f6_4170, 1]);
        }
    }
    seam_call(seam, CTRL_ADD_SLIDER, &mut controls[(c(6) - 1) as usize], &[0x00f6_4200, 29, 0, 255, (color & 0xff) as i64, 0x00e0_7428]);
    seam_call(seam, CTRL_ADD_SLIDER, &mut controls[(c(6) - 1) as usize], &[0x00f6_420c, 30, 0, 255, ((color >> 8) & 0xff) as i64, 0x00e0_7428]);
    color >>= 16;
    seam_call(seam, CTRL_ADD_SLIDER, &mut controls[(c(6) - 1) as usize], &[0x00f6_4218, 31, 0, 255, (color & 0xff) as i64, 0x00e0_7428]);
    let mut node = hair_head;
    while node != 0 {
        let item = nodes[(node - 1) as usize].word(0x00) as i64;
        let next = nodes[(node - 1) as usize].word(0x04) as i64;
        if item == 0 {
            break;
        }
        if seam_call(seam, CHOICE_OK, &mut items[(item - 1) as usize], &[]) != 0 {
            let text = seam_call(seam, HAIR_NAME_S, &mut items[(item - 1) as usize], &[]);
            let added = seam_call(seam, ADD_TEXT_S, &mut controls[(c(7) - 1) as usize], &[text, 27]);
            if added != 0 {
                seam_call(seam, SET_DATA_S, &mut items[(added - 1) as usize], &[item]);
            }
        }
        node = next;
    }
    for j in 10..19usize {
        seam_call(seam, CTRL_LINK, &mut controls[(c(9) - 1) as usize], &[names[j], c(j)]);
    }
    seam_call(seam, BUILD_SLIDERS, this, &[]);
    let (header_id, prompt, selection) = match mode {
        3 => {
            this.set_f32(0xa0, -5.2);
            this.set_f32(0xa4, 55.0);
            this.set_word(0x120, 2);
            this.set_f32(0xa8, -0.84);
            this.set_f32(0xac, -12.4);
            this.set_f32(0xb0, 135.0);
            this.set_f32(0xb4, -0.77);
            seam_call(seam, MENU_LAYOUT, this, &[]);
            (0x00e0_73c8i64, 0x00f6_4194i64, 2i64)
        }
        2 => {
            this.set_f32(0xa0, -7.4);
            this.set_f32(0xa4, 80.0);
            this.set_word(0x120, 3);
            this.set_f32(0xa8, -0.84);
            this.set_f32(0xac, -12.4);
            this.set_f32(0xb0, 135.0);
            this.set_f32(0xb4, -0.8);
            (0x00e0_739ci64, 0x00f6_41a0i64, 3i64)
        }
        _ => {
            seam_call(seam, CTRL_CHAIN, &mut controls[(c(0) - 1) as usize], &[c(1)]);
            seam_call(seam, CTRL_CHAIN, &mut controls[(c(1) - 1) as usize], &[c(2)]);
            seam_call(seam, CTRL_CHAIN, &mut controls[(c(2) - 1) as usize], &[c(3)]);
            this.set_f32(0xa0, -4.7);
            this.set_f32(0xa4, 55.0);
            this.set_f32(0xa8, -0.84);
            this.set_word(0x120, 3);
            this.set_f32(0xac, -11.4);
            this.set_f32(0xb0, 135.0);
            this.set_f32(0xb4, -0.8);
            let sel = if mode == 1 { 1 } else { 0 };
            seam_call(seam, MENU_LAYOUT, this, &[]);
            (0x00e0_7404i64, 0x00f6_4260i64, sel)
        }
    };
    this.set_word(0x90, header_id as u32);
    let language = seam_call(seam, LANGUAGE, heap, &[]);
    if language != 1 && prompt != 0 {
        seam_call(seam, PROMPT_SEND, heap, &[prompt, prompt_len + 1]);
    }
    let footer = seam_call(seam, FORMAT_S, heap, &[0x00e0_6fe8, 0x00f6_4254, prompt]);
    this.set_word(0x98, footer as u32);
    let high = if glob_float > glob_hi { 1.0 } else { glob_float };
    let amount = if high < glob_lo { 0.0 } else { high };
    this.set_f32(0xc8, amount);
    this.set_f32(0xd0, amount);
    seam_call(seam, CTRL_FINAL, &mut controls[(c(0) - 1) as usize], &[]);
    seam_call(seam, CTRL_FINAL, &mut controls[(c(1) - 1) as usize], &[]);
    seam_call(seam, CTRL_FINAL, &mut controls[(c(7) - 1) as usize], &[]);
    seam_call(seam, CLEAR_PART, this, &[0xf0, 0]);
    seam_call(seam, CLEAR_PART, this, &[0xfc, 0]);
    seam_call(seam, FINISH_MENU, heap, &[selection]);
    seam_call(seam, GLOBAL_CALL2, heap, &[0]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables() {
        assert_eq!(NAMES_TAIL.len(), 16);
        assert_eq!(LABEL_IDS[0], 0x00f6_417c);
    }
}
