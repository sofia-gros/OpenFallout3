// WV-D3 bundle B batch 10: six routines (0x00798730, 0x00798770,
// 0x007987e0, 0x00798840, 0x00798a30, 0x00798b30).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const MEMBER_CALL_F1: u32 = 0x007a_f5b0;
pub const PLAYER_CALL_F1: u32 = 0x0077_4810;
pub const MGR_CALL_F1: u32 = 0x007a_7e30;
pub const SELECTION_CALL: u32 = 0x007a_5120;
pub const DATA_CALL_F1: u32 = 0x007a_1c20;
pub const SUB_CALL_F1: u32 = 0x005a_29a0;
pub const SRC_CALL_F1: u32 = 0x0073_b220;
pub const CAST_CALL: u32 = 0x00c0_050a;
pub const RES_CALL: u32 = 0x0072_9b80;
pub const CTX_CALL_A: u32 = 0x007a_d0a0;
pub const CTX_CALL_B: u32 = 0x007b_30a0;
pub const CTX_CALL_C: u32 = 0x007a_c7c0;
pub const CTX_CALL_D: u32 = 0x007a_c700;
pub const CTX_CALL_E: u32 = 0x007b_0d80;
pub const PROC_CALL_A: u32 = 0x007a_2040;
pub const REG_CALL_A: u32 = 0x007b_5d70;
pub const GLOBAL_CALL_F1: u32 = 0x0079_d080;
pub const PROC_CALL_B: u32 = 0x007a_45a0;
pub const FREE_CALL_F1: u32 = 0x0051_8df0;
pub const PROC_CALL_C: u32 = 0x007a_2000;
pub const REG_CALL_B: u32 = 0x007b_5f40;
pub const ACTOR_VALUE2: u32 = 0x0076_50b0;
pub const COMP_CALL: u32 = 0x007b_1790;
pub const SIBLING_F1: u32 = 0x0079_8730;
pub const GET_SELECTION_S: u32 = 0xFFFF_01aa;
pub const BLOCKED_S: u32 = 0xFFFF_01ab;

/// 0x00798730 - notify the members: the member at +0x9c is
/// called (0x007af5b0) unconditionally; the members at +0x84
/// and +0x88, when set, run their virtual index 9 (byte offset
/// 0x24).
pub fn und_798730(seam: Seam, this: &mut Obj, members: &mut [Obj]) {
    let m = this.word(0x9c) as i64;
    seam_call(seam, MEMBER_CALL_F1, &mut members[(m - 1) as usize], &[]);
    for off in [0x84usize, 0x88] {
        let v = this.word(off) as i64;
        if v != 0 {
            vdispatch(seam, &mut members[(v - 1) as usize], 0x24, &[]);
        }
    }
}

/// 0x00798770 - dispatch to an actor: without an actor, return.
/// When the actor is the player (premise id): the player runs
/// its call (0x00774810 with (context, true); the context is a
/// premise id); when the selection equals the player's
/// selection (modelled seam), the selection is replaced from
/// the manager (0x007a7e30 with the context; the selection is
/// modelled state). Finally the selection runs its call
/// (0x007a5120 with the actor).
pub fn und_798770(
    seam: Seam,
    player: &mut Obj,
    mgr: &mut Obj,
    targets: &mut [Obj],
    selection: &mut i64,
    actor: i64,
    player_id: i64,
    context: i64,
) {
    if actor == 0 {
        return;
    }
    if actor == player_id {
        seam_call(seam, PLAYER_CALL_F1, player, &[context, 1]);
        let sel = seam_call(seam, GET_SELECTION_S, player, &[]);
        if *selection == sel {
            *selection = seam_call(seam, MGR_CALL_F1, mgr, &[context]);
        }
    }
    let s = *selection;
    if s != 0 {
        seam_call(seam, SELECTION_CALL, &mut targets[(s - 1) as usize], &[actor]);
    }
}

