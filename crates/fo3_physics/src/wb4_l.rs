//! WB4 physics bundle, part L: the stiff spring chain build, the
//! mesh AABB, the transform agent, the geometry mass properties, the
//! vehicle friction clamp, the character ground check, the inertia
//! graph recursion, the plane extreme points, the continuous visit,
//! the pred-GSK agent, the convex list agents, the GSK base agents,
//! the chain build from edges, the cell collect, the pair dedup,
//! the KD build job, the manifold selection, the chain Jacobian
//! build, the linear cast agent, the point-to-path data, the mesh
//! merge, and the box-box edge test.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants
//! arrive as parameters.

fn sub4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

fn dot3(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        0.0,
    ]
}

fn normalize_with_length(v: &mut [f32; 4]) -> f32 {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len != 0.0 {
        v[0] /= len;
        v[1] /= len;
        v[2] /= len;
    }
    len
}

/// Stiff spring chain build: appends the event record; copies the
/// input record with the instance and buffer pointers zeroed; the
/// base is body A's pointer minus entity A's filter info. Each
/// constraint advances body A to body B, transforms both pivots into
/// world space, takes the normalized pivot difference as the axis
/// (the identity constant and zero length when degenerate), runs the
/// two solver seams with the right-hand side rest length minus
/// length, and advances the schema by 0x30. The final seam receives
/// the count, chain parameters, offsets and base.
#[allow(clippy::too_many_arguments)]
pub fn stiff_spring_chain_build(
    num_constraints: i32,
    base: u32,
    filter_infos: &[u32],
    pivots: &[([f32; 4], [f32; 4], f32)],
    identity_axis: [f32; 4],
    transform_point: &mut dyn FnMut(usize, &[f32; 4]) -> [f32; 4],
    seam_a: &mut dyn FnMut(u32),
    seam_b: &mut dyn FnMut(&[f32; 4], f32, i32),
    finish: &mut dyn FnMut(i32, &[u32], u32),
    offsets_out: &mut Vec<u32>,
) {
    offsets_out.clear();
    let first_b = base.wrapping_add(filter_infos[0]);
    offsets_out.push(first_b.wrapping_sub(base));
    let mut body_b = first_b;
    for (i, &(pivot_a, pivot_b, rest_length)) in pivots.iter().enumerate().take(num_constraints as usize) {
        let _body_a = body_b;
        body_b = base.wrapping_add(filter_infos[i + 1]);
        offsets_out.push(body_b.wrapping_sub(base));
        let pa = transform_point(i, &pivot_a);
        let pb = transform_point(i + 1, &pivot_b);
        let mut dir = sub4(&pa, &pb);
        let mut length = normalize_with_length(&mut dir);
        if length <= 0.0 {
            dir = identity_axis;
            length = 0.0;
        }
        seam_a(body_b);
        let rhs = rest_length - length;
        seam_b(&dir, rhs, i as i32);
    }
    finish(num_constraints, offsets_out, base);
}

/// Mesh shape AABB: initializes the corners to the real max/min
/// constants (w zero); for every subpart triangle, the three
/// vertices (16- or 32-bit indices by the striding type) expand the
/// AABB through the transform seam; finally the pad (sphere radius
/// plus tolerance) expands all four lanes of both corners.
pub fn mesh_shape_aabb(
    triangles: &[([f32; 4], [f32; 4], [f32; 4])],
    sphere_radius: f32,
    tolerance: f32,
    real_max: f32,
    real_min: f32,
    expand: &mut dyn FnMut(&[f32; 4], &mut [f32; 4], &mut [f32; 4]),
    out: &mut ([f32; 4], [f32; 4]),
) {
    out.0 = [real_max, real_max, real_max, 0.0];
    out.1 = [real_min, real_min, real_min, 0.0];
    for (a, b, c) in triangles {
        expand(a, &mut out.0, &mut out.1);
        expand(b, &mut out.0, &mut out.1);
        expand(c, &mut out.0, &mut out.1);
    }
    let pad = sphere_radius + tolerance;
    for k in 0..4 {
        out.0[k] -= pad;
        out.1[k] += pad;
    }
}

/// Transform agent process: brackets with the two monitor records;
/// composes the new motion state (transform multiply, the two field
/// copies, the two rotation-apply seams for the velocity fields, and
/// the rotated position delta from the shape transform's columns);
/// the remaining fields copy; the child body (contained shape, key
/// 0, parent A) is processed by the inner agent.
#[allow(clippy::too_many_arguments)]
pub fn transform_agent_process(
    src_fields: ([f32; 4], [f32; 4], [f32; 4], [f32; 4], i32),
    shape_translation: [f32; 4],
    shape_columns: [[f32; 4]; 3],
    monitor: &mut dyn FnMut(bool),
    compose: &mut dyn FnMut(),
    rotate_apply: &mut dyn FnMut(i32, &mut [f32; 4]),
    process: &mut dyn FnMut([f32; 4]),
    ms_out: &mut ([f32; 4], [f32; 4], [f32; 4]),
) {
    monitor(true);
    compose();
    let (unk40, unk50, unk80, unk90, _unka0) = src_fields;
    let mut v60 = unk40;
    let mut v70 = unk50;
    rotate_apply(0, &mut v60);
    rotate_apply(1, &mut v70);
    let dx = unk80[0] - shape_translation[0];
    let dy = unk80[1] - shape_translation[1];
    let dz = unk80[2] - shape_translation[2];
    let rotated = [
        shape_columns[0][0] * dx + shape_columns[0][1] * dy + shape_columns[0][2] * dz,
        shape_columns[1][0] * dx + shape_columns[1][1] * dy + shape_columns[1][2] * dz,
        shape_columns[2][0] * dx + shape_columns[2][1] * dy + shape_columns[2][2] * dz,
        0.0,
    ];
    *ms_out = (v60, v70, rotated);
    let _ = unk90;
    process(rotated);
    monitor(false);
}

/// Geometry mass properties: a non-positive mass becomes 1. The
/// bounds seam gives center and dimensions; the box properties are
/// computed from the dimensions; the integrator runs on the negated
/// center; a non-positive integrator volume copies the box
/// properties out and returns. Otherwise the density and finalize
/// seam fill the result, the center is added, and the diagonal
/// fix-up loop (shared with the mass computation) raises small
/// diagonals from the box matrix.
#[allow(clippy::too_many_arguments)]
pub fn geometry_mass_properties(
    mass_in: f32,
    bounds: &mut dyn FnMut() -> ([f32; 4], [f32; 4]),
    box_compute: &mut dyn FnMut(&[f32; 4], f32, &mut [f32; 16]),
    integrate: &mut dyn FnMut(&[f32; 4]) -> f32,
    finalize: &mut dyn FnMut(f32, f32, &mut [f32; 4], &mut [f32; 16]),
    copy_box: &mut dyn FnMut(),
    result: &mut (f32, f32, [f32; 4], [f32; 16]),
    box_mat: &[f32; 16],
    fell_back: &mut bool,
) {
    let mass = if mass_in <= 0.0 { 1.0 } else { mass_in };
    let (center, dimensions) = bounds();
    let mut box_mat_local = [0.0f32; 16];
    box_compute(&dimensions, mass, &mut box_mat_local);
    let neg_center = [-center[0], -center[1], -center[2], -center[3]];
    let volume = integrate(&neg_center);
    if volume <= 0.0 {
        copy_box();
        *fell_back = true;
        return;
    }
    *fell_back = false;
    result.0 = volume;
    result.1 = mass;
    let density = mass / volume;
    finalize(mass, density, &mut result.2, &mut result.3);
    for k in 0..4 {
        result.2[k] += center[k];
    }
    diagonal_fixup(&mut result.3, &mut result.2, box_mat, &center);
}

