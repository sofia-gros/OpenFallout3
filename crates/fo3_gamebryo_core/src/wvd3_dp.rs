// WV-D3 bundle B batch 24: six routines (0x007a7cf0, 0x007a7fa0,
// 0x007a81f0, 0x007a8500, 0x007a8580, 0x007a8900).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const ACTOR_CALL_S1: u32 = 0x0071_6fb0;
pub const CONTEXT_GET: u32 = 0x007a_7d70;
pub const CONTEXT_CALL_S1: u32 = 0x007a_3db0;
pub const CONTEXT_CALL_S2: u32 = 0x007a_5120;
pub const SELF_CHECK_S1: u32 = 0x0071_07b0;
pub const SELF_CHECK_S2: u32 = 0x0071_0630;
pub const OWNER_CALL_S1: u32 = 0x007a_2080;
pub const MEMBER_CALL_S1: u32 = 0x0089_9cf0;
pub const MEMBER_CALL_S2: u32 = 0x007b_5e20;
pub const MEMBER_CALL_S3: u32 = 0x007b_6530;
pub const MEMBER_CHECK_T: u32 = 0x0079_e420;
pub const MEMBER_CHECK_T2: u32 = 0x007a_3d70;
pub const MEMBER_WHEN: u32 = 0x007a_2a90;
pub const PLAYER_CHECK_T: u32 = 0x0077_47d0;
pub const PLAYER_SCALE_T: u32 = 0x0070_0fc0;
pub const WRAP_CALL_T: u32 = 0x0079_f1f0;
pub const SUM_CALL_T: u32 = 0x007a_0910;
pub const CTOR_S_T: u32 = 0xFFFF_01ce;
pub const IS_ACTIVE_S: u32 = 0xFFFF_01cf;
pub const SET_UPDATE_S: u32 = 0xFFFF_01d0;
pub const SET_TIMER_S: u32 = 0xFFFF_01d1;
pub const FORM_GET_S: u32 = 0xFFFF_01d2;
pub const DELETE_S6: u32 = 0xFFFF_01a4;

/// 0x007a7cf0 - call every group element: for each group
/// (premise array; its count word and items are premise): walk
/// its elements (premise pool) calling each one's virtual at
/// byte offset 0x424; when the group's count changed during a
/// call, re-read it and reprocess the same element (the index
/// does not advance).
pub fn und_7a7cf0(
    seam: Seam,
    groups: &[Obj],
    elems: &mut [Obj],
    group_ids: &[i64],
    count_off: usize,
    items_of: &[Vec<i64>],
) {
    for (gi, &g) in group_ids.iter().enumerate() {
        if g == 0 {
            continue;
        }
        let mut n = groups[(g - 1) as usize].word(count_off) as i64;
        let mut j = 0i64;
        while j < n {
            let e = items_of[gi][j as usize];
            vdispatch(seam, &mut elems[(e - 1) as usize], 0x424, &[]);
            let now = groups[(g - 1) as usize].word(count_off) as i64;
            if now != n {
                n = now;
                continue;
            }
            j += 1;
        }
    }
}

/// 0x007a7fa0 - get or create the actor's object: the object
/// comes from the actor's virtual at byte offset 0x41c. When
/// there is none: when the actor's check (0x00716fb0 with the
/// request) fails, return 0; take a fresh context (0x007a7d70),
/// register the actor (0x007a3db0 with it), create the object
/// (premise fresh; modelled constructor seam with (actor,
/// context, 0)); when the context's call (0x007a5120 with the
/// request) fails, delete the object (modelled seam) and
/// return 0. When there is one: its context (premise id) runs
/// the same call with the request. Return the object.
pub fn und_7a7fa0(
    seam: Seam,
    heap: &mut Obj,
    actors: &mut [Obj],
    ctxs: &mut [Obj],
    objs: &mut [Obj],
    actor: i64,
    request: i64,
    fresh_object: i64,
    ctx_of: &[i64],
) -> i64 {
    let object = vdispatch(seam, &mut actors[(actor - 1) as usize], 0x41c, &[]);
    if object == 0 {
        if seam_call(seam, ACTOR_CALL_S1, &mut actors[(actor - 1) as usize], &[request]) == 0 {
            return 0;
        }
        let context = seam_call(seam, CONTEXT_GET, heap, &[]);
        seam_call(seam, CONTEXT_CALL_S1, &mut ctxs[(context - 1) as usize], &[actor]);
        seam_call(seam, CTOR_S_T, &mut objs[(fresh_object - 1) as usize], &[actor, context, 0]);
        if seam_call(seam, CONTEXT_CALL_S2, &mut ctxs[(context - 1) as usize], &[request]) == 0 {
            seam_call(seam, DELETE_S6, heap, &[fresh_object]);
            return 0;
        }
        return fresh_object;
    }
    let context = ctx_of[(object - 1) as usize];
    seam_call(seam, CONTEXT_CALL_S2, &mut ctxs[(context - 1) as usize], &[request]);
    object
}

