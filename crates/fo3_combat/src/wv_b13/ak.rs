//! Batch AK drafts (250-600-line bodies).
use crate::Log;

// 0x007d9f60: evade procedure update: actor = getter A; controller =
// context controller. State 0: actor position copy; build flee
// request; init from actor; set initial heading (actor radius (0));
// set flag a0 true; if actor is creature: set cant-open-doors (base
// form can-swim). destination = 0. Location switch: 14: manager call
// (context, 2, 5, 1); request set b0 (128); if actor position-out
// fails: request set no-destination; else request set destination
// (location from target position, actor as ref); destination = avoid
// search (actor position, actor, -1); destination = movement helper
// (actor, &actor position, 384, destination, 0). 10/12: request set
// b0 (global const); set no-destination; destination = movement
// helper B (actor, 0). request finalize (destination); request set
// flag 9b true; if actor submit fails: set failed ("Cannot setup
// evade path"); break (state unchanged). state = 1; state sibling
// (3). State 1: if actor pathing check: if !actor check B: if
// location == 12: controller call (0). controller reset call; set
// failed (actor check B ? "Pathing failed while evading" : "Path
// Building failed to evade") — check B is called a second time for
// the message. Else if actor arrived: controller found call (actor
// world location, location); set done.
pub struct EvadeState {
    pub state: i32,
    pub failure: Option<&'static str>,
    pub done: bool,
}
#[allow(clippy::too_many_arguments)]
pub fn evade_update(
    s: &mut EvadeState,
    location: i32,
    is_creature: bool,
    can_swim: bool,
    position_ok: bool,
    submit_ok: bool,
    actor_pathing: bool,
    actor_check_b: bool,
    actor_arrived: bool,
    log: &mut Log,
) {
    match s.state {
        0 => {
            log.rec("flee_request_init(actor)");
            log.rec("set_heading(actor_radius(0))");
            log.rec("set_flag_a0(true)");
            if is_creature {
                log.rec(if can_swim { "set_cant_open_doors(true)" } else { "set_cant_open_doors(false)" });
            }
            match location {
                14 => {
                    log.rec("manager_call(ctx,2,5,1)");
                    log.rec("request_set_b0(128)");
                    if !position_ok {
                        log.rec("request_no_destination()");
                    } else {
                        log.rec("request_set_destination(target_pos,actor)");
                    }
                    log.rec("avoid_search(&pos,actor,-1)");
                    log.rec("movement_helper(actor,&pos,384,dest,0)");
                }
                10 | 12 => {
                    log.rec("request_set_b0(global)");
                    log.rec("request_no_destination()");
                    log.rec("movement_helper_b(actor,0)");
                }
                _ => {}
            }
            log.rec("request_finalize(destination)");
            log.rec("request_set_flag_9b(true)");
            if !submit_ok {
                s.failure = Some("Cannot setup evade path");
                log.rec("set_failed(Cannot setup evade path)");
                return;
            }
            log.rec("actor_submit(&request)");
            s.state = 1;
            log.rec("state_sibling(3)");
        }
        1 => {
            if actor_pathing {
                if !actor_check_b && location == 12 {
                    log.rec("controller_call(0)");
                }
                log.rec("controller_reset()");
                s.failure = Some(if actor_check_b { "Pathing failed while evading" } else { "Path Building failed to evade" });
                log.rec("set_failed(msg)");
            } else if actor_arrived {
                log.rec("controller_found(world,location)");
                s.done = true;
                log.rec("set_done()");
            }
        }
        _ => {}
    }
}

