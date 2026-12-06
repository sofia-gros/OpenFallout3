//! Path offsetting (005d5ef0) and the smoother driver (005d81b0). Types come from m07.

use crate::reatk_b1_5c0000c::m07::Pt;

/// A 2D direction pair of 005d5ef0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pair {
    pub x: f32,
    pub y: f32,
}

impl Pair {
    /// The pair subtraction of the original: (x*o.x + y*o.y, y*o.x - x*o.y).
    pub fn sub(self, o: Pair) -> Pair {
        Pair { x: self.x * o.x + self.y * o.y, y: self.y * o.x - self.x * o.y }
    }
    pub fn angle(self) -> f32 {
        self.y.atan2(self.x)
    }
}

/// One path segment of 005d5ef0.
#[derive(Debug, Clone, PartialEq)]
pub struct Segment {
    pub a: Pair,
    pub b: Pair,
    pub p: Pt,
    pub q: Pt,
    pub start_id: i32,
    pub mid: u16,
    pub end_id: i32,
}

/// Per-node radius/side facts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NodeInfo {
    pub radius: f32,
    pub side: i32,
}

fn perp(d: Pair, side: i32) -> Pt {
    if side == 0 {
        Pt::new(-d.y, d.x, 0.0)
    } else {
        Pt::new(d.y, -d.x, 0.0)
    }
}

/// 005d5ef0: offset the path points. Per segment i: length = |q - p| (taken before any
/// adjustment). For i > 0 the turn pair a_i - b_{i-1} whose angle times node radius is below
/// 50.0 and which the wedge seam accepts marks the segment invalid; on terrain the height seam
/// raises p.z to the ground height when higher. A valid segment emits (p, start handle seam,
/// offset) where the offset is the perpendicular of a on the node's side, scaled by the turn
/// arc |angle * radius| for i > 0 (else by the radius), then by 3.0, and clamped to the segment
/// length by unitizing and scaling by length when its square exceeds length squared. On
/// terrain, when i is not last or the output is closed or `adjust` holds, the height seam
/// raises q.z likewise. The end point always emits with the perpendicular of b on the next
/// node's side, after the refresh seam runs on (start id, mid, p, q): the scale is the turn
/// arc into the next segment for non-last segments, else the next radius, then 3.0 and the
/// same length clamp. Finally, with the align setting seam on and at least one segment, the
/// last emitted offset is re-aimed at the goal angle seam when the wrapped angle between goal
/// and heading is under a quarter turn: its xy length is kept, reprojected along the goal.
/// Returns the emitted (point, handle, offset) triples in order; segments are updated in place
/// for the terrain raises.
#[allow(clippy::too_many_arguments)]
pub fn v005d5ef0(
    segments: &mut [Segment],
    nodes: &[NodeInfo],
    terrain: bool,
    output_closed: bool,
    adjust: bool,
    align_setting: bool,
    goal_angle_seam: f32,
    mut height_seam: impl FnMut(Pt, i32) -> f32,
    mut handle_seam: impl FnMut(i32) -> i32,
    mut wedge_seam: impl FnMut(Pair) -> bool,
    mut refresh_seam: impl FnMut(i32, u16, Pt, Pt) -> (Pt, Pt),
    mut heading_seam: impl FnMut(Pt) -> f32,
    mut wrap_seam: impl FnMut(f32) -> f32,
) -> Vec<(Pt, i32, Pt)> {
    let count = segments.len();
    let mut out: Vec<(Pt, i32, Pt)> = Vec::new();
    for i in 0..count {
        let delta = segments[i].q.sub(segments[i].p);
        let length = delta.sq().sqrt();
        let mut valid = true;
        if i > 0 {
            let turn = segments[i].a.sub(segments[i - 1].b);
            if turn.angle() * nodes[i].radius < 50.0 && wedge_seam(turn) {
                valid = false;
            }
            if terrain {
                let h = height_seam(segments[i].p, segments[i].start_id);
                if h >= segments[i].p.z {
                    segments[i].p.z = h;
                }
            }
        }
        if valid {
            let location = (segments[i].p, handle_seam(segments[i].start_id));
            let mut offset = perp(segments[i].a, nodes[i].side);
            if i > 0 {
                let turn = segments[i].a.sub(segments[i - 1].b);
                let arc = (turn.angle() * nodes[i].radius).abs();
                offset = offset.scale(arc);
            } else {
                offset = offset.scale(nodes[i].radius);
            }
            offset = offset.scale(3.0);
            if offset.sq() > length * length {
                offset = offset.unitized().scale(length);
            }
            out.push((location.0, location.1, offset));
        }
        if terrain && (i < count - 1 || output_closed || adjust) {
            let h = height_seam(segments[i].q, segments[i].end_id);
            if h >= segments[i].q.z {
                segments[i].q.z = h;
            }
        }
        let location = (segments[i].q, handle_seam(segments[i].end_id));
        let mut offset = perp(segments[i].b, nodes[i + 1].side);
        let (p2, q2) = refresh_seam(
            segments[i].start_id,
            segments[i].mid,
            segments[i].p,
            segments[i].q,
        );
        segments[i].p = p2;
        segments[i].q = q2;
        if i < count - 1 {
            let turn = segments[i + 1].a.sub(segments[i].b);
            let arc = (turn.angle() * nodes[i + 1].radius).abs();
            offset = offset.scale(arc);
        } else {
            offset = offset.scale(nodes[i + 1].radius);
        }
        offset = offset.scale(3.0);
        if offset.sq() > length * length {
            offset = offset.unitized().scale(length);
        }
        out.push((location.0, location.1, offset));
    }
    if align_setting && count > 0 {
        if let Some(last) = out.last_mut() {
            let endpoint = last.2;
            let heading = heading_seam(endpoint);
            let angle = wrap_seam(goal_angle_seam - heading);
            if (angle.abs() as f64) < 1.5707963267948966 {
                let flat_len = (endpoint.x * endpoint.x + endpoint.y * endpoint.y).sqrt();
                last.2 = Pt::new(
                    goal_angle_seam.cos() * flat_len,
                    goal_angle_seam.sin() * flat_len,
                    0.0,
                );
            }
        }
    }
    out
}

