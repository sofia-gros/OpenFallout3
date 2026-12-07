// WV-D3 bundle B batch 8: six routines (0x00796f10, 0x007970e0,
// 0x007971b0, 0x00797650, 0x007977c0, 0x00797ee0).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const PAIR_ADD2: u32 = 0x007b_b870;
pub const OWNER_ADD_NODE: u32 = 0x0079_8920;
pub const CMP_CALL: u32 = 0x0091_4770;
pub const BASE_INIT2_S: u32 = 0xFFFF_01a3;
pub const GET_F_S: u32 = 0xFFFF_01a6;
pub const CTOR_A_S: u32 = 0xFFFF_01a7;
pub const CTOR_B_S: u32 = 0xFFFF_01a8;
pub const GET_TYPE_S: u32 = 0xFFFF_01a5;

fn add_pairs(seam: Seam, this: &mut Obj, pairs: &[(i64, i64, i64)]) {
    for &(off, a, b) in pairs {
        seam_call(seam, PAIR_ADD2, this, &[off, a, b]);
    }
}

/// 0x00796f10 - construct the action variant: the base
/// constructor runs with the action (modelled seam), then the
/// pair adds: preconditions (+0x04) get (18, 0), (18, 17),
/// (4, 1), (8, 0), (7, 0); effects (+0x0c) get (11, 3),
/// (10, 3), (1, 2); costs (+0x14) get (0, 1).
pub fn und_796f10(seam: Seam, this: &mut Obj, action: i64) {
    seam_call(seam, BASE_INIT2_S, this, &[action]);
    add_pairs(
        seam,
        this,
        &[
            (0x04, 18, 0),
            (0x04, 18, 17),
            (0x04, 4, 1),
            (0x04, 8, 0),
            (0x04, 7, 0),
            (0x0c, 11, 3),
            (0x0c, 10, 3),
            (0x0c, 1, 2),
            (0x14, 0, 1),
        ],
    );
}

/// 0x007970e0 - construct the move action: the base constructor
/// runs with the action type (modelled seam), then the pair
/// adds: first (+0x04) gets (18, 17); action (+0x0c) gets
/// (10, -65512); effects (+0x14) gets (1, -1); second (+0x1c)
/// gets (6, 0).
pub fn und_7970e0(seam: Seam, this: &mut Obj, action_type: i64) {
    seam_call(seam, BASE_INIT2_S, this, &[action_type]);
    add_pairs(
        seam,
        this,
        &[
            (0x04, 18, 17),
            (0x0c, 10, -65512),
            (0x14, 1, -1),
            (0x1c, 6, 0),
        ],
    );
}

/// 0x007971b0 - create and register a node: the info object is
/// a premise (reached through the owner's processor member in
/// the original). When its flags word (+0x00) has bit 0, the
/// node is of kind A (modelled constructor seam with the
/// argument); otherwise of kind B (modelled constructor seam
/// with (info, the info's F value from a modelled seam, the
/// argument)). The fresh node (premise id) is registered with
/// the owner (0x00798920 with the node).
pub fn und_7971b0(
    seam: Seam,
    owner: &mut Obj,
    heap: &mut Obj,
    infos: &mut [Obj],
    info: i64,
    arg: i64,
    fresh_node: i64,
) {
    let flags = infos[(info - 1) as usize].word(0x00);
    if flags & 1 != 0 {
        seam_call(seam, CTOR_A_S, heap, &[fresh_node, arg]);
    } else {
        let f = seam_call(seam, GET_F_S, &mut infos[(info - 1) as usize], &[]);
        seam_call(seam, CTOR_B_S, heap, &[fresh_node, info, f, arg]);
    }
    seam_call(seam, OWNER_ADD_NODE, owner, &[fresh_node]);
}

