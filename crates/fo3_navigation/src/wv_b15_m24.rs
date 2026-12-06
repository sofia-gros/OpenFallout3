//! Twenty-fourth group of the 005e0000 block: dispatch and
//! wrapper bodies around the pathing searches.

/// 0x005ffc30: broadcasts the input to per-type handler lists
/// under the lock (events): each source item's handler list is
/// fetched or created through the map seam (creation uses the
/// item's type value), and every handler in the list receives the
/// input (the 0x005fe990 body, events). The progress fraction is
/// done / (done + remaining), or 1.0 when the total is zero.
/// Returns true.
pub fn broadcast_input(
    items: &[(i32, i32)],
    done: u32,
    remaining: u32,
    get_or_create: &dyn Fn(i32, i32) -> Vec<u64>,
    events: &mut Vec<(&'static str, u64)>,
) -> (bool, f32) {
    events.push(("lock", 0));
    for (key, kind) in items {
        events.push(("item_ref", *key as u64));
        let handlers = get_or_create(*key, *kind);
        for handler in handlers {
            events.push(("handle_input", handler));
        }
        events.push(("item_unref", *key as u64));
    }
    let total = done + remaining;
    let fraction = if total != 0 {
        done as f32 / total as f32
    } else {
        1.0
    };
    events.push(("unlock", 0));
    (true, fraction)
}

/// 0x005eebe0: the path build dispatch: with the global pathing
/// flag set, the classify seam decides: 0 fails with 2; 1 stores
/// the start and returns 1; 2 goes async — on the manager thread
/// the direct seam answers, otherwise a query is assembled (goal
/// copy, type = not allow-partial, request and door data events)
/// and the search seam is polled until its status leaves 0,
/// returning 1 with the output copy on status 1 and 2 otherwise.
/// With the flag clear, the direct goal seam decides: a goal
/// stores the start, appends the goal, and returns 1; else 2.
pub fn path_build_dispatch(
    flag_set: bool,
    allow_partial: bool,
    classify: &dyn Fn() -> i32,
    on_manager_thread: &dyn Fn() -> bool,
    direct_call: &dyn Fn() -> i32,
    search_poll: &dyn Fn() -> i32,
    direct_goal: &dyn Fn() -> Option<u64>,
    events: &mut Vec<&'static str>,
) -> i32 {
    if flag_set {
        match classify() {
            0 => 2,
            1 => {
                events.push("store_start");
                1
            }
            2 => {
                if on_manager_thread() {
                    return direct_call();
                }
                events.push("copy_goal");
                events.push(if allow_partial { "type_full" } else { "type_partial" });
                events.push("copy_doors");
                let mut status = search_poll();
                while status == 0 {
                    status = search_poll();
                }
                if status == 1 {
                    events.push("copy_output");
                    1
                } else {
                    2
                }
            }
            _ => 2,
        }
    } else {
        match direct_goal() {
            Some(_goal) => {
                events.push("store_start");
                events.push("append_goal");
                1
            }
            None => 2,
        }
    }
}

/// 0x005e6430: registers an input: without the global object
/// nothing happens. The input joins the first list (event); when
/// its id is not yet marked and a holder set exists for the id,
/// each holder is processed (events) and the id stored in the
/// input's own trailing field is marked (event).
pub fn register_input(
    global_present: bool,
    id: u32,
    marked: bool,
    trailing_id: u32,
    holders: &dyn Fn(u32) -> Option<Vec<u64>>,
    events: &mut Vec<(&'static str, u64)>,
) {
    if !global_present {
        return;
    }
    events.push(("list_add", id as u64));
    if !marked {
        if let Some(list) = holders(id) {
            for holder in list {
                events.push(("process_holder", holder));
            }
            events.push(("mark_id", trailing_id as u64));
        }
    }
}

/// 0x005e4890: builds the debug box for an obstacle: the colour
/// is (1, 0, 1, 0.5); the eight corners combine the min/max
/// bounds in canon order, and the geometry seam receives them in
/// the canon argument order (corners 7, 6, 2, 3, 4, 5, 1, 0) with
/// the colour and true; the geometry takes the data's translate
/// and rotate (events) and is stored as both the data's geometry
/// and the result.
pub fn build_debug_box(
    min: [f32; 3],
    max: [f32; 3],
    create: &dyn Fn([[f32; 3]; 8], [f32; 4]) -> u64,
    events: &mut Vec<(&'static str, u64)>,
) -> u64 {
    let corner = |x: f32, y: f32, z: f32| [x, y, z];
    let c0 = corner(min[0], min[1], min[2]);
    let c1 = corner(max[0], min[1], min[2]);
    let c2 = corner(max[0], min[1], max[2]);
    let c3 = corner(min[0], min[1], max[2]);
    let c4 = corner(min[0], max[1], min[2]);
    let c5 = corner(max[0], max[1], min[2]);
    let c6 = corner(max[0], max[1], max[2]);
    let c7 = corner(min[0], max[1], max[2]);
    let ordered = [c7, c6, c2, c3, c4, c5, c1, c0];
    let geometry = create(ordered, [1.0, 0.0, 1.0, 0.5]);
    events.push(("set_translate", geometry));
    events.push(("set_rotate", geometry));
    events.push(("store_geometry", geometry));
    geometry
}

/// 0x005e74f0: drains the map: each value goes to the submit body
/// (0x005e6bb0) when the global flag is set; otherwise it is added
/// to the array under the lock (events) and released. The map is
/// emptied at the end (event).
pub fn drain_map(
    values: &[u64],
    flag_set: bool,
    events: &mut Vec<(&'static str, u64)>,
) {
    for value in values {
        if flag_set {
            events.push(("submit_value", *value));
        } else {
            events.push(("lock", 0));
            events.push(("array_add", *value));
            events.push(("unlock", 0));
            events.push(("release_value", *value));
        }
    }
    events.push(("clear_map", 0));
}

/// 0x005ed960: the search dispatch: with the first global set and
/// a radius over 150, a list is built from the entries (node,
/// index pairs, events) and search A answers; with the second
/// global set, search B answers (trailing argument 1); otherwise
/// search C answers with the output.
pub fn search_dispatch(
    global_a: bool,
    global_b: bool,
    radius: f32,
    entries: &[(u64, u32)],
    search_a: &dyn Fn() -> bool,
    search_b: &dyn Fn() -> bool,
    search_c: &dyn Fn() -> bool,
    events: &mut Vec<(&'static str, u64)>,
) -> bool {
    if global_a && radius > 150.0 {
        for (node, index) in entries {
            events.push(("list_entry", *node + *index as u64));
        }
        search_a()
    } else if global_b {
        search_b()
    } else {
        search_c()
    }
}

/// One object in the recursive collect tree: the extra item's
/// type source is None when there is no extra or no item,
/// Some(None) when the item has no typed base, Some(Some(flags))
/// otherwise.
pub struct CollectNode {
    pub item_type: Option<Option<u32>>,
    pub children: Vec<CollectNode>,
}

/// 0x005e7310: recursively collects typed records: an object
/// whose extra item's masked type (flags & 0x7f) is one of 2, 4,
/// 10, 20, 28 produces a record (creation event) that takes the
/// owner, is initialized from the item (event), registered
/// (event), and added to the owner's list (event). Node children
/// are then visited in order, skipping null children (modelled by
/// presence). Always returns true.
pub fn collect_typed_records(
    node: &CollectNode,
    events: &mut Vec<&'static str>,
) -> bool {
    if let Some(typed) = &node.item_type {
        let kind = typed.map(|flags| flags & 0x7f).unwrap_or(0);
        if matches!(kind, 2 | 4 | 10 | 20 | 28) {
            events.push("create_record");
            events.push("init_record");
            events.push("register_record");
            events.push("list_add_record");
        }
    }
    for child in &node.children {
        collect_typed_records(child, events);
    }
    true
}

/// 0x005f3f90: the build wrapper: a thread-local scope is entered
/// (event); the output resets and both arrays take capacity 10
/// (events); the big build seam decides — on success the output's
/// start and end take the two locations' positions (events) and
/// the result is true.
pub fn build_wrapper(
    build: &dyn Fn() -> bool,
    events: &mut Vec<&'static str>,
) -> bool {
    events.push("enter_scope");
    events.push("reset_output");
    events.push("reserve_vertices");
    events.push("reserve_triangles");
    let ok = build();
    if ok {
        events.push("store_start");
        events.push("store_end");
        return true;
    }
    false
}
