//! WB3 physics bundle, part D: convex hull geometry utilities, segment
//! and triangle tests, mesh processing helpers, and the bv-tree / box-box
//! agent factories.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants arrive
//! as parameters.

fn add4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

fn sub4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

fn mul4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

fn xor4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [
        f32::from_bits(a[0].to_bits() ^ b[0].to_bits()),
        f32::from_bits(a[1].to_bits() ^ b[1].to_bits()),
        f32::from_bits(a[2].to_bits() ^ b[2].to_bits()),
        f32::from_bits(a[3].to_bits() ^ b[3].to_bits()),
    ]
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

/// Geometry scale build: a scratch array of three-float records is filled
/// from the source data with a stride of elementIndex / 4 records, the
/// build runs over it, and the scratch is freed. The result record is
/// opaque and returned as four words.
pub fn geometry_scale_build(
    data: &[f32],
    item_count: i32,
    element_index: i32,
    scale: f32,
    alloc: &mut dyn FnMut(i32, i32) -> Vec<[f32; 3]>,
    build: &mut dyn FnMut(&[[f32; 3]], i32, i32, f32) -> [u32; 4],
    free: &mut dyn FnMut(),
) -> [u32; 4] {
    let mut scratch = alloc(item_count * 16, 7);
    let quad = element_index / 4;
    for i in 0..item_count {
        let base = (i * quad) as usize;
        scratch[i as usize] = [data[base], data[base + 1], data[base + 2]];
    }
    let result = build(&scratch, item_count, 0, scale);
    free();
    result
}

/// OBB gradient direction: the volume gradient is estimated by forward
/// differences on the first two axes (each perturbed component is restored
/// right after its measurement), the two direction rows are negated, and
/// the pair is normalized when the combined squared length exceeds one.
/// The third axis row is copied into the working set but never perturbed,
/// exactly as the original leaves it.
#[allow(clippy::too_many_arguments)]
pub fn obb_gradient_direction(
    data: &[f32],
    count: i32,
    stride: i32,
    axes: &[[f32; 4]; 3],
    delta: f32,
    volume: &mut dyn FnMut(&[f32], i32, i32, &[[f32; 4]; 3]) -> f32,
    inv_sqrt: &mut dyn FnMut(f32) -> f32,
) -> [[f32; 4]; 2] {
    let mut changed = *axes;
    let base = volume(data, count, stride, axes);
    let inv_delta = 1.0 / delta;
    let mut direction = [[0.0f32; 4]; 2];
    for row in 0..2 {
        for col in 0..3 {
            changed[row][col] += delta;
            let vol = volume(data, count, stride, &changed);
            direction[row][col] = (vol - base) * inv_delta;
            changed[row][col] = axes[row][col];
        }
        for k in 0..4 {
            direction[row][k] *= -1.0;
        }
    }
    let norm_squared = dot3(&direction[0], &direction[0]) + dot3(&direction[1], &direction[1]);
    if norm_squared > 1.0 {
        let inv_norm = inv_sqrt(norm_squared);
        for r in 0..2 {
            for k in 0..4 {
                direction[r][k] *= inv_norm;
            }
        }
    }
    direction
}

/// Segment closest parameter: t = (unit - dot(c - b, b - a)) / |c - b|^2
/// with the global unit constant passed in; the stored t is clamped to
/// [0, 1] through the output slot itself, and the returned value is the
/// squared length of (b - a) + t * (c - b).
pub fn segment_closest_param(
    a: &[f32; 4],
    b: &[f32; 4],
    c: &[f32; 4],
    unit: f32,
    out_t: &mut f32,
) -> f32 {
    let d1 = sub4(b, a);
    let seg = sub4(c, b);
    let len_sq = dot3(&seg, &seg);
    let num = unit - dot3(&seg, &d1);
    let t = num / len_sq;
    *out_t = t;
    if t < 0.0 {
        *out_t = 0.0;
    } else if t > 1.0 {
        *out_t = 1.0;
    }
    let v = add4(&mul4(&[*out_t; 4], &seg), &d1);
    dot3(&v, &v)
}

