//! Batch AP drafts (600+ line bodies).
use super::Log;

// 0x007d4c00: counterattack decision (distance, reach): state != 3
// returns. attacker = getter A; target = getter B; !target returns.
// Timer elapsed < 1 returns. Owner flag 124 false returns. Attacker
// process virtual (0x3f4) false returns. in-attack-anim = attacker
// anim object present ? anim-group check (its group) : false; if
// true: return. If attacker virtual (0x218) and attacker flag 141:
// return. If !owner check: return. If reach helper (attacker, target,
// 0) false: return. anim action = target stage; attacking = target
// check; mid = action == 4; post = action == 8 || 10; recoiling =
// target recoil check. attack = power-selection sibling (distance,
// reach, attacking, mid, 1). If attack != 0xff: if attack-allowed
// sibling (attack): roll = random % 100; if roll < style chance:
// chance = score helper A (style, owner value, attacker actor value
// (11), attacking, !owner weapon, post, target virtual (0x230),
// recoiling); percent = score helper B (style, 50, 50, false,
// attacking); max = max helper (100 - (chance + percent), *global);
// if chance > percent and chance > max: if LOS helper (attacker,
// target, attacker pos obj, target pos obj, 0, 30): attack sibling
// (attack, 0); counter sibling (0). Else: timer = now; timer field =
// timer.
#[allow(clippy::too_many_arguments)]
pub fn counterattack_decision(
    state: i32,
    has_target: bool,
    timer_elapsed: f32,
    flag124: bool,
    process_v3f4: bool,
    in_attack_anim: bool,
    attacker_v218: bool,
    attacker_flag141: bool,
    owner_check: bool,
    reach_ok: bool,
    target_action: i32,
    target_attacking: bool,
    target_recoiling: bool,
    attack: i32,
    attack_allowed: bool,
    roll: u32,
    style_chance: i32,
    chance: f32,
    percent: f32,
    max_value: f32,
    los_ok: bool,
    now: f32,
    timer_field: &mut f32,
    log: &mut Log,
) {
    if state != 3 {
        return;
    }
    if !has_target {
        return;
    }
    if timer_elapsed < 1.0 {
        return;
    }
    if !flag124 || !process_v3f4 {
        return;
    }
    if in_attack_anim {
        return;
    }
    if attacker_v218 && attacker_flag141 {
        return;
    }
    if !owner_check {
        return;
    }
    if !reach_ok {
        log.rec("reach_helper(attacker,target,0)");
        return;
    }
    log.rec("reach_helper(attacker,target,0)");
    let mid = target_action == 4;
    let post = target_action == 8 || target_action == 10;
    let _ = (mid, post, target_recoiling);
    log.rec("attack_select(distance,reach,attacking,mid,1)");
    if attack != 0xff && attack_allowed {
        log.rec("attack_allowed(attack)");
        if (roll % 100) < style_chance as u32 {
            log.rec("score_chance(style,...)");
            log.rec("score_percent(style,50,50,false,attacking)");
            log.rec("max_helper(100-(chance+percent),global)");
            if chance > percent && chance > max_value {
                if los_ok {
                    log.rec("los_helper(attacker,target,pos,pos,0,30)");
                    log.rec("attack_sibling(attack,0)");
                    log.rec("counter_sibling(0)");
                } else {
                    log.rec("timer_assign(now)");
                    *timer_field = now;
                }
            }
        }
    }
}

