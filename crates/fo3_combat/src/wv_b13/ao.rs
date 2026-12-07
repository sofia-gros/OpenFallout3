//! Batch AO drafts (600+ line bodies).
use super::Log;

// 0x007dc8b0: search procedure update (the full state machine; each
// branch's seam conditions are parameters, side effects logged in
// canon order):
// state 0: if process level == 0 and controller secondary item == 4:
// state = 7; looking start (2); break. search door = null. If group
// searching: point = group point (actor, 0, 0); if point and its value
// > 30: build request (point position/space, 128, 0); set use-soft
// false; submit fail -> Fail("Cannot setup path to investigate
// point"), break; state = 1; check-destination start (*setting);
// investigate = *point. Else: door = group door (actor, level == 0 ?
// *setting A : *setting B, 1); if door: request (door position/space,
// 0, 0); angle = wrap (door rotation z - pi); set target angle;
// submit fail -> Fail("Cannot setup path to search door"); state = 2;
// search door = door; group mark (door). Else: center = group center;
// if no graph or center space != actor space: world = actor world;
// if world distance to center > 16384: if combat-state validate
// (center, 1, 0): request (center, 128, 0); submit fail ->
// Fail("Cannot setup path to search center"); investigate = center;
// state = 8. Else (close): state = 6; looking start (1). Else (graph
// and same space): member = group searching member; if member and
// member != actor: break. Build LOS request; init (actor); if
// creature: cant-open-doors from base; set no-destination; graph call;
// location target kinds 1/2/3 -> set target (position, state value);
// if point and point space == actor space: set destination (point
// position, actor); ignore radius = 512; field 9b = false; if group
// ignore list: set ignores. Submit (LOS variant) fail -> Fail("Cannot
// setup LOS search path"); group member = actor; check-destination
// start (*setting); state = 3; check-door start (*setting). After the
// searching block: state sibling (1).
// state 1/8: if actor pathing: if !actor check B: combat-state set
// point (investigate). Fail (moving-to-destination texts); break.
// force = false; if state == 1 and check-destination expired: world =
// actor world; if world distance to investigate < *setting^2: if the
// location check helper: force = true. check-destination restart. If
// force or actor arrived: if force: actor clear; group mark
// (investigate); state = 6; looking start (1).
// state 2: if pathing: if !check B and door: combat-state set point
// (door world); group unmark (door). Fail (search-door texts); break.
// If arrived: if door: group call (door); if level == 0: actor call;
// state = 4; looking start (3). Else: teleport = door teleport data;
// null breaks (state stays 2, door NOT cleared in canon — the clear
// is after the else block... canon: searchDoor = 0 runs after the
// if/else inside the `if (searchDoor)` block, and the teleport-null
// break exits the switch before it). If teleport: request (teleport
// position/space, 0, 0); submit fail -> Fail("Cannot setup path
// through search door"); state = 2. search door = null. Else (no
// door): state = 6; looking start (1).
// state 3: if pathing: if !check B: failed dest = actor failed dest;
// if it and graph: init it (0); graph add (it, 1); group want-update
// = true. Fail (searching texts); break. If check-door expired and
// level == 0: restart it; door = group door (actor, *setting, 1); if
// door: request; if submit ok: state = 2; search door = door; group
// mark; break. force = false; if graph and check-destination expired:
// if actor destination out: diff = actor pos - dest pos; dist = sq
// length; if dist < *setting^2: dest init (0); if dest check and
// graph contains: force = true; mesh out: neighbors = mesh neighbor
// count (triangle); if (neighbors == 1 and dist > *setting A^2) or
// (neighbors == 2 and dist > *setting B^2): force = false. If force:
// actor clear. check-destination restart (*setting). If force or
// arrived: state = 6; looking start (1).
// state 4: if actor fade value <= 0: if door: actor set angle (wrap
// (door rot z)); state = 5.
// state 5: if looking expired: if actor fade < 1: actor fade call;
// state = 0.
// state 6: if looking expired: state = 0.
// state 7: if group area-update start < looking start: if group
// center space != actor space: break. If looking expired: state = 0.
pub struct SearchProcState {
    pub state: i32,
    pub has_door: bool,
    pub failure: Option<&'static str>,
}
#[allow(clippy::too_many_arguments)]
pub struct SearchInputs {
    pub process_level: i32,
    pub secondary_item: i32,
    pub group_searching: bool,
    pub point_value: Option<f32>,
    pub submit_ok: bool,
    pub has_door: bool,
    pub has_graph: bool,
    pub center_same_space: bool,
    pub center_distance: f32,
    pub center_valid: bool,
    pub member_is_other: bool,
    pub is_creature: bool,
    pub target_kind: i32,
    pub point_same_space: bool,
    pub has_ignores: bool,
    pub actor_pathing: bool,
    pub actor_check_b: bool,
    pub actor_arrived: bool,
    pub check_dest_expired: bool,
    pub near_investigate: bool,
    pub location_check_ok: bool,
    pub check_door_expired: bool,
    pub fade_value: f32,
    pub looking_expired: bool,
    pub area_update_before_looking: bool,
    pub dest_dist: f32,
    pub dest_threshold: f32,
    pub dest_ok: bool,
    pub neighbors: u8,
    pub neighbor_limit: f32,
    pub has_failed_dest: bool,
    pub has_teleport: bool,
}
pub fn search_update(s: &mut SearchProcState, inp: &SearchInputs, log: &mut Log) {
    let fail = |s: &mut SearchProcState, msg: &'static str, log: &mut Log| {
        s.failure = Some(msg);
        log.rec(msg);
    };
    match s.state {
        0 => {
            if inp.process_level == 0 && inp.secondary_item == 4 {
                s.state = 7;
                log.rec("looking_start(2)");
                return;
            }
            s.has_door = false;
            if inp.group_searching {
                log.rec("group_point(actor,0,0)");
                if let Some(v) = inp.point_value {
                    if v > 30.0 {
                        log.rec("request_fill(point,128)");
                        log.rec("request_use_soft(false)");
                        if !inp.submit_ok {
                            fail(s, "Cannot setup path to investigate point", log);
                            return;
                        }
                        log.rec("actor_submit()");
                        s.state = 1;
                        log.rec("check_dest_start(setting)");
                        log.rec("investigate_assign(point)");
                    }
                }
                if s.state == 0 {
                    log.rec("group_door(actor,setting,1)");
                    if inp.has_door {
                        log.rec("request_fill(door,0)");
                        log.rec("request_angle(wrap(rot_z-pi))");
                        if !inp.submit_ok {
                            fail(s, "Cannot setup path to search door", log);
                            return;
                        }
                        log.rec("actor_submit()");
                        s.state = 2;
                        s.has_door = true;
                        log.rec("group_mark(door)");
                    } else {
                        log.rec("group_center()");
                        if !inp.has_graph || !inp.center_same_space {
                            if inp.center_distance > 16384.0 {
                                if inp.center_valid {
                                    log.rec("request_fill(center,128)");
                                    if !inp.submit_ok {
                                        fail(s, "Cannot setup path to search center", log);
                                        return;
                                    }
                                    log.rec("actor_submit()");
                                    log.rec("investigate_assign(center)");
                                    s.state = 8;
                                }
                            } else {
                                s.state = 6;
                                log.rec("looking_start(1)");
                            }
                        } else {
                            if inp.member_is_other {
                                // break out of the state switch: the trailing
                                // state sibling call is not reached on this path
                                return;
                            }
                            log.rec("los_request_init(actor)");
                            if inp.is_creature {
                                log.rec("los_cant_open_doors(base)");
                            }
                            log.rec("los_no_destination()");
                            log.rec("los_graph(graph)");
                            if (1..=3).contains(&inp.target_kind) {
                                log.rec("los_set_target(pos,value)");
                            }
                            if inp.point_same_space {
                                log.rec("los_set_destination(point,actor)");
                            }
                            log.rec("los_ignore_radius(512)");
                            if inp.has_ignores {
                                log.rec("los_set_ignores()");
                            }
                            if !inp.submit_ok {
                                fail(s, "Cannot setup LOS search path", log);
                                return;
                            }
                            log.rec("actor_submit_los()");
                            log.rec("group_member_assign(actor)");
                            log.rec("check_dest_start(setting)");
                            s.state = 3;
                            log.rec("check_door_start(setting)");
                        }
                    }
                }
                log.rec("state_sibling(1)");
            }
        }
        1 | 8 => {
            if inp.actor_pathing {
                if !inp.actor_check_b {
                    log.rec("combat_state_set_point(investigate)");
                }
                fail(s, if inp.actor_check_b { "Pathing failed while moving to destination" } else { "Path Building failed to destination" }, log);
                return;
            }
            let mut force = false;
            if s.state == 1 && inp.check_dest_expired {
                if inp.near_investigate && inp.location_check_ok {
                    force = true;
                }
                log.rec("check_dest_start(setting2)");
            }
            if force || inp.actor_arrived {
                if force {
                    log.rec("actor_clear()");
                }
                log.rec("group_mark(investigate)");
                s.state = 6;
                log.rec("looking_start(1)");
            }
        }
        2 => {
            if inp.actor_pathing {
                if !inp.actor_check_b && s.has_door {
                    log.rec("combat_state_set_point(door_world)");
                    log.rec("group_unmark(door)");
                }
                fail(s, if inp.actor_check_b { "Pathing failed while moving to search door" } else { "Path Building failed to search door" }, log);
                return;
            }
            if inp.actor_arrived {
                if s.has_door {
                    log.rec("group_door_call(door)");
                    if inp.process_level == 0 {
                        log.rec("actor_call_9cf0()");
                        s.state = 4;
                        log.rec("looking_start(3)");
                    } else {
                        if !inp.has_teleport {
                            return; // canon break: door stays set
                        }
                        log.rec("request_fill(teleport,0)");
                        if !inp.submit_ok {
                            fail(s, "Cannot setup path through search door", log);
                            return;
                        }
                        log.rec("actor_submit()");
                        s.state = 2;
                    }
                    s.has_door = false;
                } else {
                    s.state = 6;
                    log.rec("looking_start(1)");
                }
            }
        }
        3 => {
            if inp.actor_pathing {
                if !inp.actor_check_b && inp.has_failed_dest && inp.has_graph {
                    log.rec("failed_dest_init(0)");
                    log.rec("graph_add(failed,1)");
                    log.rec("group_want_update()");
                }
                fail(s, if inp.actor_check_b { "Pathing failed while searching" } else { "Path Building failed to search" }, log);
                return;
            }
            if inp.check_door_expired && inp.process_level == 0 {
                log.rec("check_door_start(setting)");
                if inp.has_door {
                    log.rec("request_fill(door,0)");
                    if inp.submit_ok {
                        log.rec("actor_submit()");
                        s.state = 2;
                        s.has_door = true;
                        log.rec("group_mark(door)");
                        return;
                    }
                }
            }
            let mut force = false;
            if inp.has_graph && inp.check_dest_expired {
                if inp.dest_dist < inp.dest_threshold && inp.dest_ok {
                    force = true;
                    if (inp.neighbors == 1 || inp.neighbors == 2) && inp.dest_dist > inp.neighbor_limit {
                        force = false;
                    }
                    if force {
                        log.rec("actor_clear()");
                    }
                }
                log.rec("check_dest_start(setting)");
            }
            if force || inp.actor_arrived {
                s.state = 6;
                log.rec("looking_start(1)");
            }
        }
        4 => {
            if inp.fade_value <= 0.0 {
                if s.has_door {
                    log.rec("actor_set_angle(wrap(door_rot_z))");
                }
                s.state = 5;
            }
        }
        5 => {
            if inp.looking_expired {
                if inp.fade_value < 1.0 {
                    log.rec("actor_fade_call()");
                }
                s.state = 0;
            }
        }
        6 => {
            if inp.looking_expired {
                s.state = 0;
            }
        }
        7 => {
            if inp.area_update_before_looking && !inp.center_same_space {
                return;
            }
            if inp.looking_expired {
                s.state = 0;
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs() -> SearchInputs {
        SearchInputs {
            process_level: 1, secondary_item: 0, group_searching: false, point_value: None,
            submit_ok: true, has_door: false, has_graph: false, center_same_space: false,
            center_distance: 0.0, center_valid: false, member_is_other: false, is_creature: false,
            target_kind: 0, point_same_space: false, has_ignores: false, actor_pathing: false,
            actor_check_b: false, actor_arrived: false, check_dest_expired: false,
            near_investigate: false, location_check_ok: false, check_door_expired: false,
            fade_value: 1.0, looking_expired: false, area_update_before_looking: false,
            dest_dist: 0.0, dest_threshold: 1.0, dest_ok: false, neighbors: 0,
            neighbor_limit: 0.0, has_failed_dest: false, has_teleport: false,
        }
    }

    #[test]
    fn state0_secondary_shortcut() {
        let mut log = Log::default();
        let mut s = SearchProcState { state: 0, has_door: false, failure: None };
        let mut inp = inputs();
        inp.process_level = 0;
        inp.secondary_item = 4;
        search_update(&mut s, &inp, &mut log);
        assert_eq!(s.state, 7);
    }

    #[test]
    fn state5_fade_cycle() {
        let mut log = Log::default();
        let mut s = SearchProcState { state: 5, has_door: false, failure: None };
        let mut inp = inputs();
        inp.looking_expired = true;
        inp.fade_value = 0.5;
        search_update(&mut s, &inp, &mut log);
        assert_eq!(s.state, 0);
    }

    #[test]
    fn state1_pathing_fail() {
        let mut log = Log::default();
        let mut s = SearchProcState { state: 1, has_door: false, failure: None };
        let mut inp = inputs();
        inp.actor_pathing = true;
        search_update(&mut s, &inp, &mut log);
        assert_eq!(s.failure, Some("Path Building failed to destination"));
    }
}

// 0x007cf390: current target point: result = zero point; if field10
// present: result = its point helper. If result equals the zero point
// (exact component equality in canon): height = player field at
// 0x5f4; result = camera current target position + (0, 0, height).
// Return result.
pub fn current_target_point(
    field10_point: Option<[f32; 3]>,
    target_pos: [f32; 3],
    player_height: f32,
    log: &mut Log,
) -> [f32; 3] {
    let mut result = [0.0f32; 3];
    if field10_point.is_some() {
        log.rec("field10_point()");
        result = field10_point.unwrap();
    }
    if result == [0.0; 3] {
        result = [target_pos[0], target_pos[1], target_pos[2] + player_height];
        log.rec("target_pos_plus_height()");
    }
    result
}

// 0x007d5e20: melee state-4 update: state != 4 returns. ctx = getter
// A; target = getter B; reach = range getter; dist = dist getter;
// mid = within-range sibling; process = ctx process. getter A
// (discarded). threshold = dist + shared double const (a DOUBLE in
// canon: the float dist is promoted and the comparisons promote
// reach the same way). If (reach >=
// threshold and owner check) or !owner check: compute point2; ready =
// false; if ctx check A: ready = true; else if !ctx check B: if ctx
// position out: radius helper; diff; ready = within sibling (2d
// length - radius, dist, 0). If !ready: move sibling (&point2). If
// ctx arrived: if !mid: reset sibling; return. If ctx check C: ctx
// clear (0); return. getter A (discarded). If reach <= threshold and
// owner check: if mid and reach < *global * 2: approach sibling; else
// reset sibling; return. If field14 and within sibling (reach, dist *
// 2, 0) and owner check and ctx virtual (0x218) and process and
// process virtual (0x3f4): if reach helper (ctx, target, 0): if
// random % 100 < (int)(*global * 100): attack value = anim char check
// == 0x6c ? 0x1a : 0x20; call attack sibling (value, 0); return.
// Return (falls through). Else if field14: call sibling 4c00 (reach,
// dist).
#[allow(clippy::too_many_arguments)]
pub fn melee_state4_update(
    state: i32,
    reach: f32,
    dist: f32,
    mid: bool,
    shared_const: f64,
    owner_check: bool,
    ctx_check_a: bool,
    ctx_check_b: bool,
    has_pos: bool,
    within_result: bool,
    ctx_arrived: bool,
    ctx_check_c: bool,
    global_ptr: f32,
    field14: bool,
    within2_result: bool,
    ctx_v218: bool,
    has_process: bool,
    process_v3f4: bool,
    reach_helper_ok: bool,
    random_roll: u32,
    global_chance: f32,
    anim_char: i32,
    log: &mut Log,
) {
    if state != 4 {
        return;
    }
    log.rec("within_range_sibling()");
    let threshold = dist as f64 + shared_const;
    if ((reach as f64 >= threshold && owner_check) || !owner_check) {
        log.rec("point_helper(ctx,target,target_pos,dist)");
        let mut ready = false;
        if ctx_check_a {
            ready = true;
        } else if !ctx_check_b && has_pos {
            log.rec("radius_helper(ctx,target)");
            ready = within_result;
            if ready {
                log.rec("within_sibling(len-radius,dist,0)");
            }
        }
        if !ready {
            log.rec("move_sibling(&point2)");
        }
    }
    if ctx_arrived {
        if !mid {
            log.rec("reset_sibling()");
        }
        return;
    }
    if ctx_check_c {
        log.rec("ctx_clear(0)");
        return;
    }
    if reach as f64 <= threshold && owner_check {
        if mid && reach < global_ptr * 2.0 {
            log.rec("approach_sibling()");
        } else {
            log.rec("reset_sibling()");
        }
        return;
    }
    if field14 && within2_result && owner_check && ctx_v218 && has_process && process_v3f4 {
        log.rec("within_sibling(reach,dist*2,0)");
        if reach_helper_ok {
            log.rec("reach_helper(ctx,target,0)");
            if ((random_roll % 100) as i32) < (global_chance * 100.0) as i32 {
                let attack = if anim_char == 0x6c { 0x1a } else { 0x20 };
                let _ = attack;
                log.rec("attack_sibling(value,0)");
                return;
            }
        }
        return;
    } else if field14 {
        log.rec("sibling_4c00(reach,dist)");
    }
}
