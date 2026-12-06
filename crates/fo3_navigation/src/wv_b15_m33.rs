//! Thirty-third group of the 005e0000 block: the collection
//! pass, the manager release, the attachment apply, the follow
//! request build, and the line-of-sight path build.

/// One map value for the collection pass.
pub struct CollectValue {
    pub mesh: Option<u64>,
    pub items: Vec<u64>,
}

/// 0x005ff750: the collection pass: under the lock (events), the
/// first map walk gathers every resolvable mesh into the mesh
/// array (release events per entry); the context apply seam runs
/// with the array (event); the second walk stores each item of
/// every mesh-backed value through the store body (0x005fe3c0,
/// events). Returns true.
pub fn collection_pass(
    values: &[CollectValue],
    events: &mut Vec<(&'static str, u64)>,
) -> bool {
    events.push(("lock", 0));
    for value in values {
        if let Some(mesh) = value.mesh {
            events.push(("add_mesh", mesh));
            events.push(("release_mesh", mesh));
        }
    }
    events.push(("apply_context", 0));
    for value in values {
        if let Some(mesh) = value.mesh {
            for item in &value.items {
                events.push(("store_item", *item));
            }
            events.push(("release_mesh", mesh));
        }
    }
    events.push(("destroy_meshes", 0));
    events.push(("unlock", 0));
    true
}

/// 0x005e4c80: releases an item to the manager: without a manager
/// or without the item's reference nothing happens; the reference
/// is submitted to the manager (event) and the slot is then
/// released (decrement event, delete event when it reaches zero)
/// and cleared. Returns the slot's final state.
pub fn release_to_manager(
    has_manager: bool,
    slot: &mut Option<u64>,
    submit: &dyn Fn(u64),
    release: &dyn Fn(u64) -> bool,
    events: &mut Vec<(&'static str, u64)>,
) -> Option<u64> {
    if !has_manager {
        return *slot;
    }
    let reference = (*slot)?;
    submit(reference);
    events.push(("submit", reference));
    if let Some(current) = *slot {
        let deleted = release(current);
        events.push(("release_ref", current));
        if deleted {
            events.push(("delete_ref", current));
        }
        *slot = None;
    }
    *slot
}

/// 0x005e4b90: applies an attachment: a present extra pointer sets
/// the node's property (event); the debug box build (0x005e4890)
/// produces the held node through the seam; the node attaches it
/// with flag 1 and runs both update seams (events).
pub fn apply_attachment(
    has_extra: bool,
    build_box: &dyn Fn() -> u64,
    events: &mut Vec<(&'static str, u64)>,
) {
    if has_extra {
        events.push(("set_property", 0));
    }
    let held = build_box();
    events.push(("attach", held));
    events.push(("update_node", 0));
    events.push(("update_node_typed", 0));
}

/// The built follow request.
pub struct FollowRequest {
    pub goal_radius: f32,
    pub target_radius: f32,
    pub min_distance: f32,
    pub max_distance: f32,
}

/// 0x005fb660: builds the follow request: start and destination
/// locations are constructed from the two actors (events). Each
/// radius is the larger of the bound X/Y spans, scaled, floored
/// at 32, and halved. The minimum distance is computed in double
/// precision — (double)0.9f times the distance plus the actor
/// radius — and stored as a float; the maximum is the float sum
/// of the distance and the actor radius. The dispatch seam
/// (with false) answers.
pub fn build_follow_request(
    actor_bounds: ([f32; 3], [f32; 3]),
    actor_scale: f32,
    target_bounds: ([f32; 3], [f32; 3]),
    target_scale: f32,
    distance: f32,
    dispatch: &dyn Fn(&FollowRequest) -> bool,
    events: &mut Vec<&'static str>,
) -> bool {
    events.push("copy_start");
    events.push("copy_dest");
    let radius = |bounds: ([f32; 3], [f32; 3]), scale: f32| {
        let fx = bounds.1[0] - bounds.0[0];
        let fy = bounds.1[1] - bounds.0[1];
        let mut r = if fx > fy { fx } else { fy };
        r *= scale;
        r = if r > 32.0 { r } else { 32.0 };
        r * 0.5
    };
    let actor_radius = radius(actor_bounds, actor_scale);
    let target_radius = radius(target_bounds, target_scale);
    let request = FollowRequest {
        goal_radius: actor_radius,
        target_radius,
        min_distance: ((0.9f32 as f64 * distance as f64) + actor_radius as f64) as f32,
        max_distance: distance + actor_radius,
    };
    dispatch(&request)
}

/// Search seam results for the line-of-sight build.
pub struct LosSearch {
    pub main_found: bool,
    pub field_a: u64,
    pub field_b: u64,
    pub field_c: u64,
    pub last_node: Option<(u64, u16)>,
}

/// 0x005fb9e0: the line-of-sight path build: under the alloc
/// scope, the start prepare (0x005fcc10) and acquire (0x005fc8f0)
/// must pass (failures return false). The search chain
/// short-circuits: the main search, then the partial search on
/// each non-zero fallback field in order (the first sets
/// partial1, the others partial2). A find takes the last node,
/// resets the solution (event), copies the request, builds the
/// goal from the node's centre (event), and runs the inner build
/// (0x005fb8c0). When nothing was found, or the build failed with
/// a partial set, the holder scan (0x005fff00) may supply a mesh
/// and triangle: with no end entry the start is appended (event,
/// end index 0), and the entry at the end index is set from the
/// scanned centre location (event). Returns the build result.
#[allow(clippy::too_many_arguments)]
pub fn los_path_build(
    prepare: &dyn Fn() -> bool,
    acquire: &dyn Fn() -> Option<(u64, i32)>,
    search: &dyn Fn() -> LosSearch,
    partial: &dyn Fn(u64) -> bool,
    centre: &dyn Fn(u64, u16) -> [f32; 3],
    inner_build: &dyn Fn() -> bool,
    holder_scan: &dyn Fn() -> Option<(u64, i32)>,
    solution: &mut (i64, usize),
    events: &mut Vec<&'static str>,
) -> bool {
    events.push("enter_scope");
    if !prepare() {
        events.push("exit_scope");
        return false;
    }
    let (_start_mesh, _start_tri) = match acquire() {
        Some(r) => r,
        None => {
            events.push("exit_scope");
            return false;
        }
    };
    events.push("construct_search");
    let results = search();
    let mut partial1 = false;
    let mut partial2 = false;
    let mut found = results.main_found;
    if !found && results.field_a != 0 {
        partial1 = partial(results.field_a);
        found = partial1;
    }
    if !found && results.field_b != 0 {
        partial2 = partial(results.field_b);
        found = partial2;
    }
    if !found && results.field_c != 0 {
        partial2 = partial(results.field_c);
        found = partial2;
    }
    let mut result = false;
    if found {
        let (mesh, tri) = results.last_node.expect("search found without a last node");
        let _e = centre(mesh, tri);
        events.push("reset_solution");
        events.push("copy_request");
        events.push("build_goal");
        result = inner_build();
    }
    if !found || (!result && (partial1 || partial2)) {
        if let Some((_mesh, _tri)) = holder_scan() {
            let (end_index, count) = solution;
            let mut index = *end_index;
            if index == -1 || *count == 0 {
                events.push("append_start");
                *end_index = 0;
                index = 0;
            }
            let _ = index;
            events.push("set_entry");
        }
    }
    events.push("release_start_mesh");
    events.push("exit_scope");
    result
}
