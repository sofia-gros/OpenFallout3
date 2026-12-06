//! Mesh walk, closest point, route builders, clearance and mesh gather
//! bodies of the 005e0000 block.

/// A 2D point.
pub type P2 = [f32; 2];

/// 005f1970: walks triangles from the start location toward the end point.
/// The output location is modelled by event names; returns whether the
/// walk reached the destination.
#[allow(clippy::too_many_arguments)]
pub fn mesh_walk(
    has_output: bool,
    flag_query: &dyn Fn() -> bool,
    acquire: &dyn Fn() -> Option<(u32, u16)>,
    desired: Option<(u32, u16)>,
    start_point: [f32; 3],
    end: [f32; 3],
    edge_exit: &dyn Fn(u32, u16, i32, P2, P2) -> (i32, P2),
    cross: &dyn Fn(u32, u16, i32) -> Option<(u32, u16, i32)>,
    filter_test: Option<&dyn Fn(u32, u16, i32, u32, u16, i32) -> bool>,
    edge_type: &dyn Fn(u32, u16, i32) -> Option<i32>,
    edge_endpoints: &dyn Fn(u32, u16, i32) -> (P2, P2),
    project: &dyn Fn(P2, P2, P2, P2) -> P2,
    centre: &dyn Fn(u32, u16) -> [f32; 3],
    events: &mut Vec<&'static str>,
) -> bool {
    if has_output {
        events.push("output_copy_start");
    }
    if !flag_query() {
        return desired.is_none();
    }
    let (mut mesh, mut tri) = match acquire() {
        Some(v) => v,
        None => return false,
    };
    let origin: P2 = [start_point[0], start_point[1]];
    let destination: P2 = [end[0], end[1]];
    let (mut edge, mut crossing) = edge_exit(mesh, tri, -1, origin, destination);
    while edge != -1 {
        let crossed = cross(mesh, tri, edge);
        let mut can_cross = crossed.is_some();
        if can_cross {
            if let Some(test) = filter_test {
                let (nm, nt, ne) = crossed.unwrap();
                can_cross = test(mesh, tri, edge, nm, nt, ne);
            }
        }
        if can_cross {
            if edge_type(mesh, tri, edge) == Some(1) {
                can_cross = false;
            }
        }
        if can_cross {
            let (nm, nt, ne) = crossed.unwrap();
            if nm != mesh {
                let (p0, p1) = edge_endpoints(nm, nt, ne);
                crossing = project(p0, p1, crossing, destination);
            }
            tri = nt;
            mesh = nm;
            let (e2, c2) = edge_exit(mesh, tri, ne, crossing, destination);
            edge = e2;
            crossing = c2;
        } else {
            if has_output {
                // The written position is (crossing.x, crossing.y,
                // centre z of the current triangle).
                let _z = centre(mesh, tri)[2];
                events.push("output_set_info");
                events.push("output_set_triangle");
                events.push("output_set_position");
            }
            return false;
        }
    }
    if let Some((dm, dt)) = desired {
        if dt != 0xffff {
            if mesh == dm && tri == dt {
                if has_output {
                    events.push("output_assign_destination");
                }
                return true;
            }
            return false;
        }
    }
    if has_output {
        events.push("output_set_info");
        events.push("output_set_triangle");
        events.push("output_set_position_end");
    }
    true
}

/// 005f1f30: computes the closest point between the start and end
/// locations; returns the resulting position. The result is a copy of the
/// start location with the computed position (event).
pub fn closest_point_between(
    start_valid: bool,
    start_acquire: &dyn Fn() -> Option<(u32, u16)>,
    end_valid: bool,
    end_acquire: &dyn Fn() -> Option<(u32, u16)>,
    start_position: [f32; 3],
    end_position: [f32; 3],
    cost: f32,
    search: &dyn Fn([f32; 3], (u32, u16), [f32; 3], (u32, u16), f32) -> [f32; 3],
    events: &mut Vec<&'static str>,
) -> [f32; 3] {
    if !start_valid {
        return start_position;
    }
    let from = match start_acquire() {
        Some(v) => v,
        None => return start_position,
    };
    let mut to: (u32, u16) = (0, 0xffff);
    if end_valid {
        if let Some(v) = end_acquire() {
            to = v;
        }
    }
    let position = search(start_position, from, end_position, to, cost);
    events.push("result_set_position");
    position
}

/// Shared route-builder tail: appends the start point and the route end
/// centre, runs the detailed builder, and fixes the index range.
fn route_build_tail(
    result_count: &dyn Fn() -> usize,
    events: &mut Vec<&'static str>,
) -> (usize, usize) {
    events.push("add_start_point");
    events.push("add_end_point");
    events.push("detailed_build");
    (0, result_count() - 1)
}

/// 005f45c0: start-only route builder.
pub fn route_build_start_only(
    start_flag: &dyn Fn() -> bool,
    start_acquire: &dyn Fn() -> Option<(u32, u16)>,
    search: &dyn Fn((u32, u16)) -> Option<(u32, u16)>,
    result_count: &dyn Fn() -> usize,
    events: &mut Vec<&'static str>,
) -> bool {
    events.push("alloc_scope");
    if !start_flag() {
        return false;
    }
    let start = match start_acquire() {
        Some(v) => v,
        None => return false,
    };
    let _last = match search(start) {
        Some(v) => v,
        None => return false,
    };
    let (begin, end) = route_build_tail(result_count, events);
    let _ = (begin, end);
    true
}

