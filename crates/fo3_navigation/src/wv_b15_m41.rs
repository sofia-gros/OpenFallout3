//! The two path-building orchestrators of the 005e0000 block.

/// Request fields used by the route search.
#[derive(Clone, Copy)]
pub struct RouteRequest {
    pub max_attempts: i32,
    pub target_radius: f32,
    pub allow_partial: bool,
    pub unk94: bool,
    pub unk99: bool,
    pub unk_a2: bool,
    pub unk_a3: bool,
}

/// A route record.
#[derive(Clone, Copy)]
pub struct RouteRecord {
    pub point: [f32; 3],
    pub mesh: u32,
    pub triangle: u16,
}

/// The outcome of one route build attempt.
pub struct RouteOutcome {
    pub ok: bool,
    pub records: Vec<RouteRecord>,
    pub indices: Vec<u32>,
}

fn within_goal(point: [f32; 3], goal: ([f32; 3], u32), target_radius: f32) -> (bool, u32) {
    let (gpos, gflags) = goal;
    let delta = [
        point[0] - gpos[0],
        point[1] - gpos[1],
        point[2] - gpos[2],
    ];
    let loose = gflags & 4;
    let radius = if loose != 0 { 80.0 } else { target_radius };
    (
        delta[0] * delta[0] + delta[1] * delta[1] < radius * radius && delta[2].abs() < 180.0,
        loose,
    )
}

/// 005eee90: the multi-attempt route search. Returns 0 (full), 1
/// (partial) or 2 (failed).
#[allow(clippy::too_many_arguments)]
pub fn route_search(
    global_flag: bool,
    request: &RouteRequest,
    goal_node_index: usize,
    goal_arg: i32,
    path_check: &dyn Fn() -> bool,
    node_count: &dyn Fn() -> usize,
    node_acquire: &dyn Fn(usize) -> Option<u32>,
    extra_meshes: &dyn Fn() -> Vec<u32>,
    route_build: &dyn Fn() -> RouteOutcome,
    search: &dyn Fn() -> bool,
    goal_node: &dyn Fn() -> ([f32; 3], u32),
    points: &mut Vec<[f32; 3]>,
    events: &mut Vec<&'static str>,
) -> i32 {
    if global_flag && !request.unk94 && !request.unk99 && !request.unk_a2 && path_check() {
        return 0;
    }
    let mut max_attempts = request.max_attempts;
    if max_attempts > 10 {
        max_attempts = 10;
    } else if max_attempts < 1 {
        max_attempts = 1;
    }
    let mut meshes: Vec<u32> = Vec::new();
    events.push("clear_meshes");
    for i in 0..node_count() {
        if let Some(mesh) = node_acquire(i) {
            meshes.push(mesh);
            events.push("mesh_info_add");
        }
    }
    let mut partial = false;
    for attempt in 0..max_attempts {
        if attempt == 1 {
            for extra in extra_meshes() {
                if !meshes.contains(&extra) {
                    meshes.push(extra);
                    events.push("mesh_info_add");
                }
            }
        }
        let outcome = route_build();
        if !outcome.ok {
            if outcome.records.is_empty() {
                if attempt >= 1 {
                    return 2;
                }
                continue;
            }
            let last = *outcome.records.last().unwrap();
            if goal_node_index == goal_arg as usize {
                let (inside, loose) = within_goal(last.point, goal_node(), request.target_radius);
                if inside {
                    if !request.allow_partial {
                        return 2;
                    }
                    if loose != 4 {
                        partial = true;
                        events.push("solution_partial");
                    }
                } else {
                    if attempt == 0 {
                        continue;
                    }
                    partial = true;
                    events.push("solution_partial");
                }
            } else {
                partial = true;
                events.push("solution_partial");
            }
            if !request.allow_partial {
                return 2;
            }
            events.push("goal_set_from_last");
        }
        let saved = points.len();
        if !search() {
            if attempt == max_attempts - 1 && request.unk_a3 {
                events.push("set_partial");
                partial = true;
                for record in &outcome.records {
                    points.push(record.point);
                    events.push("add_point");
                }
            } else {
                let last_point = points.last().copied();
                if let Some(lp) = last_point {
                    if goal_node_index == goal_arg as usize {
                        let (inside, _) = within_goal(lp, goal_node(), request.target_radius);
                        if inside {
                            break;
                        }
                    }
                }
                if outcome.indices.is_empty() || attempt == max_attempts - 1 {
                    if last_point.is_some() {
                        events.push("set_partial");
                        if request.allow_partial {
                            return 1;
                        }
                        while points.len() != saved {
                            points.pop();
                        }
                        return 2;
                    }
                    return 2;
                } else {
                    if attempt < max_attempts - 1 {
                        while points.len() != saved {
                            points.pop();
                        }
                    }
                    continue;
                }
            }
        }
        break;
    }
    if partial {
        1
    } else {
        0
    }
}

