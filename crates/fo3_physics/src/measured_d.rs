// Module D: largest group-1 bodies of f3blk_009c0000_o2.cpp (trace-faithful, named seams).
use crate::measured_a::Vec4;
use crate::measured_b::transform_point;
use crate::measured_c::{cross3, normalize3};

pub fn comp(v: &Vec4, i: usize) -> f32 { [v.x, v.y, v.z, v.w][i] }
pub fn set_comp(v: &mut Vec4, i: usize, val: f32) {
    match i { 0 => v.x = val, 1 => v.y = val, 2 => v.z = val, _ => v.w = val }
}
// Perpendicular vector: the smallest |component| is left out (zeroed), the
// other two are swapped with one negated. Selection trace: min=0, ok1=1,
// ok2=2; if a1<a0 {ok1=0, min=1, a0=a1}; if a2<a0 {ok2=min, min=2}.
pub fn perpendicular(v: &Vec4) -> Vec4 {
    let mut min = 0usize; let mut ok1 = 1usize; let mut ok2 = 2usize;
    let mut a0 = comp(v, 0).abs();
    let a1 = comp(v, 1).abs(); let a2 = comp(v, 2).abs();
    if a1 < a0 { ok1 = 0; min = 1; a0 = a1; }
    if a2 < a0 { ok2 = min; min = 2; }
    let _ = min;
    let mut out = Vec4::default();
    set_comp(&mut out, ok1, comp(v, ok2));
    set_comp(&mut out, ok2, -comp(v, ok1));
    out
}
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Contact { pub position: Vec4, pub normal: Vec4 } // normal.w carries distance

// --- 0x009cac30: box-box penetration test. Radius vectors are the half
// extents plus the radius broadcast to all four components; the detector
// check receives the tolerance broadcast; a 0 result adds the pair.
pub fn box_box_penetrations(half_a: &Vec4, radius_a: f32, half_b: &Vec4, radius_b: f32,
                            tolerance: f32, available: bool,
                            mark: &mut dyn FnMut(u8),
                            setup: &mut dyn FnMut(&Vec4, &Vec4),
                            check: &mut dyn FnMut(&Vec4) -> i32,
                            add_pair: &mut dyn FnMut()) {
    if available { mark(0); }
    let grow = |h: &Vec4, r: f32| Vec4 { x: h.x + r, y: h.y + r, z: h.z + r, w: h.w + r };
    let ra = grow(half_a, radius_a);
    let rb = grow(half_b, radius_b);
    setup(&ra, &rb);
    let tol4 = Vec4 { x: tolerance, y: tolerance, z: tolerance, w: tolerance };
    if check(&tol4) == 0 { add_pair(); }
    if available { mark(1); }
}

// --- 0x009ca8f0: box-box closest point; same radius growth, timer commands
// are unconditional here.
pub fn box_box_closest(half_a: &Vec4, radius_a: f32, half_b: &Vec4, radius_b: f32,
                       mark: &mut dyn FnMut(u8),
                       closest: &mut dyn FnMut(&Vec4, &Vec4) -> Option<Contact>,
                       add_point: &mut dyn FnMut(&Contact)) {
    mark(0);
    let grow = |h: &Vec4, r: f32| Vec4 { x: h.x + r, y: h.y + r, z: h.z + r, w: h.w + r };
    let ra = grow(half_a, radius_a);
    let rb = grow(half_b, radius_b);
    if let Some(c) = closest(&ra, &rb) { add_point(&c); }
    mark(1);
}