/// The shared diagonal fix-up: for each axis, when the work matrix's
/// scaled diagonal (0.10000000149011612 in double) exceeds the
/// target's, the target diagonal takes it, the center component
/// takes the bounds value, and the off-diagonals symmetrize with
/// the max-with-zero of the counterpart.
pub fn diagonal_fixup(mat: &mut [f32; 16], center_out: &mut [f32; 4], work: &[f32; 16], bounds: &[f32; 4]) {
    let scale = 0.10000000149011612f64;
    for i in 0..3 {
        let t = work[i * 5] as f64 * scale;
        if t > mat[i * 5] as f64 {
            mat[i * 5] = t as f32;
            center_out[i] = bounds[i];
            for j in 0..3 {
                if j != i {
                    let temp = mat[i * 4 + j].max(0.0);
                    mat[j * 4 + i] = temp;
                    mat[i * 4 + j] = temp;
                }
            }
        }
    }
}

/// Vehicle friction velocity clamp: per wheel, a missing ground
/// body or flag 5 skips; so does the shared-body case (entities 0
/// and 1 equal, checked for every i != 0 as written). The angular
/// velocity transforms by the accumulator's core rows dotted with
/// it; both velocities clamp against the current motion velocities
/// with a max delta of dt * 10 per component; the setters store
/// them.
pub fn vehicle_friction_clamp(
    dt: f32,
    wheels: &[Option<(i32, [[f32; 4]; 3], [f32; 4], [f32; 4], [f32; 4], [f32; 4])>],
    set_velocities: &mut dyn FnMut(usize, [f32; 4], [f32; 4]),
) {
    let clamp = |vel: [f32; 4], cur: [f32; 4], max_delta: f32| -> [f32; 4] {
        let mut out = [0.0f32; 4];
        for k in 0..4 {
            let mut d = vel[k] - cur[k];
            d = d.min(max_delta);
            d = d.max(-max_delta);
            out[k] = d + cur[k];
        }
        out
    };
    for (i, wheel) in wheels.iter().enumerate() {
        let (flag, core, ang_vel, lin_vel, cur_ang, cur_lin) = match wheel {
            None => continue,
            Some(w) => *w,
        };
        if flag == 5 {
            continue;
        }
        if i != 0 {
            if let (Some(a), Some(b)) = (&wheels[0], &wheels[1]) {
                if std::ptr::eq(a, b) || a == b {
                    continue;
                }
            }
        }
        let rotated = [
            dot3(&core[0], &ang_vel),
            dot3(&core[1], &ang_vel),
            dot3(&core[2], &ang_vel),
            ang_vel[3],
        ];
        let max_delta = dt * 10.0;
        let new_ang = clamp(rotated, cur_ang, max_delta);
        let new_lin = clamp(lin_vel, cur_lin, max_delta);
        set_velocities(i, new_ang, new_lin);
    }
}

/// Character ground check: the advance is the view advance times
/// the rate constant; the probe vector (0, setting + 4.572..., 0, 0)
/// is transformed; start and finish are formed; each geometry not
/// in the skip-flag set with a shape type of 9, 7 or 11 is raycast
/// in up to three attempts in each direction (z advancing per
/// attempt, result reset each time); a hit in the reversed pass
/// returns true immediately; a hit in the forward pass stops that
/// pass only.
#[allow(clippy::too_many_arguments)]
pub fn character_ground_check(
    advance_base: f32,
    rate_const: f32,
    setting: f32,
    geometries: &[(i32, i32, bool)],
    transform_vec: &mut dyn FnMut(&mut [f32; 4]),
    subtract_start: &mut dyn FnMut() -> [f32; 4],
    raycast: &mut dyn FnMut(usize, bool, i32) -> f32,
) -> bool {
    let advance = advance_base * rate_const;
    let range = setting + 4.572055339813232;
    let mut value = [0.0, range, 0.0, 0.0];
    transform_vec(&mut value);
    let start = subtract_start();
    let finish = [
        start[0] + value[0],
        start[1] + value[1],
        start[2] + value[2],
        start[3] + value[3],
    ];
    let _ = finish;
    const SKIP: &[i32] = &[4, 5, 6, 7, 8, 10, 11, 12, 16, 17, 22, 23, 24, 29, 30];
    for (gi, &(flags, shape_type, exists)) in geometries.iter().enumerate() {
        if !exists {
            continue;
        }
        if SKIP.contains(&(flags & 0x7f)) {
            continue;
        }
        if shape_type != 9 && shape_type != 7 && shape_type != 11 {
            continue;
        }
        let mut hit = false;
        let mut j = 0;
        loop {
            let fraction = raycast(gi, false, j);
            if fraction < 1.0 {
                hit = true;
                break;
            }
            j += 1;
            if j >= 3 {
                break;
            }
        }
        let _ = advance;
        if !hit {
            for j in 0..3 {
                let fraction = raycast(gi, true, j);
                if fraction < 1.0 {
                    return true;
                }
            }
        }
    }
    false
}