/// Point in triangle test: the three edge cross products against the
/// triangle normal must all reach the tolerance.
pub fn point_in_triangle_test(
    p: &[f32; 4],
    a: &[f32; 4],
    b: &[f32; 4],
    c: &[f32; 4],
    tolerance: f32,
) -> bool {
    let ab = sub4(b, a);
    let ac = sub4(c, a);
    let n = cross3(&ab, &ac);
    let e0 = sub4(a, p);
    let e1 = sub4(b, p);
    if dot3(&cross3(&e0, &e1), &n) < tolerance {
        return false;
    }
    let e0 = sub4(b, p);
    let e1 = sub4(c, p);
    if dot3(&cross3(&e0, &e1), &n) < tolerance {
        return false;
    }
    let e0 = sub4(c, p);
    let e1 = sub4(a, p);
    if dot3(&cross3(&e0, &e1), &n) < tolerance {
        return false;
    }
    true
}

/// Triangle quality: sqrt(3) * 2 * |cross| over the sum of the three
/// squared edge lengths, or zero when the denominator does not exceed
/// the float epsilon.
pub fn triangle_quality(first: &[f32; 4], second: &[f32; 4], third: &[f32; 4]) -> f32 {
    let e_second_first = sub4(second, first);
    let e_third_first = sub4(third, first);
    let cr = cross3(&e_second_first, &e_third_first);
    let cross_length = dot3(&cr, &cr).sqrt();
    let num = (3.0f64.sqrt() as f32) * (cross_length * 2.0);
    let len_sq_third_first = dot3(&e_third_first, &e_third_first);
    let st = sub4(second, third);
    let len_sq_second_third = dot3(&st, &st);
    let fs = sub4(first, second);
    let len_sq_first_second = dot3(&fs, &fs);
    let denominator = (len_sq_first_second + len_sq_second_third) + (len_sq_third_first + 0.0);
    if denominator > f32::EPSILON {
        num / denominator
    } else {
        0.0
    }
}

/// The split vertex record written by the triangle split.
#[derive(Clone, Copy, Default)]
pub struct SplitVertex {
    pub hit_normal: [f32; 4],
    pub contact_position: [f32; 4],
}

/// Split a triangle vertex: a new vertex (pending block fields both -1)
/// receives the global up vector as its normal and the given point as its
/// position; the same triangle is looked up twice; the vertex is bound
/// into slot 0 of the original, slot 1 of the first lookup and slot 2 of
/// the second; the five edge bindings follow in the original order (the
/// first two are the safe form).
#[allow(clippy::too_many_arguments)]
pub fn triangle_split_vertex(
    triangle: usize,
    point: &[f32; 4],
    up_vector: [f32; 4],
    push_front: &mut dyn FnMut(i32, i32) -> usize,
    lookup_triangle: &mut dyn FnMut(usize) -> usize,
    set_vertex: &mut dyn FnMut(usize, i32, usize),
    bind_safe: &mut dyn FnMut(usize, i32, usize, i32),
    bind: &mut dyn FnMut(usize, i32, usize, i32),
    vertex_out: &mut SplitVertex,
) {
    let v = push_front(-1, -1);
    vertex_out.hit_normal = up_vector;
    vertex_out.contact_position = *point;
    let t1 = lookup_triangle(triangle);
    let t2 = lookup_triangle(triangle);
    set_vertex(triangle, 0, v);
    set_vertex(t1, 1, v);
    set_vertex(t2, 2, v);
    bind_safe(t1, 2, triangle, 2);
    bind_safe(t2, 0, triangle, 0);
    bind(triangle, 0, t2, 1);
    bind(t1, 0, t2, 2);
    bind(t1, 1, triangle, 2);
}

/// Mesh distance accumulation: for each node, and then for each
/// triangle's centroid (scaled by the global third constant), the point
/// projected along the direction by dot * global scale is measured
/// through the distance seam; the square root of each measurement adds to
/// the total, and each loop stops as soon as the total reaches the limit.
pub fn mesh_distance_accumulate(
    nodes: &[[f32; 4]],
    tris: &[([f32; 4], [f32; 4], [f32; 4])],
    dir: &[f32; 4],
    limit: f32,
    scale: f32,
    third: f32,
    distance: &mut dyn FnMut(&[f32; 4]) -> f32,
) -> f32 {
    let mut total = 0.0f32;
    for pos in nodes {
        let d = dot3(dir, pos) * scale;
        let p = add4(&mul4(&[d; 4], dir), pos);
        total += (distance(&p) as f64).sqrt() as f32;
        if total >= limit {
            break;
        }
    }
    for (pa, pb, pc) in tris {
        let c = add4(&add4(pa, pb), pc);
        let v = mul4(&c, &[third; 4]);
        let d = dot3(dir, &v) * scale;
        let p = add4(&mul4(&[d; 4], dir), &v);
        total += (distance(&p) as f64).sqrt() as f32;
        if total >= limit {
            break;
        }
    }
    total
}