// 0x007da3d0: hide procedure update: actor = owner field bc; enemy =
// owner target; combat state = owner state helper. State 0: found =
// state location check (hiding); if found: hiding active = true;
// compute positions (owner, hiding, &destination, &rotation);
// rotation.z += angle helper (enemy ? enemy : actor, 2, 0). Else:
// destination = actor position; if enemy: rotation = result helper
// (enemy, 2). delta = actor position - destination; if found and
// delta length (the 2-norm helper) > 625: state sibling (3); build
// request (destination, actor cell, actor object, 0, null); request
// set heading (actor speed (0)); if submit fails: fail ("Cannot
// setup path to hiding location"); return. state = 1. Else: clock
// set (duration); if enemy: apply sibling (rotation, 3); state
// sibling (2); state = 2. State 1: state sibling (3); if actor
// pathing: fail (moving variants); return. If arrived: clock set;
// apply (rotation, 3); state sibling (2); state = 2. State 2: if
// clock expired: if reset flag: state call (0); set state (finish);
// return. should-end block: should = false; time = clock elapsed +
// 1; if time < combat time: should = true; if should: cover = state
// cover; if cover and cover kind == 1 and cover distance to actor
// world < 4096: should = false. If should: if state ready: if !keep:
// state-getter call (1); state turn (false); set state; return. If
// enemy: if actor world distance to enemy world < *global^2:
// same end sequence; return. If state timer elapsed > time:
// state-getter call (1); turn (false); set state.
pub struct HideState {
    pub state: i32,
    pub failure: Option<&'static str>,
    pub finished: bool,
}
#[allow(clippy::too_many_arguments)]
pub fn hide_update(
    s: &mut HideState,
    found: bool,
    has_enemy: bool,
    delta_len: f32,
    submit_ok: bool,
    actor_pathing: bool,
    actor_check_b: bool,
    actor_arrived: bool,
    clock_expired: bool,
    reset_flag: bool,
    clock_elapsed: f32,
    combat_time: f32,
    cover_kind: Option<i32>,
    cover_dist: f32,
    state_ready: bool,
    keep: bool,
    world_dist: f32,
    global_value: f32,
    timer_elapsed: f32,
    log: &mut Log,
) {
    match s.state {
        0 => {
            log.rec("state_location_check(hiding)");
            if found {
                log.rec("compute_positions()");
                log.rec("rotation_z_add(angle_helper)");
            } else {
                log.rec("destination_assign(actor_pos)");
                if has_enemy {
                    log.rec("rotation_assign(result_helper(enemy,2))");
                }
            }
            if found && delta_len > 625.0 {
                log.rec("state_sibling(3)");
                log.rec("request_fill(destination)");
                log.rec("request_set_heading(actor_speed(0))");
                if !submit_ok {
                    s.failure = Some("Cannot setup path to hiding location");
                    log.rec("fail(Cannot setup path to hiding location)");
                    return;
                }
                log.rec("actor_submit()");
                s.state = 1;
            } else {
                log.rec("clock_set(duration)");
                if has_enemy {
                    log.rec("apply_sibling(rotation,3)");
                }
                log.rec("state_sibling(2)");
                s.state = 2;
            }
        }
        1 => {
            log.rec("state_sibling(3)");
            if actor_pathing {
                s.failure = Some(if actor_check_b { "Pathing failed while moving to hiding location" } else { "Path Building failed to hiding location" });
                log.rec("fail(msg)");
                return;
            }
            if actor_arrived {
                log.rec("clock_set(duration)");
                log.rec("apply_sibling(rotation,3)");
                log.rec("state_sibling(2)");
                s.state = 2;
            }
        }
        2 => {
            if clock_expired {
                if reset_flag {
                    log.rec("state_call(0)");
                }
                s.finished = true;
                log.rec("set_state()");
                return;
            }
            let mut should = false;
            let time = clock_elapsed + 1.0;
            if time < combat_time {
                should = true;
            }
            if should {
                if cover_kind == Some(1) && cover_dist < 4096.0 {
                    should = false;
                }
            }
            if should {
                if state_ready {
                    if !keep {
                        log.rec("state_call(1)");
                        log.rec("state_turn(false)");
                        s.finished = true;
                        log.rec("set_state()");
                        return;
                    }
                    if has_enemy && world_dist < global_value * global_value {
                        log.rec("state_call(1)");
                        log.rec("state_turn(false)");
                        s.finished = true;
                        log.rec("set_state()");
                        return;
                    }
                }
                if timer_elapsed > time {
                    log.rec("state_call(1)");
                    log.rec("state_turn(false)");
                    s.finished = true;
                    log.rec("set_state()");
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evade_setup_fail() {
        let mut log = Log::default();
        let mut s = EvadeState { state: 0, failure: None, done: false };
        evade_update(&mut s, 12, false, false, true, false, false, false, false, &mut log);
        assert_eq!(s.failure, Some("Cannot setup evade path"));
        assert_eq!(s.state, 0);
    }

    #[test]
    fn hide_found_far() {
        let mut log = Log::default();
        let mut s = HideState { state: 0, failure: None, finished: false };
        hide_update(&mut s, true, true, 700.0, true, false, false, false, false, false, 0.0, 0.0, None, 0.0, false, false, 0.0, 1.0, 0.0, &mut log);
        assert_eq!(s.state, 1);
        let mut s2 = HideState { state: 0, failure: None, finished: false };
        hide_update(&mut s2, true, true, 100.0, true, false, false, false, false, false, 0.0, 0.0, None, 0.0, false, false, 0.0, 1.0, 0.0, &mut log);
        assert_eq!(s2.state, 2);
    }
}