// 0x007d4ec0: melee attack decision: state != 3 or no target returns.
// Controller busy check returns. attack field = 0xff. distance =
// distance sibling; reach = reach sibling. anim = attacker anim;
// attacker action; target action. follow-through = anim group (4)
// check; recoiling = anim sequence state (4) == 3; post = attacker
// action 8/10; target attacking; target mid = action 4; target post =
// 8/10; target in combat; target blocking. If within-range sibling
// (distance, reach, 0): attack score = score helper A (style, owner
// value, attacker value (11), target attacking, weapon == null,
// target post, target knocked, target blocking). If !target in combat
// and target != player: score += 100. If last-attack elapsed > 5:
// score += 100. block score = score helper B (style, 50, 50, false,
// target attacking). target down = paralyzed || knocked ||
// unconscious || sleeping || restrained. target weapon = target
// weapon getter; if down or !target weapon-check or (weapon and
// weapon is ranged): block = 0. can attack = (follow-through and
// attack score > 0) ? true : attacker process ready-for-anim. If
// !can attack or !owner check: attack score = 0; if !owner check:
// block = 0. If (follow-through and !recoiling) or maneuver == 4 or
// post: block = 0. If !anim char check (0x8b): block = 0. hold =
// max-helper (100 - (attack + block), global). If follow-through and
// !recoiling: hold = 0. If prev state == 2: hold = 0. sum = (int)
// (attack + block + hold); roll = (float)(random % (sum > 0 ? sum :
// 100)). If roll < attack score: if controller flag: attacker clear
// (false); if state == 1: set combat state (3). power = false; switch
// = false; attack = attack-select sibling (follow, distance, reach,
// t-attacking, t-mid, t-post, &power, &switch); if attack != 0xff: if
// target node present: manager call (controller, 2, power ? 1 : 0,
// 0); attack sibling (attack, switch). Else if block > 0 and (attack
// + block) > roll: attacker clear (true); set combat state (1). Else:
// if prev state != 2: set combat state (2); hold time = random range
// (style hold min, style hold max); timer start (time).
#[allow(clippy::too_many_arguments)]
pub fn melee_attack_decision(
    state: i32,
    has_target: bool,
    controller_busy: bool,
    distance: f32,
    reach: f32,
    attacker_action: i32,
    target_action: i32,
    follow_through: bool,
    recoiling: bool,
    target_attacking: bool,
    target_in_combat: bool,
    target_is_player: bool,
    target_blocking: bool,
    within: bool,
    mut attack_score: f32,
    last_attack_elapsed: f32,
    mut block_score: f32,
    target_down: bool,
    target_weapon_check: bool,
    target_weapon_ranged: bool,
    process_ready: bool,
    owner_check: bool,
    maneuver: i32,
    anim_char_8b: bool,
    global_hold: f32,
    prev_state: i32,
    roll_raw: u32,
    controller_flag: bool,
    attack: i32,
    do_power: bool,
    do_switch: bool,
    target_has_node: bool,
    hold_time: f32,
    attack_field: &mut i32,
    combat_state: &mut i32,
    log: &mut Log,
) {
    if state != 3 || !has_target {
        return;
    }
    if controller_busy {
        return;
    }
    *attack_field = 0xff;
    log.rec("distance_sibling()");
    log.rec("reach_sibling()");
    let _ = (distance, reach);
    let post = attacker_action == 8 || attacker_action == 10;
    let _t_mid = target_action == 4;
    let _t_post = target_action == 8 || target_action == 10;
    if !within {
        log.rec("within_range(distance,reach,0)");
        return;
    }
    log.rec("within_range(distance,reach,0)");
    log.rec("score_attack(style,...)");
    if !target_in_combat && !target_is_player {
        attack_score += 100.0;
    }
    if last_attack_elapsed > 5.0 {
        attack_score += 100.0;
    }
    log.rec("score_block(style,50,50,false,t_attacking)");
    if target_down || !target_weapon_check || target_weapon_ranged {
        block_score = 0.0;
    }
    let can_attack = if follow_through && attack_score > 0.0 { true } else { process_ready };
    if !can_attack || !owner_check {
        attack_score = 0.0;
        if !owner_check {
            block_score = 0.0;
        }
    }
    if (follow_through && !recoiling) || maneuver == 4 || post {
        block_score = 0.0;
    }
    if !anim_char_8b {
        block_score = 0.0;
    }
    let mut hold_score = if 100.0 - (attack_score + block_score) > global_hold { 100.0 - (attack_score + block_score) } else { global_hold };
    let _ = &mut hold_score;
    if follow_through && !recoiling {
        hold_score = 0.0;
    }
    if prev_state == 2 {
        hold_score = 0.0;
    }
    let sum = (attack_score + block_score + hold_score) as i32;
    let roll = (roll_raw % (if sum > 0 { sum } else { 100 }) as u32) as f32;
    if roll < attack_score {
        if controller_flag {
            log.rec("attacker_clear(false)");
            if state == 1 {
                *combat_state = 3;
                log.rec("set_combat_state(3)");
            }
        }
        log.rec("attack_select_wrapper(follow,dist,reach,...)");
        if attack != 0xff && target_has_node {
            log.rec(if do_power { "manager_call(controller,2,1,0)" } else { "manager_call(controller,2,0,0)" });
            let _ = do_switch;
            log.rec("attack_sibling(attack,switch)");
        }
    } else if block_score > 0.0 && (attack_score + block_score) > roll {
        log.rec("attacker_clear(true)");
        *combat_state = 1;
        log.rec("set_combat_state(1)");
    } else if prev_state != 2 {
        *combat_state = 2;
        log.rec("set_combat_state(2)");
        let _ = hold_time;
        log.rec("hold_range(style_min,style_max)");
        log.rec("timer_start(hold_time)");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_gate() {
        let mut log = Log::default();
        let mut timer = 5.0f32;
        counterattack_decision(3, true, 0.5, true, true, false, false, false, true, true, 4, false, false, 1, true, 0, 100, 90.0, 10.0, 5.0, true, 0.0, &mut timer, &mut log);
        assert_eq!(log.0.len(), 0); // timer gate returns first
    }

    #[test]
    fn melee_hold_branch() {
        let mut log = Log::default();
        let (mut af, mut cs) = (0i32, 3i32);
        melee_attack_decision(3, true, false, 10.0, 10.0, 0, 0, false, false, false, true, false, false, true, 10.0, 0.0, 0.0, false, true, false, true, true, 0, true, 0.0, 0, 99, false, 0xff, false, false, true, 1.0, &mut af, &mut cs, &mut log);
        assert_eq!(af, 0xff);
        assert_eq!(cs, 2);
    }
}