/// Mesh object state written by the mesh constructor.
#[derive(Default)]
pub struct MeshObjectState {
    pub active06: u8,
    pub f08: i32,
    pub f0c: i32,
    pub f14: i32,
    pub f18: i32,
    pub f10: u32,
    pub f20: i32,
    pub f24: i32,
    pub f28: u32,
    pub f2c: i32,
    pub f30: i32,
    pub vtable: usize,
    pub fc0: i32,
    pub fc4: i32,
    pub fc8: u32,
    pub fcc: i32,
    pub fd0: i32,
    pub fd4: u32,
    pub fd8: i32,
    pub fdc: i32,
    pub fe0: u32,
    pub f104: f32,
    pub ptr38: usize,
    pub unk_e4: i32,
    pub f108: f32,
    pub f10c: f32,
}

/// Mesh object constructor: the field initialization order, the two array
/// capacity markers, the global initial double stored at f104, the table
/// pointer, and the derived f108 = sqrt(angle) * factorA * factorB * 2
/// follow the original exactly; the sub-object init runs after the vtable
/// is installed and the state reset runs last.
#[allow(clippy::too_many_arguments)]
pub fn mesh_object_ctor(
    s: &mut MeshObjectState,
    vtable: usize,
    table_ptr: usize,
    initial: f64,
    angle: f64,
    factor_a: f32,
    factor_b: f32,
    init_sub: &mut dyn FnMut(),
    reset_state: &mut dyn FnMut(),
) {
    s.active06 = 1;
    s.f08 = 0;
    s.f0c = 0;
    s.f14 = 0;
    s.f18 = 0;
    s.f10 = 0x8000_0000;
    s.f20 = 0;
    s.f24 = 0;
    s.f28 = 0x8000_0000;
    s.f2c = 0;
    s.f30 = 0;
    s.vtable = vtable;
    init_sub();
    s.fc0 = 0;
    s.fc4 = 0;
    s.fc8 = 0x8000_0000;
    s.fcc = 0;
    s.fd0 = 0;
    s.fd4 = 0x8000_0000;
    s.fd8 = 0;
    s.fdc = 0;
    s.fe0 = 0x8000_0000;
    s.f104 = initial as f32;
    s.ptr38 = table_ptr;
    s.unk_e4 = 0;
    s.f108 = (angle.sqrt() as f32) * factor_a * factor_b * 2.0;
    s.f10c = 0.0;
    reset_state();
}

/// Mesh support cast: the threshold is the larger-side choice between the
/// negated tolerance and the two globals; the support is queried with the
/// plane normal, then with the negated normal, and the cast runs only
/// when both dot checks pass their negated comparisons. Returns 0 on a
/// hit (marking the hit flag) and 1 otherwise.
#[allow(clippy::too_many_arguments)]
pub fn mesh_support_cast(
    plane_normal: &[f32; 4],
    tol: f32,
    flag: i32,
    global_a: f32,
    global_b: f32,
    unit: f32,
    sign_mask: [f32; 4],
    support: &mut dyn FnMut(&[f32; 4], &mut [f32; 4]),
    dot_a: &mut dyn FnMut(&[f32; 4], &[f32; 4]) -> f32,
    dot_b: &mut dyn FnMut(&[f32; 4], &[f32; 4]) -> f32,
    cast: &mut dyn FnMut(&[f32; 4], i32) -> f32,
    has_hit: &mut bool,
) -> f32 {
    let n = *plane_normal;
    let neg = xor4(&n, &sign_mask);
    let f = -tol;
    let threshold = if f < global_a { global_b } else { f };
    let mut out = [0.0f32; 4];
    support(&n, &mut out);
    if !(dot_a(&n, &out) < threshold) {
        support(&neg, &mut out);
        if !(dot_b(&n, &out) > unit - threshold) {
            let r = cast(plane_normal, flag);
            if r < tol {
                *has_hit = true;
                return 0.0;
            }
        }
    }
    1.0
}