/// Inertia graph recursion: collects the node's edges (scanning the
/// array backwards, swap-removing matches into the local array with
/// grow), recurses for sum and best, frees the local array on every
/// exit (when heap-backed); a fixed body returns 0; the minimum
/// diagonal (chained minimum) is taken; a zero sum returns it;
/// otherwise the clamped value raises the diagonals, the inertia is
/// set, and the result combines the bounds.
#[allow(clippy::too_many_arguments)]
pub fn inertia_graph_recurse(
    edges: &mut Vec<(i32, i32, usize)>,
    node: i32,
    value: f32,
    is_fixed: &mut dyn FnMut(i32) -> bool,
    get_inertia: &mut dyn FnMut(i32) -> [f32; 9],
    set_inertia: &mut dyn FnMut(i32, &[f32; 9]),
    upper_bound: &mut dyn FnMut(f32, f32) -> f32,
    recurse: &mut dyn FnMut(&mut Vec<(i32, i32, usize)>, i32, f32) -> f32,
) -> f32 {
    let mut local: Vec<usize> = Vec::new();
    let mut i = edges.len() as i32 - 1;
    while i >= 0 {
        let (n14, n18, handle) = edges[i as usize];
        let other = if n14 == node {
            n18
        } else if n18 != node {
            i -= 1;
            continue;
        } else {
            n14
        };
        if other == 0 {
            i -= 1;
            continue;
        }
        let _ = other;
        let n = edges.len() - 1;
        let last = edges[n];
        edges[i as usize] = last;
        edges.truncate(n);
        local.push(handle);
        i -= 1;
    }
    let mut sum = 0.0f32;
    let mut best = 0.0f32;
    let mut j = local.len() as i32 - 1;
    while j >= 0 {
        let handle = local[j as usize];
        let (n14, n18, _) = (0, 0, handle);
        let _ = (n14, n18);
        let other = handle as i32;
        let r = recurse(edges, other, value);
        sum += r;
        if best < r {
            best = r;
        }
        j -= 1;
    }
    if is_fixed(node) {
        return 0.0;
    }
    let m = get_inertia(node);
    let max_diag = m[0].min(m[4].min(m[8]));
    if sum == 0.0 {
        return max_diag;
    }
    let mut clamped = upper_bound(sum, max_diag * value);
    clamped = clamped.min(best);
    let mut m2 = m;
    if !(clamped < m2[0]) {
        m2[0] = clamped;
    }
    if !(clamped < m2[4]) {
        m2[4] = clamped;
    }
    if !(clamped < m2[8]) {
        m2[8] = clamped;
    }
    set_inertia(node, &m2);
    upper_bound(max_diag * value, max_diag + sum).min(clamped)
}

/// Plane set extreme points: both results initialize to -1 triples;
/// each plane's intersection point (from the seam, skipping
/// failures) competes — the first point initializes the positive
/// endpoint to point minus direction times 100000 and the negative
/// to its negation; a point whose delta dots the plane above the
/// negative epsilon tolerance replaces that side's endpoint and
/// indices. Both missing endpoints must fill for a 0 return.
#[allow(clippy::too_many_arguments)]
pub fn plane_set_extremes(
    plane_count: i32,
    first: i32,
    second: i32,
    direction: &[f32; 4],
    planes: &[[f32; 4]],
    intersect: &mut dyn FnMut(i32) -> Option<([f32; 4], i32, i32, i32)>,
    fill_missing: &mut dyn FnMut(bool) -> bool,
    neg: &mut ([f32; 4], i32, i32, i32),
    pos: &mut ([f32; 4], i32, i32, i32),
) -> i32 {
    neg.1 = -1;
    neg.2 = -1;
    neg.3 = -1;
    pos.1 = -1;
    pos.2 = -1;
    pos.3 = -1;
    let mut initialized = false;
    for i in 0..plane_count {
        if i == first || i == second {
            continue;
        }
        let (point, ia, ib, ic) = match intersect(i) {
            Some(v) => v,
            None => continue,
        };
        let (x, y, z, w) = (point[0], point[1], point[2], point[3]);
        if !initialized {
            initialized = true;
            pos.0 = [
                (x as f64 - direction[0] as f64 * 100000.0) as f32,
                (y as f64 - direction[1] as f64 * 100000.0) as f32,
                (z as f64 - direction[2] as f64 * 100000.0) as f32,
                (w as f64 - direction[3] as f64 * 100000.0) as f32,
            ];
            neg.0 = [-pos.0[0], -pos.0[1], -pos.0[2], -pos.0[3]];
        }
        let tolerance = -1.1920928955078125e-7f32;
        let pd = [x - pos.0[0], y - pos.0[1], z - pos.0[2]];
        let plane = &planes[i as usize];
        let positive_dot = plane[0] * pd[0] + pd[1] * plane[1] + plane[2] * pd[2];
        if positive_dot > tolerance {
            pos.0 = point;
            pos.1 = ia;
            pos.2 = ib;
            pos.3 = ic;
        }
        let nd = [x - neg.0[0], y - neg.0[1], z - neg.0[2]];
        let negative_dot = plane[0] * nd[0] + nd[1] * plane[1] + plane[2] * nd[2];
        if negative_dot > tolerance {
            neg.0 = point;
            neg.1 = ia;
            neg.2 = ib;
            neg.3 = ic;
        }
    }
    if fill_missing(true) && fill_missing(false) {
        return 0;
    }
    1
}

/// Continuous simulation visit: the island array allocates on the
/// thread stack (0xfb0 bytes, capacity state 0x800003e8); each body
/// is ensured, marked state 8, and visited; the step record is saved,
/// set (end, delta, inverse — zero for a non-positive delta), the
/// dispatcher processes, and the record restores; the stack
/// allocation releases and frees when heap-backed. Then each body is
/// marked state 16, its constraints and slaves are visited, and the
/// newly added items and bodies are sorted when more than one.
#[allow(clippy::too_many_arguments)]
pub fn continuous_visit(
    bodies: &[(i32, i32, i32)],
    level: i32,
    time: f32,
    step_start: f32,
    states: &mut [i32],
    ensure: &mut dyn FnMut(i32),
    visit_body: &mut dyn FnMut(i32),
    process: &mut dyn FnMut(),
    visit_constraint: &mut dyn FnMut(i32, i32),
    sort_items: &mut dyn FnMut(i32, i32),
    out_counts: &mut dyn FnMut() -> (i32, i32),
    step_out: &mut (f32, f32, f32),
) {
    for &(storage_index, _, _) in bodies {
        ensure(storage_index);
        states[storage_index as usize] = 8;
        visit_body(storage_index);
    }
    let delta = time - step_start;
    let inverse = if delta > 0.0 { 1.0 / delta } else { 0.0 };
    *step_out = (time, delta, inverse);
    process();
    for &(storage_index, num_constraints, num_slaves) in bodies {
        states[storage_index as usize] = 16;
        for j in 0..num_constraints {
            visit_constraint(storage_index, j);
        }
        let (first_item, first_body) = out_counts();
        for k in 0..num_slaves {
            visit_constraint(storage_index, num_constraints + k);
        }
        let (items, bodies_n) = out_counts();
        let n_items = items - first_item;
        if n_items > 1 {
            sort_items(0, n_items - 1);
        }
        let n_bodies = bodies_n - first_body;
        if n_bodies > 1 {
            sort_items(1, n_bodies - 1);
        }
        let _ = level;
    }
}

