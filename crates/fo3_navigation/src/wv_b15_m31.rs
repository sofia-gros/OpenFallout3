//! Thirty-first group of the 005e0000 block: the waypoint step
//! search, the obstacle manager construction, the closest goal
//! find, and the close-point path build.

/// 0x005f89d0: the waypoint step search: under the context guard
/// (tag 0x2d, events) the initial build seam must pass. Two helper
/// objects are allocated (events) and wired into both the working
/// object and a temporary copy. For each argument element from
/// index 1: the temporary's dual location takes the element
/// (events); a successful step seam (global step size input) with
/// a constructed step location and a fresh sub-object goes to the
/// build seam — success moves the position back, stores the step
/// location, applies the sub-object to the arguments (event), sets
/// the flag, and returns true. The saved reference tracks the last
/// element (event). On exhaustion the temporary's pointers are
/// nulled, only the first allocation is deleted (event — the
/// second is not freed on this path in canon), the working
/// pointer clears, the flag sets, and the result is true.
pub fn waypoint_step_search(
    count: usize,
    step_size: f32,
    build_initial: &dyn Fn() -> bool,
    step: &dyn Fn(usize, f32) -> bool,
    build_step: &dyn Fn(usize) -> bool,
    events: &mut Vec<(&'static str, usize)>,
) -> bool {
    events.push(("guard_set", 0x2d));
    if !build_initial() {
        events.push(("guard_restore", 0));
        return false;
    }
    events.push(("copy_saved", 0));
    events.push(("alloc_first", 0));
    events.push(("alloc_second", 0));
    events.push(("copy_temp", 0));
    let mut i = 1usize;
    while i < count {
        events.push(("copy_element", i));
        events.push(("assign_dual", i));
        if step(i, step_size) {
            events.push(("construct_step", i));
            events.push(("assign_dual_step", i));
            events.push(("construct_sub", i));
            if build_step(i) {
                events.push(("move_position", i));
                events.push(("store_step", i));
                events.push(("apply_sub", i));
                events.push(("set_flag", 0));
                events.push(("guard_restore", 0));
                return true;
            }
            events.push(("destroy_sub", i));
        }
        events.push(("assign_saved", i));
        i += 1;
    }
    events.push(("delete_first", 0));
    events.push(("clear_pointer", 0));
    events.push(("set_flag", 0));
    events.push(("guard_restore", 0));
    true
}

/// The obstacle manager's constructed state.
pub struct ManagerState {
    pub listeners: [Option<u64>; 2],
    pub paused: bool,
    pub task_count: u32,
    pub interval: f32,
    pub modifier_active: bool,
}

/// 0x005e9600: constructs the obstacle manager: the critical
/// section base and the members are constructed in declaration
/// order — three maps of 37 buckets, two queues of (7, 8), three
/// more maps of 37 (events with their arguments) — under the
/// memory context guard 46; the listeners clear, paused clears,
/// the task count zeroes, the interval is 0.5, and the modifier
/// flag clears.
pub fn construct_obstacle_manager(events: &mut Vec<(&'static str, u32)>) -> ManagerState {
    events.push(("init_critical_section", 0));
    events.push(("construct_map", 37));
    events.push(("construct_queue", 7));
    events.push(("construct_queue", 7));
    events.push(("construct_map", 37));
    events.push(("construct_map", 37));
    events.push(("construct_map", 37));
    events.push(("construct_map", 37));
    events.push(("context_set", 46));
    events.push(("context_restore", 0));
    ManagerState {
        listeners: [None, None],
        paused: false,
        task_count: 0,
        interval: 0.5,
        modifier_active: false,
    }
}

/// 0x005ec900: finds the closest goal point: the info list is
/// collected (event); each resolvable mesh is queried (location,
/// target radius, water flag) for a triangle and edge; the edge
/// vertices and centre come from seams; the intersection starts
/// at the centre and, when the intersect seam hits, moves a tenth
/// of the way from the centre toward it (canon computes
/// intersection += (centre - intersection) * 0.1 after seeding
/// intersection = centre — the seam supplies the raw hit point).
/// The smallest squared distance wins; the result location is
/// constructed from the closest point, info, and triangle and
/// copy-assigned out (event). No candidate returns false.
#[allow(clippy::too_many_arguments)]
pub fn find_closest_goal(
    location: [f32; 3],
    radius: f32,
    allow_water: bool,
    info_count: usize,
    mesh_ok: &dyn Fn(usize) -> bool,
    query: &dyn Fn(usize) -> Option<(u16, i32)>,
    vertices: &dyn Fn(usize, u16, i32) -> ([f32; 3], [f32; 3]),
    center: &dyn Fn(usize, u16) -> [f32; 3],
    intersect: &dyn Fn(usize, [f32; 3], [f32; 3], [f32; 3]) -> Option<[f32; 3]>,
    events: &mut Vec<(&'static str, u32)>,
) -> Option<([f32; 3], usize, u16)> {
    events.push(("collect_infos", 0));
    let mut closest_dist = f32::MAX;
    let mut closest_mesh: i64 = -1;
    let mut closest_tri: u16 = 0xffff;
    let mut closest_point = [0.0f32; 3];
    for i in 0..info_count {
        if !mesh_ok(i) {
            continue;
        }
        if let Some((tri, edge)) = query(i) {
            let (v0, v1) = vertices(i, tri, edge);
            let c = center(i, tri);
            let mut intersection = c;
            if let Some(hit) = intersect(i, location, v0, v1) {
                intersection = [
                    hit[0] + (c[0] - hit[0]) * 0.1,
                    hit[1] + (c[1] - hit[1]) * 0.1,
                    hit[2] + (c[2] - hit[2]) * 0.1,
                ];
            }
            let d = [
                intersection[0] - location[0],
                intersection[1] - location[1],
                intersection[2] - location[2],
            ];
            let dist = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
            if dist < closest_dist {
                closest_dist = dist;
                closest_mesh = i as i64;
                closest_tri = tri;
                closest_point = intersection;
            }
        }
        events.push(("release_mesh", i as u32));
    }
    let _ = (radius, allow_water);
    if closest_mesh == -1 {
        return None;
    }
    events.push(("store_result", closest_mesh as u32));
    Some((closest_point, closest_mesh as usize, closest_tri))
}

/// 0x005fb040: the close-point path build: under the context
/// guard 45, a failed goal prepare or acquire delegates to the
/// avoid spawn (0x005f3cb0) through the seam; an unready target
/// needs its flag query (0x005fda30) and its own acquire, else the
/// same delegation. The flee search over the two scratch arrays
/// (32, 0, 0) must produce a last triangle (failure returns false
/// outright); its centre may be pushed out to the request radius
/// by the pair seam. Both endpoints are added to the solution
/// (events), the node indices reset, and the smoother seam runs;
/// on success with the request flag and more than two nodes, the
/// first node's tangent is set from the curved seam (0x005f27d0);
/// on failure the solution's flag byte is set (event).
#[allow(clippy::too_many_arguments)]
pub fn close_point_build(
    radius: f32,
    prepare: &dyn Fn() -> bool,
    acquire: &dyn Fn() -> Option<(u64, u16)>,
    target_ready: &dyn Fn() -> bool,
    target_flag_query: &dyn Fn() -> bool,
    target_acquire: &dyn Fn() -> Option<(u64, u16)>,
    avoid: &dyn Fn() -> bool,
    flee_search: &dyn Fn() -> Option<(u64, u16, [f32; 3])>,
    pair_query: &dyn Fn() -> Option<([f32; 3], [f32; 3])>,
    smooth: &dyn Fn() -> bool,
    request_flag: &dyn Fn() -> bool,
    node_count: &dyn Fn() -> usize,
    curved: &dyn Fn() -> [f32; 3],
    events: &mut Vec<&'static str>,
) -> bool {
    events.push("context_set");
    if !prepare() {
        events.push("context_restore");
        return avoid();
    }
    if acquire().is_none() {
        events.push("context_restore");
        return avoid();
    }
    events.push("release_start_mesh_later");
    if !target_ready() {
        if !target_flag_query() {
            events.push("context_restore");
            return avoid();
        }
        if target_acquire().is_none() {
            events.push("context_restore");
            return avoid();
        }
        events.push("release_target_mesh_later");
    }
    events.push("construct_arrays");
    let (last_mesh, _last_tri, mut end) = match flee_search() {
        Some(r) => r,
        None => {
            events.push("context_restore");
            return false;
        }
    };
    if let Some((_first, second)) = pair_query() {
        let j = [end[0] - second[0], end[1] - second[1], end[2] - second[2]];
        let length = (j[0] * j[0] + j[1] * j[1] + j[2] * j[2]).sqrt();
        if length < radius {
            end = [
                second[0] + j[0] * radius,
                second[1] + j[1] * radius,
                second[2] + j[2] * radius,
            ];
        }
    }
    events.push("add_start");
    events.push("add_end");
    events.push("reset_indices");
    let cf = smooth();
    if cf {
        if request_flag() && node_count() > 2 {
            let _tangent = curved();
            events.push("set_tangent");
        }
    } else {
        events.push("set_solution_flag");
    }
    let _ = last_mesh;
    events.push("context_restore");
    cf
}