// --- 0x009c9b60 / 0x009c9d60: sphere-sphere closest point.
// vec = posA - posB; if |vec|^2 < (rA + rB + tol)^2: normal = vec / |vec|
// (all four components), dist = |vec|^2 * invDist; zero case: normal xyz =
// identity column (seam vector), dist = 0. Position = posB + normal * rB
// (all four), then normal.w = dist - (rA + rB).
pub fn sphere_sphere(pos_a: &Vec4, pos_b: &Vec4, radius_a: f32, radius_b: f32,
                     tolerance: f32, identity_col: &Vec4,
                     mark: &mut dyn FnMut(u8)) -> Option<Contact> {
    mark(0);
    let vec = Vec4 { x: pos_a.x - pos_b.x, y: pos_a.y - pos_b.y,
        z: pos_a.z - pos_b.z, w: pos_a.w - pos_b.w };
    let dist_sq = vec.x * vec.x + vec.y * vec.y + vec.z * vec.z;
    let sum = radius_a + radius_b + tolerance;
    let mut out = None;
    if dist_sq < sum * sum {
        let mut normal;
        let dist;
        if dist_sq > 0.0 {
            let inv = 1.0 / dist_sq.sqrt();
            normal = Vec4 { x: inv * vec.x, y: inv * vec.y, z: inv * vec.z, w: inv * vec.w };
            dist = dist_sq * inv;
        } else {
            normal = Vec4 { x: identity_col.x, y: identity_col.y, z: identity_col.z, w: 0.0 };
            dist = 0.0;
        }
        let position = Vec4 { x: pos_b.x + normal.x * radius_b, y: pos_b.y + normal.y * radius_b,
            z: pos_b.z + normal.z * radius_b, w: pos_b.w + normal.w * radius_b };
        normal.w = dist - (radius_a + radius_b);
        out = Some(Contact { position, normal });
    }
    mark(1);
    out
}

// --- 0x009c2240: capsule-triangle separating normal: the nearer of the
// first two closest points wins (strict <).
pub fn capsule_triangle_sep_normal(cols_a: &[Vec4; 4], caps_verts: &[Vec4; 2],
                                   cols_b: &[Vec4; 4], tri_verts: &[Vec4; 3],
                                   radius_a: f32, radius_b: f32,
                                   closest: &mut dyn FnMut(&[Vec4; 2], f32, &[Vec4; 3], f32, f32) -> [Contact; 3]) -> Vec4 {
    let mut ends = [Vec4::default(); 2];
    for i in (0..2).rev() { ends[i] = transform_point(cols_a, &caps_verts[i]); }
    let mut tri = [Vec4::default(); 3];
    for i in (0..3).rev() { tri[i] = transform_point(cols_b, &tri_verts[i]); }
    let points = closest(&ends, radius_a, &tri, radius_b, 3.40282e38);
    if points[0].normal.w < points[1].normal.w { points[0].normal } else { points[1].normal }
}
// --- 0x009c2e20: capsule-triangle closest point with manifold search 0:
// the nearer of points[0]/points[1] is a hit iff its distance < tolerance.
pub fn capsule_triangle_closest(cols_a: &[Vec4; 4], caps_verts: &[Vec4; 2],
                                cols_b: &[Vec4; 4], tri_verts: &[Vec4; 3],
                                radius_a: f32, radius_b: f32, tolerance: f32,
                                closest: &mut dyn FnMut(&[Vec4; 2], f32, &[Vec4; 3], f32, f32) -> [Contact; 3]) -> Option<Contact> {
    let mut ends = [Vec4::default(); 2];
    for i in (0..2).rev() { ends[i] = transform_point(cols_a, &caps_verts[i]); }
    let mut tri = [Vec4::default(); 3];
    for i in (0..3).rev() { tri[i] = transform_point(cols_b, &tri_verts[i]); }
    let points = closest(&ends, radius_a, &tri, radius_b, tolerance);
    let d0 = points[0].normal.w; let d1 = points[1].normal.w;
    if d0 < d1 {
        if d0 < tolerance { return Some(points[0]); }
    } else if d1 < tolerance { return Some(points[1]); }
    None
}

