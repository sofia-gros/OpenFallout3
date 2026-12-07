// WV-D3 continuation: two routines (0x0072e5f0, 0x0066dda0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const APPEARANCE_SNAPSHOT: u32 = 0x0056_0dd0;
pub const PLAYER_INNER: u32 = 0x006f_4a50;
pub const PART_NAME: u32 = 0x0058_aa70;
pub const MERGE_ROOTS: u32 = 0x0058_ff50;
pub const PLAYER_ANIM: u32 = 0x0076_cce0;
pub const FIND_OBJECT: u32 = 0x0042_4d50;
pub const OBJECT_CALL: u32 = 0x0083_8910;
pub const FACEBASE_CALL: u32 = 0x0055_6210;
pub const PART_RESET: u32 = 0x00ad_e300;
pub const PART_PROPERTY: u32 = 0x0082_6590;
pub const ROOT_REFRESH: u32 = 0x0082_68a0;
pub const ROOT_UPDATE2: u32 = 0x0082_64c0;
pub const HAIR_APPLY: u32 = 0x0058_aef0;
pub const FINISH_CALL: u32 = 0x0066_aee0;
pub const ROOT_A_S: u32 = 0xFFFF_0156;
pub const SET_FLAGS_S: u32 = 0xFFFF_0157;
pub const GET_APPEARANCE_S: u32 = 0xFFFF_0158;
pub const ROOT_B_S: u32 = 0xFFFF_0159;
pub const FIND_S: u32 = 0xFFFF_015a;
pub const REMOVE_S: u32 = 0xFFFF_015b;
pub const GET_MANAGER_S: u32 = 0xFFFF_015c;
pub const IS_TYPE_S: u32 = 0xFFFF_015d;
pub const COLOR_S: u32 = 0xFFFF_015e;
pub const GET_NAME_S: u32 = 0xFFFF_015f;
pub const NAME_MATCH_S: u32 = 0xFFFF_0160;
pub const GET_OBJECT_S: u32 = 0xFFFF_0161;
pub const HAIR_LENGTH_S: u32 = 0xFFFF_0162;

/// 0x0072e5f0 - forward a value through the linked object
/// (word at +0x40): when it exists, when its virtual at byte
/// offset 0x22c (with 0) passes, call this virtual at byte
/// offset 0x7b0 with (a, 0); otherwise call this virtual at
/// byte offset 0x338 with (a, the linked object, 0, 0, 0, 0, 1,
/// 1, 0, 0, 0, 1, 0).
pub fn und_72e5f0(seam: Seam, this: &mut Obj, links: &mut [Obj], a: i64) {
    let link = this.word(0x40) as i64;
    if link != 0 {
        if vdispatch(seam, &mut links[(link - 1) as usize], 0x22c, &[0]) != 0 {
            vdispatch(seam, this, 0x7b0, &[a, 0]);
        } else {
            vdispatch(seam, this, 0x338, &[a, link, 0, 0, 0, 0, 1, 1, 0, 0, 0, 1, 0]);
        }
    }
}

fn store_color(typed: &mut Obj, packed: u32) {
    let r = (packed & 0xff) as f32 / 255.0;
    let g = ((packed >> 8) & 0xff) as f32 / 255.0;
    let b = ((packed >> 16) & 0xff) as f32 / 255.0;
    typed.set_f32(0x84, r);
    typed.set_f32(0x88, g);
    typed.set_f32(0x8c, b);
    typed.set_f32(0x90, 1.0);
}

fn color_property(
    seam: Seam,
    heap: &mut Obj,
    nodes: &mut [Obj],
    target: &mut Obj,
    property: i64,
    packed_first: bool,
) {
    if property == 0 {
        return;
    }
    let packed = if packed_first {
        seam_call(seam, COLOR_S, target, &[]) as u32
    } else {
        0
    };
    if seam_call(seam, IS_TYPE_S, heap, &[property, 7]) != 0 {
        let p = if packed_first { packed } else { seam_call(seam, COLOR_S, target, &[]) as u32 };
        store_color(&mut nodes[(property - 1) as usize], p);
    } else if seam_call(seam, IS_TYPE_S, heap, &[property, 11]) != 0 {
        let p = if packed_first { packed } else { seam_call(seam, COLOR_S, target, &[]) as u32 };
        store_color(&mut nodes[(property - 1) as usize], p);
    }
}