/// Pred-GSK agent3 process: the timer brackets the call. With
/// continuous physics, the allowed penetration is the minimum root
/// depth; when the distance at T1 is below the minimum separation,
/// the TOI path runs and processing continues at T1. Otherwise, when
/// the distance exceeds the keep-contact threshold and the manifold
/// flag bit is clear, the normal's w takes the distance and the
/// manifold processes (with the potential-contact adjustment);
/// else processing at T1 runs. The entry's contact count byte, the
/// size computation ((vertsB + contacts*4 + vertsA) * 2 + 31, aligned
/// down to 16) for the next pointer, and the closing timer follow.
#[allow(clippy::too_many_arguments)]
pub fn pred_gsk_agent3(
    use_continuous: bool,
    dist_at_t1: f32,
    depth_a: f32,
    depth_b: f32,
    distance: f32,
    quality: (f32, f32, f32, f32, f32),
    manifold_flag: u8,
    num_points: &mut u32,
    verts_a: u32,
    verts_b: u32,
    timer: &mut dyn FnMut(bool),
    toi_process: &mut dyn FnMut(),
    process_at_t1: &mut dyn FnMut(),
    manifold_process: &mut dyn FnMut(&mut u32),
) -> u32 {
    timer(true);
    let mut at_t1 = false;
    if use_continuous {
        let allowed = depth_a.min(depth_b);
        let (min_sep, min_extra, toi_sep, toi_extra, _keep) = quality;
        let min_separation = (min_sep * allowed).min(min_extra * allowed + distance);
        if !(dist_at_t1 >= min_separation) {
            let _toi = (toi_sep * allowed).min(toi_extra * allowed + distance);
            toi_process();
            at_t1 = true;
        }
    }
    if !at_t1 {
        if dist_at_t1 > quality.4 && (manifold_flag & 0x10) == 0 {
            if *num_points != 0 {
                manifold_process(num_points);
            }
        } else {
            process_at_t1();
        }
    } else {
        process_at_t1();
    }
    let contacts = *num_points;
    let size = (verts_b + contacts * 4 + verts_a) * 2 + 31;
    timer(false);
    size & !15
}

/// Convex list agent (full form): opens with the list record; the
/// GSK test runs with the flag collector — a hit opens the children
/// record and queries closest points. A miss runs the closest-points
/// fallback: no hit ends the call; a hit distance above the shape's
/// minimum hull distance adds the point directly; otherwise the
/// fallback record runs and closest points are queried. The closing
/// record always runs.
pub fn convex_list_agent_full(
    min_hull_distance: f32,
    prof: &mut dyn FnMut(i32),
    test_gsk: &mut dyn FnMut() -> bool,
    query_closest: &mut dyn FnMut(),
    closest_fallback: &mut dyn FnMut() -> Option<f32>,
    add_point: &mut dyn FnMut(),
) {
    prof(0);
    if test_gsk() {
        prof(1);
        query_closest();
    } else {
        match closest_fallback() {
            None => {}
            Some(distance) => {
                if distance > min_hull_distance {
                    add_point();
                } else {
                    prof(2);
                    query_closest();
                }
            }
        }
    }
    prof(3);
}

/// GSK base agent process: two monitor records open; the relative
/// transform and cache fields seed the state (dimensions, maxima
/// from the flag nibbles); both vertex sets fetch; the GSK solve
/// runs; a changed cache writes back. A zero result rotates the
/// normal into the separating normal with the distance (radii
/// subtracted) and calls the output when negative; otherwise the
/// normal zeroes and the output still calls. The closing record
/// runs.
#[allow(clippy::too_many_arguments)]
pub fn gsk_base_agent_process(
    cache: (u8, u8, u8),
    radius_a: f32,
    radius_b: f32,
    monitor: &mut dyn FnMut(i32),
    get_vertices: &mut dyn FnMut(u8, bool),
    solve: &mut dyn FnMut() -> (i32, [f32; 4], bool),
    write_cache: &mut dyn FnMut(),
    output_call: &mut dyn FnMut(),
    sep_normal: &mut [f32; 4],
) {
    monitor(0);
    monitor(1);
    let (dim_a, dim_b, flags) = cache;
    let _max_a = flags & 15;
    let _max_b = flags >> 4;
    get_vertices(dim_a, true);
    get_vertices(dim_b, false);
    let (result, normal, changed) = solve();
    if changed {
        write_cache();
    }
    if result == 0 {
        let distance = normal[3] - radius_a - radius_b;
        *sep_normal = normal;
        sep_normal[3] = distance;
        if distance < 0.0 {
            output_call();
        }
    } else {
        *sep_normal = [0.0; 4];
        output_call();
    }
    monitor(2);
}

/// Constraint chain build from edges: creates the chain and result;
/// picks the start node (the first edge's A, or its B when the
/// second edge shares the A); per edge, the validation seam failing
/// (returning 1) reports the first error and aborts with both
/// objects destroyed; a discontinuity exchanges the vectors and, if
/// still discontinuous, reports the second error; the body triple
/// resolves (missing first body reports the third error; missing
/// others default to the first); cloning replaces each with its
/// clone; the chain appends, marking reversed when the edge's A is
/// the current tail, and the result appends the other node. The
/// chain destroys at the end and the result returns (null on
/// error).
#[allow(clippy::too_many_arguments)]
pub fn constraint_chain_build(
    edges: &[(usize, usize)],
    clone: bool,
    validate: &mut dyn FnMut(usize) -> i32,
    resolve_bodies: &mut dyn FnMut(usize) -> (usize, usize, usize),
    clone_body: &mut dyn FnMut(usize) -> usize,
    report: &mut dyn FnMut(i32),
    append: &mut dyn FnMut(usize, usize, usize, bool),
    nodes_out: &mut Vec<usize>,
) -> bool {
    if edges.is_empty() {
        return true;
    }
    let mut start = edges[0].0;
    if edges.len() > 1 && (start == edges[1].0 || start == edges[1].1) {
        start = edges[0].1;
    }
    nodes_out.push(start);
    for &(a, b) in edges {
        if validate(a) == 1 {
            report(183);
            return false;
        }
        let tail = *nodes_out.last().unwrap();
        let mut ea = a;
        let mut eb = b;
        if ea != tail {
            std::mem::swap(&mut ea, &mut eb);
            if eb != tail {
                report(194);
                return false;
            }
        }
        let (mut ba, mut bb, mut bc) = resolve_bodies(a);
        if ba == 0 {
            report(207);
            return false;
        }
        if bb == 0 {
            bb = ba;
        }
        if bc == 0 {
            bc = ba;
        }
        if clone {
            ba = clone_body(ba);
            bb = clone_body(bb);
            bc = clone_body(bc);
        }
        let reversed = a == tail;
        append(ba, bb, bc, reversed);
        if a == tail {
            nodes_out.push(b);
        } else {
            nodes_out.push(a);
        }
    }
    true
}