/// 0x007a81f0 - the compatibility check: when the self check
/// (0x007107b0 with the other) fails, false. When both exist,
/// the other's lists (its virtual at byte offset 0x3f0; the
/// list object is a premise): any A entry item (premise pool)
/// passing the self check is false; any B entry item passing
/// the self call (0x00710630 with (item, 0, out, 0)) is false.
/// Otherwise true.
pub fn und_7a81f0(
    seam: Seam,
    selves: &mut [Obj],
    lists_pool: &[Obj],
    self_id: i64,
    other: i64,
    list: i64,
    a_items: &[i64],
    b_items: &[i64],
) -> bool {
    if seam_call(seam, SELF_CHECK_S1, &mut selves[(self_id - 1) as usize], &[other]) == 0 {
        return false;
    }
    if self_id != 0 && other != 0 {
        let _ = &lists_pool[(list - 1) as usize];
        if list != 0 {
            for &item in a_items {
                if seam_call(seam, SELF_CHECK_S1, &mut selves[(self_id - 1) as usize], &[item]) != 0 {
                    return false;
                }
            }
            for &item in b_items {
                if seam_call(seam, SELF_CHECK_S2, &mut selves[(self_id - 1) as usize], &[item, 0, 0, 0]) != 0 {
                    return false;
                }
            }
        }
    }
    true
}

/// 0x007a8500 - broadcast an argument: when the premise global
/// gate byte (bit 1 of the shifted word) is set, return. The
/// hit is the argument when its virtual at byte offset 0x100
/// passes. Every owner (premise array) runs the broadcast
/// (0x007a2080 with the argument). With a hit: the first member
/// (premise id) runs 0x00899cf0 with it and the third member
/// runs 0x007b5e20 with it. The second member runs 0x007b6530
/// with the argument.
pub fn und_7a8500(
    seam: Seam,
    owners: &mut [Obj],
    members: &mut [Obj],
    args: &mut [Obj],
    owner_ids: &[i64],
    member_ids: [i64; 3],
    arg: i64,
    gate_set: bool,
) {
    if gate_set {
        return;
    }
    let hit = if vdispatch(seam, &mut args[(arg - 1) as usize], 0x100, &[]) != 0 {
        arg
    } else {
        0
    };
    for &o in owner_ids {
        if o != 0 {
            seam_call(seam, OWNER_CALL_S1, &mut owners[(o - 1) as usize], &[arg]);
        }
    }
    if hit != 0 {
        seam_call(seam, MEMBER_CALL_S1, &mut members[(member_ids[0] - 1) as usize], &[hit]);
        seam_call(seam, MEMBER_CALL_S2, &mut members[(member_ids[2] - 1) as usize], &[hit]);
    }
    seam_call(seam, MEMBER_CALL_S3, &mut members[(member_ids[1] - 1) as usize], &[arg]);
}

/// Premise values for the group tracker (globals in the
/// original).
pub struct TrackerPremise {
    pub now: f32,
    pub gate_set: bool,
    pub player: i64,
    pub fifteen: f32,
    pub one: f32,
    pub five: f32,
    pub limits: [f32; 4],
    pub when_of: Vec<f32>,
    pub forms_of: Vec<Vec<i64>>,
}

