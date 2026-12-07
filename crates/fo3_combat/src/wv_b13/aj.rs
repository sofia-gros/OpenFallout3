//! Batch AJ drafts (250-600-line bodies).
use super::Log;

// 0x007d7bf0: cover procedure update: if the combat location check
// fails: fail ("Cover Location no longer exists"); return. actor =
// getter A; target = getter B; combat = manager combat; group =
// manager group. evaluated = false; changed = false; can_fire =
// location can-fire; active = manager active. If reevaluate timer not
// started: start (1). Else if expired: start (1); evaluated = true;
// if state != 0: if combat is group: reachable = combat reach check
// (location direction, cover position, target, 1); if !reachable and
// state != 7: actor clear call; finish sibling; state = 7; holding
// start (2); changed = true. Else: if (target pos - cover pos) length
// squared > 589824 and group LOS (target): location set flag (1).
// State machine:
// 0: location occupied = false; compute positions helper (manager,
// location, cover, fire); look = fire; height = active ? actor height
// A (false) : actor height B; look.z = height * 0.75 + look.z; build
// request to cover; if submit fails: fail ("Cannot setup path to
// Cover position"); return. state = 6; if location direction check:
// apply sibling (look, 3). state sibling (3).
// 1: if !actor check A: if combat stamp elapsed > 0.5 and actor value
// < *global: actor call; else if wait timer expired check: request to
// fire position; submit fail -> fail ("Cannot setup path to Fire
// position"); if location direction: finish sibling; apply sibling
// (target aim, 1); state = 2; state sibling (can_fire && active ? 2 :
// 1).
// 2: if actor pathing check: fail (actor check B ? "Pathing failed
// while moving out" : "Path Building failed to move out"); return. If
// actor arrived check: state = 3; finish sibling; out-wait start
// (style value).
// 3: stamp = combat stamp; if stamp > wait start: state = 4; firing
// start (style value); blocked reset. Else if out-wait expired: combat
// call (0); fail ("Waited out of cover without firing"); return. Else
// if out-wait elapsed > 2 and !group and group LOS: combat call (0);
// fail ("Waited out of cover and group member has LOS on target");
// return. If combat blocked: if blocked timer not running: blocked
// start (2); else if blocked expired: combat call (1); fail ("Waited
// out of cover but was blocked"); return.
// 4: attack time = actor value; if attack time < *global or actor
// check A or firing expired: request to cover; submit fail -> fail
// ("Cannot setup path to move back to Cover position"); state sibling
// (can_fire && active ? 2 : 1); state = 5.
// 5: if actor pathing: fail (moving-in variants); return. If arrived:
// state = 1; finish sibling; state sibling (2); wait start (style).
// Else: dist = squared distance actor->cover via the delta helper; if
// dist < 1024: state = 6; if direction: apply (look, 3); state
// sibling (1).
// 6: if pathing: fail (rotating variants); return. If arrived: state
// = 1; state sibling (2); wait start (style).
// 7: if evaluated and !changed: request to cover; submit fail -> fail
// (move-back text); state sibling (can_fire && active ? 2 : 1); state
// = 5. Else if holding expired: combat call (0); fail ("Target has
// LOS on Cover position"); return. Else if holding elapsed > holding
// duration / 4: delta = actor pos - target pos; if squared length <
// 262144: combat call (0); fail ("Target has LOS on Cover position")
// (no return in canon — falls out of the switch).
pub struct CoverState {
    pub state: i32,
    pub failure: Option<&'static str>,
}
#[allow(clippy::too_many_arguments)]
pub fn cover_update(
    s: &mut CoverState,
    location_exists: bool,
    reevaluate_started: bool,
    reevaluate_expired: bool,
    is_group: bool,
    reachable: bool,
    far_los: bool,
    submit_ok: bool,
    direction_check: bool,
    active: bool,
    actor_check_a: bool,
    stamp_elapsed: f32,
    actor_value: f32,
    global_wait: f32,
    wait_expired: bool,
    actor_pathing: bool,
    actor_check_b: bool,
    actor_arrived: bool,
    stamp_after_wait: bool,
    outwait_expired: bool,
    outwait_elapsed: f32,
    group_los: bool,
    combat_blocked: bool,
    blocked_running: bool,
    blocked_expired: bool,
    attack_time: f32,
    global_attack: f32,
    firing_expired: bool,
    dist_sq: f32,
    holding_expired: bool,
    holding_elapsed: f32,
    holding_duration: f32,
    delta_sq: f32,
    can_fire: bool,
    log: &mut Log,
) {
    if !location_exists {
        s.failure = Some("Cover Location no longer exists");
        log.rec("fail(Cover Location no longer exists)");
        return;
    }
    let mut evaluated = false;
    let mut changed = false;
    if !reevaluate_started {
        log.rec("reevaluate_start(1)");
    } else if reevaluate_expired {
        log.rec("reevaluate_start(1)");
        evaluated = true;
        if s.state != 0 {
            if is_group {
                if !reachable && s.state != 7 {
                    log.rec("actor_clear()");
                    log.rec("finish_sibling()");
                    s.state = 7;
                    log.rec("holding_start(2)");
                    changed = true;
                }
            } else if far_los {
                log.rec("location_set_flag(1)");
            }
        }
    }
    let fail = |s: &mut CoverState, msg: &'static str, log: &mut Log| {
        s.failure = Some(msg);
        log.rec(msg);
    };
    match s.state {
        0 => {
            log.rec("compute_positions()");
            log.rec("request_fill(cover)");
            if !submit_ok {
                fail(s, "Cannot setup path to Cover position", log);
                return;
            }
            log.rec("actor_submit()");
            s.state = 6;
            if direction_check {
                log.rec("apply_sibling(look,3)");
            }
            log.rec("state_sibling(3)");
        }
        1 => {
            if !actor_check_a {
                if stamp_elapsed > 0.5 && actor_value < global_wait {
                    log.rec("actor_call_7750()");
                } else if wait_expired {
                    log.rec("request_fill(fire)");
                    if !submit_ok {
                        fail(s, "Cannot setup path to Fire position", log);
                        return;
                    }
                    log.rec("actor_submit()");
                    if direction_check {
                        log.rec("finish_sibling()");
                    }
                    log.rec("apply_sibling(target_aim,1)");
                    s.state = 2;
                    log.rec(if can_fire && active { "state_sibling(2)" } else { "state_sibling(1)" });
                }
            }
        }
        2 => {
            if actor_pathing {
                fail(s, if actor_check_b { "Pathing failed while moving out" } else { "Path Building failed to move out" }, log);
                return;
            }
            if actor_arrived {
                s.state = 3;
                log.rec("finish_sibling()");
                log.rec("outwait_start(style)");
            }
        }
        3 => {
            if stamp_after_wait {
                s.state = 4;
                log.rec("firing_start(style)");
                log.rec("blocked_reset()");
            } else if outwait_expired {
                log.rec("combat_call(0)");
                fail(s, "Waited out of cover without firing", log);
                return;
            } else if outwait_elapsed > 2.0 && !is_group && group_los {
                log.rec("combat_call(0)");
                fail(s, "Waited out of cover and group member has LOS on target", log);
                return;
            }
            if combat_blocked {
                if !blocked_running {
                    log.rec("blocked_start(2)");
                } else if blocked_expired {
                    log.rec("combat_call(1)");
                    fail(s, "Waited out of cover but was blocked", log);
                    return;
                }
            }
        }
        4 => {
            if attack_time < global_attack || actor_check_a || firing_expired {
                log.rec("request_fill(cover)");
                if !submit_ok {
                    fail(s, "Cannot setup path to move back to Cover position", log);
                    return;
                }
                log.rec("actor_submit()");
                log.rec(if can_fire && active { "state_sibling(2)" } else { "state_sibling(1)" });
                s.state = 5;
            }
        }
        5 => {
            if actor_pathing {
                fail(s, if actor_check_b { "Pathing failed while moving in" } else { "Path Building failed to move in" }, log);
                return;
            }
            if actor_arrived {
                s.state = 1;
                log.rec("finish_sibling()");
                log.rec("state_sibling(2)");
                log.rec("wait_start(style)");
            } else if dist_sq < 1024.0 {
                s.state = 6;
                if direction_check {
                    log.rec("apply_sibling(look,3)");
                }
                log.rec("state_sibling(1)");
            }
        }
        6 => {
            if actor_pathing {
                fail(s, if actor_check_b { "Pathing failed while moving in and rotating" } else { "Path Building failed to move in and rotate" }, log);
                return;
            }
            if actor_arrived {
                s.state = 1;
                log.rec("state_sibling(2)");
                log.rec("wait_start(style)");
            }
        }
        7 => {
            if evaluated && !changed {
                log.rec("request_fill(cover)");
                if !submit_ok {
                    fail(s, "Cannot setup path to move back to Cover position", log);
                    return;
                }
                log.rec("actor_submit()");
                log.rec(if can_fire && active { "state_sibling(2)" } else { "state_sibling(1)" });
                s.state = 5;
            } else if holding_expired {
                log.rec("combat_call(0)");
                fail(s, "Target has LOS on Cover position", log);
                return;
            } else if holding_elapsed > holding_duration / 4.0 {
                if delta_sq < 262144.0 {
                    log.rec("combat_call(0)");
                    s.failure = Some("Target has LOS on Cover position");
                    log.rec("Target has LOS on Cover position");
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base(state: i32) -> CoverState {
        CoverState { state, failure: None }
    }

    #[test]
    fn cover_state0_to_6() {
        let mut log = Log::default();
        let mut s = base(0);
        cover_update(&mut s, true, false, false, false, true, false, true, true, false, false, 0.0, 0.0, 0.0, false, false, false, false, false, false, 0.0, false, false, false, false, 0.0, 0.0, false, 0.0, false, 0.0, 0.0, 0.0, false, &mut log);
        assert_eq!(s.state, 6);
        assert!(s.failure.is_none());
    }

    #[test]
    fn cover_missing_location() {
        let mut log = Log::default();
        let mut s = base(1);
        cover_update(&mut s, false, false, false, false, true, false, true, false, false, false, 0.0, 0.0, 0.0, false, false, false, false, false, false, 0.0, false, false, false, false, 0.0, 0.0, false, 0.0, false, 0.0, 0.0, 0.0, false, &mut log);
        assert_eq!(s.failure, Some("Cover Location no longer exists"));
    }

    #[test]
    fn cover_state2_fail() {
        let mut log = Log::default();
        let mut s = base(2);
        cover_update(&mut s, true, true, false, false, true, false, true, false, false, false, 0.0, 0.0, 0.0, false, true, true, false, false, false, 0.0, false, false, false, false, 0.0, 0.0, false, 0.0, false, 0.0, 0.0, 0.0, false, &mut log);
        assert_eq!(s.failure, Some("Pathing failed while moving out"));
    }
}
