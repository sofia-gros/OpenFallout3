// WV-D3 bundle A continued: ten small routines (0x0072b010,
// 0x00730e60, 0x0072a6d0, 0x0078b9f0, 0x0078d260, 0x007818b0,
// 0x0078d6b0, 0x0078ebb0, 0x0072a500, 0x0072a570).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

/// Object assign paths and the manager notify.
pub const OBJ_ASSIGN_A: u32 = 0x0072_aca0;
pub const SUB_LOAD: u32 = 0x0083_38b0;
pub const MGR_NOTIFY: u32 = 0x0078_c060;
/// Bucket find / write / refresh for the swap-remove.
pub const BUCKET_OF: u32 = 0x0078_b930;
pub const WRITE_AT: u32 = 0x005b_3880;
pub const REFRESH: u32 = 0x0078_b9a0;
/// Random entry pick helpers.
pub const RNG_GET: u32 = 0x0044_a2d0;
pub const RNG_NEXT: u32 = 0x0086_c4b0;
pub const ENTRY_EVAL: u32 = 0x0078_15b0;
/// Item sub check and the list insert.
pub const SUB_CHECK: u32 = 0x004a_7c60;
pub const LIST_INSERT: u32 = 0x0049_fac0;
/// Reset helpers.
pub const STATE_TRY: u32 = 0x0072_a480;
pub const STAT_LEVEL: u32 = 0x006f_4cd0;
pub const DATA_RESET: u32 = 0x0043_bbe0;
pub const MGR_RESET: u32 = 0x0078_db00;
pub const WINDOW_GET: u32 = 0x00be_78d0;
pub const PLAYER_APPLY: u32 = 0x0077_ea90;
/// Level-set helpers.
pub const STAT_MAX: u32 = 0x0058_50f0;
pub const SUB_ASSIGN: u32 = 0x0044_f850;
pub const OWNER_RESET2: u32 = 0x0072_a500;
pub const TAIL_A: u32 = 0x0068_54e0;
pub const TAIL_B: u32 = 0x0068_44f0;
/// The actor values get (named seam).
pub const VALUES_GET: u32 = 0xFFFF_00fc;

/// 0x0072b010 - set the object's data pointer: when the word at
/// +0xa0 is zero, delegate to the sibling assign (0x0072aca0 with
/// the argument); otherwise store the argument into the word at
/// +0x14 and load the sub-object (at +0x00) from the argument's
/// field at +0xdc (0x008338b0). Always finish with the manager
/// notify (0x0078c060 with this).
pub fn und_72b010(seam: Seam, this: &mut Obj, mgr: &mut Obj, arg: i64) {
    if this.word(0xa0) == 0 {
        seam_call(seam, OBJ_ASSIGN_A, this, &[arg]);
    } else {
        this.set_word(0x14, arg as u32);
        seam_call(seam, SUB_LOAD, this, &[arg + 0xdc]);
    }
    seam_call(seam, MGR_NOTIFY, mgr, &[1]);
}

/// 0x00730e60 - forward through the table entry at byte offset
/// 0x7e0 with (a, b), then clear the argument object's float at
/// +0x10 and its word at +0x0c.
pub fn und_730e60(seam: Seam, this: &mut Obj, arg_obj: &mut Obj, a: i64, b_id: i64) {
    vdispatch(seam, this, 0x7e0, &[a, b_id]);
    arg_obj.set_word(0x10, 0);
    arg_obj.set_word(0x0c, 0);
}

/// 0x0072a6d0 - write the owner's word at +0x00 twice to the
/// target (0x006e1830): first (value, 1, 0), then (value + 4, 4,
/// 0).
pub fn und_72a6d0(seam: Seam, owner: &Obj, target: &mut Obj) {
    let value = owner.word(0x00) as i64;
    seam_call(seam, crate::wvd3_w::ENG_WRITE, target, &[value, 1, 0]);
    seam_call(seam, crate::wvd3_w::ENG_WRITE, target, &[value + 4, 4, 0]);
}

