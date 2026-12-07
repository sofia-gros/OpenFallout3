// WV-D3 bundle B batch 13: six routines (0x00799ae0, 0x00799b50,
// 0x00799c80, 0x00799d30, 0x00799dd0, 0x00799e90).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const COPY_CALL_I1: u32 = 0x005e_30b0;
pub const PLAYER_CALL_I1: u32 = 0x0077_4810;
pub const DATA_CALL_I1: u32 = 0x007a_1c20;
pub const DATA_CALL_I2: u32 = 0x007a_51f0;
pub const SIBLING_I1: u32 = 0x0079_8b30;
pub const SIBLING_I2: u32 = 0x0079_8960;
pub const SIBLING_I3: u32 = 0x0079_98a0;
pub const ATTACKER_CHECK: u32 = 0x006f_cb00;
pub const ATTACKER_CALL: u32 = 0x0070_7830;
pub const PLANNER_CALL: u32 = 0x007a_b350;
pub const MEMBER_CALL_I1: u32 = 0x007a_ccf0;
pub const SIBLING_I4: u32 = 0x0079_9c80;
pub const ALLOC_S: u32 = 0xFFFF_01b1;
pub const REALLOC_S: u32 = 0xFFFF_01b2;
pub const DEALLOC_S: u32 = 0xFFFF_01b3;
pub const SHUTDOWN_S: u32 = 0xFFFF_01b4;
pub const DELETE1_S: u32 = 0xFFFF_01b5;
pub const ARR_CLEAR_S: u32 = 0xFFFF_01b6;
pub const PLANNER_CTOR_S: u32 = 0x0079_9b50;
pub const DELETE_S2: u32 = 0xFFFF_01a4;

/// 0x00799ae0 - grow the array (buffer and capacity are
/// modelled state): with a buffer: when the preserve count
/// equals the capacity, reallocate in place (modelled seams);
/// otherwise allocate a new buffer (modelled seam), copy the
/// preserved entries (0x005e30b0 with (new, old, preserve)),
/// deallocate the old one, and take the new buffer (the
/// capacity word is NOT updated in this branch, as written).
/// Without a buffer: allocate and set both buffer and capacity.
pub fn und_799ae0(
    seam: Seam,
    heap: &mut Obj,
    buffer: &mut i64,
    capacity: &mut i64,
    new_capacity: i64,
    preserve_count: i64,
) {
    if *buffer != 0 {
        if preserve_count == *capacity {
            *buffer = seam_call(seam, REALLOC_S, heap, &[*buffer, new_capacity]);
        } else {
            let new_buffer = seam_call(seam, ALLOC_S, heap, &[new_capacity]);
            seam_call(seam, COPY_CALL_I1, heap, &[new_buffer, *buffer, preserve_count]);
            seam_call(seam, DEALLOC_S, heap, &[*buffer]);
            *buffer = 0;
            *buffer = new_buffer;
        }
    } else {
        *buffer = seam_call(seam, ALLOC_S, heap, &[new_capacity]);
        *capacity = new_capacity;
    }
}

/// 0x00799b50 - construct the planner: the state member's
/// table word (premise offset) takes the premise table id (the
/// state value itself is zero), and the context member's owner
/// word (premise offset) takes this object's id (premise).
pub fn und_799b50(this: &mut Obj, state_off: usize, ctx_off: usize, table_id: i64, this_id: i64) {
    this.set_word(state_off, table_id as u32);
    this.set_word(ctx_off, this_id as u32);
}

