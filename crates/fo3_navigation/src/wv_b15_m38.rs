//! Thirty-eighth group of the 005e0000 block: the state machine
//! tick, the forced refresh, the route build, the interpolate,
//! and the point-to-point handler.

/// State for the state machine tick.
pub struct TickState {
    pub state: i32,
    pub time: f32,
    pub rebuild: bool,
    pub pending: i32,
}

/// 0x005e8fd0: the state machine tick: under the context guard,
/// a missing global returns at once; under the lock the time
/// decreases by the frame delta. State 0 runs the processing
/// steps in canon order (events), with the rebuild branch choosing
/// the group iteration over the worker/gather pair; the advance
/// rule is: with pending work, advance when the background count
/// is positive and equals the completed count with time expired,
/// or when there is no background work and time expired; without
/// pending work, advance when background equals completed with
/// time expired. Advancing calls the manager seam and moves to
/// state 1. State 1 waits for the manager seam; then, with
/// background work, the portal match, change check, and dual
/// clear run (events), the map drains, the manager closes, the
/// time resets to 0.5, the state returns to 0, and a changed
/// result with a ready listener notifies (event).
pub fn state_machine_tick(
    state: &mut TickState,
    global_present: bool,
    frame_delta: f32,
    counts: &dyn Fn() -> (u32, u32),
    manager_done: &dyn Fn() -> bool,
    changed_check: &dyn Fn() -> bool,
    listener_ready: bool,
    events: &mut Vec<&'static str>,
) {
    events.push("context_set");
    if !global_present {
        events.push("context_restore");
        return;
    }
    events.push("lock");
    let mut changed = false;
    state.time -= frame_delta;
    match state.state {
        0 => {
            for step in [
                "process_names",
                "sweep_pending",
                "flush_groups",
                "drain_targets",
                "step_a",
                "step_b",
            ] {
                events.push(step);
            }
            if state.rebuild {
                events.push("group_iterate");
                state.rebuild = false;
            } else {
                events.push("worker_process");
                events.push("gather_results");
            }
            events.push("tracker_scan");
            let (completed, background) = counts();
            let mut advance = false;
            if state.pending > 0 {
                if background > 0 {
                    if background == completed && state.time <= 0.0 {
                        advance = true;
                    }
                } else if state.time <= 0.0 {
                    advance = true;
                }
            } else if background > 0 && background == completed && state.time <= 0.0 {
                advance = true;
            }
            if advance {
                events.push("manager_begin");
                state.state = 1;
            }
        }
        1 => {
            if manager_done() {
                let (_completed, background) = counts();
                if background > 0 {
                    events.push("match_portals");
                    changed = changed_check();
                    events.push("clear_dual");
                }
                events.push("drain_map");
                events.push("manager_end");
                state.time = 0.5;
                state.state = 0;
                if changed && listener_ready {
                    events.push("notify_listener");
                }
            }
        }
        _ => {}
    }
    events.push("unlock");
    events.push("context_restore");
}

/// 0x005e91d0: the forced refresh: under the lock, three wait
/// loops spin (sleep events) until the two count seams agree;
/// between them the manager is begun and polled to completion
/// (events), and the portal match / change / clear cycle runs
/// three times with the full processing sequence in the middle
/// (events in canon order). The time takes the extern constant
/// (input), the state zeroes, a ready listener is notified
/// (event), and the manager closes.
pub fn forced_refresh(
    time_constant: f32,
    counts_equal: &dyn Fn() -> bool,
    manager_done: &dyn Fn() -> bool,
    listener_ready: bool,
    events: &mut Vec<&'static str>,
) -> (f32, i32) {
    events.push("lock");
    let mut wait = |events: &mut Vec<&'static str>| {
        while !counts_equal() {
            events.push("sleep");
        }
    };
    wait(events);
    events.push("manager_begin");
    while !manager_done() {
        events.push("manager_poll");
    }
    for step in ["match_portals", "change_check", "clear_dual", "drain_map"] {
        events.push(step);
    }
    wait(events);
    for step in [
        "match_portals",
        "change_check",
        "clear_dual",
        "process_names",
        "sweep_pending",
        "group_iterate",
        "tracker_scan",
        "flush_groups",
        "drain_targets",
        "drain_map",
    ] {
        events.push(step);
    }
    wait(events);
    for step in ["match_portals", "change_check", "clear_dual"] {
        events.push(step);
    }
    if listener_ready {
        events.push("notify_listener");
    }
    events.push("manager_end");
    events.push("unlock");
    (time_constant, 0)
}