/// Triangle facts for the 005d81b0 driver.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DriverTri {
    pub mesh: usize,
    pub tri: u16,
    pub center_z: f32,
    pub cell_present: bool,
    pub blocked: bool,
    pub form_value: u32,
}

/// Outcome of the 005d81b0 driver.
#[derive(Debug, Clone, PartialEq)]
pub struct DriverOutcome {
    pub found: bool,
    pub start_ok: bool,
    pub goal_ok: bool,
    pub both_ok_flag: bool,
    pub start_pos: Pt,
    pub goal_pos: Pt,
    pub capacities: [usize; 6],
    pub seed_cost: f32,
    pub solution_points: Vec<u32>,
    pub freed: usize,
}

/// 005d81b0: the smoother driver. Stores the request data; the start height check compares the
/// first triangle's centre z against the world height seam at the start plus 50.0 (only when a
/// cell is present; absent cell means ok), and a failure reprojects the start through the
/// projection seam. The goal check is the same on the last triangle but is skipped entirely
/// when the request flag bit 1 is set, and then the goal is reprojected. Both-ok sets the
/// member flag. Six working arrays are sized: four to the edge count, one to twice the request
/// list size (0 without a list), one to that capacity plus twice the edge count plus 2. The
/// build seam runs; the seed seam receives the start node key with cost = distance(start,
/// goal) * 0.75 (the distance via a double sqrt). Both path lists are cleared (event seam),
/// the thread seam sets the best-node flag, and the search seam or the first-node member
/// supplies the node; a present node goes to the emit seam. When the search failed, the
/// fallback build seam runs and, with an output list, the output fill seam runs and the last
/// path point's edge is appended when its type is 0 or 1. The finish seam receives not-found.
/// Blocked triangles append their form values to the solution in order, and every extra item
/// is freed through the free seam (counted in the outcome).
#[allow(clippy::too_many_arguments)]
pub fn v005d81b0(
    triangles: &[DriverTri],
    edge_count: usize,
    request_flags: u8,
    request_list_size: Option<usize>,
    start: Pt,
    goal: Pt,
    both_ok_initial: bool,
    first_node: Option<i32>,
    extra_items: &[i32],
    range_seam: f32,
    height_seam_const: f32,
    mut world_height_seam: impl FnMut(Pt, usize) -> f32,
    mut project_seam: impl FnMut(usize, u16, Pt, f32, f32) -> f32,
    mut build_seam: impl FnMut(),
    mut seed_seam: impl FnMut(f32),
    mut clear_seam: impl FnMut(),
    mut thread_seam: impl FnMut() -> bool,
    mut search_seam: impl FnMut() -> Option<i32>,
    mut emit_seam: impl FnMut(i32),
    mut fallback_build_seam: impl FnMut(),
    mut output_fill_seam: Option<&mut dyn FnMut(&mut Vec<(usize, u16, i32)>)>,
    mut last_point_seam: impl FnMut() -> (i32, (usize, u16, i32)),
    mut finish_seam: impl FnMut(bool),
    mut free_seam: impl FnMut(i32),
) -> (DriverOutcome, Vec<(usize, u16, i32)>, bool) {
    let mut start_pos = start;
    let mut goal_pos = goal;
    let first = triangles[0];
    let start_ok = if first.cell_present {
        first.center_z < world_height_seam(start, first.mesh) + 50.0
    } else {
        true
    };
    if !start_ok {
        start_pos.z = project_seam(first.mesh, first.tri, start_pos, range_seam, height_seam_const);
    }
    let last = triangles[triangles.len() - 1];
    let mut goal_ok = false;
    if (request_flags & 2) == 0 && last.cell_present {
        if last.center_z < world_height_seam(goal, last.mesh) + 50.0 {
            goal_ok = true;
        }
    }
    if !goal_ok {
        goal_pos.z = project_seam(last.mesh, last.tri, goal_pos, range_seam, height_seam_const);
    }
    let mut both_ok_flag = both_ok_initial;
    if start_ok && goal_ok {
        both_ok_flag = true;
    }
    let cap_a = edge_count;
    let cap_list = request_list_size.map(|s| s * 2).unwrap_or(0);
    let cap_big = cap_list + edge_count * 2 + 2;
    let capacities = [cap_a, cap_a, cap_a, cap_a, cap_list, cap_big];
    build_seam();
    let delta = goal_pos.sub(start_pos);
    let dist = (delta.sq() as f64).sqrt() as f32;
    let seed_cost = (dist as f64 * 0.75) as f32;
    seed_seam(seed_cost);
    clear_seam();
    let use_best = thread_seam();
    let node = search_seam();
    let found = node.is_some();
    let effective = node.or(first_node);
    if let Some(n) = effective {
        emit_seam(n);
    }
    let mut output_edges: Vec<(usize, u16, i32)> = Vec::new();
    if !found {
        fallback_build_seam();
        if let Some(fill) = output_fill_seam.as_deref_mut() {
            fill(&mut output_edges);
            let (kind, edge) = last_point_seam();
            if kind == 0 || kind == 1 {
                output_edges.push(edge);
            }
        }
    }
    finish_seam(!found);
    let mut solution_points: Vec<u32> = Vec::new();
    for t in triangles {
        if t.blocked {
            solution_points.push(t.form_value);
        }
    }
    let mut freed = 0usize;
    for &item in extra_items {
        free_seam(item);
        freed += 1;
    }
    (
        DriverOutcome {
            found,
            start_ok,
            goal_ok,
            both_ok_flag,
            start_pos,
            goal_pos,
            capacities,
            seed_cost,
            solution_points,
            freed,
        },
        output_edges,
        use_best,
    )
}


