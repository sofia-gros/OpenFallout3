//! Batch AH drafts (250-600-line bodies).
use crate::Log;

// 0x007d45b0: melee state-1 update: state != 1 returns. ctx = getter
// A; actor = getter B. If ctx check false: prev state = state; state
// = 3. target = ctx weapon-target (virtual chain); null returns. busy
// = false; if the getter-A anim chain (three calls) resolves and its
// sub value != 1: busy = true. If (target value (0) <= 0) and !busy:
// ctx clear call (0); prev = state; state = 3; return. is8 = actor ?
// actor stage == 8 : (uninitialized in canon when actor is null —
// that path is undefined behavior in the original and is not
// reproduced; the seam treats null actor as not state 8). If actor and
// is8: if busy return; ctx clear (0); prev = state; state = 3; call
// stage sibling; return. If busy return. Call finish-check sibling.
pub struct MeleeState1 {
    pub state: i32,
    pub prev_state: i32,
}
pub fn melee_state1_update(
    s: &mut MeleeState1,
    ctx_check: bool,
    has_target: bool,
    busy: bool,
    target_value: f32,
    has_actor: bool,
    actor_stage: i32,
    log: &mut Log,
) {
    if s.state != 1 {
        return;
    }
    if !ctx_check {
        s.prev_state = s.state;
        s.state = 3;
    }
    if !has_target {
        return;
    }
    if target_value <= 0.0 && !busy {
        log.rec("ctx_clear(0)");
        s.prev_state = s.state;
        s.state = 3;
        return;
    }
    let is8 = has_actor && actor_stage == 8;
    if has_actor && is8 {
        if busy {
            return;
        }
        log.rec("ctx_clear(0)");
        s.prev_state = s.state;
        s.state = 3;
        log.rec("stage_sibling()");
        return;
    }
    if busy {
        return;
    }
    log.rec("finish_check_sibling()");
}

// 0x007d4730: dodge/reaction decision: actor = getter A; target =
// getter B; null target returns. target2 = target stage == 2;
// condition = condition helper (target); chance = chance helper
// (style, (int) actor value A, actor value B, target2); if chance <
// 0: chance = 0. If flag50: chance += const A. If previous == 2:
// chance += const B. If target != player and !target flag f8: chance
// -= const C. If actor flag141: chance = 0. roll = (float)(random
// signed % 100 as unsigned). If roll <= chance: actor2 = actor stage
// == 2; if range < 0: range = distance helper (getters again);
// distance = range; r = reach getter; code = code helper (style,
// actor2, target2, distance, r, flag50, condition, options). If code
// nonzero: if actor anim present: action = 3; duration by code & 15:
// 2 -> action 4, duration from style pair (6c, 70); 4 -> action 5,
// pair (5c, 60); 8 -> action 6, pair (5c, 60); default pair (64, 68).
// If the group-kind helper (actor start action (action, 0, 0, 0)) ==
// action: time = actor action time (action); duration = clamp
// helper (time, duration); actor set flags (target2 && *global <
// shared double const ? code | 0x200 : code | 0x100); reaction timer
// set (duration); duration timer set (time); set mode (2). Else if
// the global debug byte: name by code bits (4 -> text A, 8 -> B, 1 ->
// C, else D); print (format, actor name, name). Else (roll > chance):
// if state != 1: duration from style pair (74, 78); reaction timer
// set (duration); a = getter A; a call A; a call B; fail-check
// sibling; set mode (1); return.
pub struct ReactionState {
    pub range: f32,
    pub mode: i32,
    pub reaction: f32,
    pub duration_timer: f32,
}
#[allow(clippy::too_many_arguments)]
pub fn reaction_decision(
    s: &mut ReactionState,
    has_target: bool,
    target_stage: i32,
    chance_base: f32,
    flag50: bool,
    const_a: f32,
    previous: i32,
    const_b: f32,
    target_is_player: bool,
    target_flagf8: bool,
    const_c: f32,
    actor_flag141: bool,
    roll_signed: i32,
    actor_stage: i32,
    distance_result: f32,
    code: u16,
    has_anim: bool,
    duration_pair: f32,
    clamped_duration: f32,
    group_matches: bool,
    action_time: f32,
    global_less: bool,
    debug_byte: bool,
    state: i32,
    fail_duration: f32,
    log: &mut Log,
) {
    if !has_target {
        return;
    }
    let target2 = target_stage == 2;
    let mut chance = chance_base;
    if chance < 0.0 {
        chance = 0.0;
    }
    if flag50 {
        chance += const_a;
    }
    if previous == 2 {
        chance += const_b;
    }
    if !target_is_player && !target_flagf8 {
        chance -= const_c;
    }
    if actor_flag141 {
        chance = 0.0;
    }
    let roll = ((roll_signed % 100) as u32) as f32;
    if roll <= chance {
        let _actor2 = actor_stage == 2;
        if s.range < 0.0 {
            s.range = distance_result;
            log.rec("distance_helper(a,b,0)");
        }
        log.rec("code_helper(style,actor2,target2,dist,reach,flag50,cond,options)");
        if code != 0 {
            if has_anim {
                let (action, _pair) = match code & 15 {
                    2 => (4, "6c70"),
                    4 => (5, "5c60"),
                    8 => (6, "5c60"),
                    _ => (3, "6468"),
                };
                log.rec("duration_helper(style_pair)");
                if group_matches {
                    let time = action_time;
                    // canon: duration = clamp helper (time, duration)
                    let duration = clamped_duration;
                    log.rec("clamp_helper(time,duration)");
                    let flags = if target2 && global_less { code | 0x200 } else { code | 0x100 };
                    log.rec(if flags & 0x200 != 0 { "actor_set_flags(code|0x200)" } else { "actor_set_flags(code|0x100)" });
                    s.reaction = duration;
                    s.duration_timer = time;
                    s.mode = 2;
                    log.rec("set_mode(2)");
                } else if debug_byte {
                    log.rec("print(attack_name)");
                }
            }
        }
    } else if state != 1 {
        s.reaction = fail_duration;
        log.rec("reaction_timer_set(style_pair_7478)");
        log.rec("actor_call_a()");
        log.rec("actor_call_b()");
        log.rec("fail_check_sibling()");
        s.mode = 1;
        log.rec("set_mode(1)");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state1_branches() {
        let mut log = Log::default();
        let mut s = MeleeState1 { state: 1, prev_state: 0 };
        melee_state1_update(&mut s, true, true, false, 0.0, true, 0, &mut log);
        assert_eq!(s.state, 3);
        let mut s2 = MeleeState1 { state: 1, prev_state: 0 };
        melee_state1_update(&mut s2, true, true, true, 5.0, true, 0, &mut log);
        assert_eq!(s2.state, 1);
        assert!(log.0.iter().all(|t| *t != "finish_check_sibling()"));
    }

    #[test]
    fn reaction_fail_branch() {
        let mut log = Log::default();
        let mut s = ReactionState { range: 1.0, mode: 0, reaction: 0.0, duration_timer: 0.0 };
        reaction_decision(&mut s, true, 0, 10.0, false, 0.0, 0, 0.0, true, true, 0.0, false, 99, 0, 0.0, 0, false, 0.0, 0.0, false, 0.0, false, false, 0, 2.5, &mut log);
        assert_eq!(s.mode, 1);
        assert_eq!(s.reaction, 2.5);
    }
}