// --- 0x009dd3a0: prismatic setInWorldSpace. Basis: normalised axis,
// perpendicular (normalised), cross. Each body's rotation columns are the
// inverse-rotated basis; translations are the inverse-transformed pivot
// (transform seam).
pub fn inv_dir(cols: &[Vec4; 3], v: &Vec4) -> Vec4 {
    Vec4 { x: cols[0].x * v.x + cols[0].y * v.y + cols[0].z * v.z,
           y: cols[1].x * v.x + cols[1].y * v.y + cols[1].z * v.z,
           z: cols[2].x * v.x + cols[2].y * v.y + cols[2].z * v.z, w: 0.0 }
}
pub fn prismatic_world(rot_a: &[Vec4; 3], rot_b: &[Vec4; 3], pivot: &Vec4, axis: &Vec4,
                       inv_pos: &mut dyn FnMut(u8, &Vec4) -> Vec4)
    -> ([Vec4; 3], Vec4, [Vec4; 3], Vec4) {
    let c0 = normalize3(axis);
    let c1 = normalize3(&perpendicular(&c0));
    let basis = [c0, c1, cross3(&c0, &c1)];
    let apply = |cols: &[Vec4; 3]| [inv_dir(cols, &basis[0]), inv_dir(cols, &basis[1]), inv_dir(cols, &basis[2])];
    (apply(rot_a), inv_pos(0, pivot), apply(rot_b), inv_pos(1, pivot))
}

// --- 0x009d9af0: phantom setPositionAndLinearCast. The AABB is grown by
// min(0,path)/max(0,path) after the shape AABB query at
// halfTolerance + startPointTolerance; details are cast in REVERSE order.
pub struct PhantomOut { pub aabb_min: Vec4, pub aabb_max: Vec4,
    pub path: Vec4, pub path_len: f32, pub max_extra_pen: f32 }
pub fn phantom_cast(position: &Vec4, to: &Vec4, world_tolerance: f32,
                    start_tol: f32, max_extra_pen: f32, details: &[u32],
                    get_aabb: &mut dyn FnMut(f32) -> (Vec4, Vec4),
                    update_bp: &mut dyn FnMut(&Vec4, &Vec4),
                    cast: &mut dyn FnMut(u32, &Vec4, f32)) -> PhantomOut {
    let half_tol = 0.5 * world_tolerance;
    let (mut mn, mut mx) = get_aabb(half_tol + start_tol);
    let path = Vec4 { x: to.x - position.x, y: to.y - position.y,
        z: to.z - position.z, w: to.w - position.w };
    let pmin = Vec4 { x: 0.0f32.min(path.x), y: 0.0f32.min(path.y), z: 0.0f32.min(path.z), w: 0.0f32.min(path.w) };
    let pmax = Vec4 { x: 0.0f32.max(path.x), y: 0.0f32.max(path.y), z: 0.0f32.max(path.z), w: 0.0f32.max(path.w) };
    mn = Vec4 { x: mn.x + pmin.x, y: mn.y + pmin.y, z: mn.z + pmin.z, w: mn.w + pmin.w };
    mx = Vec4 { x: mx.x + pmax.x, y: mx.y + pmax.y, z: mx.z + pmax.z, w: mx.w + pmax.w };
    update_bp(&mn, &mx);
    let path_len = (path.x * path.x + path.y * path.y + path.z * path.z).sqrt();
    for &d in details.iter().rev() { cast(d, &path, start_tol); }
    PhantomOut { aabb_min: mn, aabb_max: mx, path, path_len, max_extra_pen }
}

// --- 0x009db830: wheel setInBodySpace. Suspension frame B: column0 =
// suspension axis (NOT normalised), column1 = perpendicular normalised,
// column2 = cross. Steering: axles normalised; initial axle/steering of B
// are saved; column1 of A is its perpendicular-of-axle normalised, of B the
// normalised steering axis; column2 = crosses.
pub struct WheelFrames { pub trans_a: Vec4, pub trans_b: Vec4,
    pub susp_b: [Vec4; 3], pub steer_a: [Vec4; 3], pub steer_b: [Vec4; 3],
    pub initial_axle_b: Vec4, pub initial_steering_b: Vec4 }
pub fn wheel_body_space(pivot_a: &Vec4, pivot_b: &Vec4, axle_a: &Vec4, axle_b: &Vec4,
                        suspension_b: &Vec4, steering_b: &Vec4) -> WheelFrames {
    let susp_b = { let c0 = *suspension_b;
        let c1 = normalize3(&perpendicular(&c0));
        [c0, c1, cross3(&c0, &c1)] };
    let a0 = normalize3(axle_a);
    let b0 = normalize3(axle_b);
    let a1 = normalize3(&perpendicular(&a0));
    let b1 = normalize3(steering_b);
    WheelFrames { trans_a: *pivot_a, trans_b: *pivot_b, susp_b,
        steer_a: [a0, a1, cross3(&a0, &a1)],
        steer_b: [b0, b1, cross3(&b0, &b1)],
        initial_axle_b: b0, initial_steering_b: b1 }
}

