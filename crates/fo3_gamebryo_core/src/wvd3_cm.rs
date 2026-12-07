// WV-D3 continuation: two routines (0x00739b20, 0x00739f10).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const DIST_CALL: u32 = 0x004e_dbf0;
pub const RADIUS_CALL: u32 = 0x004a_0890;
pub const PKG_CHOSEN2: u32 = 0x005a_cd80;
pub const CTX_LEVEL: u32 = 0x005a_cce0;
pub const CTX_SCORE2: u32 = 0x005a_5690;
pub const OBJ_CHECK_A: u32 = 0x004f_26c0;
pub const OBJ_CHECK_B: u32 = 0x004f_3990;
pub const OBJ_PROBE2: u32 = 0x0071_0630;
pub const MOVE_CALL: u32 = 0x0070_3430;
pub const SET_CALL: u32 = 0x007e_e280;
pub const TABLE_APPLY: u32 = 0x0073_0e90;
pub const PKG_CLEAR: u32 = 0x006f_8e10;
pub const HEIGHT_CALL: u32 = 0x0070_3490;
pub const SELECT_CALL: u32 = 0x0072_fa30;
pub const ACTOR_INNER_A: u32 = 0x006f_6c70;
pub const ACTOR_INNER_B: u32 = 0x006f_6c90;
pub const ACTOR_SET3: u32 = 0x006f_ef60;
pub const CTX_CHECK6: u32 = 0x0045_e180;
pub const CTX_SET2: u32 = 0x0046_0090;
pub const LIMITS_CALL: u32 = 0x005a_50e0;

// Premise layout (Obj739): state word +0x04, active state
// +0x08, flags +0x1c, height float +0x28, sub2c +0x2c, sub
// +0x30, target +0x44, kind +0xfc, list +0x254, mode +0x360,
// working byte +0x341. State739: status +0x04, target +0x08,
// attempts +0x0c, elapsed float +0x10. Entry739: object +0x00,
// count +0x08. Node739: entry +0x00, next +0x04, empty byte
// +0x08.

