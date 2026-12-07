//! Batch AQ drafts (600+ line bodies).
use super::Log;

// 0x007d68f0: ranged attack update (the big one): attack = 255. If
// !weapon or !anim or !weapon projectile: Fail("Missing either
// weapon, animation, or weapon projectile"); return. If FOV > 0 and
// target and !FOV helper (actor, target position, FOV * degrees-to-
// radians 0.01745329238474369, 2pi): Fail("Target outside targeting
// FOV"); return. Destination via destination sibling (&dest, 0). If
// controller check holds: ready = false (ready is computed fresh
// per call from the process/actor checks). If state != 0 and !ready: stop
// sibling; state = 0. If ready: range helper fills (min, ideal, max);
// target position = dest; if target: z = target z; distance =
// (target pos - actor pos) squared length; if > max^2: ready = false.
// If combat state active: targeted point = dest. If active and state
// ready-check and ready: switch state: 1: if burst: if firing timer
// not started and aim heading != -FLT_MAX: duration = *setting;
// group = anim group (4); if its kind == 80 or 86: if sequence found
// in map: duration += group end (1) - start (0) (controller sequence
// -1's group). firing timer start (duration). If firing timer started
// and expired: stop sibling; cooldown start (*setting); state = 2. 2:
// if cooldown expired: combat state refresh; fire-call sibling
// (automatic); state = 1. default: suppressive reset; fire-call;
// state = 1. Else (not all active): switch state: 1: fire-call; state
// = 3; suppressive start (2). 2: if cooldown expired: fire-call;
// state = 3; suppressive start (2). 3: if suppressive expired: stop;
// state = 0. 0: if ready and !suppressive expired: fire-call; state =
// 3. If target and combat state ready-check: manager call (controller,
// 2, 0, 0). outside = false; if target: near = global * weapon range;
// if (actor pos - target pos) squared > near^2: outside = true.
// controller set-close (outside). If weapon arc > 0: angle = arc *
// deg2rad; if !actor pathing: angle *= *setting; if targeted point
// not zero and FOV helper (actor, &targeted, angle, FLT_MAX):
// set-aim (4) else set-aim (0). If state == 0: if target and !in
// cover and (active or (state flag and ready-check)): if targeted not
// zero or combat-state point call (&targeted): apply sibling
// (targeted, 2); else finish sibling. Else finish sibling. Return. If
// targeted point equals zero (the 730 variant): targeted = dest. If
// targeted not zero (770 variant): apply sibling (targeted, 4). If
// state == 2: return. If !can-fire sibling: return. If fire-delay
// timer not expired: return. fire = false; shots = 1; if automatic:
// can = true; shots = process attack-flag getter (actor); if anim
// group (4) check: seq state; if < 1 or >= 2: can = false. If can and
// shots: fire = true. Else: switch process attack state: 4: if anim
// sequence state (4) == 3: fire = true. -1: fire = true. If !fire:
// return. Firing location helper; hit = raycast helper (actor,
// projectile, 0, firing location, destination, &hit point, &hit ref,
// &fraction). If hit: can past = false; switch state: 1: if hit ref
// and is actor: hit actor = ref; if hit actor == target getter or
// group contains: can past = true. If !can past: explosive =
// projectile explosion; if explosive: delta = hit point - dest; if
// delta length <= explosion radius: can past = true. 3: if !hit ref
// or !is actor: if fraction > 0.5: can past = true. Else if ref actor
// and !dead and group contains: can past = true. If !can past: state
// = 0; stop sibling; suppressive reset; return. If can past: state
// set-blocked (0); else: if !state blocked: set-blocked (1); return.
// If explosion (weapon's): impact = targeted; if hit: impact = hit
// point; travel = travel helper (projectile, firing location, impact,
// 0, 0); if !explosion manager call (actor, explosion, &impact,
// travel): fire = false; if blocked timer not started: start
// (*setting); else if expired: state set-explosion (explosion). Else:
// set-explosion (0); blocked timer reset. If fire: switch anim kind:
// 51->38, 52->44, 53->50, 54->56, 55->62, 56->68, 108->26; default:
// weapon attack value != 255 ? it : 32. process set attack flag
// (shots); attacked = actor call (attack); if attacked and !automatic:
// min delay = weapon min * style min mult; max delay likewise; fire
// delay start (random in [min, max]). If explosion and explosion
// check: manager call (controller, 2, 4, 1).
pub struct RangedState {
    pub state: i32,
    pub ready: bool,
    pub targeted: [f32; 3],
    pub failure: Option<&'static str>,
}
#[allow(clippy::too_many_arguments)]
pub struct RangedInputs {
    pub has_weapon: bool,
    pub has_anim: bool,
    pub has_projectile: bool,
    pub fov: f32,
    pub has_target: bool,
    pub fov_ok: bool,
    pub process_is_ready: bool,
    pub actor_extra_ready: bool,
    pub controller_check_holds: bool,
    pub max_range: f32,
    pub actor_pos: [f32; 3],
    pub dest: [f32; 3],
    pub target_pos: [f32; 3],
    pub combat_active: bool,
    pub combat_ready: bool,
    pub burst: bool,
    pub firing_started: bool,
    pub firing_expired: bool,
    pub aim_heading_valid: bool,
    pub anim_group_kind: i32,
    pub seq_found: bool,
    pub seq_span: f32,
    pub cooldown_expired: bool,
    pub suppressive_expired: bool,
    pub automatic: bool,
    pub weapon_range: f32,
    pub near_factor: f32,
    pub arc: f32,
    pub actor_pathing: bool,
    pub arc_factor: f32,
    pub in_cover: bool,
    pub state_flag: bool,
    pub point_call_ok: bool,
    pub can_fire: bool,
    pub delay_expired: bool,
    pub shots: u8,
    pub group_check: bool,
    pub group_seq_state: i32,
    pub process_attack_state: i32,
    pub anim_seq_state4: i32,
    pub hit: Option<(bool, bool, f32, bool)>, // (ref is actor, ref is target-or-group, fraction, ref dead) simplified below
    pub hit_ref_is_actor: bool,
    pub hit_ref_is_friendly: bool,
    pub hit_ref_dead: bool,
    pub hit_fraction: f32,
    pub hit_delta_len: f32,
    pub explosion_radius: f32,
    pub has_explosion: bool,
    pub state_blocked: bool,
    pub explosion_call_ok: bool,
    pub blocked_timer_started: bool,
    pub blocked_timer_expired: bool,
    pub anim_kind: i32,
    pub weapon_attack_value: u32,
    pub attacked: bool,
}
pub fn ranged_attack_update(s: &mut RangedState, inp: &RangedInputs, log: &mut Log) {
    let mut attack: u32 = 255;
    if !inp.has_weapon || !inp.has_anim || !inp.has_projectile {
        s.failure = Some("Missing either weapon, animation, or weapon projectile");
        log.rec("fail(Missing either weapon, animation, or weapon projectile)");
        return;
    }
    if inp.fov > 0.0 && inp.has_target {
        let _angle = inp.fov * 0.01745329238474369f32;
        log.rec("fov_helper(actor,target_pos,fov_rad,2pi)");
        if !inp.fov_ok {
            s.failure = Some("Target outside targeting FOV");
            log.rec("fail(Target outside targeting FOV)");
            return;
        }
    }
    log.rec("destination_sibling(&dest,0)");
    // ready is a fresh local on every call: process ready or the actor
    // extra check, cleared when the controller check holds.
    let mut ready = inp.process_is_ready || inp.actor_extra_ready;
    if inp.controller_check_holds {
        ready = false;
    }
    if s.state != 0 && !ready {
        log.rec("stop_sibling()");
        s.state = 0;
    }
    if ready {
        log.rec("range_helper(controller,weapon,&min,&ideal,&max)");
        let mut tp = inp.dest;
        if inp.has_target {
            tp[2] = inp.target_pos[2];
        }
        let d = [tp[0] - inp.actor_pos[0], tp[1] - inp.actor_pos[1], tp[2] - inp.actor_pos[2]];
        let dist = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        if dist > inp.max_range * inp.max_range {
            ready = false;
        }
    }
    s.ready = ready;
    if inp.combat_active {
        s.targeted = inp.dest;
    }
    if inp.combat_active && inp.combat_ready && ready {
        match s.state {
            1 => {
                if inp.burst {
                    if !inp.firing_started && inp.aim_heading_valid {
                        let mut duration = 0.0f32;
                        log.rec("firing_duration(setting)");
                        if inp.anim_group_kind == 80 || inp.anim_group_kind == 86 {
                            if inp.seq_found {
                                duration += inp.seq_span;
                            }
                        }
                        let _ = duration;
                        log.rec("firing_timer_start(duration)");
                    }
                    if inp.firing_started && inp.firing_expired {
                        log.rec("stop_sibling()");
                        log.rec("cooldown_start(setting)");
                        s.state = 2;
                    }
                }
            }
            2 => {
                if inp.cooldown_expired {
                    log.rec("combat_refresh()");
                    log.rec("fire_call(automatic)");
                    s.state = 1;
                }
            }
            _ => {
                log.rec("suppressive_reset()");
                log.rec("fire_call(automatic)");
                s.state = 1;
            }
        }
    } else {
        match s.state {
            1 => {
                log.rec("fire_call(automatic)");
                s.state = 3;
                log.rec("suppressive_start(2)");
            }
            2 => {
                if inp.cooldown_expired {
                    log.rec("fire_call(automatic)");
                    s.state = 3;
                    log.rec("suppressive_start(2)");
                }
            }
            3 => {
                if inp.suppressive_expired {
                    log.rec("stop_sibling()");
                    s.state = 0;
                }
            }
            0 => {
                if ready && !inp.suppressive_expired {
                    log.rec("fire_call(automatic)");
                    s.state = 3;
                }
            }
            _ => {}
        }
    }
    if inp.has_target && inp.combat_ready {
        log.rec("manager_call(controller,2,0,0)");
    }
    let mut outside = false;
    if inp.has_target {
        let near = inp.near_factor * inp.weapon_range;
        let d = [inp.actor_pos[0] - inp.target_pos[0], inp.actor_pos[1] - inp.target_pos[1], inp.actor_pos[2] - inp.target_pos[2]];
        if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] > near * near {
            outside = true;
        }
    }
    log.rec(if outside { "set_close(true)" } else { "set_close(false)" });
    if inp.arc > 0.0 {
        let mut angle = inp.arc * 0.01745329238474369f32;
        if !inp.actor_pathing {
            angle *= inp.arc_factor;
        }
        let _ = angle;
        if s.targeted != [0.0; 3] {
            log.rec("fov_helper(actor,&targeted,angle,FLT_MAX)");
            log.rec(if inp.fov_ok { "set_aim(4)" } else { "set_aim(0)" });
        } else {
            log.rec("set_aim(0)");
        }
    }
    if s.state == 0 {
        if inp.has_target && !inp.in_cover && (inp.combat_active || (inp.state_flag && inp.combat_ready)) {
            if s.targeted != [0.0; 3] || inp.point_call_ok {
                log.rec("apply_sibling(targeted,2)");
            } else {
                log.rec("finish_sibling()");
            }
        } else {
            log.rec("finish_sibling()");
        }
        return;
    }
    if s.targeted == [0.0; 3] {
        s.targeted = inp.dest;
    }
    if s.targeted != [0.0; 3] {
        log.rec("apply_sibling(targeted,4)");
    }
    if s.state == 2 {
        return;
    }
    if !inp.can_fire {
        log.rec("can_fire_sibling()");
        return;
    }
    if !inp.delay_expired {
        return;
    }
    let mut fire = false;
    let mut shots = 1u8;
    if inp.automatic {
        let mut can = true;
        shots = inp.shots;
        log.rec("attack_flag_getter(actor)");
        if inp.group_check && (inp.group_seq_state < 1 || inp.group_seq_state >= 2) {
            can = false;
        }
        if can && shots != 0 {
            fire = true;
        }
    } else {
        match inp.process_attack_state {
            4 => {
                if inp.anim_seq_state4 == 3 {
                    fire = true;
                }
            }
            -1 => fire = true,
            _ => {}
        }
    }
    if !fire {
        return;
    }
    log.rec("firing_location_helper(&loc,actor)");
    log.rec("raycast_helper(actor,projectile,0,loc,dest,&hit,&ref,&fraction)");
    if inp.hit.is_some() {
        let mut can_past = false;
        match s.state {
            1 => {
                if inp.hit_ref_is_actor && inp.hit_ref_is_friendly {
                    can_past = true;
                }
                if !can_past && inp.has_explosion && inp.hit_delta_len <= inp.explosion_radius {
                    can_past = true;
                }
            }
            3 => {
                if !inp.hit_ref_is_actor {
                    if inp.hit_fraction > 0.5 {
                        can_past = true;
                    }
                } else if !inp.hit_ref_dead && inp.hit_ref_is_friendly {
                    can_past = true;
                }
                if !can_past {
                    s.state = 0;
                    log.rec("stop_sibling()");
                    log.rec("suppressive_reset()");
                    return;
                }
            }
            _ => {}
        }
        if can_past {
            log.rec("set_blocked(0)");
        } else {
            if !inp.state_blocked {
                log.rec("set_blocked(1)");
            }
            return;
        }
    }
    let mut fire2 = fire;
    if inp.has_explosion {
        log.rec("travel_helper(projectile,loc,impact,0,0)");
        if !inp.explosion_call_ok {
            log.rec("explosion_manager(actor,explosion,&impact,travel)");
            fire2 = false;
            if !inp.blocked_timer_started {
                log.rec("blocked_timer_start(setting)");
            } else if inp.blocked_timer_expired {
                log.rec("set_explosion(explosion)");
            }
        } else {
            log.rec("explosion_manager(actor,explosion,&impact,travel)");
            log.rec("set_explosion(0)");
            log.rec("blocked_timer_reset()");
        }
    }
    if fire2 {
        attack = match inp.anim_kind {
            51 => 38,
            52 => 44,
            53 => 50,
            54 => 56,
            55 => 62,
            56 => 68,
            108 => 26,
            _ => {
                if inp.weapon_attack_value != 255 {
                    inp.weapon_attack_value
                } else {
                    32
                }
            }
        };
        let _ = attack;
        log.rec("process_set_attack_flag(shots)");
        log.rec("actor_call(attack)");
        if inp.attacked && !inp.automatic {
            log.rec("fire_delay_start(random(min,max))");
        }
        if inp.has_explosion {
            log.rec("explosion_check()");
            log.rec("manager_call(controller,2,4,1)");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_inputs() -> RangedInputs {
        RangedInputs {
            has_weapon: true, has_anim: true, has_projectile: true, fov: 0.0, has_target: false,
            fov_ok: true, process_is_ready: true, actor_extra_ready: false, controller_check_holds: false, max_range: 1000.0, actor_pos: [0.0; 3],
            dest: [1.0, 0.0, 0.0], target_pos: [0.0; 3], combat_active: false, combat_ready: false,
            burst: false, firing_started: false, firing_expired: false, aim_heading_valid: false,
            anim_group_kind: 0, seq_found: false, seq_span: 0.0, cooldown_expired: false,
            suppressive_expired: true, automatic: false, weapon_range: 100.0, near_factor: 0.5,
            arc: 0.0, actor_pathing: false, arc_factor: 1.0, in_cover: false, state_flag: false,
            point_call_ok: false, can_fire: true, delay_expired: true, shots: 1, group_check: false,
            group_seq_state: 0, process_attack_state: -1, anim_seq_state4: 0, hit: None,
            hit_ref_is_actor: false, hit_ref_is_friendly: false, hit_ref_dead: false,
            hit_fraction: 0.0, hit_delta_len: 0.0, explosion_radius: 0.0, has_explosion: false,
            state_blocked: false, explosion_call_ok: true, blocked_timer_started: false,
            blocked_timer_expired: false, anim_kind: 0, weapon_attack_value: 255, attacked: false,
        }
    }

    #[test]
    fn missing_weapon_fails() {
        let mut log = Log::default();
        let mut s = RangedState { state: 0, ready: true, targeted: [0.0; 3], failure: None };
        let mut inp = base_inputs();
        inp.has_weapon = false;
        ranged_attack_update(&mut s, &inp, &mut log);
        assert!(s.failure.is_some());
    }

    #[test]
    fn state0_ready_to_suppressive() {
        let mut log = Log::default();
        let mut s = RangedState { state: 0, ready: true, targeted: [0.0; 3], failure: None };
        let mut inp = base_inputs();
        inp.suppressive_expired = false;
        ranged_attack_update(&mut s, &inp, &mut log);
        assert_eq!(s.state, 3);
    }
}