/// 0x007a8580 - the group tracker update: the active state
/// (modelled seam on this) is read first. When the elapsed
/// time (premise now minus the float at +0x2c) exceeds the
/// float at +0x30 and the premise gate is clear: set the update
/// stamp (modelled seam with the premise one constant); the
/// random value is the player's scale call (0x00700fc0 with
/// -1.0, float bits). Scan the members (premise pool): skip a
/// member with its word at +0xd0 positive, its word at +0x10
/// clear, or passing its check (0x0079e420). When the member
/// matches the player (0x007a3d70): take its time (0x007a2a90;
/// premise per member); a difference not below the premise
/// fifteen skips it; when the tracker was active, found is set
/// and the scan stops; else sum the values (premise chain: the
/// word at +0x9c, the float at +0xc8) of the member's entry
/// forms (premise) the player knows (0x007747d0 with the form;
/// the form's object is a modelled seam result - premise per
/// form); a positive sum with rnd / sum below the first limit
/// sets found and stops. When the member does not match: its
/// word at +0x154 must be 1; when active, a successful wrap
/// call (0x0079f1f0 with (player, the second limit)) sets
/// found and stops; when inactive, a failed wrap call with the
/// third limit skips it, the list-hit scan runs once (any
/// known form), the total grows by the member's sum call
/// (0x007a0910 with 0, float bits), and with a list hit a total
/// above the fourth limit times rnd sets found and stops.
/// When the active state changed: on found, the duration at
/// +0x28 zeroes and the active time (premise offset) takes
/// now; on lost, a zero duration sets the timer (modelled seam
/// with the premise five), else an elapsed duration (now minus
/// the float at +0x24 above the duration) clears the active
/// time to -FLT_MAX and the duration. Return the active state
/// (modelled seam). Outside the window, return the initial
/// state.
#[allow(clippy::too_many_arguments)]
pub fn und_7a8580(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    player: &mut Obj,
    members: &mut [Obj],
    forms: &mut [Obj],
    objs: &[Obj],
    member_ids: &[i64],
    p: &TrackerPremise,
    active_time_off: usize,
    form_obj: &[i64],
) -> bool {
    let was_active = seam_call(seam, IS_ACTIVE_S, this, &[]) != 0;
    if !(p.now - this.f32_at(0x2c) > this.f32_at(0x30)) || p.gate_set {
        return was_active;
    }
    seam_call(seam, SET_UPDATE_S, this, &[p.one.to_bits() as i64]);
    let mut found = false;
    let mut list_hit = false;
    let mut total = 0.0f32;
    let rnd = f32::from_bits(seam_call(seam, PLAYER_SCALE_T, player, &[(-1.0f32).to_bits() as i64]) as u32);
    for (mi, &m) in member_ids.iter().enumerate() {
        if m == 0 {
            continue;
        }
        let mo = &members[(m - 1) as usize];
        if mo.word(0xd0) > 0 || mo.word(0x10) == 0 {
            continue;
        }
        if seam_call(seam, MEMBER_CHECK_T, &mut members[(m - 1) as usize], &[]) != 0 {
            continue;
        }
        if seam_call(seam, MEMBER_CHECK_T2, &mut members[(m - 1) as usize], &[p.player]) != 0 {
            let when = p.when_of[mi];
            seam_call(seam, MEMBER_WHEN, &mut members[(m - 1) as usize], &[p.player]);
            let dt = p.now - when;
            if !(dt < p.fifteen) {
                continue;
            }
            if was_active {
                found = true;
                break;
            }
            let mut sum = 0.0f32;
            for &f in &p.forms_of[mi] {
                if seam_call(seam, PLAYER_CHECK_T, player, &[f]) != 0 {
                    let o = form_obj[(f - 1) as usize];
                    if o != 0 {
                        let st = objs[(o - 1) as usize].word(0x9c) as i64;
                        if st != 0 {
                            sum += objs[(st - 1) as usize].f32_at(0xc8);
                        }
                    }
                }
            }
            if sum > 0.0 {
                let ratio = rnd / sum;
                if ratio < p.limits[0] {
                    found = true;
                    break;
                }
            }
        } else {
            if members[(m - 1) as usize].word(0x154) != 1 {
                continue;
            }
            if was_active {
                if seam_call(seam, WRAP_CALL_T, &mut members[(m - 1) as usize], &[p.player, p.limits[1].to_bits() as i64]) != 0 {
                    found = true;
                    break;
                }
            } else {
                if seam_call(seam, WRAP_CALL_T, &mut members[(m - 1) as usize], &[p.player, p.limits[2].to_bits() as i64]) == 0 {
                    continue;
                }
                if !list_hit {
                    for &f in &p.forms_of[mi] {
                        if seam_call(seam, PLAYER_CHECK_T, player, &[f]) != 0 {
                            list_hit = true;
                            break;
                        }
                    }
                }
                let s = seam_call(seam, SUM_CALL_T, &mut members[(m - 1) as usize], &[0]);
                total += f32::from_bits(s as u32);
                if list_hit && total > p.limits[3] * rnd {
                    found = true;
                    break;
                }
            }
        }
    }
    if was_active != found {
        if found {
            this.set_f32(0x28, 0.0);
            this.set_f32(active_time_off, p.now);
        } else if this.f32_at(0x28) == 0.0 {
            seam_call(seam, SET_TIMER_S, this, &[p.five.to_bits() as i64]);
        } else if p.now - this.f32_at(0x24) > this.f32_at(0x28) {
            this.set_f32(active_time_off, -f32::MAX);
            this.set_f32(0x28, 0.0);
        }
    }
    seam_call(seam, IS_ACTIVE_S, this, &[]) != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fa0_no_object_no_check() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut heap = Obj::new(None);
        let mut actors = vec![Obj::new(None)];
        assert_eq!(
            und_7a7fa0(&mut seam, &mut heap, &mut actors, &mut [], &mut [], 1, 5, 1, &[0]),
            0
        );
    }
}