/// A door record.
#[derive(Clone, Copy)]
pub struct DoorRec {
    pub position: [f32; 3],
    pub mesh: u32,
    pub triangle: u16,
}

/// Entry node information.
#[derive(Clone, Copy)]
pub struct NodeInfo {
    pub is_ref: bool,
    pub ref_id: u32,
    pub cell: u32,
}

fn len_xy(d: [f32; 3]) -> f32 {
    (d[0] * d[0] + d[1] * d[1]).sqrt()
}

/// 005f0070: connects two solution entries, trying a direct detailed
/// path first and falling back to the route search.
#[allow(clippy::too_many_arguments)]
pub fn segment_connect(
    a: usize,
    b: usize,
    start_classify: &dyn Fn() -> (i32, Vec<[f32; 3]>, Vec<DoorRec>),
    goal_classify: &dyn Fn() -> (i32, Vec<[f32; 3]>, Vec<DoorRec>),
    entry_point: &dyn Fn(usize) -> [f32; 3],
    detailed: &dyn Fn() -> (i32, Vec<[f32; 3]>),
    node_info: &dyn Fn(usize) -> NodeInfo,
    entry_cell: &dyn Fn(usize) -> u32,
    solution_count: &dyn Fn() -> usize,
    edge_snap: &dyn Fn() -> bool,
    route_search_call: &dyn Fn([f32; 3], [f32; 3]) -> i32,
    los_check: &dyn Fn() -> bool,
    float68: f32,
    threshold: f32,
    failed: &mut bool,
    events: &mut Vec<&'static str>,
) -> bool {
    let (start_result, start_path, start_doors) = start_classify();
    let (goal_result, mut goal_path, goal_doors) = goal_classify();
    if start_result == 0 || goal_result == 0 {
        return false;
    }
    let mut start_dist = 0.0f32;
    if !start_doors.is_empty() {
        let d = start_doors[0].position;
        let e = entry_point(a);
        start_dist = len_xy([d[0] - e[0], d[1] - e[1], d[2] - e[2]]);
    }
    let mut goal_dist = 0.0f32;
    if !goal_doors.is_empty() {
        let d = goal_doors[0].position;
        let e = entry_point(b);
        goal_dist = len_xy([d[0] - e[0], d[1] - e[1], d[2] - e[2]]);
    }
    let ea = entry_point(a);
    let eb = entry_point(b);
    let direct = len_xy([ea[0] - eb[0], ea[1] - eb[1], ea[2] - eb[2]]);
    let mut try_direct = direct < (start_dist + goal_dist) * 2.0;
    if start_result == 2 || goal_result == 2 {
        if direct < 512.0 {
            try_direct = true;
        }
    }
    let node_logic = |events: &mut Vec<&'static str>| {
        let node = node_info(b);
        if node.is_ref {
            events.push("last_segment_set_ref");
        } else if node.cell != 0 {
            if solution_count() > b + 1 && entry_cell(b + 1) == node.cell {
                events.push("add_next_point");
                events.push("last_segment_set_flag4");
            }
        }
    };
    if try_direct {
        let (code, points) = detailed();
        match code {
            1 => {
                for _ in &points {
                    events.push("add_point");
                }
                node_logic(events);
                return true;
            }
            0 => return false,
            _ => {}
        }
    }
    if start_result == 2 {
        return false;
    }
    if goal_result == 2 {
        if goal_doors.is_empty() {
            return false;
        }
        if !edge_snap() {
            *failed = true;
            events.push("set_failed");
        }
        goal_path.push(goal_doors[0].position);
        events.push("goal_path_append_door");
    }
    for _ in &start_path[..start_path.len().saturating_sub(1)] {
        events.push("add_point");
    }
    let start_last = *start_path.last().unwrap();
    let goal_last = *goal_path.last().unwrap();
    match route_search_call(start_last, goal_last) {
        2 => {
            if direct < 512.0 && float68 < threshold {
                if los_check() {
                    return false;
                }
                let (code, retry) = detailed();
                if code != 1 {
                    return false;
                }
                *failed = false;
                events.push("set_failed_false");
                for _ in &retry {
                    events.push("add_point");
                }
                return !*failed;
            }
            false
        }
        0 => {
            for _ in goal_path.iter().rev() {
                events.push("add_point");
            }
            node_logic(events);
            !*failed
        }
        1 => {
            *failed = true;
            events.push("set_failed");
            false
        }
        _ => false,
    }
}