// --- 0x009db3b0: wheel setInWorldSpace. Axle/steering are normalised first;
// pivots become (pivot - body translation) inverse-rotated; the suspension
// column of B is the inverse-rotated suspension axis (not renormalised);
// steering columns are the inverse-rotated normalised axle/steering.
pub fn wheel_world_space(rot_a: &[Vec4; 3], trans_a: &Vec4, rot_b: &[Vec4; 3], trans_b: &Vec4,
                         pivot: &Vec4, axle: &Vec4, suspension: &Vec4, steering: &Vec4) -> WheelFrames {
    let axle_n = normalize3(axle);
    let steer_n = normalize3(steering);
    let sub = |a: &Vec4, b: &Vec4| Vec4 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z, w: a.w - b.w };
    let ta = inv_dir(rot_a, &sub(pivot, trans_a));
    let tb = inv_dir(rot_b, &sub(pivot, trans_b));
    let s0 = inv_dir(rot_b, suspension);
    let s1 = normalize3(&perpendicular(&s0));
    let susp_b = [s0, s1, cross3(&s0, &s1)];
    let a0 = inv_dir(rot_a, &axle_n);
    let b0 = inv_dir(rot_b, &axle_n);
    let a1 = inv_dir(rot_a, &steer_n);
    let b1 = inv_dir(rot_b, &steer_n);
    WheelFrames { trans_a: ta, trans_b: tb, susp_b,
        steer_a: [a0, a1, cross3(&a0, &a1)],
        steer_b: [b0, b1, cross3(&b0, &b1)],
        initial_axle_b: b0, initial_steering_b: b1 }
}

// --- 0x009dad90: breakable constraint check. If not broken: sum the squared
// impulses; if the sum exceeds limit^2: mark broken, clear the setup
// callback request bit, notify the listener with sqrt(sum), and optionally
// revert velocities by interpolation factor limit / sqrt(sum). Finally ALL
// impulses are zeroed regardless.
pub struct BreakableState { pub broken: bool, pub callback_request: u32,
    pub saved_lin_a: Vec4, pub saved_lin_b: Vec4, pub saved_ang_a: Vec4, pub saved_ang_b: Vec4,
    pub lin_a: Vec4, pub lin_b: Vec4, pub ang_a: Vec4, pub ang_b: Vec4 }
pub fn breakable_check(impulses: &mut [f32], limit: f32, state: &mut BreakableState,
                       has_listener: bool, remove_when_broken: bool, revert: bool,
                       notify: &mut dyn FnMut(f32, bool)) {
    if !state.broken {
        let mut sum = 0.0f32;
        for &i in impulses.iter() { sum += i * i; }
        if sum > limit * limit {
            state.broken = true;
            state.callback_request &= !4u32; // CALLBACK_REQUEST_SETUP_CALLBACK = 4
            if has_listener { notify(sum.sqrt(), remove_when_broken); }
            if revert {
                let f = limit * (1.0 / sum.sqrt());
                // setInterpolate4(v0, v1, f) = v0 + (v1 - v0) * f, all four comps;
                // the saved copies were built with a 3-component set (w = 0).
                let interp = |s: Vec4, d: Vec4| Vec4 {
                    x: s.x + (d.x - s.x) * f, y: s.y + (d.y - s.y) * f,
                    z: s.z + (d.z - s.z) * f, w: s.w + (d.w - s.w) * f };
                state.lin_a = interp(state.saved_lin_a, state.lin_a);
                state.lin_b = interp(state.saved_lin_b, state.lin_b);
                state.ang_a = interp(state.saved_ang_a, state.ang_a);
                state.ang_b = interp(state.saved_ang_b, state.ang_b);
            }
        }
    }
    for i in impulses.iter_mut() { *i = 0.0; }
}