/// Cell mesh collect points: builds the cell structure (returning
/// unless the build result is 3); the pending stack starts with the
/// root bounds (depth bits 0x3f000000 in the min w); each popped
/// cell's center and squared radius are computed; the distance seam
/// decides — outside the radius, an unaccepted center inside-test
/// emits the center with w = sqrt(distance) * scale; inside it and
/// below the depth limit, the eight corner children push with the
/// incremented depth bits.
#[allow(clippy::too_many_arguments)]
pub fn cell_collect_points(
    depth_limit: i32,
    scale: f32,
    invert: bool,
    root: ([f32; 4], [f32; 4]),
    build_ok: &mut dyn FnMut() -> i32,
    distance: &mut dyn FnMut(&[f32; 4]) -> (f32, bool),
    inside_test: &mut dyn FnMut(&[f32; 4]) -> bool,
    output: &mut Vec<[f32; 4]>,
) {
    if build_ok() != 3 {
        return;
    }
    let mut pending: Vec<([f32; 4], [f32; 4], i32)> = vec![(root.0, root.1, 0)];
    while let Some((mn, mx, depth)) = pending.pop() {
        let mut sum = [0.0f32; 4];
        for k in 0..4 {
            sum[k] = mx[k] + mn[k];
        }
        let center = [sum[0] * 0.5, sum[1] * 0.5, sum[2] * 0.5, sum[3] * 0.5];
        let delta = [center[0] - mx[0], center[1] - mx[1], center[2] - mx[2], 0.0];
        let radius_sq = dot3(&delta, &delta);
        let (dist, inside) = distance(&center);
        let accepted = if invert { !inside } else { inside };
        if dist > radius_sq {
            if !accepted && inside_test(&center) {
                let mut point = center;
                point[3] = (dist as f64).sqrt() as f32 * scale;
                output.push(point);
            }
        } else if depth < depth_limit {
            let child_depth = depth + 1;
            for i in 0..8 {
                let corner = [
                    if i & 1 != 0 && i != 3 && i != 5 { mx[0] } else if i == 2 || i == 3 || i == 6 || i == 7 { mx[0] } else { mn[0] },
                    if i == 2 || i == 3 || i == 6 || i == 7 { mx[1] } else { mn[1] },
                    if i >= 4 { mx[2] } else { mn[2] },
                    0.0,
                ];
                let mut child_min = [0.0f32; 4];
                let mut child_max = [0.0f32; 4];
                for k in 0..4 {
                    child_min[k] = center[k].min(corner[k]);
                    child_max[k] = center[k].max(corner[k]);
                }
                pending.push((child_min, child_max, child_depth));
            }
        }
    }
}

/// Broadphase pair dedup: below 32 pairs, each deleted pair is
/// looked up in the new list — found pairs remove the new entry,
/// unfound ones compact into the deleted list. Otherwise the map
/// path counts new pairs (duplicates zeroed in place), cancels
/// deleted pairs against the map (decrementing counts above 1, else
/// removing and zeroing the stored new pair), compacts both lists,
/// and cleans up.
pub fn broadphase_pair_dedup(
    new_pairs: &mut Vec<(usize, usize)>,
    del_pairs: &mut Vec<(usize, usize)>,
    same_pair: &dyn Fn(&(usize, usize), &(usize, usize)) -> bool,
) {
    let n = new_pairs.len().min(del_pairs.len());
    if n < 32 {
        let mut d = 0;
        for j in 0..del_pairs.len() {
            let target = del_pairs[j];
            let mut found = None;
            for (i, p) in new_pairs.iter().enumerate() {
                if same_pair(p, &target) {
                    found = Some(i);
                    break;
                }
            }
            match found {
                None => {
                    if d != j {
                        del_pairs[d] = del_pairs[j];
                    }
                    d += 1;
                }
                Some(i) => {
                    new_pairs.remove(i);
                }
            }
        }
        del_pairs.truncate(d);
    } else {
        use std::collections::HashMap;
        let mut map: HashMap<(usize, usize), (usize, i32)> = HashMap::new();
        for i in 0..new_pairs.len() {
            let key = ordered_pair(new_pairs[i]);
            if let Some(entry) = map.get_mut(&key) {
                entry.1 += 1;
                new_pairs[i].0 = 0;
            } else {
                map.insert(key, (i, 1));
            }
        }
        let mut d = 0;
        for j in 0..del_pairs.len() {
            let key = ordered_pair(del_pairs[j]);
            if let Some(entry) = map.get(&key) {
                let (idx, count) = *entry;
                if count > 1 {
                    map.insert(key, (idx, count - 1));
                } else {
                    map.remove(&key);
                    new_pairs[idx].0 = 0;
                }
            } else {
                del_pairs[d] = del_pairs[j];
                d += 1;
            }
        }
        del_pairs.truncate(d);
        let mut w = 0;
        for i in 0..new_pairs.len() {
            if new_pairs[i].0 != 0 {
                new_pairs[w] = new_pairs[i];
                w += 1;
            }
        }
        new_pairs.truncate(w);
    }
}

fn ordered_pair(p: (usize, usize)) -> (usize, usize) {
    if p.0 <= p.1 {
        p
    } else {
        (p.1, p.0)
    }
}

/// KD tree build job: brackets with the timer records; clears the
/// solver temp region (16-byte units of the aligned size); runs the
/// two build seams around the integrate-motion job construction and
/// queue add; finishes with the queue's finish-and-next call.
pub fn kd_build_job(
    num_solver_temps: u32,
    timer: &mut dyn FnMut(i32),
    clear: &mut dyn FnMut(i32),
    build_a: &mut dyn FnMut(),
    add_job: &mut dyn FnMut(),
    build_b: &mut dyn FnMut(),
    finish_job: &mut dyn FnMut(),
) {
    timer(0);
    let size = (num_solver_temps * 4 + 15) & 0xffff_fff0;
    clear((size >> 4) as i32);
    build_a();
    add_job();
    timer(1);
    build_b();
    timer(2);
    finish_job();
}