/// Clear and free a sized mesh array: the count zeroes, a non-local array
/// is freed at masked count * 64, the flags become the local marker, and
/// the object itself is freed (size 12) when the flag byte's low bit is
/// set. Returns the object identity.
pub fn mesh_clear_and_free(
    data_slot: &mut usize,
    flags: &mut u32,
    count: &mut i32,
    self_id: usize,
    ac_flags: u8,
    free_sized: &mut dyn FnMut(usize, usize),
    free_self: &mut dyn FnMut(usize, usize),
) -> usize {
    let u_flags = *flags;
    *count = 0;
    if u_flags & 0x8000_0000 == 0 {
        free_sized(*data_slot, (u_flags & 0x3fff_ffff) as usize * 64);
    }
    *data_slot = 0;
    *flags = 0x8000_0000;
    if ac_flags & 1 != 0 {
        free_self(self_id, 12);
    }
    self_id
}

/// Clear and free mesh items: each item block is freed at size 0x288 in
/// order, the length is zeroed (twice, as written), and the item array is
/// freed at masked capacity * 4 unless local.
pub fn mesh_clear_and_free_items(
    items: &[usize],
    array_length: &mut i32,
    cap_bits: &mut u32,
    items_base: usize,
    free_block: &mut dyn FnMut(usize, usize),
    free_array: &mut dyn FnMut(usize, usize),
) {
    let mut i = 0i32;
    if i < *array_length {
        loop {
            free_block(items[i as usize], 0x288);
            i += 1;
            if i >= *array_length {
                break;
            }
        }
    }
    *array_length = 0;
    let cap = *cap_bits;
    *array_length = 0;
    if cap & 0x8000_0000 == 0 {
        free_array(items_base, (cap & 0x3fff_ffff) as usize * 4);
    }
    *cap_bits = 0x8000_0000;
}

/// One mesh list node (indices, -1 = null).
#[derive(Clone, Copy, Default)]
pub struct MeshNode {
    pub next: i32,
    pub previous: i32,
}

/// Mesh list head/count.
#[derive(Default)]
pub struct MeshListState {
    pub head: i32,
    pub count: i32,
}

/// Push a node onto the mesh list front: the manager's free-list head is
/// popped (its counter bumped first), the node is constructed in place
/// with the argument, and it is linked at the head with a null previous.
/// The manager resolution itself is folded into the free-list parameters.
pub fn mesh_push_front_node(
    list: &mut MeshListState,
    nodes: &mut [MeshNode],
    free_head: &mut i32,
    free_counter: &mut u32,
    construct: &mut dyn FnMut(i32, i32) -> i32,
    argument: i32,
) {
    let node = *free_head;
    let next = nodes[node as usize].next;
    *free_counter += 1;
    *free_head = next;
    let node = construct(node, argument);
    nodes[node as usize].previous = -1;
    nodes[node as usize].next = list.head;
    if list.head >= 0 {
        let h = list.head;
        nodes[h as usize].previous = node;
    }
    list.count += 1;
    list.head = node;
}

/// Build mesh roots: the grid zeroes, the old structure is cleared and
/// freed (0x10), each entry is freed (0x388), and when roots are requested
/// the four corners and two faces are created, their links cleared, and
/// the boundary edges bound (face 1 edge 2 to face 2 edge 0).
#[allow(clippy::too_many_arguments)]
pub fn mesh_build_roots(
    grid: &mut [i32; 256],
    field_24c: &mut Option<usize>,
    entries: &[usize],
    entry_count: &mut i32,
    do_first: &mut dyn FnMut(),
    clear_entry: &mut dyn FnMut(usize),
    free: &mut dyn FnMut(usize, usize),
    create_corner: &mut dyn FnMut(i32, i32, i32) -> usize,
    create_face: &mut dyn FnMut(usize, usize, usize) -> usize,
    clear_links: &mut dyn FnMut(usize),
    bind_boundary: &mut dyn FnMut(usize, i32, usize, i32),
    build_roots: bool,
) {
    do_first();
    for i in 0..256 {
        grid[i] = 0;
    }
    if let Some(p) = *field_24c {
        clear_entry(p);
        free(p, 0x10);
        *field_24c = None;
    }
    for i in 0..*entry_count {
        let p = entries[i as usize];
        free(p, 0x388);
    }
    *entry_count = 0;
    if build_roots {
        let v0 = create_corner(0, 0, 0);
        let v1 = create_corner(0, 0x7fff, 0);
        let v2 = create_corner(0x7fff, 0, 0);
        let v3 = create_corner(0x7fff, 0x7fff, 0);
        let t1 = create_face(v0, v2, v3);
        let t2 = create_face(v0, v3, v1);
        clear_links(t1);
        clear_links(t2);
        bind_boundary(t1, 2, t2, 0);
    }
}

