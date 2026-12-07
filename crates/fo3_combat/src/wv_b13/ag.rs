//! Batch AG drafts (250-600-line bodies).
use super::Log;

// 0x007d3200: melee finish check: if the actor's anim object (getter
// chain, called three times) exists and its sub-field exists and that
// value != 1, return. a = getter A; target = getter B. If actor check
// false and pending state != 1, return. If !target: finish (a);
// return. b13 = target check A; b12 = target stage == 4; busy = false;
// if target sub-object: busy = its check. If destination range < 0:
// destination range = distance helper (getter A, getter B, 0).
// remaining = it. cur = getter A; if current range < 0: context =
// this.actor path context; current range = range helper (cur,
// context). range = it. moving = target virtual A or target virtual B
// or target field fc == 3 or target field 19c == 9 or target field fc
// == 5. If !(remaining > range) and !moving and !b12 and !busy: if
// ((random % 100 >= 5 || b13) and a check): return. Finish (a).
pub struct FinishRanges {
    pub destination_range: f32,
    pub current_range: f32,
}
#[allow(clippy::too_many_arguments)]
pub fn melee_finish_check(
    ranges: &mut FinishRanges,
    anim_blocked: bool,
    actor_check: bool,
    pending_state: u32,
    has_target: bool,
    target_check_a: bool,
    target_stage: i32,
    has_target_sub: bool,
    sub_busy: bool,
    dest_result: f32,
    current_result: f32,
    target_moving: bool,
    random_roll: u32,
    a_check: bool,
    log: &mut Log,
) {
    if anim_blocked {
        return;
    }
    if !actor_check && pending_state != 1 {
        return;
    }
    if !has_target {
        log.rec("finish(a)");
        return;
    }
    let b12 = target_stage == 4;
    let busy = has_target_sub && sub_busy;
    if ranges.destination_range < 0.0 {
        ranges.destination_range = dest_result;
        log.rec("distance_helper(a,b,0)");
    }
    let remaining = ranges.destination_range;
    if ranges.current_range < 0.0 {
        ranges.current_range = current_result;
        log.rec("range_helper(cur,ctx)");
    }
    let range = ranges.current_range;
    if !(remaining > range) && !target_moving && !b12 && !busy {
        if ((random_roll % 100) >= 5 || target_check_a) && a_check {
            return;
        }
    }
    log.rec("finish(a)");
}

// 0x007d4220: attack selection wrapper (mid-attack, distance, reach,
// target attacking, target post-attack, target recoiling, out power,
// out switch): attacker = getter A; target = getter B; *switch =
// false; attack = 0xff; weapon = owner weapon. If !target return
// 0xff. If attacker virtual (0x218) and attacker flag at 0x141: *power
// = false; else *power = power-decision helper (owner style, attacker
// value, recoiling, target virtual (0x230), 0). If field10 == 4: reach
// += global; if random % 100 < 2: reach += 100. within = within helper
// (distance, reach, 0). If !mid-attack: if *power: attack = power
// selection sibling (distance, reach, attacking, post, 0); if attack
// == 0xff and within: attack = weapon ? weapon attack : 0xff; if
// attack == 0xff: attack = attacker anim char check (1, global id, 0)
// == 'l' ? 0x1a : 0x20. Else if attacker anim state == 3: if *power:
// attack = power selection; if attack == 0xff and within: switch on
// attacker anim sub-state: 0x33 -> 0x26, 0x34 -> 0x2c, 0x35 -> 0x32,
// 0x36 -> 0x38, 0x37 -> 0x3e, 0x38 -> 0x44, 0x6c -> 0x1a, default:
// weapon attack if weapon and != 0xff else 0x20. *switch = true.
// Return attack.
pub struct AttackSelectOut {
    pub power: bool,
    pub switch: bool,
}
#[allow(clippy::too_many_arguments)]
pub fn attack_select(
    has_target: bool,
    attacker_v218: bool,
    attacker_flag141: bool,
    power_decision: bool,
    field10: i32,
    reach_in: f32,
    reach_global: f32,
    random_roll: u32,
    within: bool,
    mid_attack: bool,
    power_result: i32,
    weapon_attack: Option<i32>,
    anim_char_is_l: bool,
    anim_state: i32,
    anim_substate: i32,
    out: &mut AttackSelectOut,
    log: &mut Log,
) -> i32 {
    out.switch = false;
    let mut attack = 0xff;
    if !has_target {
        return attack;
    }
    out.power = if attacker_v218 && attacker_flag141 { false } else { power_decision };
    let mut reach = reach_in;
    if field10 == 4 {
        reach += reach_global;
        if (random_roll % 100) < 2 {
            reach += 100.0;
        }
    }
    let _ = reach;
    if !mid_attack {
        if out.power {
            attack = power_result;
            log.rec("power_selection(dist,reach,attacking,post,0)");
        }
        if attack == 0xff && within {
            attack = weapon_attack.unwrap_or(0xff);
            if attack == 0xff {
                attack = if anim_char_is_l { 0x1a } else { 0x20 };
            }
        }
    } else if anim_state == 3 {
        if out.power {
            attack = power_result;
            log.rec("power_selection(dist,reach,attacking,post,0)");
        }
        if attack == 0xff && within {
            attack = match anim_substate {
                0x33 => 0x26,
                0x34 => 0x2c,
                0x35 => 0x32,
                0x36 => 0x38,
                0x37 => 0x3e,
                0x38 => 0x44,
                0x6c => 0x1a,
                _ => match weapon_attack {
                    Some(w) if w != 0xff => w,
                    _ => 0x20,
                },
            };
            out.switch = true;
        }
    }
    attack
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finish_paths() {
        let mut log = Log::default();
        let mut r = FinishRanges { destination_range: 5.0, current_range: 10.0 };
        melee_finish_check(&mut r, false, true, 0, true, true, 0, false, false, 0.0, 0.0, false, 50, true, &mut log);
        assert!(log.0.is_empty());
        melee_finish_check(&mut r, false, true, 0, true, false, 0, false, false, 0.0, 0.0, false, 3, true, &mut log);
        assert_eq!(log.0, vec!["finish(a)"]);
    }

    #[test]
    fn select_normal() {
        let mut log = Log::default();
        let mut out = AttackSelectOut { power: false, switch: false };
        let a = attack_select(true, false, false, false, 0, 10.0, 0.0, 50, true, false, 0xff, None, true, 0, 0, &mut out, &mut log);
        assert_eq!(a, 0x1a);
        let mut out2 = AttackSelectOut { power: false, switch: false };
        let a2 = attack_select(true, false, false, false, 0, 10.0, 0.0, 50, true, true, 0xff, None, false, 3, 0x35, &mut out2, &mut log);
        assert_eq!(a2, 0x32);
        assert!(out2.switch);
    }
}