/// Manifold point selection: distances from the fifth point to the
/// first four seed the far/near indices (dr from the near point's
/// field difference); the farthest-from-far (after scaling maxDist
/// by 1.05), the widest cross product against the far edge, and the
/// farthest-from-third selections mark used; when the fifth point
/// is unused with a negative dr and minDist below 526 * dr^2, the
/// ratio fallback (starting at 0.030461745) picks a point; otherwise
/// the first unused index returns, or 0.
pub fn manifold_point_select(
    points: &[([f32; 4], f32); 5],
    big_const: f32,
) -> i32 {
    let mut max_dist = 0.0f32;
    let mut min_dist = big_const;
    let mut dists = [0.0f32; 4];
    let mut used = [false; 5];
    let mut far_idx = 0usize;
    let mut near_idx = 0usize;
    for i in 0..4 {
        let d = {
            let diff = sub4(&points[4].0, &points[i].0);
            dot3(&diff, &diff)
        };
        dists[i] = d;
        if max_dist < d {
            max_dist = d;
            far_idx = i;
        }
        if d < min_dist {
            min_dist = d;
            near_idx = i;
        }
    }
    let dr = points[4].1 - points[near_idx].1;
    used[far_idx] = true;
    let far_pos = points[far_idx].0;
    max_dist *= 1.05;
    let mut idx2 = 4usize;
    for i in 0..5 {
        if !used[i] {
            let diff = sub4(&far_pos, &points[i].0);
            let d = dot3(&diff, &diff);
            if d > max_dist {
                max_dist = d;
                idx2 = i;
            }
        }
    }
    used[idx2] = true;
    let edge = sub4(&far_pos, &points[idx2].0);
    let mut idx3 = 0usize;
    let mut max3 = 0.0f32;
    for i in 0..5 {
        if !used[i] {
            let diff = sub4(&points[i].0, &far_pos);
            let cr = cross3(&diff, &edge);
            let d = dot3(&cr, &cr);
            if d > max3 {
                max3 = d;
                idx3 = i;
            }
        }
    }
    used[idx3] = true;
    let third_pos = points[idx3].0;
    let mut idx4 = 0usize;
    max3 = 0.0;
    for i in 0..5 {
        if !used[i] {
            let diff = sub4(&third_pos, &points[i].0);
            let d = dot3(&diff, &diff);
            if d > max3 {
                max3 = d;
                idx4 = i;
            }
        }
    }
    used[idx4] = true;
    if !used[4] && dr < 0.0 && min_dist < 526.0 * dr * dr {
        let mut ratio = 0.030461745f32;
        let mut result = 4;
        let base = points[4].1;
        for i in 0..4 {
            let dd = points[i].1 - base;
            let sq = dd * dd;
            let cand = sq + 1e-9;
            if cand > dists[i] * ratio {
                ratio = cand / (dists[i] + 1e-9);
                result = i as i32;
            }
        }
        return result;
    }
    for i in 0..5 {
        if !used[i] {
            return i as i32;
        }
    }
    0
}

/// Powered chain Jacobian build: copies the 24 source vectors into
/// the work block, resets the rows, runs the three seams, copies the
/// first 12 vectors to the destination, runs the seam, clamps the
/// six diagonal fields to at least the constant, copies the
/// destination back, runs the final seams, and writes the outputs
/// (three vectors plus the helper copy and the block pointer value).
#[allow(clippy::too_many_arguments)]
pub fn powered_chain_jacobian_build(
    obj: &mut [[f32; 4]],
    clamp_const: f32,
    reset_rows: &mut dyn FnMut(&mut [[f32; 4]]),
    seam_a: &mut dyn FnMut(&mut [[f32; 4]]),
    seam_b: &mut dyn FnMut(&mut [[f32; 4]]),
    seam_c: &mut dyn FnMut(&mut [[f32; 4]], usize),
    seam_d: &mut dyn FnMut(&mut [[f32; 4]]),
    out_vecs: &mut [[f32; 4]; 4],
    out_value: &mut i32,
) {
    // obj layout: f0c0 block at 0 (48 vectors), f180 at 30*4 floats
    // in vector units 30, f240 source at 36, in vector units of the
    // flat field array — modeled with vector indices directly.
    let mut a = [[0.0f32; 4]; 24];
    a.copy_from_slice(&obj[36..60]);
    reset_rows(&mut a);
    seam_a(&mut a);
    seam_b(&mut a);
    seam_c(&mut a, 0);
    obj[0..12].copy_from_slice(&a[0..12]);
    seam_d(&mut obj[0..12]);
    let clamp_fields = [0usize, 21, 5, 25, 9, 29];
    for &f in &clamp_fields {
        let vec = f / 4;
        let lane = f % 4;
        let input = obj[vec][lane];
        obj[vec][lane] = if clamp_const < input { input } else { clamp_const };
    }
    let mut b = [[0.0f32; 4]; 12];
    b.copy_from_slice(&obj[0..12]);
    seam_d(&mut b);
    seam_c(&mut obj[0..12], 1);
    out_vecs[0] = obj[36];
    out_vecs[1] = obj[37];
    out_vecs[2] = obj[38];
    out_vecs[3] = obj[39];
    *out_value = 30;
}

/// Iterative linear cast agent: the input scalar grows by the max
/// extra penetration; the cast runs; no hit returns. The hit point
/// copies; a start collector receives it when the distance is below
/// the input scalar. The closing speed and endpoint decide the
/// early returns; within the path minimum distance the fraction is
/// computed (or zero) and the point adds; otherwise the iteration
/// loop projects the body along the step by the current fraction,
/// recasts, and advances the fraction until the separation reaches
/// the minimum distance; the point adds at the end.
#[allow(clippy::too_many_arguments)]
pub fn iterative_linear_cast_agent(
    input_scalar: f32,
    max_extra: f32,
    step: &[f32; 4],
    extra_penetration: f32,
    min_distance: f32,
    num_iterations: i32,
    big_const: f32,
    cast: &mut dyn FnMut(f32) -> Option<([f32; 4], [f32; 4], f32)>,
    advance_fraction: &mut dyn FnMut(f32, f32, f32, f32) -> Option<f32>,
    early_out: &dyn Fn() -> f32,
    add_start: &mut dyn FnMut(f32),
    add_cast: &mut dyn FnMut(f32),
) {
    let linear_scalar = input_scalar + max_extra;
    let (pos, normal, distance) = match cast(linear_scalar) {
        Some(v) => v,
        None => return,
    };
    let _ = pos;
    if distance < input_scalar {
        add_start(distance);
    }
    let closing = dot3(&normal, step);
    let endpoint = distance + closing;
    if endpoint > 0.0 {
        return;
    }
    if 0.0 <= closing + extra_penetration {
        return;
    }
    if min_distance >= distance {
        if distance > 0.0 {
            let t = distance / (distance - endpoint);
            if t > early_out() {
                return;
            }
            add_cast(t);
        } else {
            add_cast(0.0);
        }
        return;
    }
    let mut fraction = distance / (distance - endpoint);
    let mut iterations = num_iterations;
    loop {
        iterations -= 1;
        if iterations < 0 {
            break;
        }
        let (_p, pnormal, separation) = match cast(linear_scalar) {
            Some(v) => v,
            None => return,
        };
        let _ = big_const;
        let approach = dot3(step, &pnormal);
        if approach >= 0.0 {
            return;
        }
        let rounded_speed = -approach;
        let new_fraction = match advance_fraction(rounded_speed, fraction, separation, early_out()) {
            Some(v) => v,
            None => return,
        };
        fraction = new_fraction;
        if separation <= min_distance {
            break;
        }
    }
    add_cast(fraction);
}

