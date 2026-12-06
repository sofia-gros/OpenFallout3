//! Thirty-fifth group of the 005e0000 block: the obstacle
//! transform setup, the cut orchestration, and the parameter
//! process.

/// A 3x3 matrix as three columns.
pub type Mat3 = [[f32; 3]; 3];

fn mat_vec(m: &Mat3, v: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2],
    ]
}

fn mat_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    [mat_vec(a, b[0]), mat_vec(a, b[1]), mat_vec(a, b[2])]
}

fn mat_transpose(m: &Mat3) -> Mat3 {
    [
        [m[0][0], m[1][0], m[2][0]],
        [m[0][1], m[1][1], m[2][1]],
        [m[0][2], m[1][2], m[2][2]],
    ]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn neg(v: [f32; 3]) -> [f32; 3] {
    [-v[0], -v[1], -v[2]]
}

/// The set-up obstacle transform.
pub struct ObstacleTransform {
    pub position: [f32; 3],
    pub orientation: Mat3,
    pub local_min: [f32; 3],
    pub local_max: [f32; 3],
    pub world_min: [f32; 3],
    pub world_max: [f32; 3],
}

/// 0x005e3250: sets up an obstacle from its physics body: without
/// a collision object or body it fails. The body transform is
/// converted (seam event; scale 1) and the bounds fetched (seam);
/// the rotation's Euler extraction runs and is unused (event).
/// The orientation basis picks the rotation column with the
/// largest absolute Z as up (ties fall through in canon order),
/// negates up and forward when up points down, then replaces up
/// with the global up constant and recomputes right as
/// cross(up, forward); the orientation columns are
/// (-cross(right, up), right, up). (The inverse callee is modelled
/// by the transpose, its rotation semantics.) The eight local
/// corners come from the relative rotation (inverse orientation
/// times the body rotation) applied to the bound corners in canon
/// order; the world corners are the orientation times the locals
/// plus the position. A corner whose world X or Y sits within 15
/// of a 4096 boundary (absolute remainder) is pushed 30 further
/// and its local corner recomputed. Local and world min/max
/// accumulate over the corners; the time stamp is stored (seam).
#[allow(clippy::too_many_arguments)]
pub fn setup_obstacle_transform(
    has_collision: bool,
    body: Option<(Mat3, [f32; 3])>,
    bounds: ([f32; 3], [f32; 3]),
    up_constant: [f32; 3],
    clock: &dyn Fn() -> u32,
    events: &mut Vec<&'static str>,
) -> Option<ObstacleTransform> {
    if !has_collision {
        return None;
    }
    let (rotate, translate) = body?;
    events.push("convert_transform");
    events.push("fetch_bounds");
    events.push("extract_euler");
    let position = translate;
    let cols = rotate;
    let (mut up, mut forward, mut right);
    if cols[0][2].abs() > cols[1][2].abs() {
        if cols[0][2].abs() > cols[2][2].abs() {
            up = cols[0];
            forward = cols[1];
            right = cols[2];
        } else {
            up = cols[2];
            forward = cols[0];
            right = cols[1];
        }
    } else if cols[1][2].abs() > cols[2][2].abs() {
        up = cols[1];
        forward = cols[2];
        right = cols[0];
    } else {
        up = cols[2];
        forward = cols[0];
        right = cols[1];
    }
    if up[2] < 0.0 {
        up = neg(up);
        forward = neg(forward);
    }
    up = up_constant;
    right = cross(up, forward);
    let orientation: Mat3 = [neg(cross(right, up)), right, up];
    let (min, max) = bounds;
    let rel = mat_mul(&mat_transpose(&orientation), &rotate);
    let corner = |x: f32, y: f32, z: f32| [x, y, z];
    let corners = [
        corner(min[0], min[1], min[2]),
        corner(max[0], min[1], min[2]),
        corner(min[0], max[1], min[2]),
        corner(max[0], max[1], min[2]),
        corner(min[0], min[1], max[2]),
        corner(max[0], min[1], max[2]),
        corner(min[0], max[1], max[2]),
        corner(max[0], max[1], max[2]),
    ];
    let mut local: [[f32; 3]; 8] = [[0.0; 3]; 8];
    for j in 0..8 {
        local[j] = mat_vec(&rel, corners[j]);
    }
    let mut world: [[f32; 3]; 8] = [[0.0; 3]; 8];
    for j in 0..8 {
        let w = mat_vec(&orientation, local[j]);
        world[j] = [w[0] + position[0], w[1] + position[1], w[2] + position[2]];
    }
    let inverse = mat_transpose(&orientation);
    for k in 0..8 {
        if (world[k][0] % 4096.0).abs() < 15.0 {
            world[k][0] += 30.0;
            let d = [
                world[k][0] - position[0],
                world[k][1] - position[1],
                world[k][2] - position[2],
            ];
            local[k] = mat_vec(&inverse, d);
        }
        if (world[k][1] % 4096.0).abs() < 15.0 {
            world[k][1] += 30.0;
            let d = [
                world[k][0] - position[0],
                world[k][1] - position[1],
                world[k][2] - position[2],
            ];
            local[k] = mat_vec(&inverse, d);
        }
    }
    let mut local_min = [f32::MAX; 3];
    let mut local_max = [-f32::MAX; 3];
    let mut world_min = [f32::MAX; 3];
    let mut world_max = [-f32::MAX; 3];
    for j in 0..8 {
        for c in 0..3 {
            if local[j][c] < local_min[c] {
                local_min[c] = local[j][c];
            }
            if local[j][c] > local_max[c] {
                local_max[c] = local[j][c];
            }
            if world[j][c] < world_min[c] {
                world_min[c] = world[j][c];
            }
            if world[j][c] > world_max[c] {
                world_max[c] = world[j][c];
            }
        }
    }
    let _time = clock();
    events.push("store_time");
    Some(ObstacleTransform {
        position,
        orientation,
        local_min,
        local_max,
        world_min,
        world_max,
    })
}

/// 0x005e2a10: the obstacle cut orchestration: the vertex and
/// edge arrays clear without freeing (edge obstacles released
/// first, events); a fresh undo record is allocated (event); the
/// overlap collect seam (with the (5, 5, 5) point) must produce
/// triangles — empty deletes the undo and fails. The undo takes
/// state 1, the obstacle, and the mesh's current vertex/triangle
/// counts; the boundary collect (0x005e0860), the overlapped
/// flag sets, the edge build (0x005e1810), the obstacle-map
/// transfer for overlapped triangles, the vertex build
/// (0x005e1c70), the edge split (0x005e2110), the in-area marks,
/// and the pairing steps (0x005e0a60) run in canon order (events).
/// A failed first closure (0x005e0da0) truncates the mesh arrays
/// back to the recorded counts, deletes the undo, and fails. The
/// remaining steps (second pairing, second closure, portal and
/// cross-reference seams, counts, map registration for the added
/// triangles, grid and cover updates, the vertex collect
/// 0x005e2690, and the mesh registration seam) follow; the undo is
/// handed to the mesh and the result is true.
#[allow(clippy::too_many_arguments)]
pub fn cut_obstacle(
    edge_obstacles: &[u64],
    overlapped: Vec<u16>,
    vertex_count: usize,
    triangle_count: usize,
    vertex_in_area: &[bool],
    closure_ok: &dyn Fn() -> bool,
    old_obstacle: &dyn Fn(u16) -> Option<u64>,
    events: &mut Vec<(&'static str, u64)>,
) -> bool {
    events.push(("clear_vertices", 0));
    for obstacle in edge_obstacles {
        events.push(("release_edge_obstacle", *obstacle));
    }
    events.push(("clear_edges", 0));
    events.push(("alloc_undo", 0));
    events.push(("collect_overlaps", 0));
    if overlapped.is_empty() {
        events.push(("delete_undo", 0));
        return false;
    }
    events.push(("init_undo", 0));
    events.push(("max_obstacle_count", 0));
    events.push(("collect_boundary", 0));
    for &tri in &overlapped {
        events.push(("flag_triangle", tri as u64));
    }
    events.push(("build_edges", 0));
    for &tri in &overlapped {
        if let Some(old) = old_obstacle(tri) {
            events.push(("save_old_obstacle", tri as u64 + old));
            events.push(("erase_obstacle_map", tri as u64));
        }
    }
    events.push(("build_vertices", 0));
    events.push(("split_edges", 0));
    for (i, &inside) in vertex_in_area.iter().enumerate() {
        if inside {
            events.push(("mark_in_area", i as u64));
        }
    }
    events.push(("prepare_pairing", 0));
    events.push(("pair_obstacles", 0));
    if !closure_ok() {
        events.push(("truncate_vertices", vertex_count as u64));
        events.push(("truncate_triangles", triangle_count as u64));
        events.push(("delete_undo", 0));
        return false;
    }
    events.push(("pair_edges", 0));
    events.push(("close_triangles", 0));
    events.push(("portal_step", 0));
    events.push(("cross_references", 0));
    events.push(("register_added", 0));
    events.push(("grid_add", 0));
    events.push(("cover_update", 0));
    events.push(("collect_vertices", 0));
    events.push(("register_undo", 0));
    true
}

/// 0x005e77d0: processes a parameter: with its flag set, each
/// array element goes through the get-or-create body
/// (0x005e4ce0) and the typed add (0x005ea490) with kind 0x21
/// (events), and the array clears. The register body
/// (0x005e3250) and the bounds flag body (0x005e45a0) always run
/// (events); with the owner flag, the attachment body
/// (0x005e4b90) runs (event). With the parameter flag set again,
/// the gather body (0x005e7120) may produce items whose keys go
/// through get-or-create and the typed add with kind 0x11, and
/// join the parameter array (events).
pub fn process_parameter(
    flag_set: bool,
    elements: &[u64],
    owner_flag: bool,
    gathered: Option<Vec<u64>>,
    events: &mut Vec<(&'static str, u64)>,
) {
    if flag_set {
        for element in elements {
            events.push(("get_or_create", *element));
            events.push(("typed_add_21", *element));
        }
        events.push(("clear_array", 0));
    }
    events.push(("register", 0));
    events.push(("bounds_flag", 0));
    if owner_flag {
        events.push(("attach", 0));
    }
    if flag_set {
        if let Some(items) = gathered {
            for key in items {
                events.push(("get_or_create", key));
                events.push(("typed_add_11", key));
                events.push(("array_add", key));
            }
        }
    }
}