/// 0x007987e0 - forward an attacker: when the actor is the
/// player (premise id), the player runs its call (0x00774810
/// with (attacker, 0); the attacker is a premise id); when the
/// data member (premise id) exists, it runs its call
/// (0x007a1c20 with the actor).
pub fn und_7987e0(
    seam: Seam,
    player: &mut Obj,
    datas: &mut [Obj],
    actor: i64,
    player_id: i64,
    attacker: i64,
    data: i64,
) {
    if actor == player_id {
        seam_call(seam, PLAYER_CALL_F1, player, &[attacker, 0]);
    }
    if data != 0 {
        seam_call(seam, DATA_CALL_F1, &mut datas[(data - 1) as usize], &[actor]);
    }
}

/// 0x00798840 - compute a value from the member object
/// (premise id; the source is a premise id): when the object's
/// virtual at byte offset 0x21c fails: with a source, the
/// result is the object's sub member call (0x005a29a0, folded
/// onto the object with the sub offset 0x9c) on the source's
/// call result (0x0073b220); without one, on the constant 0x2d.
/// Otherwise the cast call (0x00c0050a with (object, 0, two
/// premise type ids, 0)) may yield a result object whose call
/// (0x00729b80) gives the result. The default result is 0.
pub fn und_798840(
    seam: Seam,
    heap: &mut Obj,
    objs: &mut [Obj],
    srcs: &mut [Obj],
    results: &mut [Obj],
    obj: i64,
    src: i64,
) -> i64 {
    let mut result = 0i64;
    if vdispatch(seam, &mut objs[(obj - 1) as usize], 0x21c, &[]) == 0 {
        if src != 0 {
            let v = seam_call(seam, SRC_CALL_F1, &mut srcs[(src - 1) as usize], &[]);
            result = seam_call(seam, SUB_CALL_F1, &mut objs[(obj - 1) as usize], &[0x9c, v]);
        } else {
            result = seam_call(seam, SUB_CALL_F1, &mut objs[(obj - 1) as usize], &[0x9c, 0x2d]);
        }
    } else {
        let p = seam_call(seam, CAST_CALL, heap, &[obj, 0, 1, 2, 0]);
        if p != 0 {
            result = seam_call(seam, RES_CALL, &mut results[(p - 1) as usize], &[]);
        }
    }
    result
}

/// 0x00798a30 - activate the selected slot: the index is the
/// selection's index word (premise offset) or -1 without a
/// selection. With an index: when the slots' primary entry
/// (premise arrays) exists, run the context calls (0x007ad0a0
/// with it; 0x007b30a0 with the secondary entry when set, which
/// also sets the secondary flag), clear both entries and jump
/// to the finish; otherwise set the primary flag when the
/// context's active entry has this index, and the secondary
/// flag likewise for its secondary entry; when the primary
/// flag is set, jump to the finish. Without taking the jump,
/// run the context reset (0x007ac7c0). Finish: with the
/// secondary flag, run 0x007ac700 with the context's secondary
/// entry; else run 0x007b0d80 with 0.
#[allow(clippy::too_many_arguments)]
pub fn und_798a30(
    seam: Seam,
    ctxs: &mut [Obj],
    objs: &mut [Obj],
    ctx: i64,
    selection: i64,
    idx_off: usize,
    primary: &mut [i64],
    secondary: &mut [i64],
    ctx_active: i64,
    ctx_secondary: i64,
) {
    let index = if selection != 0 {
        objs[(selection - 1) as usize].word(idx_off) as i64
    } else {
        -1
    };
    let mut primary_flag = false;
    let mut secondary_flag = false;
    let mut finish = false;
    if index != -1 {
        let p = primary[index as usize];
        if p != 0 {
            seam_call(seam, CTX_CALL_A, &mut ctxs[(ctx - 1) as usize], &[p]);
            let s = secondary[index as usize];
            if s != 0 {
                secondary_flag = true;
                seam_call(seam, CTX_CALL_B, &mut ctxs[(ctx - 1) as usize], &[s]);
            }
            primary[index as usize] = 0;
            secondary[index as usize] = 0;
            finish = true;
        } else {
            if ctx_active != 0 && objs[(ctx_active - 1) as usize].word(idx_off) as i64 == index {
                primary_flag = true;
            }
            if ctx_secondary != 0 && objs[(ctx_secondary - 1) as usize].word(idx_off) as i64 == index {
                secondary_flag = true;
            }
            if primary_flag {
                finish = true;
            }
        }
    }
    if !finish {
        seam_call(seam, CTX_CALL_C, &mut ctxs[(ctx - 1) as usize], &[]);
    }
    if secondary_flag {
        seam_call(seam, CTX_CALL_D, &mut ctxs[(ctx - 1) as usize], &[ctx_secondary]);
    } else {
        seam_call(seam, CTX_CALL_E, &mut ctxs[(ctx - 1) as usize], &[0]);
    }
}

