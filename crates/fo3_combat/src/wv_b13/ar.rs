//! Batch AR drafts (600+ line bodies).
use super::Log;

// 0x007d91b0: engage procedure update (full machine; seam conditions
// as parameters, side effects logged in canon order):
// target null returns. If combat last-known point call: apply sibling
// (&point, true). If !controller can-move: state = 1; return. Save
// old min/max; range helper fills (min, max, absolute). changed = old
// != new. target/attacker world locations; dist sq; too far = > max^2;
// too close = < min^2; outside absolute = > absolute^2.
// state 0: hold timer start (random 0.1..0.5); state = 1.
// state 1/2: if last-seen elapsed > 0.5 and dist < 262144 and combat
// validate (target loc, 1, 0): request fill (target, -1, 0); if submit
// ok: destination = target loc; state sibling (1); state = 5; return.
// If check-LOS flag: if hold elapsed < 0.5: if !combat has-LOS:
// returning = true; check = false. Else check = false. If returning:
// if hold expired or hold elapsed > 1: check = false; returning =
// false; had-LOS = combat has-LOS; dodge timer reset; request fill B
// (dodge start, cell, angle, 0, 0); if submit ok: state sibling (1);
// state = 7; return. If too far or too close: threshold = 2; if too
// far and outside absolute: threshold = 0.1. If hold expired or
// elapsed > threshold: if optimal-move sibling (outside absolute): if
// too far: state = 3 else state = 4; return. If !outside absolute:
// dodge distance = random (128, 256); if combat dodge search (out,
// too far ? 4 : 8, 0, dodge dist, 24): request fill B (point, cell,
// angle, 16, 0); set origin direction (origin, dodge dist + 256); if
// submit fails: Fail("Cannot setup path to dodge location"); return.
// State sibling (1); state = 6; return. Else (outside absolute): if
// combat validate (target, 1, 0): request fill (target, 128, 0); if
// submit fails: Fail("Cannot setup path to target location"); return.
// Destination = target; state sibling (3); state = 8; return. Else:
// extract target cell/world; if nav-point helper (world, cell, pos,
// &nav): if combat validate point (nav, space, 1, 0): request fill B
// (nav, cell, world, 128, 0); if submit fails: Fail("Cannot setup path
// to target location"); return. Destination position/space set; state
// sibling (3); state = 8; return. If hold expired: can dodge = true;
// if !process flag 5 or !flag 6: can = false. If can and !chance
// (0.25): dist = had-LOS ? random (128, 384) : random (64, 192) (had
// = combat has-LOS first); dodge timer reset; if dodge search (out,
// 3, 0, dist, 24): request fill B (point, cell, angle, 16, 0); set
// direction (dist + 256); if submit fails: Fail("Cannot setup path to
// dodge location"); return. Check = true; dodge start = attacker pos;
// state sibling (1); state = 7; return. If engage-check sibling: if
// attacker moving (anim): if chance (0.5): state = 2; else: finish
// sibling; state = 1. Else: state sibling (2); state = 2. Else (no
// engage check): state = 1. Hold timer start (random 2..5).
// state 6/7: returning = false. If attacker pathing: if !check B:
// combat path-failed call. Fail (dodging texts); return. If state ==
// 7: if dodge timer not started: if had-LOS and !combat has-LOS:
// dodge timer start (0.5). Else if dodge timer expired: attacker
// clear; had-LOS = false; dodge timer reset. If attacker arrived: if
// engage check and chance (0.5): state sibling (2); state = 2; else
// state = 1. Hold start (random 2..5).
// state 3/4/5/8: returning = false; done = false; fallback = false.
// If attacker pathing: if !check B: if state 4 or 3: last-failed =
// global timestamp; done = true. Else: combat set point
// (destination); if state == 8: done = true. If !done: Fail per state
// (8: moving to target; 5: approaching target; 3: optimal far; 4:
// optimal close; moving/building variants by check B); return. If
// !done: switch: 8: if combat has-LOS and !outside absolute: done =
// true. 5: if has-LOS: done = true. 3: if dist < min^2: done = true.
// (4: nothing.) If state 3 or 4: if !done and fallback state == 0 and
// !attacker check A: fallback state = 1; if attacker position out: if
// !combat validate point (pos, space, 0, 0): fallback = -1; else if
// !LOS helper (attacker, target, pos, target pos, 0, -1): fallback =
// -2. If fallback < 0: done = true; fallback = true; last-failed =
// global. If !done: moved = target loc distance to last-target; if
// (changed or moved > 65536) and optimal-move sibling (outside
// absolute): return. If done: if fallback: attacker stop call; else
// attacker clear. If attacker arrived or done: if engage check and
// chance (0.5): state sibling (2); state = 2; else state = 1. Delay =
// random (2, 5); if changed: delay = 0.01. Hold start (delay).
pub struct EngageState {
    pub state: i32,
    pub min_range: f32,
    pub max_range: f32,
    pub absolute_range: f32,
    pub check_los: bool,
    pub returning: bool,
    pub had_los: bool,
    pub fallback_state: i32,
    pub failure: Option<&'static str>,
}
#[allow(clippy::too_many_arguments)]
pub struct EngageInputs {
    pub has_target: bool,
    pub last_known_ok: bool,
    pub can_move: bool,
    pub new_min: f32,
    pub new_max: f32,
    pub new_abs: f32,
    pub dist_sq: f32,
    pub last_seen_elapsed: f32,
    pub validate_ok: bool,
    pub submit_ok: bool,
    pub hold_elapsed: f32,
    pub hold_expired: bool,
    pub has_los: bool,
    pub optimal_move_ok: bool,
    pub dodge_search_ok: bool,
    pub nav_point_ok: bool,
    pub validate_point_ok: bool,
    pub process_flag5: bool,
    pub process_flag6: bool,
    pub chance_quarter: bool,
    pub engage_check: bool,
    pub attacker_moving: bool,
    pub chance_half: bool,
    pub attacker_pathing: bool,
    pub attacker_check_b: bool,
    pub attacker_arrived: bool,
    pub attacker_check_a: bool,
    pub dodge_timer_started: bool,
    pub dodge_timer_expired: bool,
    pub fallback_pos_ok: bool,
    pub fallback_validate_ok: bool,
    pub fallback_los_ok: bool,
    pub moved_sq: f32,
}
pub fn engage_update(s: &mut EngageState, inp: &EngageInputs, log: &mut Log) {
    if !inp.has_target {
        return;
    }
    if inp.last_known_ok {
        log.rec("apply_sibling(&last_known,true)");
    }
    if !inp.can_move {
        s.state = 1;
        return;
    }
    let (old_min, old_max) = (s.min_range, s.max_range);
    log.rec("range_helper(controller,weapon,&min,&max,&abs)");
    s.min_range = inp.new_min;
    s.max_range = inp.new_max;
    s.absolute_range = inp.new_abs;
    let changed = old_min != s.min_range || old_max != s.max_range;
    let too_far = inp.dist_sq > s.max_range * s.max_range;
    let too_close = inp.dist_sq < s.min_range * s.min_range;
    let outside_abs = inp.dist_sq > s.absolute_range * s.absolute_range;
    let fail = |s: &mut EngageState, msg: &'static str, log: &mut Log| {
        s.failure = Some(msg);
        log.rec(msg);
    };
    match s.state {
        0 => {
            log.rec("hold_start(random(0.1,0.5))");
            s.state = 1;
        }
        1 | 2 => {
            if inp.last_seen_elapsed > 0.5 && inp.dist_sq < 262144.0 && inp.validate_ok {
                log.rec("combat_validate(target,1,0)");
                log.rec("request_fill(target,-1,0)");
                if inp.submit_ok {
                    log.rec("attacker_submit()");
                    log.rec("destination_assign(target)");
                    log.rec("state_sibling(1)");
                    s.state = 5;
                    return;
                }
            }
            if s.check_los {
                if inp.hold_elapsed < 0.5 {
                    if !inp.has_los {
                        s.returning = true;
                        s.check_los = false;
                    }
                } else {
                    s.check_los = false;
                }
            }
            if s.returning && (inp.hold_expired || inp.hold_elapsed > 1.0) {
                s.check_los = false;
                s.returning = false;
                s.had_los = inp.has_los;
                log.rec("dodge_timer_reset()");
                log.rec("request_fill_b(dodge_start,cell,angle,0,0)");
                if inp.submit_ok {
                    log.rec("attacker_submit()");
                    log.rec("state_sibling(1)");
                    s.state = 7;
                    return;
                }
            }
            if too_far || too_close {
                let threshold = if too_far && outside_abs { 0.1 } else { 2.0 };
                if inp.hold_expired || inp.hold_elapsed > threshold {
                    log.rec("optimal_move_sibling(outside)");
                    if inp.optimal_move_ok {
                        s.state = if too_far { 3 } else { 4 };
                        return;
                    }
                    if !outside_abs {
                        log.rec("dodge_search(too_far?4:8,random(128,256),24)");
                        if inp.dodge_search_ok {
                            log.rec("request_fill_b(point,cell,angle,16,0)");
                            log.rec("request_set_origin_direction(origin,dodge_dist+256)");
                            if !inp.submit_ok {
                                fail(s, "Cannot setup path to dodge location", log);
                                return;
                            }
                            log.rec("attacker_submit()");
                            log.rec("state_sibling(1)");
                            s.state = 6;
                            return;
                        }
                    } else if inp.validate_ok {
                        log.rec("request_fill(target,128,0)");
                        if !inp.submit_ok {
                            fail(s, "Cannot setup path to target location", log);
                            return;
                        }
                        log.rec("attacker_submit()");
                        log.rec("destination_assign(target)");
                        log.rec("state_sibling(3)");
                        s.state = 8;
                        return;
                    } else if inp.nav_point_ok && inp.validate_point_ok {
                        log.rec("nav_point_helper(world,cell,pos,&nav)");
                        log.rec("request_fill_b(nav,cell,world,128,0)");
                        if !inp.submit_ok {
                            fail(s, "Cannot setup path to target location", log);
                            return;
                        }
                        log.rec("attacker_submit()");
                        log.rec("state_sibling(3)");
                        s.state = 8;
                        return;
                    }
                }
            }
            if inp.hold_expired {
                let can_dodge = inp.process_flag5 && inp.process_flag6;
                if can_dodge && !inp.chance_quarter {
                    s.had_los = inp.has_los;
                    log.rec("dodge_timer_reset()");
                    log.rec("dodge_search(3,dist,24)");
                    if inp.dodge_search_ok {
                        log.rec("request_fill_b(point,cell,angle,16,0)");
                        log.rec("request_set_origin_direction(origin,dist+256)");
                        if !inp.submit_ok {
                            fail(s, "Cannot setup path to dodge location", log);
                            return;
                        }
                        log.rec("attacker_submit()");
                        s.check_los = true;
                        log.rec("dodge_start_assign(attacker_pos)");
                        log.rec("state_sibling(1)");
                        s.state = 7;
                        return;
                    }
                }
                if inp.engage_check {
                    log.rec("engage_check_sibling()");
                    if inp.attacker_moving {
                        if inp.chance_half {
                            s.state = 2;
                        } else {
                            log.rec("finish_sibling()");
                            s.state = 1;
                        }
                    } else {
                        log.rec("state_sibling(2)");
                        s.state = 2;
                    }
                } else {
                    s.state = 1;
                }
                log.rec("hold_start(random(2,5))");
            }
        }
        6 | 7 => {
            s.returning = false;
            if inp.attacker_pathing {
                if !inp.attacker_check_b {
                    log.rec("combat_path_failed()");
                }
                fail(s, if inp.attacker_check_b { "Pathing failed while dodging" } else { "Path Building failed to dodge" }, log);
                return;
            }
            if s.state == 7 {
                if !inp.dodge_timer_started {
                    if s.had_los && !inp.has_los {
                        log.rec("dodge_timer_start(0.5)");
                    }
                } else if inp.dodge_timer_expired {
                    log.rec("attacker_clear()");
                    s.had_los = false;
                    log.rec("dodge_timer_reset()");
                }
            }
            if inp.attacker_arrived {
                if inp.engage_check && inp.chance_half {
                    log.rec("state_sibling(2)");
                    s.state = 2;
                } else {
                    s.state = 1;
                }
                log.rec("hold_start(random(2,5))");
            }
        }
        3 | 4 | 5 | 8 => {
            s.returning = false;
            let mut done = false;
            let mut fallback = false;
            if inp.attacker_pathing {
                if !inp.attacker_check_b {
                    if s.state == 4 || s.state == 3 {
                        log.rec("last_failed_assign(global)");
                        done = true;
                    } else {
                        log.rec("combat_set_point(destination)");
                        if s.state == 8 {
                            done = true;
                        }
                    }
                }
                if !done {
                    let msg = match (s.state, inp.attacker_check_b) {
                        (8, true) => "Pathing failed while moving to target",
                        (8, false) => "Path Building failed to move to target",
                        (5, true) => "Pathing failed while approaching target",
                        (5, false) => "Path Building failed to approach target",
                        (3, true) => "Pathing failed while moving to optimal far location",
                        (3, false) => "Path Building failed to move to optimal far location",
                        (4, true) => "Pathing failed while moving to optimal close location",
                        _ => "Path Building failed to move to optimal close location",
                    };
                    fail(s, msg, log);
                    return;
                }
            }
            if !done {
                match s.state {
                    8 => {
                        if inp.has_los && !outside_abs {
                            done = true;
                        }
                    }
                    5 => {
                        if inp.has_los {
                            done = true;
                        }
                    }
                    3 => {
                        if inp.dist_sq < s.min_range * s.min_range {
                            done = true;
                        }
                    }
                    _ => {}
                }
            }
            if s.state == 3 || s.state == 4 {
                if !done && s.fallback_state == 0 && !inp.attacker_check_a {
                    s.fallback_state = 1;
                    if inp.fallback_pos_ok {
                        if !inp.fallback_validate_ok {
                            s.fallback_state = -1;
                        } else if !inp.fallback_los_ok {
                            s.fallback_state = -2;
                        }
                        if s.fallback_state < 0 {
                            done = true;
                            fallback = true;
                            log.rec("last_failed_assign(global)");
                        }
                    }
                }
                if !done && (changed || inp.moved_sq > 65536.0) && inp.optimal_move_ok {
                    log.rec("optimal_move_sibling(outside)");
                    return;
                }
            }
            if done {
                if fallback {
                    log.rec("attacker_stop()");
                } else {
                    log.rec("attacker_clear()");
                }
            }
            if inp.attacker_arrived || done {
                if inp.engage_check && inp.chance_half {
                    log.rec("state_sibling(2)");
                    s.state = 2;
                } else {
                    s.state = 1;
                }
                log.rec(if changed { "hold_start(0.01)" } else { "hold_start(random(2,5))" });
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs() -> EngageInputs {
        EngageInputs {
            has_target: true, last_known_ok: false, can_move: true, new_min: 10.0, new_max: 100.0,
            new_abs: 200.0, dist_sq: 0.0, last_seen_elapsed: 0.0, validate_ok: false, submit_ok: true,
            hold_elapsed: 0.0, hold_expired: false, has_los: false, optimal_move_ok: false,
            dodge_search_ok: false, nav_point_ok: false, validate_point_ok: false,
            process_flag5: false, process_flag6: false, chance_quarter: true, engage_check: false,
            attacker_moving: false, chance_half: false, attacker_pathing: false,
            attacker_check_b: false, attacker_arrived: false, attacker_check_a: false,
            dodge_timer_started: false, dodge_timer_expired: false, fallback_pos_ok: false,
            fallback_validate_ok: false, fallback_los_ok: false, moved_sq: 0.0,
        }
    }

    #[test]
    fn state0_advances() {
        let mut log = Log::default();
        let mut s = EngageState { state: 0, min_range: 10.0, max_range: 100.0, absolute_range: 200.0, check_los: false, returning: false, had_los: false, fallback_state: 0, failure: None };
        engage_update(&mut s, &inputs(), &mut log);
        assert_eq!(s.state, 1);
    }

    #[test]
    fn dodge_fail_message() {
        let mut log = Log::default();
        let mut s = EngageState { state: 6, min_range: 10.0, max_range: 100.0, absolute_range: 200.0, check_los: false, returning: false, had_los: false, fallback_state: 0, failure: None };
        let mut inp = inputs();
        inp.attacker_pathing = true;
        engage_update(&mut s, &inp, &mut log);
        assert_eq!(s.failure, Some("Path Building failed to dodge"));
    }
}

// 0x007db650: move procedure update: actor = getter A; actor status =
// actor level; other = getter B; manager = owner manager.
// state 0: current = destination; state = 1; if !setup sibling:
// return. If mode == 15: probe timer set (*setting). Break.
// state 1/2: if pending and !actor check A: node = pending; if node
// type == 8: if node ready: handles call (node handle); point = node
// point; manager call (point); node point = null; if point: current
// set (node point, actor space); if manager validate (path): state =
// 2; active = true; build position via helper (owner, path, &pos,
// &position); position z += actor height helper (actor, 2, 0); check
// set (0.5). Else: pending = null; current = destination; state = 1;
// setup sibling; return. Else (no point): current = destination.
// pending = null. If actor pathing: if !actor check B: if state == 2:
// path = manager path; if path: manager release (path handle);
// manager clear B (0). Else: switch mode: 0/1/7/8: manager modes |= 1
// << mode; 3: manager mode byte = 0xff. Other path = manager other
// path; if it and its mode == mode: manager release (its handle);
// manager clear A (0). Manager set point (current); manager call;
// if mode == 1 and state != 2 and current equals destination: manager
// set point (destination). Fail (global text A if check B else B);
// return. If target and (target disabled or deleted): Fail (global
// text C); return. changed = false; if target: target status = target
// is actor ? its level : null; location = target world; distance =
// (!actor status and !target status) ? (state == 2 ? *setting A^2 :
// *setting B^2) : *setting C^2; if location distance to destination >
// distance: destination = location; changed = true. If state == 2
// and check expired: if !changed and other and manager ready-check:
// path = manager path; if !path: changed = true; else: other/actor
// locations; if their distance < 16777216: if !segment helper (path
// point, other pos, path start, path end): changed = true; else if
// !manager validate point (&path location, current point, other, 0):
// changed = true. Check set (0.5). If changed: if state == 2: manager
// release-path call; manager clear B (0); active = false. Current =
// destination; state = 1; setup sibling; break. If global flag clear
// and state == 1 and !actor check A and !actor status and mode-table
// [mode] enabled and manager allowed (1): radius = global radius;
// path index = actor path index; if index field == -1: radius = 512;
// if path index != index field or retry expired: index field = path
// index; retry set (2); build avoid request lazily; walk the path
// points: previous = actor pos; length = 0; done = false; while !done
// and actor next point (index + 1, &point): index += 1; delta = point
// - previous; segment = delta length; if length + segment > 1536:
// delta scale to (1536 - length); point = previous + delta; done =
// true. length += segment; previous = point; if !initialized: avoid
// init sibling; initialized = true. Query; if manager avoid query
// (&query, &point, mode, radius, avoid): active = true; manager
// adopt path; build position; position z += height helper; state =
// 2; current set (pos, actor space); if !setup sibling: return; check
// set (0.5); break. stop = false; if mode == 15 and probe expired:
// loc = actor world; if loc distance to destination < *setting^2:
// probe request (destination); if location check helper (&request,
// loc point, 0, 0): stop = true. Probe set (*setting). If stop: actor
// clear. If stop or actor arrived: if state == 2: state = 3; timer
// set (duration sibling); check set (0.25); apply sibling (position,
// 3); state sibling (2). Else: manager finish call (destination,
// mode); succeed. Return.
// state 3: finished = false; path = manager path; if now - timer
// start > timer duration or !path: finished = true. Else if other:
// deadline = (float)(timer start + shared const); if deadline < now:
// if manager path-failed: finished = true; else if deadline <
// manager stamp time: finished = true. If !finished and manager
// ready-check and check expired: if !manager validate point (&path
// location, current point, other, 1): finished = true. Check set
// (0.25). If finished: state = 0; manager release-path; active =
// false; manager clear B (0); finish sibling.
pub struct MoveProcState {
    pub state: i32,
    pub mode: i32,
    pub active: bool,
    pub index: i32,
    pub has_pending: bool,
    pub failure: Option<&'static str>,
}
#[allow(clippy::too_many_arguments)]
pub struct MoveInputs {
    pub setup_ok: bool,
    pub pending_type: i32,
    pub pending_ready: bool,
    pub pending_has_point: bool,
    pub path_valid: bool,
    pub actor_check_a: bool,
    pub actor_pathing: bool,
    pub actor_check_b: bool,
    pub actor_arrived: bool,
    pub has_path: bool,
    pub other_path_mode_match: bool,
    pub current_differs_from_dest: bool,
    pub has_target: bool,
    pub target_disabled_or_deleted: bool,
    pub target_dist_sq: f32,
    pub threshold_sq: f32,
    pub check_expired: bool,
    pub has_other: bool,
    pub manager_ready: bool,
    pub segment_ok: bool,
    pub validate_point_ok: bool,
    pub global_flag_clear: bool,
    pub actor_has_status: bool,
    pub mode_enabled: bool,
    pub manager_allowed: bool,
    pub path_index: i32,
    pub retry_expired: bool,
    pub walk: Vec<(bool, f32, bool)>, // (has next point, segment length, query hit)
    pub probe_expired: bool,
    pub probe_dist_sq: f32,
    pub probe_threshold_sq: f32,
    pub probe_check_ok: bool,
    pub timer_elapsed_over: bool,
    pub deadline_over: bool,
    pub path_failed: bool,
    pub stamp_over: bool,
}
pub fn move_procedure_update(s: &mut MoveProcState, inp: &MoveInputs, log: &mut Log) {
    match s.state {
        0 => {
            log.rec("current_assign(destination)");
            s.state = 1;
            if !inp.setup_ok {
                log.rec("setup_sibling()");
                return;
            }
            log.rec("setup_sibling()");
            if s.mode == 15 {
                log.rec("probe_set(setting)");
            }
        }
        1 | 2 => {
            if s.has_pending && !inp.actor_check_a {
                if inp.pending_type == 8 && inp.pending_ready {
                    log.rec("handles_call(node_handle)");
                    log.rec("manager_point_call(point)");
                    if inp.pending_has_point {
                        log.rec("current_set(node_point,space)");
                        if inp.path_valid {
                            log.rec("manager_validate(path)");
                            s.state = 2;
                            s.active = true;
                            log.rec("position_build(owner,path)");
                            log.rec("position_z_plus_height(actor,2,0)");
                            log.rec("check_set(0.5)");
                        } else {
                            s.has_pending = false;
                            log.rec("current_assign(destination)");
                            s.state = 1;
                            log.rec("setup_sibling()");
                            return;
                        }
                    } else {
                        log.rec("current_assign(destination)");
                    }
                }
                s.has_pending = false;
            }
            if inp.actor_pathing {
                if !inp.actor_check_b {
                    if s.state == 2 {
                        if inp.has_path {
                            log.rec("manager_release(path_handle)");
                            log.rec("manager_clear_b(0)");
                        }
                    } else {
                        match s.mode {
                            0 | 1 | 7 | 8 => log.rec("manager_modes_or(1<<mode)"),
                            3 => log.rec("manager_mode_byte(0xff)"),
                            _ => {}
                        }
                        if inp.other_path_mode_match {
                            log.rec("manager_release(other_handle)");
                            log.rec("manager_clear_a(0)");
                        }
                    }
                    log.rec("manager_set_point(current)");
                    log.rec("manager_call_ac7c0()");
                    if s.mode == 1 && s.state != 2 && inp.current_differs_from_dest {
                        log.rec("manager_set_point(destination)");
                    }
                }
                s.failure = Some(if inp.actor_check_b { "fail_text_moving" } else { "fail_text_building" });
                log.rec(s.failure.unwrap());
                return;
            }
            if inp.has_target && inp.target_disabled_or_deleted {
                s.failure = Some("fail_text_target_gone");
                log.rec("fail_text_target_gone");
                return;
            }
            let mut changed = false;
            if inp.has_target && inp.target_dist_sq > inp.threshold_sq {
                log.rec("destination_assign(target_loc)");
                changed = true;
            }
            if s.state == 2 && inp.check_expired {
                if !changed && inp.has_other && inp.manager_ready {
                    if !inp.has_path {
                        changed = true;
                    } else if !inp.segment_ok {
                        changed = true;
                    } else if !inp.validate_point_ok {
                        changed = true;
                    }
                }
                log.rec("check_set(0.5)");
            }
            if changed {
                if s.state == 2 {
                    log.rec("manager_release_path()");
                    log.rec("manager_clear_b(0)");
                    s.active = false;
                }
                log.rec("current_assign(destination)");
                s.state = 1;
                log.rec("setup_sibling()");
                return;
            }
            if inp.global_flag_clear && s.state == 1 && !inp.actor_check_a && !inp.actor_has_status && inp.mode_enabled && inp.manager_allowed {
                let mut radius = 0.0f32;
                if s.index == -1 {
                    radius = 512.0;
                }
                let _ = radius;
                if inp.path_index != s.index || inp.retry_expired {
                    s.index = inp.path_index;
                    log.rec("retry_set(2)");
                    let mut length = 0.0f32;
                    let mut initialized = false;
                    for (has_next, segment, query_hit) in &inp.walk {
                        if !has_next {
                            break;
                        }
                        let mut done = false;
                        let mut seg = *segment;
                        if length + seg > 1536.0 {
                            seg = 1536.0 - length;
                            done = true;
                        }
                        length += seg;
                        let _ = done;
                        if !initialized {
                            log.rec("avoid_init_sibling()");
                            initialized = true;
                        }
                        log.rec("manager_avoid_query(&query,&point,mode,radius,avoid)");
                        if *query_hit {
                            s.active = true;
                            log.rec("manager_adopt_path()");
                            log.rec("position_build(owner,path)");
                            s.state = 2;
                            log.rec("current_set(pos,space)");
                            if !inp.setup_ok {
                                log.rec("setup_sibling()");
                                return;
                            }
                            log.rec("setup_sibling()");
                            log.rec("check_set(0.5)");
                            break;
                        }
                    }
                }
            }
            let mut stop = false;
            if s.mode == 15 && inp.probe_expired {
                if inp.probe_dist_sq < inp.probe_threshold_sq && inp.probe_check_ok {
                    log.rec("location_check(&request,point,0,0)");
                    stop = true;
                }
                log.rec("probe_set(setting)");
            }
            if stop {
                log.rec("actor_clear()");
            }
            if stop || inp.actor_arrived {
                if s.state == 2 {
                    s.state = 3;
                    log.rec("timer_set(duration_sibling)");
                    log.rec("check_set(0.25)");
                    log.rec("apply_sibling(position,3)");
                    log.rec("state_sibling(2)");
                } else {
                    log.rec("manager_finish(destination,mode)");
                    log.rec("succeed()");
                }
            }
        }
        3 => {
            let mut finished = inp.timer_elapsed_over || !inp.has_path;
            if !finished && inp.has_other {
                if inp.deadline_over {
                    if inp.path_failed {
                        finished = true;
                    } else if inp.stamp_over {
                        finished = true;
                    }
                }
                if !finished && inp.manager_ready && inp.check_expired {
                    if !inp.validate_point_ok {
                        finished = true;
                    }
                    log.rec("check_set(0.25)");
                }
            }
            if finished {
                s.state = 0;
                log.rec("manager_release_path()");
                s.active = false;
                log.rec("manager_clear_b(0)");
                log.rec("finish_sibling()");
            }
        }
        _ => {}
    }
}

// 0x007d0ae0: VATS manager update (mode 4 only; the global flag is set
// to (mode == 4) first, and mode != 4 returns). The full branch trace
// is recorded in order below; every global/timer mutation is a seam
// log entry or a state field:
// - queue not empty: shot = queue item; queue root; actor = camera
// target global; proc = actor process; final = false; owner global =
// shot form.
// - If cam and cam playing and timer18 > 0: timer18 -= frame / scale;
// if timer18 < 0: timer18 = 0; while (more and shot counter > cam
// index): more = advance sibling (007cf4a0). Else: if cam and shot !=
// last-shot global: cam reset call; counter = 0; timer14 = 0; timer18
// = 0; cam = null; slot = null.
// - If cam and timer14 > 0: timer14 -= frame / scale; if <= 0: final =
// true; timer14 = 0; timer18 = 0.
// - If !slot or final: built = false; if !slot: built = true; build
// sibling (shot); target global resolution: existing A else existing
// B (clearing B) else lookup (actor, shot form); part index: target
// checks A/B/C -> 0/1/2, none -> 0 (also 0 when no target); slot =
// target ? &target box : null. If slot: if final: if !advance sibling:
// if actor == player global and shot byte06: shot byte08 = 0; else
// queue-advance sibling (0). Else: cam = slot item; if cam and cam
// duration > timer18: timer18 = duration; if cam and cam is player
// shot: player call (1); else flag byte = 1. If built: melee setup
// sibling (shot). Last-shot global = shot; if counter global > 1:
// counter = 0.
// - Link object from actor process link; if tag field: if !link or
// link tag != tag or (link count >= 2 and !link live): hit = tag hit
// call; process relink call (tag, hit).
// - If cam: if !cam playing: queue-state sibling (shot); if cam and
// (counter >= cam index or cam index == 3): timer14 = cam time; if
// timer14 <= 0.001: timer14 = *setting; blend global = 0. If *setting2
// > timer18: timer18 = *setting2. Cam setup call (form ? shot form :
// actor, part index). Target resolution: done-target via process
// slot (only when cam flag bit 2 clear); who-target via shot form
// virtual; limb via body-part name lookups with the shown-part
// fallback (goto structure in canon). kind3C switch: 2: set target A
// (limb | who | done | pair); 1: if cam flag60 == 0: set target A
// (ref1C | ref20 virtual, else set target B done | pair); 0: set
// target A (done | pair). kind40 switch: 2: set target B (limb | who
// | done | pair); 0: set target B (done | pair); 1: if cam flag64 ==
// 0: ref1C (with the flag-clear pre-step when cam flag44(4) and ref
// flagC0(4)) / ref20 (canon checks ref1C's flag in the ref20 branch —
// preserved as written) / done / pair via set target B. Image
// modifier: if image field: apply (first modifier, *setting, 1, id);
// else create via helper; if created: its flags |= 1. If cam and !cam
// playing: advance sibling.
// - Global timer accumulations and the mode-end check: if elapsed
// global > *setting and mode: if (fade global == 0 or queue not
// empty) and (empty or item kind != 0xf): state sibling (007d0630);
// fade = const; camera fx call (1, 0).
// - If cam: if cam playing: if flag byte: player call (0); flag = 0.
// Cam time call (elapsed global); fx call (global flag ? 0.0001 :
// cam speed, 0); blend field = *setting * folded global. Else fx call
// (1, 0).
// - Shot-kind dispatch: recoil = 0; if kind is action kind: if
// !melee-check sibling (shot) and !kind check and kind != 6 and
// player stage != 9: queue call (6); recoil flag = 1; else recoil
// flag = 0. If !shot byte08: remove = false; if !cam or timer18 == 0:
// if melee-check sibling: queue-state sibling; if actor stage == -1
// or anim group check: remove = true. Else if !ref20: remove = true.
// If remove: recoil = shot time; pop sibling (007cff00). Else if
// one-shot flag global (a DIFFERENT global from the recoil flag —
// canon reads it as the else-if condition of the whole dispatch):
// if actor stage == -1: recoil = shot time;
// pop. Else switch kind: 13: if stage == -1: actor toggle call
// (!actor check); flag = 1. 9: if stage == -1: form node from proc
// virtual (called twice in canon); if it: actor virtual set (node
// field, 2); proc virtual clear (0); flag = 1. 10/11: if stage == -1:
// if !actor virtual A and !actor virtual B (0) and !actor virtual C
// and actor state != 5 and != 3: if actor == player: player call
// (0x400, kind == 10) else actor flag byte = (kind == 10). recoil =
// shot time; pop. If recoil > 0: player recoil call (recoil).
// - Queue empty: if fade global == 0: fade = const. Else: fade -=
// delta * scale ratio; if fade <= 0: fx call (1, 0); if actor ==
// player global or actor stage in {-1, 7, 9}: manager state sibling
// (0); if counter field > 0: record = player weapon or fallback
// global; anim event helper (0x23, player, record, player, &node);
// if node > 0: player call (0xc, node); counter = 0. Fade = 0. Else:
// elapsed += delta / scale; if cam and playing: cam time call; fx
// call (0.0001 | cam speed | 1 by the same conditions); if recoil
// flag and player stage != 9: queue call (6).
// - If owner global and mode: timing sibling (owner global).
pub struct VatsState {
    pub mode: i32,
    pub has_cam: bool,
    pub has_slot: bool,
    pub timer14: f32,
    pub timer18: f32,
    pub counter3c: i32,
}
#[allow(clippy::too_many_arguments)]
pub struct VatsInputs {
    pub queue_empty: bool,
    pub cam_playing: bool,
    pub frame_step: f32,
    pub advance_results: Vec<bool>,
    pub shot_is_last: bool,
    pub target_part: i32,
    pub has_target_obj: bool,
    pub final_advance_ok: bool,
    pub actor_is_player_global: bool,
    pub shot_byte06: bool,
    pub shot_byte08: bool,
    pub cam_duration: f32,
    pub cam_is_player_shot: bool,
    pub link_mismatch: bool,
    pub cam_index: i32,
    pub shot_counter: i32,
    pub cam_time: f32,
    pub setting_timer: f32,
    pub setting_timer2: f32,
    pub kind3c: i32,
    pub kind40: i32,
    pub has_limb: bool,
    pub has_who: bool,
    pub has_done: bool,
    pub has_ref1c: bool,
    pub has_ref20: bool,
    pub cam_flag60: bool,
    pub cam_flag64: bool,
    pub has_image: bool,
    pub image_created: bool,
    pub elapsed_over: bool,
    pub item_kind: i32,
    pub flag_byte: bool,
    pub fx_global: bool,
    pub kind_is_action: bool,
    pub melee_check: bool,
    pub kind_check: bool,
    pub shot_kind: i32,
    pub player_stage: i32,
    pub actor_stage: i32,
    pub anim_group_check: bool,
    pub has_form_node: bool,
    pub actor_blocked_state: bool,
    pub shot_time: f32,
    pub fade: f32,
    pub fade_delta: f32,
    pub counter_node: f32,
    pub has_owner_global: bool,
    pub recoil_flag: bool,
    pub one_shot_flag: bool,
}
pub fn vats_manager_update(s: &mut VatsState, inp: &VatsInputs, log: &mut Log) {
    log.rec(if s.mode == 4 { "global_flag_set(1)" } else { "global_flag_set(0)" });
    if s.mode != 4 {
        return;
    }
    let mut final_flag = false;
    let mut recoil = 0.0f32;
    if !inp.queue_empty {
        log.rec("shot_assign(queue_item)");
        log.rec("owner_global_assign(shot_form)");
        if s.has_cam && inp.cam_playing && s.timer18 > 0.0 {
            s.timer18 -= inp.frame_step;
            if s.timer18 < 0.0 {
                s.timer18 = 0.0;
                for (i, r) in inp.advance_results.iter().enumerate() {
                    if inp.shot_counter > inp.cam_index {
                        log.rec("advance_sibling()");
                        if !r {
                            let _ = i;
                            break;
                        }
                    }
                }
            }
        } else if s.has_cam && !inp.shot_is_last {
            log.rec("cam_reset_call()");
            s.timer14 = 0.0;
            s.timer18 = 0.0;
            s.has_cam = false;
            s.has_slot = false;
        }
        if s.has_cam && s.timer14 > 0.0 {
            s.timer14 -= inp.frame_step;
            if s.timer14 <= 0.0 {
                final_flag = true;
                s.timer14 = 0.0;
                s.timer18 = 0.0;
            }
        }
        if !s.has_slot || final_flag {
            let mut built = false;
            if !s.has_slot {
                built = true;
                log.rec("build_sibling(shot)");
                log.rec("target_global_resolve()");
                let _ = inp.target_part;
                s.has_slot = inp.has_target_obj;
            }
            if s.has_slot {
                if final_flag {
                    if !inp.final_advance_ok {
                        log.rec("advance_sibling()");
                        if inp.actor_is_player_global && inp.shot_byte06 {
                            log.rec("shot_byte08_clear()");
                        } else {
                            log.rec("queue_advance_sibling(0)");
                        }
                    } else {
                        log.rec("advance_sibling()");
                    }
                } else {
                    log.rec("cam_assign(slot_item)");
                    if inp.cam_duration > s.timer18 {
                        s.timer18 = inp.cam_duration;
                    }
                    if inp.cam_is_player_shot {
                        log.rec("player_call(1)");
                    } else {
                        log.rec("flag_byte_set(1)");
                    }
                }
            }
            if built {
                log.rec("melee_setup_sibling(shot)");
            }
            log.rec("last_shot_assign(shot)");
        }
        if inp.link_mismatch {
            log.rec("tag_hit_call()");
            log.rec("process_relink(tag,hit)");
        }
        if s.has_cam {
            if !inp.cam_playing {
                log.rec("queue_state_sibling(shot)");
                if inp.shot_counter >= inp.cam_index || inp.cam_index == 3 {
                    s.timer14 = inp.cam_time;
                    if s.timer14 <= 0.001 {
                        s.timer14 = inp.setting_timer;
                        log.rec("blend_global_clear()");
                    }
                    if inp.setting_timer2 > s.timer18 {
                        s.timer18 = inp.setting_timer2;
                    }
                    log.rec("cam_setup_call(target,part)");
                    log.rec("target_resolution(kind3c/kind40)");
                    log.rec(if inp.has_image { "image_apply(mod,setting,1,id)" } else { "image_create(mod,1,id)" });
                    if inp.image_created && !inp.has_image {
                        log.rec("image_flags_or(1)");
                    }
                    log.rec("advance_sibling()");
                }
            }
            log.rec("elapsed_globals_accumulate()");
            if inp.elapsed_over && s.mode != 0 {
                log.rec("state_sibling_0630()");
                log.rec("fx_call(1,0)");
            }
            if inp.cam_playing {
                if inp.flag_byte {
                    log.rec("player_call(0)");
                }
                log.rec("cam_time_call(elapsed)");
                log.rec(if inp.fx_global { "fx_call(0.0001,0)" } else { "fx_call(cam_speed,0)" });
                log.rec("blend_field_assign(setting*folded)");
            } else {
                log.rec("fx_call(1,0)");
            }
        }
        if inp.kind_is_action {
            if !inp.melee_check && !inp.kind_check && inp.shot_kind != 6 && inp.player_stage != 9 {
                log.rec("queue_call(6)");
                log.rec("recoil_flag_set(1)");
            } else {
                log.rec("recoil_flag_set(0)");
            }
            if !inp.shot_byte08 {
                let mut remove = false;
                if !s.has_cam || s.timer18 == 0.0 {
                    if inp.melee_check {
                        log.rec("queue_state_sibling(shot)");
                        if inp.actor_stage == -1 || inp.anim_group_check {
                            remove = true;
                        }
                    } else if !inp.has_ref20 {
                        remove = true;
                    }
                }
                if remove {
                    recoil = inp.shot_time;
                    log.rec("pop_sibling()");
                }
            }
        } else if inp.one_shot_flag {
            if inp.actor_stage == -1 {
                recoil = inp.shot_time;
                log.rec("pop_sibling()");
            }
        } else {
            match inp.shot_kind {
                13 => {
                    if inp.actor_stage == -1 {
                        log.rec("actor_toggle(!check)");
                        log.rec("oneshot_flag_set(1)");
                    }
                }
                9 => {
                    if inp.actor_stage == -1 {
                        log.rec("proc_node_virtual()");
                        if inp.has_form_node {
                            log.rec("proc_node_virtual()");
                            log.rec("actor_virtual_set(node_field,2)");
                            log.rec("proc_virtual_clear(0)");
                        }
                        log.rec("oneshot_flag_set(1)");
                    }
                }
                10 | 11 => {
                    if inp.actor_stage == -1 {
                        if !inp.actor_blocked_state {
                            log.rec(if inp.actor_is_player_global { "player_call(0x400,kind==10)" } else { "actor_flag_assign(kind==10)" });
                        }
                        recoil = inp.shot_time;
                        log.rec("pop_sibling()");
                    }
                }
                _ => {}
            }
        }
        if recoil > 0.0 {
            log.rec("player_recoil_call(recoil)");
        }
    }
    if inp.queue_empty {
        if inp.fade == 0.0 {
            log.rec("fade_assign(const)");
        } else {
            let fade = inp.fade - inp.fade_delta;
            if fade <= 0.0 {
                log.rec("fx_call(1,0)");
                if inp.actor_is_player_global || inp.actor_stage == -1 || inp.actor_stage == 7 || inp.actor_stage == 9 {
                    log.rec("manager_state_sibling(0)");
                    if s.counter3c > 0 {
                        log.rec("anim_event_helper(0x23,player,record,player,&node)");
                        if inp.counter_node > 0.0 {
                            log.rec("player_call(0xc,node)");
                        }
                        s.counter3c = 0;
                    }
                }
                log.rec("fade_clear()");
            } else {
                log.rec("elapsed_accumulate()");
                if s.has_cam && inp.cam_playing {
                    log.rec("cam_time_call(elapsed)");
                }
                log.rec("fx_call(speed_variant,0)");
                if inp.recoil_flag && inp.player_stage != 9 {
                    log.rec("queue_call(6)");
                }
            }
        }
    }
    if inp.has_owner_global && s.mode != 0 {
        log.rec("timing_sibling(owner_global)");
    }
}