/// 0x00739b20 - pick a nearby object for the subject: take the
/// context object (this virtual at byte offset 0x278); the flag
/// is whether its sub2c word (+0x2c) is set. Take the reference
/// (this virtual at byte offset 0x128). With the flag, run the
/// context's virtual at byte offset 0x13c with (p1, 0, -1.0,
/// 0); otherwise call the distance (0x004edbf0 with (reference,
/// 0, 0), result discarded) and the sub object's radius
/// (0x004a0890, discarded). The radius r2 is the squared float
/// of the context's sub radius (0x004a0890). When bit 28 of the
/// context's flags word (+0x1c) is set, jump to the fail path.
/// Walk the list (this word at +0x254; premise nodes): stop at
/// a missing or empty node; take the entry's object; skip the
/// reference itself, objects passing any of the virtuals at
/// byte offsets 0x22c (with 0), 0x2e8, 0x230, 0x234, kind 3
/// objects (word at +0xfc) and entries with count (+0x08) not
/// positive. For the rest, when the squared distance between
/// the reference's and the object's premise positions is below
/// r2: when there is no reference, stop; when the reference's
/// checks (0x004f26c0 and 0x004f3990 with (object, 1)) both
/// pass, continue; when the probe (0x00710630 with (object, 1,
/// a disposition slot, 0)) passes, stop with this object. On a
/// stop: when p3, run this virtual at byte offset 0x290 with
/// p1 and the move call (0x00703430 with the object's position
/// and 0); set the object on p2 (0x007ee280), apply the table
/// (0x00730e90 with (p1, p2)) and set p2's state word (+0x04)
/// to 2. Fail path: run this virtuals at byte offsets 0x63c and
/// 0x64c with 0 and clear p1 (0x006f8e10); without p3, return.
/// With the flag: when the context's score (0x005a5690 with p1)
/// is positive, run this virtual at byte offset 0x834 with (p1,
/// 0, -1.0) and return. Without it: when r2 is positive, run
/// the same virtual with (p1, the reference's position,
/// sqrt(r2)) and return. Then the fallback target is the
/// sub2c's chosen object (0x005acd80), overridden by this
/// target word (+0x44); return when p1's check (0x006f8d80)
/// passes, its virtual at byte offset 0x214 passes, or there is
/// no target; when the target's flags word is not the premise
/// form id, require the sub2c to exist with level (0x005acce0)
/// 3. When the target's height float (+0x28) differs from p1's
/// by more than 0.01745329238474369, set p1's height
/// (0x00703490 with (height, 1)).
#[allow(clippy::too_many_arguments)]
pub fn und_739b20(
    seam: Seam,
    this: &mut Obj,
    objs: &mut [Obj],
    nodes: &[Obj],
    entries: &[Obj],
    positions: &[[f32; 3]],
    p1: i64,
    p2: i64,
    p3: bool,
) {
    let a = vdispatch(seam, this, 0x278, &[]);
    let flag = objs[(a - 1) as usize].word(0x2c) != 0;
    let b = vdispatch(seam, this, 0x128, &[]);
    if flag {
        vdispatch(seam, &mut objs[(a - 1) as usize], 0x13c, &[p1, 0, (-1.0f32).to_bits() as i64, 0]);
    } else {
        seam_call(seam, DIST_CALL, &mut objs[(p1 - 1) as usize], &[b, 0, 0]);
        let sub = objs[(a - 1) as usize].word(0x30) as i64;
        if sub != 0 {
            seam_call(seam, RADIUS_CALL, &mut objs[(sub - 1) as usize], &[]);
        }
    }
    let c = vdispatch(seam, this, 0x278, &[]);
    let csub = objs[(c - 1) as usize].word(0x30) as i64;
    let dd = seam_call(seam, RADIUS_CALL, &mut objs[(csub - 1) as usize], &[]);
    let rf = dd as f32;
    let r2 = rf * rf;
    let mut obj = 0i64;
    let mut found = false;
    let f = vdispatch(seam, this, 0x278, &[]);
    if (objs[(f - 1) as usize].word(0x1c) >> 28) & 1 == 0 {
        let mut node = this.word(0x254) as i64;
        'walk: loop {
            if node == 0 || nodes[(node - 1) as usize].byte(0x08) != 0 {
                break 'walk;
            }
            let next = nodes[(node - 1) as usize].word(0x04) as i64;
            let item = nodes[(node - 1) as usize].word(0x00) as i64;
            obj = entries[(item - 1) as usize].word(0x00) as i64;
            node = next;
            if obj == 0 || obj == b {
                continue;
            }
            let o = &mut objs[(obj - 1) as usize];
            if vdispatch(seam, o, 0x22c, &[0]) != 0
                || vdispatch(seam, o, 0x2e8, &[]) != 0
                || vdispatch(seam, o, 0x230, &[]) != 0
                || vdispatch(seam, o, 0x234, &[]) != 0
            {
                continue;
            }
            if objs[(obj - 1) as usize].word(0xfc) == 3 {
                continue;
            }
            if (entries[(item - 1) as usize].word(0x08) as i32) <= 0 {
                continue;
            }
            let h = positions[(b - 1) as usize];
            let k = positions[(obj - 1) as usize];
            let dx = k[0] - h[0];
            let dy = k[1] - h[1];
            let dz = k[2] - h[2];
            let dist2 = dx * dx + dy * dy + dz * dz;
            if dist2 < r2 {
                if b == 0 {
                    found = true;
                    break 'walk;
                }
                if seam_call(seam, OBJ_CHECK_A, &mut objs[(b - 1) as usize], &[]) != 0
                    && seam_call(seam, OBJ_CHECK_B, &mut objs[(b - 1) as usize], &[obj, 1]) != 0
                {
                    continue;
                }
                if seam_call(seam, OBJ_PROBE2, &mut objs[(p1 - 1) as usize], &[obj, 1, 0, 0]) != 0 {
                    found = true;
                    break 'walk;
                }
            }
        }
    }
    if found {
        if p3 {
            vdispatch(seam, this, 0x290, &[p1]);
            let e = positions[(obj - 1) as usize];
            seam_call(seam, MOVE_CALL, &mut objs[(p1 - 1) as usize], &[e[0].to_bits() as i64, e[1].to_bits() as i64, e[2].to_bits() as i64, 0]);
        }
        seam_call(seam, SET_CALL, &mut objs[(p2 - 1) as usize], &[obj]);
        seam_call(seam, TABLE_APPLY, this, &[p1, p2]);
        objs[(p2 - 1) as usize].set_word(0x04, 2);
        return;
    }
    // fail path
    vdispatch(seam, this, 0x63c, &[0]);
    vdispatch(seam, this, 0x64c, &[0]);
    seam_call(seam, PKG_CLEAR, &mut objs[(p1 - 1) as usize], &[]);
    if !p3 {
        return;
    }
    if flag {
        let ctx = vdispatch(seam, this, 0x278, &[]);
        if seam_call(seam, CTX_SCORE2, &mut objs[(ctx - 1) as usize], &[p1]) > 0 {
            vdispatch(seam, this, 0x834, &[p1, 0, (-1.0f32).to_bits() as i64]);
            return;
        }
    } else if r2 > 0.0 {
        let bp = positions[(b - 1) as usize];
        vdispatch(seam, this, 0x834, &[p1, bp[0].to_bits() as i64, bp[1].to_bits() as i64, bp[2].to_bits() as i64, r2.sqrt().to_bits() as i64]);
        return;
    }
    let t2 = objs[(a - 1) as usize].word(0x2c) as i64;
    let mut ebx = 0i64;
    if t2 != 0 {
        ebx = seam_call(seam, PKG_CHOSEN2, &mut objs[(t2 - 1) as usize], &[]);
    }
    if this.word(0x44) != 0 {
        ebx = this.word(0x44) as i64;
    }
    if seam_call(seam, 0x006f_8d80, &mut objs[(p1 - 1) as usize], &[]) != 0 {
        return;
    }
    if vdispatch(seam, &mut objs[(p1 - 1) as usize], 0x214, &[]) != 0 {
        return;
    }
    if ebx == 0 {
        return;
    }
    if objs[(ebx - 1) as usize].word(0x1c) != 0x0107_1664 {
        if t2 == 0 {
            return;
        }
        if seam_call(seam, CTX_LEVEL, &mut objs[(t2 - 1) as usize], &[]) != 3 {
            return;
        }
    }
    let height = objs[(ebx - 1) as usize].f32_at(0x28);
    let diff = (height - objs[(p1 - 1) as usize].f32_at(0x28)).abs();
    if diff > 0.01745329238474369f32 {
        seam_call(seam, HEIGHT_CALL, &mut objs[(p1 - 1) as usize], &[height.to_bits() as i64, 1]);
    }
}