/// Flip transform build: the scale factor is the global base minus twice
/// the flipped flag (in double); the transform starts from identity, the
/// rotation/scale entries use the sine and cosine of the angle difference
/// (computed in double as the original), the translation takes the source
/// point, then the sub-transform is set and the roots are rebuilt.
/// Returns the transform.
#[allow(clippy::too_many_arguments)]
pub fn flip_transform_build(
    from: [f32; 2],
    to: [f32; 2],
    angle_diff: f32,
    flipped: bool,
    global_base: f64,
    set_sub_transform: &mut dyn FnMut(&[[f32; 4]; 4], f32),
    build_roots: &mut dyn FnMut(),
) -> [[f32; 4]; 4] {
    let flipped_i = flipped as i32;
    let scale_factor = (global_base - flipped_i as f64 * 2.0) as f32;
    let sin = (angle_diff as f64).sin() as f32;
    let cos = (angle_diff as f64).cos() as f32;
    let kx = (to[0] - from[0]) / scale_factor;
    let ky = (to[1] - from[1]) / scale_factor;
    let mut t = [[0.0f32; 4]; 4];
    for i in 0..4 {
        t[i][i] = 1.0;
    }
    t[0][0] = kx * cos;
    t[0][1] = ky * sin;
    t[0][3] = from[0];
    t[1][0] = -sin * kx;
    t[1][1] = ky * cos;
    t[1][3] = from[1];
    set_sub_transform(&t, 0.0);
    build_roots();
    t
}

/// Transform from axis angle: a quaternion is built from the angle about
/// the z axis, the global identity transform (passed in) is rotated by
/// it, converted, and handed to the finish call with the outer arguments.
#[allow(clippy::too_many_arguments)]
pub fn transform_from_axis_angle(
    a: i32,
    angle: i32,
    b: i32,
    c: i32,
    identity: &[[f32; 4]; 4],
    quat_from_angle: &mut dyn FnMut(i32, &[f32; 4]) -> [f32; 4],
    set_from_quat: &mut dyn FnMut(&[f32; 4], &mut [[f32; 4]; 4]),
    convert: &mut dyn FnMut(&[[f32; 4]; 4]) -> [f32; 16],
    finish: &mut dyn FnMut(i32, &[f32; 16], i32, i32),
) {
    let axis = [0.0, 0.0, 1.0, 0.0];
    let q = quat_from_angle(angle, &axis);
    let mut t = *identity;
    set_from_quat(&q, &mut t);
    let u = convert(&t);
    finish(a, &u, b, c);
}

/// Bv-tree agent process: between the monitor brackets, the relative
/// matrix and the first shape's AABB are computed, the tree query yields
/// the hit keys, and each key passing the filter dispatches a call with a
/// modified body (the second body re-based on the child shape); an early
/// out breaks the loop.
#[allow(clippy::too_many_arguments)]
pub fn bv_tree_agent_process(
    body_a_shape: i32,
    body_a_matrix: i32,
    body_a_type: u32,
    body_b_shape: i32,
    body_b_matrix: i32,
    tolerance: f32,
    split_tag_a: usize,
    split_tag_b: usize,
    begin_monitor: &mut dyn FnMut(),
    split_monitor: &mut dyn FnMut(usize),
    relative_matrix: &mut dyn FnMut(i32, i32) -> i32,
    shape_aabb: &mut dyn FnMut(i32, i32, f32) -> [f32; 6],
    tree_query: &mut dyn FnMut(i32, &[f32; 6]) -> Vec<u32>,
    container: &mut dyn FnMut(i32) -> i32,
    filter_enabled: &mut dyn FnMut(i32, u32) -> bool,
    child_shape: &mut dyn FnMut(i32, u32) -> (i32, u32),
    dispatch: &mut dyn FnMut(u32, u32) -> i32,
    call_agent: &mut dyn FnMut(i32, i32, u32),
    early_out: &mut dyn FnMut() -> bool,
) {
    begin_monitor();
    let relative = relative_matrix(body_b_matrix, body_a_matrix);
    let bounds = shape_aabb(body_a_shape, relative, tolerance);
    let hits = tree_query(body_b_shape, &bounds);
    split_monitor(split_tag_a);
    let cont = container(body_b_shape);
    for key in &hits {
        if filter_enabled(cont, *key) {
            let (shape, shape_type) = child_shape(cont, *key);
            let call = dispatch(body_a_type, shape_type);
            call_agent(call, shape, *key);
            if early_out() {
                break;
            }
        }
    }
    split_monitor(split_tag_b);
}

