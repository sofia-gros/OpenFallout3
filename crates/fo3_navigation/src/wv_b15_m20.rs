//! Twentieth group of the 005e0000 block: the entry range apply,
//! the path solve handler, and the path build wrapper.

/// One table entry for the range apply.
pub struct RangeEntry {
    pub flags: u8,
    pub point: u64,
    pub door_ref: Option<u64>,
}

/// One table node for the range apply.
pub struct RangeNode {
    pub flags: u32,
    pub point: [f32; 3],
    pub door_ref: Option<u64>,
}

/// 0x005eccd0: applies the table over the inclusive entry range:
/// each entry's point is copied (event); when the entry's flag
/// bit 1 is clear the point is replaced by its source position
/// (seam); the apply seam runs with the shared zero offset. After
/// the range, when the last entry's flag bit 2 is set, the door is
/// attached to the last node: its reference is stored, its point
/// set from the reference position (seam), and its flags gain
/// bits 0 and 1. Returns true.
pub fn apply_entry_range(
    entries: &[RangeEntry],
    nodes: &mut [RangeNode],
    first: usize,
    last: usize,
    source_position: &dyn Fn(u64) -> [f32; 3],
    reference_position: &dyn Fn(u64) -> [f32; 3],
    events: &mut Vec<(&'static str, u64)>,
) -> bool {
    for i in first..=last {
        let entry = &entries[i];
        let mut point = entry.point;
        events.push(("copy_point", point));
        if entry.flags & 2 == 0 {
            point = 0;
            let _ = source_position(entry.point);
            events.push(("set_from_source", entry.point));
        }
        let _ = point;
        events.push(("apply", entry.point));
    }
    if entries[last].flags & 4 != 0 {
        if let Some(node) = nodes.last_mut() {
            let r = entries[last].door_ref;
            node.door_ref = r;
            if let Some(rv) = r {
                node.point = reference_position(rv);
            }
            node.flags |= 3;
            events.push(("attach_door", r.unwrap_or(0)));
        }
    }
    true
}

/// The solve request view.
pub struct SolveRequest {
    pub has_third_block: bool,
    pub smooth_flag: u8,
}

/// 0x005ec160: the path solve handler: the route and transition
/// arrays are constructed (20, 0, allocator — events). The third
/// location is passed only when the request's block flag is clear;
/// smoothing is the request's trailing flag as an integer. The
/// search seam runs with the start and goal positions and returns
/// (ok, route, transitions). A route of length at most 1 emits
/// just the start and goal adds. Otherwise the start is added; a
/// first transition node adds its point against route[0] and its
/// mesh destination against route[1]; each middle index adds its
/// node's point and destination, or a plain add when the
/// transition is empty; the goal is added last. Returns the search
/// result.
pub fn solve_path(
    request: &SolveRequest,
    search: &dyn Fn(bool, bool) -> (bool, Vec<u64>, Vec<Option<(u64, [f32; 3], [f32; 3])>>),
    events: &mut Vec<(&'static str, u64)>,
) -> bool {
    events.push(("construct_route", 20));
    events.push(("construct_transitions", 20));
    let use_third = !request.has_third_block;
    let smooth = request.smooth_flag != 0;
    let (ok, route, transitions) = search(use_third, smooth);
    if route.len() <= 1 {
        events.push(("add_start", 0));
        events.push(("add_goal", 0));
    } else {
        events.push(("add_start", 0));
        if let Some((node, pos, dest)) = transitions[0] {
            let _ = (pos, dest);
            events.push(("add_node_point", node));
            events.push(("add_node_dest", route[1]));
        }
        for i in 1..route.len() - 1 {
            match transitions[i] {
                Some((node, _, _)) => {
                    events.push(("add_node_point", node));
                    events.push(("add_node_dest", route[i + 1]));
                }
                None => {
                    events.push(("add_plain", route[i]));
                }
            }
        }
        events.push(("add_goal", 0));
    }
    ok
}

/// The pair view for the build wrapper.
pub struct BuildPair {
    pub key_a: Option<u64>,
    pub first_source: bool,
    pub second_source: bool,
    pub same_a: bool,
    pub same_b: bool,
}

/// 0x005efb00: the path build wrapper: identical non-null
/// arguments add both pair endpoints and return true. Otherwise,
/// when either argument is null or the solve fails, the pair is
/// examined: with a first key, matching first keys with both
/// sources present returns false; without one, matching second
/// keys with both sources present returns false. The list is then
/// cleared without release (event) and the rebuild seam decides.
/// Returns true otherwise.
pub fn build_path(
    a0: Option<u64>,
    a1: Option<u64>,
    pair: &BuildPair,
    solve: &dyn Fn(u64, u64) -> bool,
    rebuild: &dyn Fn() -> bool,
    events: &mut Vec<&'static str>,
) -> bool {
    if let (Some(x), Some(y)) = (a0, a1) {
        if x == y {
            events.push("add_first");
            events.push("add_second");
            return true;
        }
    }
    let solved = match (a0, a1) {
        (Some(x), Some(y)) => solve(x, y),
        _ => false,
    };
    if a0.is_none() || a1.is_none() || !solved {
        if pair.key_a.is_some() {
            if pair.same_a && pair.first_source && pair.second_source {
                return false;
            }
        } else if pair.same_b && pair.first_source && pair.second_source {
            return false;
        }
        events.push("clear_list");
        if !rebuild() {
            return false;
        }
    }
    true
}