/// Point-to-path constraint data build: appends the event; composes
/// the path and body world transforms; finds the nearest path point
/// for the body pivot (through the curve search drafted earlier);
/// builds the tangent frame (perpendicular and cross); the limit
/// pivot offsets along the tangent by the negated curvature; the
/// friction row runs when friction is positive; the two linear rows
/// run with the two perpendiculars; the orientation rows run for
/// orientation types above none (with the extra binormal row for
/// the to-path type); the limit row runs for open curves.
#[allow(clippy::too_many_arguments)]
pub fn point_to_path_build(
    friction: f32,
    orientation_type: i32,
    closed: bool,
    tangent: &[f32; 4],
    body_translation: &[f32; 4],
    curvature: f32,
    perpendicular: &mut dyn FnMut(&[f32; 4]) -> [f32; 4],
    friction_row: &mut dyn FnMut(),
    linear_row: &mut dyn FnMut(i32),
    angular_row: &mut dyn FnMut(i32),
    limit_row: &mut dyn FnMut([f32; 4]),
    value_out: &mut f32,
    nearest: &mut dyn FnMut() -> f32,
) {
    *value_out = nearest();
    let mut perp1 = perpendicular(tangent);
    let len = (perp1[0] * perp1[0] + perp1[1] * perp1[1] + perp1[2] * perp1[2]).sqrt();
    if len != 0.0 {
        perp1 = [perp1[0] / len, perp1[1] / len, perp1[2] / len, perp1[3]];
    }
    let perp2 = cross3(tangent, &perp1);
    let distance = -curvature;
    let limit_pivot = [
        distance * tangent[0] + body_translation[0],
        distance * tangent[1] + body_translation[1],
        distance * tangent[2] + body_translation[2],
        distance * tangent[3] + body_translation[3],
    ];
    if friction > 0.0 {
        friction_row();
    }
    linear_row(0);
    linear_row(1);
    if orientation_type > 0 {
        angular_row(0);
        angular_row(1);
        if orientation_type == 2 {
            angular_row(2);
        }
    }
    if !closed {
        limit_row(limit_pivot);
    }
    let _ = perp2;
}

/// Mesh merge: allocates and constructs the merged object; reports;
/// loops the pair-merge phase (resetting both targets, querying
/// pairs, merging matching triangles) until no merge happens; when
/// any merge occurred, the coincident-triangle phase removes fully
/// coincident pairs from both meshes; the object returns, or is
/// deleted and null returns when nothing merged.
#[allow(clippy::too_many_arguments)]
pub fn mesh_merge(
    report: &mut dyn FnMut(i32),
    query_pairs: &mut dyn FnMut() -> Vec<(usize, usize)>,
    try_merge: &mut dyn FnMut(usize, usize) -> bool,
    has_vertex_at: &mut dyn FnMut(usize, usize, i32) -> bool,
    remove_triangle: &mut dyn FnMut(bool, usize),
    reset_targets: &mut dyn FnMut(),
) -> bool {
    report(0);
    let mut phase_flag = false;
    loop {
        let mut found = false;
        reset_targets();
        let pairs = query_pairs();
        for (ta, tb) in pairs {
            if try_merge(ta, tb) {
                found = true;
                phase_flag = true;
            }
        }
        if !found {
            break;
        }
    }
    if phase_flag {
        report(1);
        let mut merged: Vec<usize> = Vec::new();
        reset_targets();
        let pairs = query_pairs();
        for (ta, tb) in pairs {
            if merged.contains(&ta) || merged.contains(&tb) {
                continue;
            }
            let mut all = true;
            for k in 0..3 {
                if !has_vertex_at(ta, tb, k) {
                    all = false;
                }
                if !has_vertex_at(tb, ta, k) {
                    all = false;
                }
            }
            if !all {
                continue;
            }
            merged.push(ta);
            merged.push(tb);
            remove_triangle(false, ta);
            remove_triangle(true, tb);
        }
        report(2);
        reset_targets();
        return true;
    }
    false
}

/// Box-box edge-edge contact test: decodes the features; vertex A
/// is the basis times A's sign vector; B's edge length doubles its
/// basis component; B's vertex transforms by the rotation rows plus
/// translation; the parameter t solves from the edge cross terms
/// and must lie strictly inside the epsilon margins; u likewise;
/// A's vertex advances; the contact normal is the normalized cross
/// of the edges (rsqrt Newton iteration, zero-guarded), rejected
/// below the minimum length, flipped against A's sign vector, and
/// the distance along it must not exceed the scalar; the contact
/// writes (position at A, negated normal, distance).
#[allow(clippy::too_many_arguments)]
pub fn box_box_edge_contact(
    feature_a: i32,
    feature_b: i32,
    basis: &[f32; 4],
    third_basis: &[f32; 4],
    rotation: &[[f32; 4]; 3],
    translation: &[f32; 4],
    min_normal_length: f32,
    scalar: f32,
    sign_of: &dyn Fn(i32) -> [f32; 4],
    contact: &mut ([f32; 4], [f32; 4], f32),
) -> bool {
    let axis_a = (feature_a & 0xf) as usize;
    let signs_a = sign_of(feature_a & 0x70);
    let mut vertex_a = [
        basis[0] * signs_a[0],
        basis[1] * signs_a[1],
        basis[2] * signs_a[2],
        basis[3] * signs_a[3],
    ];
    let axis_b = (feature_b & 0xf) as usize;
    let edge_len_b = third_basis[axis_b] + third_basis[axis_b];
    let signs_b = sign_of(feature_b & 0x70);
    let vertex_b_local = [
        signs_b[0] * third_basis[0],
        signs_b[1] * third_basis[1],
        signs_b[2] * third_basis[2],
        signs_b[3] * third_basis[3],
    ];
    let edge_b = [
        edge_len_b * rotation[axis_b][0],
        edge_len_b * rotation[axis_b][1],
        edge_len_b * rotation[axis_b][2],
        edge_len_b * rotation[axis_b][3],
    ];
    let edge_len_a = basis[axis_a] * -2.0;
    let vertex_b = [
        vertex_b_local[1] * rotation[1][0] + vertex_b_local[0] * rotation[0][0]
            + vertex_b_local[2] * rotation[2][0] + translation[0],
        vertex_b_local[1] * rotation[1][1] + vertex_b_local[0] * rotation[0][1]
            + vertex_b_local[2] * rotation[2][1] + translation[1],
        vertex_b_local[1] * rotation[1][2] + vertex_b_local[0] * rotation[0][2]
            + vertex_b_local[2] * rotation[2][2] + translation[2],
        vertex_b_local[1] * rotation[1][3] + vertex_b_local[0] * rotation[0][3]
            + vertex_b_local[2] * rotation[2][3] + translation[3],
    ];
    let diff = sub4(&vertex_b, &vertex_a);
    let ab = edge_b[axis_a] * edge_len_a;
    let bb = third_basis[axis_b] * third_basis[axis_b] * 4.0;
    let aa = edge_len_a * edge_len_a;
    let db = dot3(&diff, &edge_b);
    let denom = bb * aa - ab * ab;
    let abs_denom = denom.abs();
    let da = diff[axis_a] * edge_len_a;
    let mut t = da * bb - db * ab;
    if t <= abs_denom * 1.1920928955078125e-07 || t >= abs_denom * 0.99999988079071044921875 {
        return false;
    }
    t /= abs_denom;
    let u = t * ab - db;
    if u <= bb * 1.1920928955078125e-07 || u >= (bb * 0.99999988079071044921875) as f32 {
        return false;
    }
    vertex_a[axis_a] = t * edge_len_a + vertex_a[axis_a];
    let mut edge_a = [0.0f32; 4];
    edge_a[axis_a] = edge_len_a * 0.5;
    let cr = cross3(&edge_a, &edge_b);
    let len_sq = dot3(&cr, &cr);
    let r = 1.0 / len_sq.sqrt();
    let nr = if len_sq == 0.0 {
        0.0
    } else {
        0.5 * r * (3.0 - len_sq * r * r)
    };
    let mut normal = [cr[0] * nr, cr[1] * nr, cr[2] * nr, cr[3] * nr];
    let length = len_sq * nr;
    if length < min_normal_length {
        return false;
    }
    if dot3(&signs_a, &normal) < 0.0 {
        for k in 0..4 {
            normal[k] = -normal[k];
        }
    }
    let dist = dot3(&normal, &diff);
    if dist > scalar {
        return false;
    }
    contact.0 = vertex_a;
    contact.1 = [-normal[0], -normal[1], -normal[2], -normal[3]];
    contact.2 = dist;
    true
}