/// Bv stream agent creation: with flags present, the classification
/// selects the 0x38 form (case 1) or the 0x40 form (cases 0 and 2), each
/// allocated 0x1f-aligned with its size word written and initialized with
/// the flag value; other classifications yield null; without flags the
/// 64-bit maker runs directly with a zero flag.
#[allow(clippy::too_many_arguments)]
pub fn bv_stream_agent_create(
    second: usize,
    first: usize,
    context: usize,
    flags: usize,
    classify: &mut dyn FnMut(usize, usize, usize) -> i32,
    alloc: &mut dyn FnMut(u32, u32) -> usize,
    set_size: &mut dyn FnMut(usize, u32),
    init56: &mut dyn FnMut(usize, usize, usize, usize, u32) -> usize,
    init64: &mut dyn FnMut(usize, usize, usize, usize, u32) -> usize,
    make64: &mut dyn FnMut(usize, usize, usize, u32) -> usize,
) -> usize {
    if flags != 0 {
        match classify(second, first, context) {
            1 => {
                let obj = alloc(0x38, 0x1f);
                set_size(obj, 0x38);
                return init56(obj, second, first, context, flags as u32);
            }
            0 | 2 => {
                let obj = alloc(0x40, 0x1f);
                set_size(obj, 0x40);
                return init64(obj, second, first, context, flags as u32);
            }
            _ => return 0,
        }
    }
    make64(first, second, context, 0)
}

/// Spawned box-box agent header fields.
#[derive(Clone, Copy, Default)]
pub struct SpawnedAgent {
    pub vtbl: usize,
    pub size: u16,
    pub flag06: u16,
    pub a4: usize,
}

/// Box-box agent creation: when the source value is below both bodies'
/// scaled limits (each body's base value times the global factor), a
/// 0x50 agent is allocated, its header written (size 0x50, flag 1, the
/// fourth argument, the vtable) and its sub-object initialized; otherwise
/// the call delegates.
#[allow(clippy::too_many_arguments)]
pub fn boxbox_agent_create(
    first: usize,
    second: usize,
    a3: usize,
    a4: usize,
    src_value: f32,
    first_base: f32,
    second_base: f32,
    limit_factor: f32,
    vtbl: usize,
    alloc: &mut dyn FnMut(u32, u32) -> usize,
    spawned_out: &mut SpawnedAgent,
    init_sub: &mut dyn FnMut(usize),
    delegate: &mut dyn FnMut(usize, usize, usize, usize) -> usize,
) -> usize {
    if src_value < first_base * limit_factor {
        if src_value < second_base * limit_factor {
            let p = alloc(0x50, 0x1f);
            spawned_out.size = 0x50;
            spawned_out.flag06 = 1;
            spawned_out.a4 = a4;
            spawned_out.vtbl = vtbl;
            init_sub(p);
            return p;
        }
    }
    delegate(first, second, a3, a4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_in_triangle_basic() {
        let a = [0.0, 0.0, 0.0, 0.0];
        let b = [1.0, 0.0, 0.0, 0.0];
        let c = [0.0, 1.0, 0.0, 0.0];
        let inside = [0.25, 0.25, 0.0, 0.0];
        let outside = [2.0, 2.0, 0.0, 0.0];
        assert!(point_in_triangle_test(&inside, &a, &b, &c, -1.0));
        assert!(!point_in_triangle_test(&outside, &a, &b, &c, 0.0));
    }

    #[test]
    fn segment_param_clamps() {
        let a = [0.0, 0.0, 0.0, 0.0];
        let b = [1.0, 0.0, 0.0, 0.0];
        let c = [3.0, 0.0, 0.0, 0.0];
        let mut t = 0.0;
        let r = segment_closest_param(&a, &b, &c, 1.0, &mut t);
        // t = (1 - dot((2,0,0), (1,0,0))) / 4 = -0.25, clamped to 0.
        assert_eq!(t, 0.0);
        assert!((r - 1.0).abs() < 1e-6);
    }

    #[test]
    fn triangle_quality_equilateral() {
        let a = [0.0, 0.0, 0.0, 0.0];
        let b = [1.0, 0.0, 0.0, 0.0];
        let c = [0.5, 3.0f32.sqrt() / 2.0, 0.0, 0.0];
        let q = triangle_quality(&a, &b, &c);
        assert!((q - 1.0).abs() < 1e-5, "q = {}", q);
    }
}
