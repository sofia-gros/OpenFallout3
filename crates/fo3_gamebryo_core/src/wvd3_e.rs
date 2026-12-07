// WV-D3 bundle A continued: race/skill/topic rows (0x0056xxxx).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT};

pub const HEAP_ALLOC: u32 = 0x0086_b930;
pub const HEAP_FREE: u32 = 0x0086_ba60;
/// String assign from a C string.
pub const STRING_ASSIGN: u32 = 0x0058_c5b0;
/// Get the global model map.
pub const GET_MODEL_MAP: u32 = 0x0058_a820;
/// Register a model path in the map.
pub const MAP_REGISTER: u32 = 0x0058_bc80;
/// Skill list initialisation.
pub const SKILL_LIST_INIT: u32 = 0x006c_8220;
/// Topic info reset call.
pub const INFO_RESET: u32 = 0x0056_5da0;
/// Base form cleanup at the end of the quest destructor.
pub const BASE_CLEANUP: u32 = 0x00c2_4b70;
/// Text set from a string address.
pub const TEXT_SET: u32 = 0x0040_19c0;
/// Named seams: the race-form cast, and the topic-info destroy.
pub const SEAM_CAST_RACE_FORM: u32 = 0xFFFF_0050;
pub const SEAM_INFO_DESTROY: u32 = 0xFFFF_0051;
/// Premise address of the default text string for 0x005663d0.
pub const DEFAULT_TEXT_ADDR: i64 = 0x00db_3438;

/// 0x00560c20 - register a race's model paths: for each of the eight
/// slots, take the male model (models[2i]) and, when its Path virtual
/// (byte offset 0x14) returns a non-empty string (the seam returns 0
/// for an empty path), build "Meshes\\" + path (modelled by passing
/// the path handle to the string-assign seam), assign it to the local
/// string and register the string's data in the global map
/// (0x0058a820 then 0x0058bc80). Then the female model (models[2i+1]):
/// when its path is non-empty and its Compare virtual (byte offset
/// 0x0c) against the male model returns true, do the same. The string
/// destructor (freeing its data) runs at scope exit, after the loop.
pub fn und_560c20(seam: Seam, race: &mut Obj, models: &mut [Obj], map: &mut Obj, filename: &mut Obj) {
    for i in 0..8usize {
        let male = 2 * i;
        let female = 2 * i + 1;
        let mp = vdispatch(seam, &mut models[male], 0x14, &[]);
        if mp != 0 {
            seam_call(seam, STRING_ASSIGN, filename, &[mp]);
            seam_call(seam, GET_MODEL_MAP, race, &[]);
            seam_call(seam, MAP_REGISTER, map, &[mp]);
        }
        let fp = vdispatch(seam, &mut models[female], 0x14, &[]);
        if fp != 0 {
            let cmp = vdispatch(seam, &mut models[female], 0x0c, &[male as i64]);
            if cmp != 0 {
                seam_call(seam, STRING_ASSIGN, filename, &[fp]);
                seam_call(seam, GET_MODEL_MAP, race, &[]);
                seam_call(seam, MAP_REGISTER, map, &[fp]);
            }
        }
    }
    // local string destruction: free its data when non-null
    if filename.word(0x00) != 0 {
        seam_call(seam, HEAP_FREE, filename, &[filename.word(0x00) as i64]);
    }
}

/// 0x00562a90 - when the form casts to the race-form type (named
/// seam), return its race word (at cast object +0x04); otherwise 0.
pub fn und_562a90(seam: Seam, form: &mut Obj, cast: &Obj) -> i64 {
    let hit = seam_call(seam, SEAM_CAST_RACE_FORM, form, &[]);
    if hit != 0 {
        cast.word(0x04) as i64
    } else {
        0
    }
}

/// 0x00563ac0 - skill initialisation: store -1 at +0x2c, 0 at +0x34,
/// 5 at +0x30, 1.0 at +0x38 and +0x3c; run the entry virtual at byte
/// offset 0x00 on each of the four entries (at +0x40, modelled as
/// separate blocks); dispatch this at byte offset 0x50 with 0; then
/// initialise the skill list (member at +0x10) through 0x006c8220.
pub fn und_563ac0(seam: Seam, skill: &mut Obj, entries: &mut [Obj], list: &mut Obj) {
    skill.set_word(0x2c, (-1i32) as u32);
    skill.set_word(0x34, 0);
    skill.set_word(0x30, 5);
    skill.set_f32(0x38, 1.0);
    skill.set_f32(0x3c, 1.0);
    for e in entries.iter_mut() {
        vdispatch(seam, e, 0x00, &[]);
    }
    vdispatch(seam, skill, 0x50, &[0]);
    seam_call(seam, SKILL_LIST_INIT, list, &[]);
}

/// 0x00563b30 - skill constructor: after the base constructions
/// (premise), store the type byte 15 at +0x04 and run the skill
/// initialisation (the 0x00563ac0 body).
pub fn und_563b30(seam: Seam, skill: &mut Obj, entries: &mut [Obj], list: &mut Obj) {
    skill.set_byte(0x04, 15);
    und_563ac0(seam, skill, entries, list);
}