// --- 0x009c8340 / 0x009c8b90: sphere-capsule closest point.
// Miss when |a-b|^2 >= (radiusSum + tolerance)^2. Zero distance: the
// normal starts as the perpendicular of the capsule edge. Position =
// posA + normal * (capsuleRadius - dist); distance = dist - radiusSum.
pub fn sphere_capsule(pos_a: &Vec4, cols_b: &[Vec4; 4], caps_verts: &[Vec4; 2],
                      radius_a: f32, radius_b: f32, tolerance: f32,
                      closest_on_edge: &mut dyn FnMut(&Vec4, &Vec4, &Vec4) -> Vec4) -> Option<Contact> {
    let mut caps = [Vec4::default(); 2];
    for i in (0..2).rev() { caps[i] = transform_point(cols_b, &caps_verts[i]); }
    let point_on_edge = closest_on_edge(pos_a, &caps[0], &caps[1]);
    let amb = Vec4 { x: pos_a.x - point_on_edge.x, y: pos_a.y - point_on_edge.y,
        z: pos_a.z - point_on_edge.z, w: pos_a.w - point_on_edge.w };
    let radius_sum = radius_a + radius_b;
    let ref_dist = radius_sum + tolerance;
    let dist_sq = amb.x * amb.x + amb.y * amb.y + amb.z * amb.z;
    if dist_sq >= ref_dist * ref_dist { return None; }
    let (dist, raw_normal) = if dist_sq > 0.0 {
        (dist_sq.sqrt(), amb)
    } else {
        let edge = Vec4 { x: caps[1].x - caps[0].x, y: caps[1].y - caps[0].y,
            z: caps[1].z - caps[0].z, w: caps[1].w - caps[0].w };
        (0.0, perpendicular(&edge))
    };
    let normal = normalize3(&raw_normal);
    let k = radius_b - dist;
    let position = Vec4 { x: pos_a.x + normal.x * k, y: pos_a.y + normal.y * k,
        z: pos_a.z + normal.z * k, w: pos_a.w + normal.w * k };
    let mut c = Contact { position, normal };
    c.normal.w = dist - radius_sum;
    Some(c)
}

// --- 0x009d3da0: BV agent penetrations. The BV shape is probed first with
// key 0xffffffff; on a hit the contained shape (key 0) is used, creating the
// child agent lazily, and the child agent runs against the real collector.
pub struct BvState { pub agent: Option<u32> }
pub fn bv_penetrations(state: &mut BvState, bv_shape: u32, contained_shape: u32,
                       mark: &mut dyn FnMut(u8),
                       probe: &mut dyn FnMut(u32, u32) -> bool,
                       create_agent: &mut dyn FnMut(u32) -> u32,
                       run_agent: &mut dyn FnMut(u32, u32)) {
    mark(0);
    if probe(bv_shape, 0xffffffff) {
        mark(1);
        if state.agent.is_none() { state.agent = Some(create_agent(contained_shape)); }
        run_agent(state.agent.unwrap(), contained_shape);
    }
    mark(2);
}

// --- 0x009c1070 / 0x009c14a0: multi-sphere triangle points. EVERY sphere
// within distance < radiusSum + tolerance emits a point (no break):
// position = sphere + hitDir * (triRadius - distance), distance field =
// distance - radiusSum. 0x009c1070 uses the member cache, 0x009c14a0 builds
// a local cache first (build_cache seam invoked before the loop).
pub fn multi_sphere_triangle_points(cols_tri: &[Vec4; 4], tri_verts: &[Vec4; 3],
                                    cols_sph: &[Vec4; 4], local_spheres: &[Vec4],
                                    tri_radius: f32, tolerance: f32,
                                    closest: &mut dyn FnMut(&Vec4, &[Vec4; 3]) -> (Vec4, f32),
                                    add_point: &mut dyn FnMut(&Contact)) {
    let mut world_tri = [Vec4::default(); 3];
    for i in (0..3).rev() { world_tri[i] = transform_point(cols_tri, &tri_verts[i]); }
    for s in local_spheres.iter() {
        let world = transform_point(cols_sph, s);
        let radius_sum = s.w + tri_radius;
        let (hit_dir, distance) = closest(&world, &world_tri);
        if distance < radius_sum + tolerance {
            let k = tri_radius - distance;
            let position = Vec4 { x: world.x + hit_dir.x * k, y: world.y + hit_dir.y * k,
                z: world.z + hit_dir.z * k, w: world.w + hit_dir.w * k };
            let mut c = Contact { position, normal: hit_dir };
            c.normal.w = distance - radius_sum;
            add_point(&c);
        }
    }
}