/// 0x00739f10 - advance an actor toward its target: read the
/// state's target (word at +0x08). In the special mode (this
/// word at +0x360): mark special; when the actor's virtual at
/// byte offset 0x4a4 passes and there is a target, run this
/// virtual at byte offset 0x2a0 with (target, 0, 0, 0, 0, 0).
/// Take the reference (this virtual at byte offset 0x128);
/// without one, reset the state (status word +0x04 = 0, this
/// virtual at byte offset 0x7e0 with (actor, state), elapsed
/// float +0x10 = 0, attempts word +0x0c = 0) and return. A
/// missing or excluded target (virtuals at byte offsets 0x22c
/// with 0, 0x2e8, 0x230, 0x234, or kind word +0xfc == 3) also
/// resets. The radius is the context sub's radius (0x004a0890)
/// as a float; the threshold is the premise float times the
/// radius. The distance is the squared length of the target
/// minus reference premise positions. Selected when the
/// distance is below radius squared; near when below threshold
/// squared; the choice is the target when selected, else the
/// reference. Run this virtual at byte offset 0x620 with the
/// choice. When selected: run the select call (0x0072fa30 with
/// (actor, target, 0)); else clear the actor (0x006f8e10).
/// When selected: take the context (this virtual at byte
/// offset 0x1b4), run this virtual at byte offset 0x334 with
/// the premise float; when the context check (0x0045e180)
/// fails, set it (0x00460090 with (1, 0)). Set the working byte
/// (+0x341). When the actor's inner call (0x006f6c70) fails,
/// set the actor (0x006fef60 with 1). When the actor's object
/// call (0x006f6c90) returns an object and the inner call
/// passes, when its byte at +0xf4 is a special kind (3..=9),
/// run this virtual at byte offset 0x3fc with 1. Run this
/// virtual at byte offset 0x630 with the choice. In special
/// mode, return. Accumulate the state's elapsed by the premise
/// delta. Retry starts as near; when not near and the elapsed
/// reaches the premise limit float: take the limits through
/// the context object (0x005a50e0; the limit word is at +0x08,
/// default 2); retry is attempts above the limit, update is
/// its negation. When not retrying: when updating, apply the
/// table (0x00730e90 with (actor, state)); return. When
/// retrying: when this virtual at byte offset 0x338 (with
/// (actor, the state's target, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1,
/// 0)) passes and the active state word (+0x08) is this state,
/// zero the status. When not selected: run this virtual at
/// byte offset 0x3fc with 0; when there is no context object or
/// its flags bit 23 is clear, clear the actor's set call
/// (0x006fef60 with 0); set the status to 1, zero the elapsed
/// and attempts, run this virtual at byte offset 0x64c with 1.
#[allow(clippy::too_many_arguments)]
pub fn und_739f10(
    seam: Seam,
    this: &mut Obj,
    objs: &mut [Obj],
    states: &mut [Obj],
    contexts: &mut [Obj],
    limits: &[Obj],
    positions: &[[f32; 3]],
    actor: i64,
    state: i64,
    threshold_factor: f32,
    tick_float: f32,
    elapsed_limit: f32,
    delta: f32,
) {
    let target = states[(state - 1) as usize].word(0x08) as i64;
    let mut special = false;
    if this.word(0x360) != 0 {
        special = true;
        if vdispatch(seam, &mut objs[(actor - 1) as usize], 0x4a4, &[]) != 0 && target != 0 {
            vdispatch(seam, this, 0x2a0, &[target, 0, 0, 0, 0, 0]);
        }
    }
    let reference = vdispatch(seam, this, 0x128, &[]);
    if reference == 0 {
        states[(state - 1) as usize].set_word(0x04, 0);
        vdispatch(seam, this, 0x7e0, &[actor, state]);
        states[(state - 1) as usize].set_f32(0x10, 0.0);
        states[(state - 1) as usize].set_word(0x0c, 0);
        return;
    }
    let excluded = target == 0 || {
        let t = &mut objs[(target - 1) as usize];
        vdispatch(seam, t, 0x22c, &[0]) != 0
            || vdispatch(seam, t, 0x2e8, &[]) != 0
            || vdispatch(seam, t, 0x230, &[]) != 0
            || vdispatch(seam, t, 0x234, &[]) != 0
            || objs[(target - 1) as usize].word(0xfc) == 3
    };
    if excluded {
        states[(state - 1) as usize].set_word(0x04, 0);
        vdispatch(seam, this, 0x7e0, &[actor, state]);
        states[(state - 1) as usize].set_f32(0x10, 0.0);
        states[(state - 1) as usize].set_word(0x0c, 0);
        return;
    }
    let ctx = vdispatch(seam, this, 0x278, &[]);
    let csub = objs[(ctx - 1) as usize].word(0x30) as i64;
    let radius = seam_call(seam, RADIUS_CALL, &mut objs[(csub - 1) as usize], &[]) as f32;
    let threshold = threshold_factor * radius;
    let base = positions[(reference - 1) as usize];
    let tp = positions[(target - 1) as usize];
    let dx = tp[0] - base[0];
    let dy = tp[1] - base[1];
    let dz = tp[2] - base[2];
    let distance = dx * dx + dy * dy + dz * dz;
    let radius_squared = radius * radius;
    let (selected, choice) = if distance < radius_squared {
        (true, target)
    } else {
        (false, reference)
    };
    let near = distance < threshold * threshold;
    vdispatch(seam, this, 0x620, &[choice]);
    if selected {
        seam_call(seam, SELECT_CALL, &mut objs[(actor - 1) as usize], &[target, 0]);
    } else {
        seam_call(seam, PKG_CLEAR, &mut objs[(actor - 1) as usize], &[]);
    }
    if selected {
        let context = vdispatch(seam, this, 0x1b4, &[]);
        vdispatch(seam, this, 0x334, &[tick_float.to_bits() as i64]);
        if context != 0 && seam_call(seam, CTX_CHECK6, &mut contexts[(context - 1) as usize], &[]) == 0 {
            seam_call(seam, CTX_SET2, &mut contexts[(context - 1) as usize], &[1, 0]);
        }
        this.set_byte(0x341, 1);
        if seam_call(seam, ACTOR_INNER_A, &mut objs[(actor - 1) as usize], &[]) == 0 {
            seam_call(seam, ACTOR_SET3, &mut objs[(actor - 1) as usize], &[1]);
        }
        let inner_obj = seam_call(seam, ACTOR_INNER_B, &mut objs[(actor - 1) as usize], &[]);
        if inner_obj != 0 && seam_call(seam, ACTOR_INNER_A, &mut objs[(actor - 1) as usize], &[]) != 0 {
            let kind = objs[(inner_obj - 1) as usize].byte(0xf4);
            if (3..=9).contains(&kind) {
                vdispatch(seam, this, 0x3fc, &[1]);
            }
        }
        vdispatch(seam, this, 0x630, &[choice]);
        if special {
            return;
        }
        let elapsed = states[(state - 1) as usize].f32_at(0x10) + delta;
        states[(state - 1) as usize].set_f32(0x10, elapsed);
        let mut retry = near;
        let mut update = false;
        if !near && elapsed >= elapsed_limit {
            let process = vdispatch(seam, this, 0x278, &[]);
            let lim = if process != 0 {
                seam_call(seam, LIMITS_CALL, &mut objs[(process - 1) as usize], &[])
            } else {
                0
            };
            let limit = if lim != 0 {
                limits[(lim - 1) as usize].word(0x08) as i64
            } else {
                2
            };
            retry = (states[(state - 1) as usize].word(0x0c) as i64) > limit;
            update = !retry;
        }
        if !retry {
            if update {
                seam_call(seam, TABLE_APPLY, this, &[actor, state]);
            }
            return;
        }
        let retry_target = states[(state - 1) as usize].word(0x08) as i64;
        if vdispatch(seam, this, 0x338, &[actor, retry_target, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0]) != 0
            && this.word(0x08) as i64 == state
        {
            states[(state - 1) as usize].set_word(0x04, 0);
        }
        return;
    }
    vdispatch(seam, this, 0x3fc, &[0]);
    let process = vdispatch(seam, this, 0x278, &[]);
    if process == 0 || (objs[(process - 1) as usize].word(0x1c) >> 23) & 1 == 0 {
        seam_call(seam, ACTOR_SET3, &mut objs[(actor - 1) as usize], &[0]);
    }
    states[(state - 1) as usize].set_word(0x04, 1);
    states[(state - 1) as usize].set_f32(0x10, 0.0);
    states[(state - 1) as usize].set_word(0x0c, 0);
    vdispatch(seam, this, 0x64c, &[1]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f10_no_reference() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut objs: Vec<Obj> = vec![Obj::new(None)];
        let mut states: Vec<Obj> = vec![Obj::new(None)];
        let mut contexts: Vec<Obj> = Vec::new();
        let limits: Vec<Obj> = Vec::new();
        let positions: Vec<[f32; 3]> = vec![[0.0; 3]];
        und_739f10(&mut seam, &mut this, &mut objs, &mut states, &mut contexts, &limits, &positions, 1, 1, 1.0, 0.0, 1.0, 0.1);
        assert_eq!(states[0].word(0x04), 0);
    }
}
