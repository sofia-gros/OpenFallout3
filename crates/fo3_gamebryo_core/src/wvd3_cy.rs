// WV-D3 bundle B batch 9: six routines (0x00797f90, 0x007980b0,
// 0x00798180, 0x00798250, 0x00798530, 0x007986c0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const PAIR_ADD3: u32 = 0x007b_b870;
pub const SINGLE_ADD: u32 = 0x007b_b8c0;
pub const BLK_COPY: u32 = 0x00bf_fa60;
pub const MODIFIER_CALL: u32 = 0x007a_bd10;
pub const BASE_INIT3_S: u32 = 0xFFFF_01a3;
pub const PROC_NOTIFY_S: u32 = 0xFFFF_01a9;

fn pairs(seam: Seam, this: &mut Obj, list: &[(i64, i64, i64)]) {
    for &(off, a, b) in list {
        seam_call(seam, PAIR_ADD3, this, &[off, a, b]);
    }
}

fn singles(seam: Seam, this: &mut Obj, list: &[(i64, i64)]) {
    for &(off, a) in list {
        seam_call(seam, SINGLE_ADD, this, &[off, a]);
    }
}

/// 0x00797f90 - construct the action variant on the move-action
/// base (modelled seam): the single add on action (+0x0c) with
/// 10; the pair adds: first (+0x04) gets (12, 2); second
/// (+0x1c) gets (11, 2) and (10, 2).
pub fn und_797f90(seam: Seam, this: &mut Obj, action_type: i64) {
    seam_call(seam, BASE_INIT3_S, this, &[action_type]);
    singles(seam, this, &[(0x0c, 10)]);
    pairs(seam, this, &[(0x04, 12, 2), (0x1c, 11, 2), (0x1c, 10, 2)]);
}

/// 0x007980b0 - construct the action variant (base modelled):
/// single adds: first (+0x04) gets 3 and 18; action (+0x0c)
/// gets 1, 6, 5; effects (+0x14) gets 0. Pair adds: first gets
/// (18, 17) and (15, 0); effects gets (1, -1); second (+0x1c)
/// gets (6, 0).
pub fn und_7980b0(seam: Seam, this: &mut Obj, action_type: i64) {
    seam_call(seam, BASE_INIT3_S, this, &[action_type]);
    singles(
        seam,
        this,
        &[(0x04, 3), (0x04, 18), (0x0c, 1), (0x0c, 6), (0x0c, 5), (0x14, 0)],
    );
    pairs(
        seam,
        this,
        &[(0x04, 18, 17), (0x04, 15, 0), (0x14, 1, -1), (0x1c, 6, 0)],
    );
}

/// 0x00798180 - construct the action variant (base modelled):
/// the vtable word (+0x00) takes the premise table id. Single
/// adds: required (+0x04) gets 3 and 18; excluded (+0x0c) gets
/// 1, 6, 5; effects (+0x14) gets 0. Pair adds: required gets
/// (18, 17) and (15, 0); effects gets (1, -1); costs (+0x1c)
/// gets (6, 0).
pub fn und_798180(seam: Seam, this: &mut Obj, action: i64, table_id: i64) {
    seam_call(seam, BASE_INIT3_S, this, &[action]);
    this.set_word(0x00, table_id as u32);
    singles(
        seam,
        this,
        &[(0x04, 3), (0x04, 18), (0x0c, 1), (0x0c, 6), (0x0c, 5), (0x14, 0)],
    );
    pairs(
        seam,
        this,
        &[(0x04, 18, 17), (0x04, 15, 0), (0x14, 1, -1), (0x1c, 6, 0)],
    );
}

/// 0x00798250 - construct the action variant (base modelled):
/// single adds: first (+0x04) gets 3; action (+0x0c) gets 1, 6,
/// 5; effects (+0x14) gets 0. Pair adds: first gets (18, 17)
/// and (15, 0); effects gets (1, -1); second (+0x1c) gets
/// (6, 0).
pub fn und_798250(seam: Seam, this: &mut Obj, action_type: i64) {
    seam_call(seam, BASE_INIT3_S, this, &[action_type]);
    singles(seam, this, &[(0x04, 3), (0x0c, 1), (0x0c, 6), (0x0c, 5), (0x14, 0)]);
    pairs(
        seam,
        this,
        &[(0x04, 18, 17), (0x04, 15, 0), (0x14, 1, -1), (0x1c, 6, 0)],
    );
}

/// 0x00798530 - copy a source record: run the block copy
/// (0x00bffa60, folded onto this; it fills the 0x30-byte block
/// at +0x14c from its own +12 offset form), take the word at
/// +0x17c from the source's virtual index 0x34 (byte offset
/// 0xd0), the word at +0x180 from the source's word at +0x0c,
/// and the float at +0x184 from the premise global float.
pub fn und_798530(seam: Seam, this: &mut Obj, srcs: &mut [Obj], src: i64, global_float: f32) {
    seam_call(seam, BLK_COPY, this, &[0x14c, 0x30]);
    let v = vdispatch(seam, &mut srcs[(src - 1) as usize], 0xd0, &[]);
    this.set_word(0x17c, v as u32);
    let vc = srcs[(src - 1) as usize].word(0x0c);
    this.set_word(0x180, vc);
    this.set_f32(0x184, global_float);
}

/// 0x007986c0 - forward an inventory change: the modifier
/// (premise id) runs its call (0x007abd10 with (ref, object,
/// count, script-only flag)); when present, the current
/// procedure and then the queued procedure are notified
/// (modelled notify seam with the same arguments).
pub fn und_7986c0(
    seam: Seam,
    mods: &mut [Obj],
    procs: &mut [Obj],
    modifier: i64,
    current: i64,
    queued: i64,
    r: i64,
    object: i64,
    count: i64,
    script_only: i64,
) {
    seam_call(seam, MODIFIER_CALL, &mut mods[(modifier - 1) as usize], &[r, object, count, script_only]);
    if current != 0 {
        seam_call(seam, PROC_NOTIFY_S, &mut procs[(current - 1) as usize], &[r, object, count, script_only]);
    }
    if queued != 0 {
        seam_call(seam, PROC_NOTIFY_S, &mut procs[(queued - 1) as usize], &[r, object, count, script_only]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ctors() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        und_797f90(&mut seam, &mut this, 1);
        und_7980b0(&mut seam, &mut this, 1);
        und_798180(&mut seam, &mut this, 1, 9);
        und_798250(&mut seam, &mut this, 1);
    }
}