// --- 0x009c1ae0: multi-sphere triangle process with contact-point ids.
// Spheres are visited with the index counting DOWN while the pointers
// advance FORWARD (sphere order is forward; the id slot is j = countdown).
// On a hit: reserve a point; add via manager when the id is invalid; commit
// when the id is valid afterwards, else abort. On a miss with a valid id:
// remove and invalidate. HK_INVALID_CONTACT_POINT is modelled as -1.
pub struct IdState { pub ids: Vec<i32> }
pub fn multi_sphere_triangle_process(cols_tri: &[Vec4; 4], tri_verts: &[Vec4; 3],
                                     cols_sph: &[Vec4; 4], local_spheres: &[Vec4],
                                     tri_radius: f32, tolerance: f32, state: &mut IdState,
                                     closest: &mut dyn FnMut(&Vec4, &[Vec4; 3]) -> (Vec4, f32),
                                     reserve: &mut dyn FnMut(&Contact),
                                     add_id: &mut dyn FnMut(&Contact) -> i32,
                                     commit: &mut dyn FnMut(i32),
                                     abort: &mut dyn FnMut(),
                                     remove_id: &mut dyn FnMut(i32)) {
    let mut world_tri = [Vec4::default(); 3];
    for i in (0..3).rev() { world_tri[i] = transform_point(cols_tri, &tri_verts[i]); }
    let n = local_spheres.len();
    for idx in 0..n {
        let j = n - 1 - idx;
        let s = local_spheres[idx];
        let world = transform_point(cols_sph, &s);
        let radius_sum = s.w + tri_radius;
        let (hit_dir, distance) = closest(&world, &world_tri);
        if distance < radius_sum + tolerance {
            let k = tri_radius - distance;
            let position = Vec4 { x: world.x + hit_dir.x * k, y: world.y + hit_dir.y * k,
                z: world.z + hit_dir.z * k, w: world.w + hit_dir.w * k };
            let mut c = Contact { position, normal: hit_dir };
            c.normal.w = distance - radius_sum;
            reserve(&c);
            if state.ids[j] == -1 { state.ids[j] = add_id(&c); }
            if state.ids[j] != -1 { commit(state.ids[j]); } else { abort(); }
        } else if state.ids[j] != -1 {
            remove_id(state.ids[j]);
            state.ids[j] = -1;
        }
    }
}

// --- 0x009c6310: sphere-box agent: marks, closest-point seam, add on hit.
pub fn sphere_box_agent(mark: &mut dyn FnMut(u8),
                        closest_hit: &mut dyn FnMut() -> Option<Contact>,
                        add_point: &mut dyn FnMut(&Contact)) {
    mark(0);
    if let Some(c) = closest_hit() { add_point(&c); }
    mark(1);
}

// --- 0x009c5e70: sphere-box process variant with a single contact id.
// Reserve happens BEFORE the closest-point test (canon order); on a hit the
// id is added when invalid, then commit/abort by validity; on a miss a
// valid id is removed and invalidated.
pub fn sphere_box_process(id: &mut i32, mark: &mut dyn FnMut(u8),
                          reserve: &mut dyn FnMut(),
                          closest_hit: &mut dyn FnMut() -> bool,
                          add_id: &mut dyn FnMut() -> i32,
                          commit: &mut dyn FnMut(i32),
                          abort: &mut dyn FnMut(),
                          remove_id: &mut dyn FnMut(i32)) {
    mark(0);
    reserve();
    if closest_hit() {
        if *id == -1 { *id = add_id(); }
        if *id != -1 { commit(*id); } else { abort(); }
    } else if *id != -1 {
        remove_id(*id);
        *id = -1;
    }
    mark(1);
}