/// 0x00798b30 - retarget the tracked object: with the same
/// object, return. For the old tracked object: the process
/// (premise id) runs 0x007a2040 with it when present, and the
/// registry (premise) runs 0x007b5d70 with (tracked, actor).
/// The tracked id (modelled state) becomes the object. When
/// not suppressed and the actor is not blocked (modelled seam):
/// with a previous object and no new one, when the process has
/// no state (premise word), the global runs 0x0079d080 with
/// (this, 4, 6, false); with a new object and no previous, when
/// the process call (0x007a45a0 with the object) is positive,
/// run the free call (0x00518df0 with (tracked, the actor's key
/// word - a premise, 0x8000)) and the global call with
/// (this, 4, 4, true). With a tracked object: the process runs
/// 0x007a2000 with it and the registry runs 0x007b5f40 with
/// (tracked, actor). When not suppressed: when the component
/// (premise id) is inactive and the actor's value call
/// (0x007650b0) is zero, the component runs 0x007b1790; then
/// the sibling notification (0x00798730 on this) runs.
#[allow(clippy::too_many_arguments)]
pub fn und_798b30(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    procs: &mut [Obj],
    actors: &mut [Obj],
    comps: &mut [Obj],
    registry: &mut Obj,
    global: &mut Obj,
    tracked: &mut i64,
    object: i64,
    process: i64,
    actor: i64,
    component: i64,
    suppress: bool,
    proc_state: i64,
    actor_key: i64,
    comp_active: bool,
) {
    if object == *tracked {
        return;
    }
    if *tracked != 0 {
        if process != 0 {
            seam_call(seam, PROC_CALL_A, &mut procs[(process - 1) as usize], &[tracked_val(tracked)]);
        }
        seam_call(seam, REG_CALL_A, registry, &[tracked_val(tracked), actor]);
    }
    let previous = *tracked;
    *tracked = object;
    if !suppress && seam_call(seam, BLOCKED_S, &mut actors[(actor - 1) as usize], &[]) == 0 {
        if previous != 0 && *tracked == 0 {
            if proc_state == 0 {
                seam_call(seam, GLOBAL_CALL_F1, global, &[4, 6, 0]);
            }
        } else if *tracked != 0 && previous == 0 {
            if seam_call(seam, PROC_CALL_B, &mut procs[(process - 1) as usize], &[object]) > 0 {
                seam_call(seam, FREE_CALL_F1, heap, &[tracked_val(tracked), actor_key, 0x8000]);
                seam_call(seam, GLOBAL_CALL_F1, global, &[4, 4, 1]);
            }
        }
    }
    if *tracked != 0 {
        seam_call(seam, PROC_CALL_C, &mut procs[(process - 1) as usize], &[tracked_val(tracked)]);
        seam_call(seam, REG_CALL_B, registry, &[tracked_val(tracked), actor]);
    }
    if !suppress {
        if !comp_active && seam_call(seam, ACTOR_VALUE2, &mut actors[(actor - 1) as usize], &[]) == 0 {
            seam_call(seam, COMP_CALL, &mut comps[(component - 1) as usize], &[]);
        }
        seam_call(seam, SIBLING_F1, this, &[]);
    }
}

fn tracked_val(t: &i64) -> i64 {
    *t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b30_same() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut heap = Obj::new(None);
        let mut reg = Obj::new(None);
        let mut glo = Obj::new(None);
        let mut tracked = 5i64;
        und_798b30(
            &mut seam, &mut this, &mut heap, &mut [], &mut [], &mut [], &mut reg, &mut glo,
            &mut tracked, 5, 0, 1, 0, false, 0, 0, false,
        );
        assert_eq!(tracked, 5);
    }
}