/// 0x00799c80 - the controller update: with an actor: when it
/// is the player (premise id), the player runs its call
/// (0x00774810 with (attacker, 0)); the data member (premise
/// id), when set, runs its call (0x007a1c20 with the actor);
/// when the target (modelled state) is the actor: retarget
/// through the sibling (0x00798b30 on this, with the data
/// member's call result 0x007a51f0 with the attacker); when the
/// target is then clear, run the siblings 0x00798960 and
/// 0x007998a0 on this and set the float at +0xb8 to -1.0.
/// Without an actor the result is true. Finally, when the
/// attacker's check (0x006fcb00) passes, it runs its call
/// (0x00707830 with 0).
pub fn und_799c80(
    seam: Seam,
    this: &mut Obj,
    player: &mut Obj,
    datas: &mut [Obj],
    attackers: &mut [Obj],
    target: &mut i64,
    actor: i64,
    player_id: i64,
    attacker: i64,
    data: i64,
) -> bool {
    let mut res = false;
    if actor != 0 {
        if actor == player_id {
            seam_call(seam, PLAYER_CALL_I1, player, &[attacker, 0]);
        }
        if data != 0 {
            seam_call(seam, DATA_CALL_I1, &mut datas[(data - 1) as usize], &[actor]);
        }
        if *target == actor {
            let obj = if data != 0 {
                seam_call(seam, DATA_CALL_I2, &mut datas[(data - 1) as usize], &[attacker])
            } else {
                0
            };
            seam_call(seam, SIBLING_I1, this, &[obj]);
            if *target == 0 {
                seam_call(seam, SIBLING_I2, this, &[]);
                seam_call(seam, SIBLING_I3, this, &[]);
                this.set_f32(0xb8, -1.0);
            }
        }
    } else {
        res = true;
    }
    if seam_call(seam, ATTACKER_CHECK, &mut attackers[(attacker - 1) as usize], &[]) != 0 {
        seam_call(seam, ATTACKER_CALL, &mut attackers[(attacker - 1) as usize], &[0]);
    }
    res
}

/// 0x00799d30 - run a planner over this: construct a planner
/// (premise fresh object; its constructor is the sibling
/// 0x00799b50), take its call result (0x007ab350 with (this,
/// 1)) and delete it (modelled delete seam).
pub fn und_799d30(seam: Seam, this: &mut Obj, heap: &mut Obj, planners: &mut [Obj], planner: i64, this_id: i64) {
    seam_call(seam, PLANNER_CTOR_S, &mut planners[(planner - 1) as usize], &[]);
    let ptr = seam_call(seam, PLANNER_CALL, &mut planners[(planner - 1) as usize], &[this_id, 1]);
    let _ = this;
    seam_call(seam, DELETE_S2, heap, &[ptr]);
}

/// 0x00799dd0 - shut down the array: for each element (premise
/// array and count): shut it down (modelled seam) and delete
/// it with flag 1 (modelled seam). Then clear the array
/// (modelled seam on this).
pub fn und_799dd0(seam: Seam, this: &mut Obj, objs: &mut [Obj], array: &[i64]) {
    for &o in array {
        if o != 0 {
            seam_call(seam, SHUTDOWN_S, &mut objs[(o - 1) as usize], &[]);
            seam_call(seam, DELETE1_S, &mut objs[(o - 1) as usize], &[1]);
        }
    }
    seam_call(seam, ARR_CLEAR_S, this, &[]);
}

/// 0x00799e90 - broadcast a value: the member at +0x9c, when
/// set, runs its call (0x007accf0 with (value, 0)); the members
/// at +0x84 and +0x88, when set, run the function at vtable
/// slot 4 (byte offset 0x10) with the value; when the word at
/// +0xc0 equals the value, the sibling (0x00799c80 on this)
/// runs with it.
pub fn und_799e90(seam: Seam, this: &mut Obj, members: &mut [Obj], value: i64) {
    let m = this.word(0x9c) as i64;
    if m != 0 {
        seam_call(seam, MEMBER_CALL_I1, &mut members[(m - 1) as usize], &[value, 0]);
    }
    for off in [0x84usize, 0x88] {
        let v = this.word(off) as i64;
        if v != 0 {
            vdispatch(seam, &mut members[(v - 1) as usize], 0x10, &[value]);
        }
    }
    if this.word(0xc0) as i64 == value {
        seam_call(seam, SIBLING_I4, this, &[value]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ae0_alloc() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 7 };
        let mut heap = Obj::new(None);
        let mut buffer = 0i64;
        let mut capacity = 0i64;
        und_799ae0(&mut seam, &mut heap, &mut buffer, &mut capacity, 10, 0);
        assert_eq!(buffer, 7);
        assert_eq!(capacity, 10);
    }
}