/// 005f4990: start-to-goal route builder.
pub fn route_build_start_goal(
    start_prepare: &dyn Fn() -> bool,
    start_acquire: &dyn Fn() -> Option<(u32, u16)>,
    goal_prepare: &dyn Fn() -> bool,
    goal_acquire: &dyn Fn() -> Option<(u32, u16)>,
    search: &dyn Fn((u32, u16), (u32, u16)) -> Option<(u32, u16)>,
    result_count: &dyn Fn() -> usize,
    events: &mut Vec<&'static str>,
) -> bool {
    events.push("alloc_scope");
    if !start_prepare() {
        return false;
    }
    let start = match start_acquire() {
        Some(v) => v,
        None => return false,
    };
    if !goal_prepare() {
        return false;
    }
    let goal = match goal_acquire() {
        Some(v) => v,
        None => return false,
    };
    let _last = match search(start, goal) {
        Some(v) => v,
        None => return false,
    };
    let (begin, end) = route_build_tail(result_count, events);
    let _ = (begin, end);
    true
}

/// 005f7ce0: clearance check around a location.
pub fn clearance_check(
    location: [f32; 3],
    radius: f32,
    gather: &dyn Fn() -> Vec<u32>,
    indices_in_box: &dyn Fn(u32, [f32; 3], [f32; 3]) -> Vec<u16>,
    resolve: &dyn Fn(u32) -> Option<u32>,
    has_edge: &dyn Fn(u32, u16, i32) -> bool,
    edge_vertices: &dyn Fn(u32, u16, i32) -> ([f32; 3], [f32; 3]),
    too_close: &dyn Fn([f32; 3], [f32; 3], [f32; 3], f32) -> bool,
) -> bool {
    let meshes = gather();
    let lo = [location[0] - radius, location[1] - radius, location[2]];
    let hi = [location[0] + radius, location[1] + radius, location[2]];
    let mut scratch: Vec<(u32, u16)> = Vec::new();
    for &mesh in &meshes {
        let indices = indices_in_box(mesh, lo, hi);
        for t in indices {
            scratch.push((mesh, t));
        }
    }
    for &(key, tri) in &scratch {
        if let Some(mesh) = resolve(key) {
            for edge in 0..3 {
                if !has_edge(mesh, tri, edge) {
                    let (a, b) = edge_vertices(mesh, tri, edge);
                    if too_close(a, b, location, radius) {
                        return false;
                    }
                }
            }
        }
    }
    true
}

/// A cell record for the mesh gather.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct GatherCell {
    pub id: u32,
    pub interior: bool,
    pub grid_x: i32,
    pub grid_y: i32,
    pub world: u32,
}

/// 005f5eb0: gathers the meshes around a location into the sink.
#[allow(clippy::too_many_arguments)]
pub fn gather_meshes(
    position: [f32; 3],
    radius: f32,
    use_location: bool,
    cell: Option<GatherCell>,
    world_cell: &dyn Fn(i32, i32) -> Option<GatherCell>,
    cell_meshes: &dyn Fn(u32) -> Vec<u32>,
    location_flag: &dyn Fn() -> bool,
    location_add: &dyn Fn(&mut Vec<u32>) -> bool,
    info_entries: &dyn Fn(u32) -> Vec<Option<u32>>,
    entry_mesh: &dyn Fn(u32) -> Option<u32>,
    mesh_cell: &dyn Fn(u32) -> Option<GatherCell>,
    mesh_bounds: &dyn Fn(u32) -> Option<([f32; 3], [f32; 3])>,
    sink: &mut Vec<u32>,
) -> bool {
    let cell = match cell {
        Some(c) => c,
        None => return false,
    };
    let lo = [position[0] - radius, position[1] - radius, f32::MIN];
    let hi = [position[0] + radius, position[1] + radius, f32::MAX];
    if !use_location {
        let mut cells: Vec<GatherCell> = Vec::new();
        if !cell.interior {
            for x in cell.grid_x - 1..cell.grid_x + 2 {
                for y in cell.grid_y - 1..cell.grid_y + 2 {
                    let cmin = [(x << 12) as f32, (y << 12) as f32];
                    let far = [(x << 12) as f32 + 4096.0, (y << 12) as f32 + 4096.0];
                    if !(lo[0] >= far[0] || hi[0] <= cmin[0] || lo[1] >= far[1] || hi[1] <= cmin[1]) {
                        if let Some(c) = world_cell(x, y) {
                            cells.push(c);
                        }
                    }
                }
            }
        } else {
            cells.push(cell);
        }
        if cells.is_empty() {
            return false;
        }
        for c in &cells {
            for mesh in cell_meshes(c.id) {
                sink.push(mesh);
            }
        }
    } else if !location_flag() || !location_add(sink) {
        return false;
    }
    if sink.is_empty() {
        return false;
    }
    let mut i = 0;
    while i < sink.len() {
        let mesh = sink[i];
        let entries = info_entries(mesh);
        for entry in entries.into_iter().flatten() {
            if let Some(nm) = entry_mesh(entry) {
                if sink.contains(&nm) {
                    continue;
                }
                let nc = match mesh_cell(nm) {
                    Some(c) => c,
                    None => continue,
                };
                if cell.interior {
                    if nc.id != cell.id {
                        continue;
                    }
                } else if cell.world != nc.world {
                    continue;
                }
                if let Some((a, cmin)) = mesh_bounds(nm) {
                    if aabb_overlap(a, cmin, lo, hi) {
                        sink.push(nm);
                    }
                }
            }
        }
        i += 1;
    }
    true
}

/// Axis-aligned box overlap (the f1280 test).
pub fn aabb_overlap(a: [f32; 3], b: [f32; 3], lo: [f32; 3], hi: [f32; 3]) -> bool {
    let (mn, mx) = (
        [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])],
        [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])],
    );
    !(mn[0] > hi[0] || mx[0] < lo[0] || mn[1] > hi[1] || mx[1] < lo[1] || mn[2] > hi[2] || mx[2] < lo[2])
}