/// 0x005eada0: the route build: both locations must acquire
/// (0x005fc8f0, failures return false); the search object takes
/// the edge route (event) and the search seam answers.
pub fn route_build(
    start: &dyn Fn() -> Option<(u64, u16)>,
    goal: &dyn Fn() -> Option<(u64, u16)>,
    search: &dyn Fn() -> bool,
    events: &mut Vec<&'static str>,
) -> bool {
    if start().is_none() {
        return false;
    }
    if goal().is_none() {
        events.push("release_start");
        return false;
    }
    events.push("set_edges");
    let ok = search();
    events.push("destroy_search");
    events.push("release_goal");
    events.push("release_start");
    ok
}

/// 0x005ee080: the interpolate: the first location validates
/// (0x005fdde0, event) and its mesh must resolve. With the flag
/// set, the query seam runs at twice the distance to the second
/// location; a hit blends the edge endpoints and centre as
/// (p1 + p2) * 0.45 + centre * 0.1, raises Z to the ground height
/// when it is within 25, and stores the constructed location
/// (event). Without the flag, the candidate triangles are scanned:
/// with the owner radius over 150, flag-4 triangles are skipped;
/// the canon comparison assigns the best length backwards, so the
/// best length never tightens and the last qualifying candidate
/// wins — preserved. The winner's centre gets the same ground
/// raise and store. The mesh is released on scope exit (event)
/// whenever it resolved.
#[allow(clippy::too_many_arguments)]
pub fn interpolate_location(
    has_mesh: bool,
    flag_set: bool,
    span: f32,
    owner_radius: f32,
    query: &dyn Fn(f32) -> Option<(u16, i32)>,
    endpoints: &dyn Fn(u16, i32) -> ([f32; 3], [f32; 3]),
    centre: &dyn Fn(u16) -> [f32; 3],
    ground: &dyn Fn([f32; 3]) -> f32,
    candidates: &dyn Fn() -> Vec<u16>,
    tri_flag4: &dyn Fn(u16) -> bool,
    tri_centre: &dyn Fn(u16) -> [f32; 3],
    target: [f32; 3],
    events: &mut Vec<&'static str>,
) -> Option<[f32; 3]> {
    events.push("validate_location");
    if !has_mesh {
        return None;
    }
    let result = if flag_set {
        match query(span * 2.0) {
            Some((tri, edge)) => {
                let (p1, p2) = endpoints(tri, edge);
                let c = centre(tri);
                let mut point = [
                    (p1[0] + p2[0]) * 0.45 + c[0] * 0.1,
                    (p1[1] + p2[1]) * 0.45 + c[1] * 0.1,
                    (p1[2] + p2[2]) * 0.45 + c[2] * 0.1,
                ];
                let g = ground(point);
                if g + 25.0 > point[2] {
                    point[2] = g;
                }
                events.push("store_location");
                Some(point)
            }
            None => None,
        }
    } else {
        let mut best: u16 = 0xffff;
        for tri in candidates() {
            if owner_radius > 150.0 && tri_flag4(tri) {
                continue;
            }
            let c = tri_centre(tri);
            let d = [c[0] - target[0], c[1] - target[1], c[2] - target[2]];
            let length = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            if length < f32::MAX {
                // canon: the comparison value is overwritten by
                // the best-so-far instead of the reverse, so the
                // threshold stays at the maximum and every
                // qualifying candidate replaces the best.
                best = tri;
            }
        }
        if best != 0xffff {
            let mut point = tri_centre(best);
            let g = ground(point);
            if g + 25.0 > point[2] {
                point[2] = g;
            }
            events.push("store_location");
            Some(point)
        } else {
            None
        }
    };
    events.push("release_mesh");
    result
}

/// 0x005ee5a0: the point-to-point handler: both locations are
/// constructed (events) and must validate (0x005fdde0). The search
/// seam runs with a zero third argument and no smoothing. A failed
/// search with an empty route or without the request byte returns
/// false; with the byte, the solution flag is set (event). The
/// start is added; the middle route entries are added plainly
/// (events); on success the goal is added with the flag when the
/// flag argument is non-zero, else plainly; on failure the route
/// head entry is added (event). Returns the search result.
pub fn point_to_point(
    flag: i32,
    validate: &dyn Fn(bool) -> bool,
    search: &dyn Fn() -> (bool, usize, bool),
    request_byte: &dyn Fn() -> bool,
    events: &mut Vec<&'static str>,
) -> bool {
    events.push("construct_locations");
    if !validate(true) {
        return false;
    }
    if !validate(false) {
        return false;
    }
    events.push("construct_search");
    let (ok, route_len, route_empty) = search();
    if !ok {
        if route_empty || !request_byte() {
            events.push("destroy_search");
            return false;
        }
        events.push("set_solution_flag");
    }
    events.push("add_start");
    if route_len >= 2 {
        for _ in 1..route_len - 1 {
            events.push("add_plain");
        }
    }
    if ok {
        if flag != 0 {
            events.push("add_goal_flagged");
        } else {
            events.push("add_goal");
        }
    } else {
        events.push("add_route_head");
    }
    events.push("destroy_search");
    ok
}