/// 0x0066dda0 - refresh the player's appearance: when the
/// player's first root (modelled seam with false) is missing,
/// return false. Set the target's flags (the target is this
/// word at +0xd8; modelled seam with 0x800). On a rebuild: take
/// a snapshot through the appearance (modelled seam) call
/// (0x00560dd0 with (the player's face base word at +0x1c, a
/// snapshot slot, the player's inner call 0x006f4a50 result,
/// false)); take both roots (modelled seams); remove the two
/// named parts (names from 0x0058aa70 with the index; find and
/// remove are modelled seams) from the first root; merge
/// (0x0058ff50 with (first root, second root, snapshot,
/// false)); through the animation (0x0076cce0 with false) and
/// its manager (modelled seam), take the text word at +0x78
/// and, when present, resolve the object (0x00424d50 with (the
/// premise global id, the word)) and call it (0x00838910); call
/// the face base (0x00556210 with (player, false)); then for
/// both part indices again: find the part, reset it
/// (0x00ade300 with (part, false, false)), take its property
/// (0x00826590 with 3) and store the target colour (modelled
/// seam, read once before the type checks here) into a type-7
/// or type-11 property's colour floats at +0x84 (channels are
/// the packed bytes / 255, alpha 1.0); refresh the first root
/// (0x008268a0). Otherwise (no rebuild): walk the first root's
/// children (the count word at +0xa6 and the premise child
/// list; the root is re-taken per read, as written): a child
/// whose name (modelled seam) matches the premise hair string
/// (11 chars) or accessory string (16 chars) (modelled match
/// seam) contributes its object (modelled seam); for hair,
/// apply the hair length (0x0058aef0 with the target's length,
/// modelled seam); colour its property as above, except the
/// colour is read inside each type branch here, as written.
/// Finally update the first root (0x008264c0), run the finish
/// call (0x0066aee0) and return true.
#[allow(clippy::too_many_arguments)]
pub fn und_66dda0(
    seam: Seam,
    this: &mut Obj,
    player: &mut Obj,
    heap: &mut Obj,
    nodes: &mut [Obj],
    appearances: &mut [Obj],
    managers: &[Obj],
    children: &[i64],
    rebuild: bool,
    global_id: i64,
    hair_string: i64,
    accessory_string: i64,
) -> bool {
    if seam_call(seam, ROOT_A_S, player, &[0]) == 0 {
        return false;
    }
    let target_id = this.word(0xd8) as i64;
    seam_call(seam, SET_FLAGS_S, &mut nodes[(target_id - 1) as usize], &[0x800]);
    if rebuild {
        let face_base = player.word(0x1c) as i64;
        let appearance = seam_call(seam, GET_APPEARANCE_S, player, &[]);
        let inner = seam_call(seam, PLAYER_INNER, player, &[]);
        seam_call(seam, APPEARANCE_SNAPSHOT, &mut appearances[(appearance - 1) as usize], &[face_base, 0, inner, 0]);
        let first_root = seam_call(seam, ROOT_A_S, player, &[0]);
        let second_root = seam_call(seam, ROOT_B_S, player, &[0]);
        for index in 0..2i64 {
            let name = seam_call(seam, PART_NAME, heap, &[index]);
            let part = seam_call(seam, FIND_S, &mut nodes[(first_root - 1) as usize], &[name]);
            if part != 0 {
                seam_call(seam, REMOVE_S, &mut nodes[(first_root - 1) as usize], &[part]);
            }
        }
        seam_call(seam, MERGE_ROOTS, heap, &[first_root, second_root, 0, 0]);
        let animation = seam_call(seam, PLAYER_ANIM, player, &[0]);
        if animation != 0 {
            let manager = seam_call(seam, GET_MANAGER_S, &mut nodes[(animation - 1) as usize], &[]);
            if manager != 0 {
                let text = managers[(manager - 1) as usize].word(0x78) as i64;
                if text != 0 {
                    let object = seam_call(seam, FIND_OBJECT, heap, &[global_id, text]);
                    if object != 0 {
                        seam_call(seam, OBJECT_CALL, &mut nodes[(object - 1) as usize], &[]);
                    }
                }
            }
        }
        seam_call(seam, FACEBASE_CALL, &mut nodes[(face_base - 1) as usize], &[1, 0]);
        for index in 0..2i64 {
            let name = seam_call(seam, PART_NAME, heap, &[index]);
            let part = seam_call(seam, FIND_S, &mut nodes[(first_root - 1) as usize], &[name]);
            if part != 0 {
                seam_call(seam, PART_RESET, heap, &[part, 0, 0]);
                let property = seam_call(seam, PART_PROPERTY, &mut nodes[(part - 1) as usize], &[3]);
                let mut target_obj = nodes[(target_id - 1) as usize].clone();
                color_property(seam, heap, nodes, &mut target_obj, property, true);
            }
        }
        seam_call(seam, ROOT_REFRESH, &mut nodes[(first_root - 1) as usize], &[]);
    } else {
        let root = seam_call(seam, ROOT_A_S, player, &[0]);
        let count = nodes[(root - 1) as usize].word(0xa6) as i64;
        let mut index = 0i64;
        while index < count {
            seam_call(seam, ROOT_A_S, player, &[0]);
            let child = children[index as usize];
            index += 1;
            if child == 0 {
                continue;
            }
            let name = seam_call(seam, GET_NAME_S, &mut nodes[(child - 1) as usize], &[]);
            let hair = seam_call(seam, NAME_MATCH_S, heap, &[name, hair_string, 11]) != 0;
            let accessory = !hair && seam_call(seam, NAME_MATCH_S, heap, &[name, accessory_string, 16]) != 0;
            if hair || accessory {
                let owned = seam_call(seam, GET_OBJECT_S, &mut nodes[(child - 1) as usize], &[]);
                if owned != 0 {
                    if hair {
                        let len = seam_call(seam, HAIR_LENGTH_S, &mut nodes[(target_id - 1) as usize], &[]);
                        seam_call(seam, HAIR_APPLY, heap, &[owned, len]);
                    }
                    let property = seam_call(seam, PART_PROPERTY, &mut nodes[(owned - 1) as usize], &[3]);
                    let mut target_obj = nodes[(target_id - 1) as usize].clone();
                    color_property(seam, heap, nodes, &mut target_obj, property, false);
                }
            }
        }
    }
    let root = seam_call(seam, ROOT_A_S, player, &[0]);
    seam_call(seam, ROOT_UPDATE2, &mut nodes[(root - 1) as usize], &[0]);
    seam_call(seam, FINISH_CALL, heap, &[]);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dda0_no_root() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut player = Obj::new(None);
        let mut heap = Obj::new(None);
        let mut nodes: Vec<Obj> = Vec::new();
        let mut appearances: Vec<Obj> = Vec::new();
        let managers: Vec<Obj> = Vec::new();
        let r = und_66dda0(&mut seam, &mut this, &mut player, &mut heap, &mut nodes, &mut appearances, &managers, &[], false, 0, 0, 0);
        assert!(!r);
    }
}