/// An endpoint record created by 005c7ee0.
#[derive(Debug, Clone, PartialEq)]
pub struct EndpointRec {
    pub kind: i32,
    pub pos: Pt,
    pub radius: f32,
    pub id: u16,
}

/// 005c7ee0: the full path request. Stores context and output; with the debug flag seam set,
/// the old debug root is released through the scene seam (event 1) and a fresh root created
/// (event 2). The route seam runs (event 0). With the flag set, every group endpoint in order
/// draws a sphere: colour (0, 1 - i/group count, i/group count, alpha seam), position copied,
/// a blending alpha property attached, the node attached to the root (events 3 and 4 per
/// endpoint). Start and end locations are copied from the arguments, the start is prepared
#[allow(clippy::too_many_arguments)]
pub fn v005c7ee0(
    debug_flag_seam: bool,
    from_pos: Pt,
    to_pos: Pt,
    groups: &[Vec<(f32, Pt)>],
    transitions: &[(Pt, i32, Pt, i32)],
    temporaries: &[(bool, i32)],
    distance_scale_seam: f64,
    alpha_seam: f32,
    zero_point_seam: Pt,
    fallback_member: Option<i32>,
    mut route_seam: impl FnMut(),
    mut validate_seam: impl FnMut() -> bool,
    mut expand_seam: impl FnMut(f32),
    mut thread_seam: impl FnMut() -> bool,
    mut active_seam: impl FnMut() -> Option<i32>,
    mut emit_seam: impl FnMut(i32),
    mut delete_seam: impl FnMut(i32),
) -> (bool, Vec<(u8, usize, usize)>, Vec<(Pt, i32)>, EndpointRec, EndpointRec) {
    let mut events: Vec<(u8, usize, usize)> = Vec::new();
    if debug_flag_seam {
        events.push((1, 0, 0));
        events.push((2, 0, 0));
    }
    route_seam();
    events.push((0, 0, 0));
    if debug_flag_seam {
        let count = groups.len();
        for (i, group) in groups.iter().enumerate() {
            for (j, _) in group.iter().enumerate() {
                let _step = i as f32;
                let _color = (0.0f32, 1.0 - _step / count as f32, _step / count as f32, alpha_seam);
                events.push((3, i, j));
                events.push((4, i, j));
            }
        }
    }
    let first_blank = EndpointRec { kind: -1, pos: zero_point_seam, radius: 0.0, id: 0 };
    if !validate_seam() {
        return (false, events, Vec::new(), first_blank.clone(), first_blank);
    }
    let first = EndpointRec { kind: 3, pos: from_pos, radius: 0.0, id: 0xffff };
    let last = EndpointRec { kind: 4, pos: to_pos, radius: 0.0, id: 0xffff };
    let d = to_pos.sub(from_pos);
    let distance = (d.y * d.y + d.x * d.x + d.z * d.z).sqrt();
    expand_seam((distance as f64 * distance_scale_seam) as f32);
    let _thread_ok = thread_seam();
    let (active, success) = match active_seam() {
        Some(a) => (Some(a), true),
        None => (fallback_member, false),
    };
    if let Some(a) = active {
        emit_seam(a);
    }
    let mut out: Vec<(Pt, i32)> = Vec::new();
    for &(p1, c1, p2, c2) in transitions {
        out.push((p1, c1));
        out.push((p2, c2));
    }
    if debug_flag_seam {
        events.push((5, 0, 0));
        events.push((6, 0, 0));
        events.push((7, 0, 0));
    }
    for &(has_object, token) in temporaries {
        if has_object {
            delete_seam(token);
        }
    }
    (success, events, out, first, last)
}