/// 0x0078b9f0 - swap-remove an element: the bucket is the find
/// (0x0078b930) of the premise original index; when it is not -1:
/// when the bucket's end exceeds its start, decrement the end;
/// when the original differs from the premise last index, write
/// the last element's data over the original (0x005b3880); write
/// zero over the (new) end slot the same way; refresh (0x0078b9a0).
/// The starts/ends are the premise word arrays.
pub fn und_78b9f0(
    seam: Seam,
    owner: &mut Obj,
    starts: &mut [i64],
    ends: &mut [i64],
    data: &[i64],
    original: i64,
    last: i64,
) {
    let bucket = seam_call(seam, BUCKET_OF, owner, &[original]);
    if bucket == -1 {
        return;
    }
    let b = bucket as usize;
    if ends[b] > starts[b] {
        ends[b] -= 1;
    }
    if original != last {
        let v = data[last as usize];
        seam_call(seam, WRITE_AT, owner, &[original, v]);
    }
    let e = ends[b];
    seam_call(seam, WRITE_AT, owner, &[e, 0]);
    seam_call(seam, REFRESH, owner, &[]);
}

/// 0x0078d260 - fetch the index-th element of one of the owner's
/// lists (heads are the premise list array; data id at +0x00, next
/// index+1 at +0x04): walk with a counter; an empty node (no next
/// and no data) or the end returns zero; when the counter (as
/// u16) equals the index, return the node's data.
pub fn und_78d260(lists: &[Obj], nodes: &[Obj], which: i64, index: i64) -> i64 {
    let mut idx = lists[which as usize].word(0x00) as i64;
    let mut i: i64 = 0;
    loop {
        if idx == 0 {
            return 0;
        }
        let node = &nodes[(idx - 1) as usize];
        let data = node.word(0x00) as i64;
        let next = node.word(0x04) as i64;
        if next == 0 && data == 0 {
            return 0;
        }
        if (i as u16) == (index as u16) {
            return data;
        }
        idx = next;
        i += 1;
    }
}

/// 0x007818b0 - pick a random entry and evaluate it: the result
/// starts at 0; when the count word (at +0x9b4) is non-zero: get
/// the rng (0x0044a2d0), pick the entry at (rng next (0x0086c4b0
/// with -1) modulo count) from the premise entries array; m0 is
/// the entry's inner's word at +0x00 (inner at entry +0x00; zero
/// without an inner), m8 is the entry's word at +0x08; the result
/// is the evaluation (0x007815b0 with (m8, m0, 1, 1)).
pub fn und_7818b0(seam: Seam, this: &mut Obj, rng: &mut Obj, entries: &[Obj], inners: &[Obj], array: &[i64]) -> i64 {
    let count = this.word(0x9b4) as i64;
    if count == 0 {
        return 0;
    }
    seam_call(seam, RNG_GET, rng, &[]);
    let pick = seam_call(seam, RNG_NEXT, rng, &[-1]);
    let entry_id = array[(pick % count) as usize];
    let entry = &entries[(entry_id - 1) as usize];
    let inner = entry.word(0x00) as i64;
    let m0 = if inner != 0 { inners[(inner - 1) as usize].word(0x00) as i64 } else { 0 };
    let m8 = entry.word(0x08) as i64;
    seam_call(seam, ENTRY_EVAL, this, &[m8, m0, 1, 1])
}

/// 0x0078d6b0 - whether any of the object's items (count word at
/// +0x24, ids in the premise array) is active (byte at +0x79) and
/// has a sub whose check (0x004a7c60; sub at item +0x1c) equals v.
pub fn und_78d6b0(seam: Seam, object: &Obj, items: &mut [Obj], subs: &mut [Obj], array: &[i64], v: i64) -> bool {
    let count = object.word(0x24) as i64;
    for i in 0..count {
        let item_id = array[i as usize];
        if item_id == 0 {
            continue;
        }
        let item = &items[(item_id - 1) as usize];
        if item.byte(0x79) == 0 {
            continue;
        }
        let sub = item.word(0x1c) as i64;
        if sub != 0 && seam_call(seam, SUB_CHECK, &mut subs[(sub - 1) as usize], &[]) == v {
            return true;
        }
    }
    false
}

/// 0x0078ebb0 - add a value to the owner's embedded list (at
/// +0x80, modelled as the nodes slice starting at the head):
/// a null value returns; walk the chain (value id at +0x00, next
/// index+1 at +0x04) and return when the value is already present;
/// otherwise insert it (0x0049fac0 on the head).
pub fn und_78ebb0(seam: Seam, nodes: &mut [Obj], value_id: i64) {
    if value_id == 0 {
        return;
    }
    let mut idx = 1i64;
    loop {
        let node = &nodes[(idx - 1) as usize];
        if node.word(0x00) as i64 == value_id {
            return;
        }
        let next = node.word(0x04) as i64;
        if next == 0 {
            break;
        }
        idx = next;
    }
    seam_call(seam, LIST_INSERT, &mut nodes[0], &[value_id]);
}