/// 0x00565570 - quest destructor: walk the quest-info list (nodes in
/// this module's list model; the head is the owner's list member):
/// while the list is non-empty, take the head quest; for each index
/// below its info array's size (at quest +0x10; elements are words of
/// the array block starting at +0x00), when the element is non-null,
/// clear it through the array's set-at semantics, reset the info
/// (0x00565da0 with 0xffff) and destroy it (named seam, argument
/// true). Then free the quest and remove the list head. After the
/// loop, run the base cleanup 0x00c24b70. Set-at semantics: writing
/// index i beyond size grows size to i+1 and counts a non-null
/// element; inside size, the non-null count adjusts by the old and
/// new values; the count lives at quest +0x14.
pub fn und_565570(
    seam: Seam,
    owner: &mut Obj,
    nodes: &mut Vec<Obj>,
    quests: &mut [Obj],
    arrays: &mut [Obj],
    infos: &mut [Obj],
) {
    while !nodes.is_empty() {
        let qid = nodes[0].word(0x00) as usize;
        let quest = &quests[qid - 1];
        let arr_id = quest.word(0x04) as usize;
        let count = quests[qid - 1].word(0x10);
        for i in 0..count as usize {
            let info = arrays[arr_id - 1].word(i * 4);
            if info != 0 {
                // SetAt(i, 0) with the template semantics
                let size = quests[qid - 1].word(0x10);
                if (i as u32) < size {
                    let esize = quests[qid - 1].word(0x14);
                    quests[qid - 1].set_word(0x14, esize - 1);
                }
                arrays[arr_id - 1].set_word(i * 4, 0);
                seam_call(seam, INFO_RESET, &mut infos[(info - 1) as usize], &[0xffff]);
                seam_call(seam, SEAM_INFO_DESTROY, &mut infos[(info - 1) as usize], &[1]);
            }
        }
        seam_call(seam, HEAP_FREE, owner, &[qid as i64]);
        nodes.remove(0);
    }
    seam_call(seam, BASE_CLEANUP, owner, &[]);
}

/// 0x00565d30 - topic reset: clear the byte at +0x22 and dispatch the
/// virtual at byte offset 0x4c (slot 19) with 0x80000000.
pub fn und_565d30(seam: Seam, topic: &mut Obj) {
    topic.set_byte(0x22, 0);
    vdispatch(seam, topic, 0x4c, &[0x8000_0000u32 as i64]);
}

/// 0x005663d0 - quest-like constructor (member constructions are
/// premises): clear the four flag bytes at +0x23; store 0 at +0x4c,
/// byte 0 at +0x22, unsigned short 0xffff at +0x20, type byte 0x46 at
/// +0x04, 0 at +0x38, 0 at +0x48; set the text (member at +0x28) from
/// the premise string address with size 0 (0x004019c0); store 0 at
/// +0x3c, 0 at +0x40, 1 at +0x44; store the kind byte into the first
/// flag byte (+0x23); when kind is 1, allocate and construct the
/// zeroed 16-byte block, set flag byte +0x25's bit 1, and store the
/// block id at +0x38.
pub fn und_5663d0(seam: Seam, obj: &mut Obj, text: &mut Obj, block: &mut Obj, kind: i64) {
    for off in 0x23..0x27 {
        obj.set_byte(off, 0);
    }
    obj.set_word(0x4c, 0);
    obj.set_byte(0x22, 0);
    obj.set_u16(0x20, 0xffff);
    obj.set_byte(0x04, 0x46);
    obj.set_word(0x38, 0);
    obj.set_word(0x48, 0);
    seam_call(seam, TEXT_SET, text, &[DEFAULT_TEXT_ADDR, 0]);
    obj.set_word(0x3c, 0);
    obj.set_word(0x40, 0);
    obj.set_word(0x44, 1);
    obj.set_byte(0x23, kind as u8);
    if kind == 1 {
        let id = seam_call(seam, HEAP_ALLOC, obj, &[16]);
        seam_call(seam, SEAM_CONSTRUCT, block, &[]);
        for off in [0x00, 0x04, 0x08, 0x0c] {
            block.set_word(off, 0);
        }
        let b = obj.byte(0x25) | 2;
        obj.set_byte(0x25, b);
        obj.set_word(0x38, id as u32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skill_init_fields() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut skill = Obj::new(None);
        let mut entries = [Obj::new(None), Obj::new(None), Obj::new(None), Obj::new(None)];
        let mut list = Obj::new(None);
        und_563b30(&mut seam, &mut skill, &mut entries, &mut list);
        assert_eq!(skill.byte(0x04), 15);
        assert_eq!(skill.word(0x2c), (-1i32) as u32);
        assert_eq!(skill.word(0x30), 5);
        assert_eq!(skill.f32_at(0x38), 1.0);
    }

    #[test]
    fn quest_ctor_kind1() {
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            if c == HEAP_ALLOC {
                0x77
            } else {
                0
            }
        };
        let (mut obj, mut text, mut block) = (Obj::new(None), Obj::new(None), Obj::new(None));
        und_5663d0(&mut seam, &mut obj, &mut text, &mut block, 1);
        assert_eq!(obj.byte(0x04), 0x46);
        assert_eq!(obj.u16_at(0x20), 0xffff);
        assert_eq!(obj.byte(0x23), 1);
        assert_eq!(obj.byte(0x25), 2);
        assert_eq!(obj.word(0x38), 0x77);
        assert_eq!(obj.word(0x44), 1);
    }
}