/// 0x00797650 - construct the table action: the base
/// constructor runs with the pointer (modelled seam); the
/// table word (+0x00) takes the premise table id; the pair
/// adds: first (+0x04) gets (18, 17); second (+0x0c) gets
/// (1, 14); third (+0x14) gets (14, 0). (Member names in the
/// original map onto the shared base layout in order.)
pub fn und_797650(seam: Seam, this: &mut Obj, p: i64, table_id: i64) {
    seam_call(seam, BASE_INIT2_S, this, &[p]);
    this.set_word(0x00, table_id as u32);
    add_pairs(
        seam,
        this,
        &[(0x04, 18, 17), (0x0c, 1, 14), (0x14, 14, 0)],
    );
}

/// 0x007977c0 - construct the flags action: the base member
/// (at +0x00) is constructed with the value (modelled seam);
/// its table word (+0x00) takes the premise table id; the pair
/// adds: first (+0x0c) gets (10, 0xffff0018 as a signed word)
/// and (1, 15); second (+0x14) gets (3, 0).
pub fn und_7977c0(seam: Seam, this: &mut Obj, value: i64, table_id: i64) {
    seam_call(seam, BASE_INIT2_S, this, &[value]);
    this.set_word(0x00, table_id as u32);
    add_pairs(
        seam,
        this,
        &[(0x0c, 10, 0xffff0018u32 as i32 as i64), (0x0c, 1, 15), (0x14, 3, 0)],
    );
}

/// 0x00797ee0 - compare an owner against a value: the object
/// (word at +0x88) and the comparator (the word at +0x9c leads
/// to an object whose word at +0x184 is the comparator) must
/// both exist, and the comparator's word at +0x14 must equal
/// the value. For a type-6 object (modelled type seam): the
/// comparator's +0x14 must equal the object's word at +0x3c;
/// when the comparator's word at +0x10 is set it must equal the
/// object's word at +0x38, else the position check (0x00914770
/// with the object) must fail; the result is whether the
/// comparator's word at +0x1c has bit 0 clear. For a type-4
/// object: the result requires bit 0 of the comparator's +0x1c
/// set and its +0x14 equal to the object's position-bits word
/// (+0x38, premise). Anything else is false.
pub fn und_797ee0(
    seam: Seam,
    owner: &Obj,
    mids: &[Obj],
    objs: &mut [Obj],
    cmps: &mut [Obj],
    value: i64,
) -> bool {
    let obj = owner.word(0x88) as i64;
    if obj == 0 {
        return false;
    }
    let mid = owner.word(0x9c) as i64;
    if mid == 0 {
        return false;
    }
    let cmp = mids[(mid - 1) as usize].word(0x184) as i64;
    if cmp == 0 {
        return false;
    }
    if cmps[(cmp - 1) as usize].word(0x14) as i64 != value {
        return false;
    }
    let ty = seam_call(seam, GET_TYPE_S, &mut objs[(obj - 1) as usize], &[]);
    if ty == 6 {
        if cmps[(cmp - 1) as usize].word(0x14) != objs[(obj - 1) as usize].word(0x3c) {
            return false;
        }
        if cmps[(cmp - 1) as usize].word(0x10) != 0 {
            if cmps[(cmp - 1) as usize].word(0x10) != objs[(obj - 1) as usize].word(0x38) {
                return false;
            }
        } else if seam_call(seam, CMP_CALL, &mut cmps[(cmp - 1) as usize], &[obj]) != 0 {
            return false;
        }
        let mut ok = true;
        if cmps[(cmp - 1) as usize].word(0x1c) & 1 != 0 {
            ok = false;
        }
        return ok;
    } else if ty == 4 {
        let mut ok = true;
        if cmps[(cmp - 1) as usize].word(0x1c) & 1 == 0 {
            ok = false;
        } else if cmps[(cmp - 1) as usize].word(0x14) != objs[(obj - 1) as usize].word(0x38) {
            ok = false;
        }
        return ok;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ee0_no_obj() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let owner = Obj::new(None);
        assert!(!und_797ee0(&mut seam, &owner, &[], &mut [], &mut [], 1));
    }
}