/// 0x0072a500 - reset the level state: when the state check
/// (0x0072a480 with the player's level (0x006f4cd0) plus one)
/// fails: clear the state's active byte at +0x00, reset the data
/// (0x0043bbe0), reset the manager (0x0078db00); when the window
/// getter (0x00be78d0) returns a window, set its dirty byte at
/// +0x00; when the premise global flag is set, apply on the
/// player (0x0077ea90 with 0). The state is the owner's word at
/// +0x00.
#[allow(clippy::too_many_arguments)]
pub fn und_72a500(
    seam: Seam,
    owner: &Obj,
    states: &mut [Obj],
    player: &mut Obj,
    data: &mut Obj,
    mgr: &mut Obj,
    windows: &mut [Obj],
    global_flag: bool,
) {
    let state_id = owner.word(0x00) as i64;
    let level = seam_call(seam, STAT_LEVEL, player, &[]);
    let ok = seam_call(seam, STATE_TRY, &mut states[(state_id - 1) as usize], &[level + 1]);
    if ok != 0 {
        return;
    }
    states[(state_id - 1) as usize].set_byte(0x00, 0);
    seam_call(seam, DATA_RESET, data, &[]);
    seam_call(seam, MGR_RESET, mgr, &[]);
    let window = seam_call(seam, WINDOW_GET, mgr, &[]);
    if window != 0 {
        windows[(window - 1) as usize].set_byte(0x00, 1);
    }
    if global_flag {
        seam_call(seam, PLAYER_APPLY, player, &[0]);
    }
}

/// 0x0072a570 - set the player's level: when the level differs
/// from the player's current level (0x006f4cd0): the state is the
/// player's word at +0x7b0; the old value is the values get
/// (named seam, with 0x18); delta = max-for (0x005850f0 with
/// level - 1) minus the old value; set the state's byte at +0x08,
/// modify through the player's table entry at byte offset 0x3a4
/// with (0x18, delta, 0), clear the state's bytes at +0x08 and
/// +0x00; store max-for (level + 1) into the state's word at
/// +0x04; assign the level into the base's level sub-object
/// (base at player +0x1c, sub at +0x30; 0x0044f850); then run the
/// reset (0x0072a500) and the two tail calls (0x006854e0,
/// 0x006844f0) on the owner.
pub fn und_72a570(seam: Seam, owner: &mut Obj, player: &mut Obj, states: &mut [Obj], bases: &mut [Obj], level: i64) {
    if level == seam_call(seam, STAT_LEVEL, player, &[]) {
        return;
    }
    let state_id = player.word(0x7b0) as i64;
    let old_value = seam_call(seam, VALUES_GET, player, &[0x18]);
    let delta = seam_call(seam, STAT_MAX, player, &[level - 1]) - old_value;
    let state = &mut states[(state_id - 1) as usize];
    state.set_byte(0x08, 1);
    vdispatch(seam, player, 0x3a4, &[0x18, delta, 0]);
    state.set_byte(0x08, 0);
    state.set_byte(0x00, 0);
    let next = seam_call(seam, STAT_MAX, player, &[level + 1]);
    state.set_word(0x04, next as u32);
    let base_id = player.word(0x1c) as i64;
    seam_call(seam, SUB_ASSIGN, &mut bases[(base_id - 1) as usize], &[0x30, level]);
    seam_call(seam, OWNER_RESET2, owner, &[]);
    seam_call(seam, TAIL_A, owner, &[]);
    seam_call(seam, TAIL_B, owner, &[]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nth_element() {
        let lists = vec![Obj::new(None)];
        let mut nodes = vec![Obj::new(None), Obj::new(None)];
        nodes[0].set_word(0x00, 10);
        nodes[0].set_word(0x04, 2);
        nodes[1].set_word(0x00, 20);
        let mut lists = lists;
        lists[0].set_word(0x00, 1);
        assert_eq!(und_78d260(&lists, &nodes, 0, 1), 20);
    }
}