/// GSK base agent closest points (static form): the monitor opens;
/// the cache initializes (triangle variant when B's type is 4); the
/// solver initializes and runs; on success the output extracts, the
/// point rotates into A's frame, the distance loses both radii, and
/// within tolerance the B point offsets by A's radius along the
/// point, the event position is computed through the inverse
/// relative transform and B's world transform, and the point adds
/// to the collector. The closing record runs.
#[allow(clippy::too_many_arguments)]
pub fn gsk_base_closest_points(
    type_b: i32,
    tolerance: f32,
    radius_a: f32,
    radius_b: f32,
    monitor: &mut dyn FnMut(bool),
    init_cache: &mut dyn FnMut(bool),
    solve: &mut dyn FnMut() -> Option<([f32; 4], [f32; 4], f32)>,
    add_point: &mut dyn FnMut([f32; 4], [f32; 4], f32),
    out_distance: &mut f32,
) {
    monitor(true);
    init_cache(type_b == 4);
    if let Some((point_a, point_b, dist_sq)) = solve() {
        let dist = dist_sq - radius_a - radius_b;
        *out_distance = dist;
        if dist < tolerance {
            let mut pb = point_b;
            for k in 0..4 {
                pb[k] += -radius_a * point_a[k];
            }
            add_point(pb, point_a, dist);
        }
    }
    monitor(false);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layer_and_dedup() {
        let mut new = vec![(1usize, 2usize), (3, 4)];
        let mut del = vec![(2usize, 1usize), (5, 6)];
        broadphase_pair_dedup(&mut new, &mut del, &|a, b| {
            (a.0 == b.0 && a.1 == b.1) || (a.0 == b.1 && a.1 == b.0)
        });
        assert_eq!(new.len(), 1);
        assert_eq!(del, vec![(5, 6)]);
    }

    #[test]
    fn manifold_select_returns_index() {
        let pts = [
            ([0.0, 0.0, 0.0, 0.0], 0.0),
            ([1.0, 0.0, 0.0, 0.0], 0.0),
            ([0.0, 1.0, 0.0, 0.0], 0.0),
            ([0.0, 0.0, 1.0, 0.0], 0.0),
            ([0.0, 0.0, 0.0, 0.0], 0.0),
        ];
        let r = manifold_point_select(&pts, 3.40282e38);
        assert!((0..5).contains(&r));
    }
}

/// GSK base agent entry: builds the relative transform through the
/// seam, unpacks the cached feature ids (dimensions and packed
/// features: feature A is the low nibble, feature B the high), fills
/// both vertex arrays through the shape seams, and runs the closest
/// point solve. A nonzero status flag runs the simplex reduction
/// seam; the point build seam produces the contact. The hit normal
/// transforms by the first body's rotation columns into the world
/// normal field. The closest distance squared drops by both sphere
/// radii; below the input scalar, the contact position backs off by
/// the first radius along the normal, the relative-space point is
/// the backed-off position plus the negated distance along the
/// normal minus the relative translation, transformed by the
/// transposed relative rotation into the second output field, and
/// the result is true.
#[allow(clippy::too_many_arguments)]
pub fn gsk_base_agent_entry(
    radius_a: f32,
    radius_b: f32,
    input_scalar: f32,
    rotation_a: &[[f32; 4]; 3],
    relative_rotation: &[[f32; 4]; 3],
    relative_translation: &[f32; 4],
    unpack_cache: &mut dyn FnMut() -> (i32, u32, i32, Vec<i32>),
    get_vertices_a: &mut dyn FnMut(&[i32], i32),
    get_vertices_b: &mut dyn FnMut(&[i32], i32),
    solve_closest: &mut dyn FnMut(i32, i32, u32, u32) -> (bool, [f32; 4]),
    reduce_simplex: &mut dyn FnMut(&[i32]),
    build_point: &mut dyn FnMut(&[f32; 4], &mut [f32; 4], &mut [f32; 4], &mut f32),
    hit_normal: &mut [f32; 4],
    contact_position: &mut [f32; 4],
    distance_squared: &mut f32,
    world_normal_out: &mut [f32; 4],
    relative_point_out: &mut [f32; 4],
) -> bool {
    let (dim_b, features, dim_a, ids) = unpack_cache();
    let feature_a = features & 0x0f;
    let feature_b = features >> 4;
    get_vertices_a(&ids, dim_a);
    let split = dim_a.max(0) as usize;
    let ids_b: &[i32] = if split <= ids.len() { &ids[split..] } else { &[] };
    get_vertices_b(ids_b, dim_b);
    let (needs_reduce, timing) = solve_closest(dim_a, dim_b, feature_a, feature_b);
    if needs_reduce {
        reduce_simplex(&ids);
    }
    build_point(&timing, hit_normal, contact_position, distance_squared);
    for k in 0..4 {
        world_normal_out[k] = hit_normal[0] * rotation_a[0][k]
            + hit_normal[1] * rotation_a[1][k]
            + hit_normal[2] * rotation_a[2][k];
    }
    let dim = *distance_squared - radius_a - radius_b;
    *distance_squared = dim;
    if dim < input_scalar {
        for k in 0..4 {
            contact_position[k] -= radius_a * hit_normal[k];
        }
        let neg = -dim;
        let mut r0 = [0.0f32; 4];
        for k in 0..4 {
            r0[k] = contact_position[k] + neg * hit_normal[k] - relative_translation[k];
        }
        for i in 0..4 {
            relative_point_out[i] = relative_rotation[0][i] * r0[0]
                + relative_rotation[1][i] * r0[1]
                + relative_rotation[2][i] * r0[2];
        }
        return true;
    }
    false
}
