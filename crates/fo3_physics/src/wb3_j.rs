//! WB3 physics bundle, part J: shape collection utilities, constraint
//! utils, chain connection, inertia tensor computation, collision record
//! processing, weapon casts, vehicle instance and wheel collide, and the
//! sin/cos kernel.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants arrive
//! as parameters. Message strings quoted from the original are its own
//! diagnostic text.

fn add4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

fn sub4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

fn mul4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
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

fn normalize3(v: &[f32; 4]) -> [f32; 4] {
    let inv = 1.0 / dot3(v, v).sqrt();
    [v[0] * inv, v[1] * inv, v[2] * inv, v[3]]
}

fn read_u32(mem: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(mem[off..off + 4].try_into().unwrap())
}

/// Collapse shape collect: type 10 pushes every list child; type 28
/// pushes the child at the first single field; types 12 and 13 push the
/// child at the second single field; all other types push nothing.
pub fn collapse_shape_collect(
    shape_type: i32,
    children: &[usize],
    single_a: usize,
    single_b: usize,
    out: &mut Vec<usize>,
) {
    match shape_type {
        10 => {
            for c in children {
                out.push(*c);
            }
        }
        28 => out.push(single_a),
        12 | 13 => out.push(single_b),
        _ => {}
    }
}

/// Constraint pivot points: kind 0 takes the vectors at the first pair
/// of offsets; kinds 1, 2 and 7 take the second pair; anything else
/// reports the unsupported-type message (the original writes it through
/// its message writer with file and line, folded into the seam) and
/// returns 1.
#[allow(clippy::too_many_arguments)]
pub fn constraint_pivot_points(
    kind: i32,
    m20: &[f32; 4],
    m30: &[f32; 4],
    m50: &[f32; 4],
    m90: &[f32; 4],
    out_a: &mut [f32; 4],
    out_b: &mut [f32; 4],
    report: &mut dyn FnMut(&str),
) -> i32 {
    match kind {
        0 => {
            *out_a = *m20;
            *out_b = *m30;
            0
        }
        1 | 2 | 7 => {
            *out_a = *m50;
            *out_b = *m90;
            0
        }
        _ => {
            report("Unsupported type of constraint in prepareSystemForRagdoll()");
            1
        }
    }
}

/// Constraint motor values: type 2 yields its stored field and zeros;
/// type 7 yields the three motor getters in order; the default zeroes
/// all three (in D, B, A store order, as written), reports the message
/// and returns 1.
pub fn constraint_motor_values(
    kind: i32,
    b0_value: i32,
    motor_a: &mut dyn FnMut() -> i32,
    motor_b: &mut dyn FnMut() -> i32,
    motor_d: &mut dyn FnMut() -> i32,
    values: &mut [i32; 3],
    report: &mut dyn FnMut(&str),
) -> i32 {
    match kind {
        2 => {
            values[0] = b0_value;
            values[1] = 0;
            values[2] = 0;
            0
        }
        7 => {
            values[0] = motor_a();
            values[1] = motor_b();
            values[2] = motor_d();
            0
        }
        _ => {
            values[2] = 0;
            values[1] = 0;
            values[0] = 0;
            report("This type of constraint does not have motors");
            1
        }
    }
}

/// Chain connection: the limit pair is fetched first (failure returns
/// 1). An empty list gains the first key. Then, by which endpoint the
/// list's last element matches, the pair is applied in matching or
/// swapped order and the other key appended; by which endpoint the
/// FIRST element matches, the pair is inserted at the head (swapped for
/// the first key) with the other key inserted at the front (and its
/// object notified) or prepended through the list object. No match
/// returns 1.
#[allow(clippy::too_many_arguments)]
pub fn chain_connect(
    key14: usize,
    key18: usize,
    list: &mut Vec<usize>,
    get_pair: &mut dyn FnMut() -> Option<([f32; 4], [f32; 4])>,
    append: &mut dyn FnMut(&mut Vec<usize>, usize),
    apply_pair: &mut dyn FnMut(&[f32; 4], &[f32; 4]),
    insert_pair: &mut dyn FnMut(&[f32; 4], &[f32; 4]),
    insert_front: &mut dyn FnMut(&mut Vec<usize>, usize),
    prepend: &mut dyn FnMut(&mut Vec<usize>, usize),
    notify_obj: &mut dyn FnMut(usize),
) -> i32 {
    let (lo, hi) = match get_pair() {
        Some(p) => p,
        None => return 1,
    };
    if list.is_empty() {
        append(list, key14);
    }
    let last = list[list.len() - 1];
    if last == key14 {
        apply_pair(&lo, &hi);
        append(list, key18);
        return 0;
    }
    if last == key18 {
        apply_pair(&hi, &lo);
        append(list, key14);
        return 0;
    }
    if list[0] == key14 {
        insert_pair(&hi, &lo);
        insert_front(list, key18);
        notify_obj(key18);
        return 0;
    }
    if list[0] == key18 {
        insert_pair(&lo, &hi);
        prepend(list, key14);
        return 0;
    }
    1
}

/// Apply relative orientation: each entity's sub-object is resolved
/// through its +0x10 header — when the byte at +0x18 is 1, the signed
/// byte at +0x10 offsets the base, otherwise the pointer is null (the
/// original would dereference the null-based address; the port passes
/// an empty window on that path). Both points at +0xf0 are transformed
/// by the matrix; the relative orientation is built from the +0x160
/// fields (second entity first); the callee receives the points, the
/// relative data and the three arguments; the second entity is
/// referenced at the end.
#[allow(clippy::too_many_arguments)]
pub fn apply_relative_orientation(
    entity_a: &[u8],
    entity_b: &[u8],
    matrix: &[f32; 4],
    a4: i32,
    a5: i32,
    a6: i32,
    transform_point: &mut dyn FnMut(&[u8], &[f32; 4]) -> [f32; 4],
    relative: &mut dyn FnMut(&[u8], &[u8]) -> usize,
    call: &mut dyn FnMut(&[f32; 4], &[f32; 4], usize, i32, i32, i32),
    add_ref: &mut dyn FnMut(),
) {
    let resolve = |e: &[u8]| -> Option<usize> {
        if e[0x10 + 0x18] == 1 {
            Some((0x10 + e[0x10] as i8 as i32) as usize)
        } else {
            None
        }
    };
    fn window<'a>(e: &'a [u8], base: Option<usize>, off: usize) -> &'a [u8] {
        match base {
            Some(b) => &e[b + off..b + off + 16],
            None => &e[0..0],
        }
    }
    let e1 = resolve(entity_a);
    let e2 = resolve(entity_b);
    let first = transform_point(window(entity_a, e1, 0xf0), matrix);
    let second = transform_point(window(entity_b, e2, 0xf0), matrix);
    let rel = relative(window(entity_b, e2, 0x160), window(entity_a, e1, 0x160));
    call(&first, &second, rel, a4, a5, a6);
    add_ref();
}

/// Mass properties block.
#[derive(Default)]
pub struct MassProperties {
    pub inertia: [f32; 12],
    pub center: [f32; 4],
    pub buffer_size: f32,
    pub viscosity: f32,
}

/// Box mass properties: a non-positive mass returns 1. The inertia
/// tensor (twelve floats) is zeroed, its diagonal set to 1 and then to
/// the box terms with k = mass / 3 — (y^2 + z^2) k, (x^2 + z^2) k,
/// (x^2 + y^2) k at indices 0, 5, 10; the center zeroes; the buffer
/// size is x * y * z times the volume factor (the factor call's result,
/// passed in); the viscosity field takes the mass.
pub fn box_mass_properties(
    half_extents: &[f32; 4],
    mass: f32,
    volume_factor: f32,
    result: &mut MassProperties,
) -> i32 {
    if mass <= 0.0 {
        return 1;
    }
    let (x, y, z) = (half_extents[0], half_extents[1], half_extents[2]);
    let k = mass * (1.0 / 3.0);
    for v in result.inertia.iter_mut() {
        *v = 0.0;
    }
    result.inertia[0] = 1.0;
    result.inertia[5] = 1.0;
    result.inertia[10] = 1.0;
    result.inertia[0] = (y * y + z * z) * k;
    result.inertia[5] = (x * x + z * z) * k;
    result.inertia[10] = (x * x + y * y) * k;
    result.center = [0.0; 4];
    result.buffer_size = x * y * z * volume_factor;
    result.viscosity = mass;
    0
}

/// Inertia shift: the parallel-axis correction with the origin fields
/// in their stored order (first, second, third) — the diagonal entries
/// lose scale times the other two squared fields; the off-diagonals gain
/// the pairwise products, each computed once and stored to both
/// symmetric slots in the original's order.
pub fn inertia_shift(origin: &[f32; 3], scale: f32, matrix: &mut [f32; 12]) {
    let (u0, u4, u8) = (origin[0], origin[1], origin[2]);
    matrix[0] -= scale * (u8 * u8 + u4 * u4);
    matrix[5] -= scale * (u0 * u0 + u8 * u8);
    matrix[10] -= scale * (u0 * u0 + u4 * u4);
    let v = u0 * scale * u4 + matrix[1];
    matrix[1] = v;
    matrix[4] = v;
    let v = scale * u4 * u8 + matrix[6];
    matrix[6] = v;
    matrix[9] = v;
    let v = scale * u8 * u0 + matrix[8];
    matrix[8] = v;
    matrix[2] = v;
}

/// Moment fields for the inertia computation.
#[derive(Clone, Copy, Default)]
pub struct MomentFields {
    pub m64: f32,
    pub m68: f32,
    pub m6c: f32,
    pub m70: f32,
    pub m74: f32,
    pub m78: f32,
    pub m7c: f32,
    pub m80: f32,
    pub m84: f32,
    pub m88: f32,
}

/// Inertia from moments: the center is the three moment ratios; the
/// diagonal starts at scale times the moment sums; the off-diagonals
/// start at the negated scaled moments; then the parallel-axis
/// correction applies with a1 — each line transcribed with its own
/// written operand order.
pub fn inertia_from_moments(
    f: &MomentFields,
    a1: f32,
    scale: f32,
    p: &mut [f32; 3],
    matrix: &mut [f32; 12],
) {
    p[0] = f.m68 / f.m64;
    p[1] = f.m6c / f.m64;
    p[2] = f.m70 / f.m64;
    matrix[0] = scale * (f.m7c + f.m78);
    matrix[5] = scale * (f.m7c + f.m74);
    matrix[10] = scale * (f.m78 + f.m74);
    let r = -scale * f.m80;
    matrix[1] = r;
    matrix[4] = r;
    let r = -scale * f.m84;
    matrix[6] = r;
    matrix[9] = r;
    let r = -scale * f.m88;
    matrix[8] = r;
    matrix[2] = r;
    matrix[0] = matrix[0] - a1 * (p[1] * p[1] + p[2] * p[2]);
    matrix[5] = matrix[5] - (p[2] * p[2] + p[0] * p[0]) * a1;
    matrix[10] = matrix[10] - (p[0] * p[0] + p[1] * p[1]) * a1;
    let t = (a1 * p[0]) * p[1] + matrix[1];
    matrix[1] = t;
    matrix[4] = t;
    let t = (a1 * p[1]) * p[2] + matrix[6];
    matrix[6] = t;
    matrix[9] = t;
    let t = (a1 * p[2]) * p[0] + matrix[8];
    matrix[8] = t;
    matrix[2] = t;
}

/// One capsule piece's properties.
#[derive(Default)]
pub struct CapsulePiece {
    pub m00: f32,
    pub m04: f32,
    pub matrix: [f32; 12],
}

/// Capsule output block.
#[derive(Default)]
pub struct CapsuleOut {
    pub m00: f32,
    pub m04: f32,
    pub center: [f32; 4],
    pub matrix: [f32; 12],
}

/// Inertia capsule segment: non-positive span, start not above t, or
/// non-positive t each return 1. The two sub-pieces are built at start
/// and at d = start - t with the cubed terms (double-precision factor
/// times the cube, cast to float); the output center zeroes, the matrix
/// is the first piece's minus the second's, and both scalar fields are
/// the differences; the output is scaled by span / (a - b).
pub fn inertia_capsule(
    start: f32,
    span: f32,
    t: f32,
    cube_factor: f64,
    build: &mut dyn FnMut(f32, f32) -> CapsulePiece,
    scale_out: &mut dyn FnMut(&mut CapsuleOut, f32),
    out: &mut CapsuleOut,
) -> i32 {
    if span <= 0.0 {
        return 1;
    }
    if start <= t {
        return 1;
    }
    if t <= 0.0 {
        return 1;
    }
    let d = start - t;
    let a = (cube_factor * (start as f64) * (start as f64) * (start as f64)) as f32;
    let b = (cube_factor * (d as f64) * (d as f64) * (d as f64)) as f32;
    let px = build(start, a);
    let py = build(d, b);
    out.center = [0.0; 4];
    out.matrix = px.matrix;
    for k in 0..12 {
        out.matrix[k] -= py.matrix[k];
    }
    out.m04 = px.m04 - py.m04;
    out.m00 = px.m00 - py.m00;
    scale_out(out, span / (a - b));
    0
}

/// Load vector array: the count is read from the stream; a non-local
/// buffer is freed at capacity * 16; the capacity flags become (old &
/// 0xc0000000) | 0x80000000; the array is sized to the count; each item
/// is read (16 bytes) and, when the owner's byte order flag is not 1,
/// its four floats are byte-swapped. Returns count * 16.
#[allow(clippy::too_many_arguments)]
pub fn load_vector_array(
    cap_flags: &mut u32,
    data: &mut Vec<[f32; 4]>,
    swap_needed: bool,
    load_count: &mut dyn FnMut() -> u32,
    free_old: &mut dyn FnMut(usize),
    set_size: &mut dyn FnMut(&mut Vec<[f32; 4]>, i32),
    read_item: &mut dyn FnMut(usize) -> [f32; 4],
    swap4: &mut dyn FnMut(&mut f32),
) -> u32 {
    let count = load_count();
    if *cap_flags & 0x8000_0000 == 0 {
        let capacity = *cap_flags & 0x3fff_ffff;
        free_old(capacity as usize * 16);
    }
    *cap_flags = (*cap_flags & 0xc000_0000) | 0x8000_0000;
    data.clear();
    set_size(data, count as i32);
    let bytes = count * 16;
    for i in 0..count {
        let mut item = read_item(i as usize);
        if swap_needed {
            for k in 0..4 {
                swap4(&mut item[k]);
            }
        }
        data[i as usize] = item;
    }
    bytes
}

/// Hollow box output.
#[derive(Default)]
pub struct HollowOut {
    pub center: [f32; 4],
    pub inertia: [f32; 12],
    pub mass: f32,
    pub volume: f32,
}

/// Hollow box properties: the mass must be positive, every extent must
/// exceed the thickness, and the thickness must be positive (the
/// original's negated comparisons, transcribed). The inner extents are
/// the outer minus the thickness; both volumes use the double-precision
/// constant product; the box properties are computed for both and
/// subtracted (inertia, mass, volume), the center zeroes, and the
/// output is scaled by mass / (outer - inner volume).
#[allow(clippy::too_many_arguments)]
pub fn hollow_box_properties(
    src: &[f32; 3],
    mass: f32,
    thickness: f32,
    volume_const: f64,
    box_props: &mut dyn FnMut(&[f32; 4], f32) -> (f32, f32, [f32; 12]),
    scale_out: &mut dyn FnMut(&mut HollowOut, f32),
    out: &mut HollowOut,
) -> i32 {
    if !(mass <= 0.0)
        && src[0] > thickness
        && src[1] > thickness
        && src[2] > thickness
        && !(thickness <= 0.0)
    {
        let inner = [src[0] - thickness, src[1] - thickness, src[2] - thickness];
        let outer_volume = (src[0] as f64 * volume_const * src[1] as f64 * src[2] as f64) as f32;
        let inner_volume =
            (inner[0] as f64 * volume_const * inner[1] as f64 * inner[2] as f64) as f32;
        let (o_mass, o_vol, o_inertia) = box_props(&[src[0], src[1], src[2], 0.0], outer_volume);
        let (i_mass, i_vol, i_inertia) = box_props(&[inner[0], inner[1], inner[2], 0.0], inner_volume);
        out.center = [0.0; 4];
        out.inertia = o_inertia;
        for k in 0..12 {
            out.inertia[k] -= i_inertia[k];
        }
        out.mass = o_mass - i_mass;
        out.volume = o_vol - i_vol;
        scale_out(out, mass / (outer_volume - inner_volume));
        return 0;
    }
    1
}

/// Collision record processing: the output starts null. Record kind 6
/// returns 1; kinds 4/5 take the data at offset 48 or 32 (by the offset
/// flag), kinds 2/3 at 32 or 16; kinds 0/1 set the size to 16 and
/// return 0; other kinds return 0. The entry key for the record index
/// classifies: types 1-4 just report the record size; type 5 reports
/// the size, returns 0 when the data byte at +11 has bit 32 set, and
/// otherwise builds the output and processes it; types 6-8 report the
/// size, output the data pointer (modeled as its offset) and process;
/// any other type returns 1.
#[allow(clippy::too_many_arguments)]
pub fn collision_record_process(
    record_kind: u8,
    record_index: u8,
    record_size: i32,
    offset_flag: bool,
    entries: &[usize],
    data: &[u8],
    size: &mut i32,
    out_type: &mut i32,
    output: &mut usize,
    classify: &mut dyn FnMut(usize) -> i32,
    build_output: &mut dyn FnMut() -> usize,
    process: &mut dyn FnMut(usize) -> i32,
) -> i32 {
    *output = 0;
    let data_off: usize = match record_kind {
        6 => return 1,
        4 | 5 => {
            if offset_flag {
                48
            } else {
                32
            }
        }
        2 | 3 => {
            if offset_flag {
                32
            } else {
                16
            }
        }
        0 | 1 => {
            *size = 16;
            return 0;
        }
        _ => return 0,
    };
    let key = entries[record_index as usize];
    let t = classify(key);
    *out_type = t;
    match t {
        1 | 2 | 3 | 4 => {
            *size = record_size;
            0
        }
        5 => {
            *size = record_size;
            if data[data_off + 11] & 32 != 0 {
                return 0;
            }
            let o = build_output();
            *output = o;
            process(o)
        }
        6 | 7 | 8 => {
            *size = record_size;
            *output = data_off;
            process(data_off)
        }
        _ => 1,
    }
}

/// Linear cast result.
#[derive(Default)]
pub struct CastResult {
    pub contact_position: [f32; 4],
    pub hit_normal: [f32; 4],
    pub rigid_body: usize,
    pub shape_key: u32,
}

/// First person cast: a sphere of the radius at the from point (identity
/// rotation) is cast to the target with the global penetration constant
/// for both limits (all folded into the seam, including the sphere's
/// release). On a hit the result takes the contact position, the
/// separating normal, the owner when the hit collidable's type is 1
/// (else null), and the shape key, returning success. On a miss the
/// body is null, the position is the target, the normal is the global
/// zero vector (passed in) and the key is 0xffffffff, returning failure.
pub fn first_person_cast(
    from: &[f32; 4],
    to: &[f32; 4],
    zero_vec: &[f32; 4],
    cast: &mut dyn FnMut(&[f32; 4], &[f32; 4]) -> Option<([f32; 4], [f32; 4], i32, usize, u32)>,
    result: &mut CastResult,
) -> bool {
    match cast(from, to) {
        Some((pos, normal, hit_type, owner, key)) => {
            result.contact_position = pos;
            result.hit_normal = normal;
            result.rigid_body = if hit_type == 1 { owner } else { 0 };
            result.shape_key = key;
            true
        }
        None => {
            result.rigid_body = 0;
            result.contact_position = *to;
            result.hit_normal = *zero_vec;
            result.shape_key = 0xffff_ffff;
            false
        }
    }
}

/// Gravity gun update: the first action runs the first behavior and
/// notifies every listener with (the target vector, null); the second
/// action, below the picked-body cap, runs the second behavior and
/// notifies with (gun translation, target vector), and at the cap runs
/// the third behavior and notifies with (target vector, null). The tick
/// always runs last.
#[allow(clippy::too_many_arguments)]
pub fn gravity_gun_update(
    dt: f32,
    b1: bool,
    b2: bool,
    picked_count: i32,
    max_picked: i32,
    a3_vec: &[f32; 4],
    gun_translation: &[f32; 4],
    listeners: &[usize],
    action_a: &mut dyn FnMut(),
    action_b: &mut dyn FnMut(),
    action_c: &mut dyn FnMut(),
    gun_action: &mut dyn FnMut(usize, &[f32; 4], Option<&[f32; 4]>),
    tick: &mut dyn FnMut(f32),
) {
    if b1 {
        action_a();
        let v1 = *a3_vec;
        for l in listeners {
            gun_action(*l, &v1, None);
        }
    } else if b2 {
        if picked_count != max_picked {
            action_b();
            let v2 = *gun_translation;
            let v1 = *a3_vec;
            for l in listeners {
                gun_action(*l, &v2, Some(&v1));
            }
        } else {
            action_c();
            let v2 = *a3_vec;
            for l in listeners {
                gun_action(*l, &v2, None);
            }
        }
    }
    tick(dt);
}

/// Apply turn rate: above the minimum speed, the velocity direction's
/// cross with the body's first column, when longer than 1e-5, gives the
/// rotation — angle = cross length * turn rate * -5.0 about the
/// normalized cross axis — applied as the product with the current
/// rotation (the rotation construction and geometry update fold into
/// the seam).
pub fn apply_turn_rate(
    velocity: &[f32; 4],
    min_speed: f32,
    turn_rate: f32,
    col0: &[f32; 4],
    apply_rotation: &mut dyn FnMut(&[f32; 4], f32),
) {
    if dot3(velocity, velocity).sqrt() > min_speed {
        let dir = normalize3(velocity);
        let cross = cross3(&dir, col0);
        let len = dot3(&cross, &cross).sqrt();
        if len > 1e-5 {
            let angle = len * turn_rate * -5.0;
            let axis = normalize3(&cross);
            apply_rotation(&axis, angle);
        }
    }
}

/// Transmission fields.
#[derive(Clone, Copy, Default)]
pub struct Transmission {
    pub gear_count: i8,
    pub gear_capacity: i8,
    pub gear2: i8,
    pub gear3: i8,
    pub extra: f32,
}

/// Vehicle transmission update: the working transmission takes the gear
/// count from the data block (at its +0x20 byte) and the capacity, two
/// gear bytes and the float from the instance; the target processes it;
/// the four instance fields are written back (the gear count is not).
pub fn vehicle_transmission_update(
    dt: f32,
    data_gear_count: i8,
    self_fields: &mut Transmission,
    target_call: &mut dyn FnMut(f32, &mut Transmission),
) {
    let mut s = Transmission {
        gear_count: data_gear_count,
        gear_capacity: self_fields.gear_capacity,
        gear2: self_fields.gear2,
        gear3: self_fields.gear3,
        extra: self_fields.extra,
    };
    target_call(dt, &mut s);
    self_fields.gear_capacity = s.gear_capacity;
    self_fields.gear2 = s.gear2;
    self_fields.gear3 = s.gear3;
    self_fields.extra = s.extra;
}

/// Vehicle wheel forces: for each wheel, the suspension force is
/// computed; a contact body replaces the axle's maximum-mass body when
/// there is none or its inverse mass w is smaller (note the comparison
/// selects the LIGHTER body, as written); the total force computation
/// follows with the chassis linear velocity.
#[allow(clippy::too_many_arguments)]
pub fn vehicle_wheel_forces(
    dt: f32,
    linear_velocity: f32,
    wheel_axles: &[i32],
    contact_bodies: &[usize],
    max_per_axle: &mut [usize; 2],
    suspension: &mut [f32],
    total: &[f32],
    inv_mass_of: &mut dyn FnMut(usize) -> f32,
    calc_suspension: &mut dyn FnMut(f32, i32, &mut f32),
    calc_total: &mut dyn FnMut(i32, f32, f32, f32, i32),
) {
    for i in 0..wheel_axles.len() {
        let axle = wheel_axles[i];
        calc_suspension(dt, i as i32, &mut suspension[i]);
        let contact = contact_bodies[i];
        if contact != 0 {
            let cur = max_per_axle[axle as usize];
            if cur == 0 || inv_mass_of(contact) < inv_mass_of(cur) {
                max_per_axle[axle as usize] = contact;
            }
        }
        calc_total(i as i32, total[i], suspension[i], linear_velocity, axle);
    }
}

/// Vehicle update steering: the steering output is seeded from the
/// current main angle and a copy of the wheel angles, the steering
/// calculation runs, and both are copied back.
pub fn vehicle_update_steering(
    dt: f32,
    main_angle: &mut f32,
    wheel_angles: &mut [f32],
    calc: &mut dyn FnMut(f32, f32, &mut [f32]) -> f32,
) {
    let mut out_angles: Vec<f32> = wheel_angles.to_vec();
    let out_main = calc(dt, *main_angle, &mut out_angles);
    *main_angle = out_main;
    wheel_angles.copy_from_slice(&out_angles);
}

/// Vehicle step: after the pre-step, the stack top advances by
/// ((wheel count * 3 << 5) + 127) & !127; the wheel collide and the
/// post step run against the original top; the top is restored; the
/// scratch free is unreachable as written because the capacity flags
/// always carry the local bit (transcribed for fidelity).
pub fn vehicle_step(
    wheel_count: i32,
    dt: f32,
    stack_top: &mut usize,
    pre: &mut dyn FnMut(),
    collide: &mut dyn FnMut(f32, usize),
    post: &mut dyn FnMut(f32, usize),
    free: &mut dyn FnMut(usize, i32),
) {
    pre();
    let original_top = *stack_top;
    let bytes = ((wheel_count * 3 << 5) + 127) & !127;
    *stack_top = original_top + bytes as usize;
    let capacity_and_flags = wheel_count | i32::MIN;
    collide(dt, original_top);
    post(dt, original_top);
    *stack_top = original_top;
    if capacity_and_flags & i32::MIN == 0 {
        free(original_top, (capacity_and_flags & 0x3fff_ffff) * 3 << 5);
    }
}

/// Clone fields produced by the vehicle source clone.
pub struct CloneFields {
    pub m08: i32,
    pub m0c: i32,
    pub shape: usize,
    pub agent: usize,
    pub agent_state: i32,
    pub cloned9c: usize,
}

/// Vehicle source clone: the clone is created from the shape and
/// initialized; its two scalar fields zero; the collision shape is
/// installed; the agent is created from the factory and its state set
/// to 1; the clonable field is cloned; the nine reference fields are
/// referenced in order, and the tenth when present.
#[allow(clippy::too_many_arguments)]
pub fn vehicle_source_clone(
    shape: usize,
    flags: i32,
    field9c: usize,
    field40: usize,
    create: &mut dyn FnMut(usize) -> usize,
    init_clone: &mut dyn FnMut(usize),
    create_agent: &mut dyn FnMut(usize, i32) -> usize,
    clone_field: &mut dyn FnMut(usize) -> usize,
    add_ref: &mut dyn FnMut(i32),
) -> CloneFields {
    let clone = create(shape);
    init_clone(clone);
    let agent = create_agent(shape, flags);
    let cloned = clone_field(field9c);
    for idx in 0..9 {
        add_ref(idx);
    }
    if field40 != 0 {
        add_ref(9);
    }
    CloneFields {
        m08: 0,
        m0c: 0,
        shape,
        agent,
        agent_state: 1,
        cloned9c: cloned,
    }
}

/// A real array header.
#[derive(Default)]
pub struct RealArray {
    pub count: i32,
    pub cap_state: i32,
    pub data: usize,
}

/// Vehicle arrays destroy: the second array is emptied first — its
/// count zeroes, a non-local buffer is freed at the masked capacity
/// (element count, as written), the data nulls and the capacity state
/// becomes 0x80000000; then the first array follows identically except
/// its free size is the masked capacity times four.
pub fn vehicle_arrays_destroy(
    second: &mut RealArray,
    first: &mut RealArray,
    free: &mut dyn FnMut(usize, i32),
) {
    let c = second.cap_state;
    second.count = 0;
    if c & i32::MIN == 0 {
        free(second.data, c & 0x3fff_ffff);
    }
    second.data = 0;
    second.cap_state = i32::MIN;
    let c = first.cap_state;
    first.count = 0;
    if c & i32::MIN == 0 {
        free(first.data, (c & 0x3fff_ffff) * 4);
    }
    first.data = 0;
    first.cap_state = i32::MIN;
}

/// Vehicle data block: every field of the original record, with the
/// array and flag blocks held as value vectors.
#[derive(Clone, Default)]
pub struct VehicleData {
    pub mem_size_flags: u16,
    pub ref_count: i16,
    pub i08: i32,
    pub i0c: i32,
    pub i10: i32,
    pub name: usize,
    pub i18: i32,
    pub i1c: i32,
    pub i20: i32,
    pub i24: i32,
    pub i28: i32,
    pub i2c: i32,
    pub i30: i32,
    pub i34: i32,
    pub i38: i32,
    pub i3c: i32,
    pub i40: i32,
    pub i44: i32,
    pub wheels: Vec<i32>,
    pub block54: Vec<i32>,
    pub i9c: i32,
    pub flags: Vec<u8>,
    pub f_ac: f32,
    pub b_b0: bool,
    pub f_b4: f32,
    pub f_b8: f32,
    pub f_bc: f32,
    pub values: Vec<f32>,
    pub b_cc: bool,
    pub b_cd: bool,
    pub b_ce: bool,
    pub f_d0: f32,
}

/// Vehicle data assignment: every field copies from the other record in
/// the original's field order (a plain whole-record copy, which the
/// clone reproduces exactly).
pub fn vehicle_data_assign(dest: &mut VehicleData, other: &VehicleData) {
    *dest = other.clone();
}

/// Wheel collide dispatch: the wheel pointer table base is read from
/// the object; the wheel sits at (index + index * 2) << 5 bytes into
/// the table; the function at its vtable + 0x28 is called on the wheel;
/// the unsigned value at the wheel + 0xd4 returns. All pointer reads are
/// 32-bit, as in the original.
pub fn wheel_collide_dispatch(mem: &[u8], this: usize, wheel_index: u8, call: &mut dyn FnMut(u32, u32)) -> u32 {
    let table = read_u32(mem, this + 0x10) as usize;
    let offset = ((wheel_index as usize + wheel_index as usize * 2) << 5) as usize;
    let wheel = read_u32(mem, table + offset) as usize;
    let vtbl = read_u32(mem, wheel) as usize;
    let func = read_u32(mem, vtbl + 0x28);
    call(func, wheel as u32);
    read_u32(mem, wheel + 0xd4)
}

/// Wheel collide output block.
#[derive(Default)]
pub struct WheelCdInfo {
    pub contact_shape_keys: u32,
    pub contact_friction: f32,
    pub value_4c: f32,
    pub contact_position: [f32; 4],
    pub separating_normal: [f32; 4],
    pub suspension_length: f32,
    pub value_50: f32,
}

/// Raycast wheel collide (default output): the contact shape keys zero;
/// the contact friction takes the wheel's rest length; the +0x4c value
/// zeroes; the contact position is the wheel's contact point velocity;
/// the separating normal is the negated hard point (all four lanes
/// negated, then the w lane overwritten with the rest length); the
/// suspension length zeroes and the +0x50 value is 1.
pub fn raycast_wheel_collide(
    rest_length: f32,
    contact_point_velocity: &[f32; 4],
    hard_point_ws: &[f32; 4],
    out: &mut WheelCdInfo,
) {
    out.contact_shape_keys = 0;
    out.contact_friction = rest_length;
    out.value_4c = 0.0;
    out.contact_position = *contact_point_velocity;
    out.separating_normal = [
        -hard_point_ws[0],
        -hard_point_ws[1],
        -hard_point_ws[2],
        -hard_point_ws[3],
    ];
    out.suspension_length = 0.0;
    out.value_50 = 1.0;
    out.separating_normal[3] = rest_length;
}

/// Linear cast input block.
pub struct CastInput {
    pub max_pen: f32,
    pub max_pen_fixed: f32,
    pub to: [f32; 4],
    pub unk24: f32,
    pub unk4c: f32,
    pub flag50: i32,
}

/// Linear cast wheel: the result object is set up from the wheel state
/// with the wheel count as its filter data (folded into the seam); the
/// input's penetration fields are first set from the global constant
/// and then overwritten by the collide's own limits, the bounds fields
/// take the global bound constant, the target is the contact position
/// and the flag clears; the shape cast runs; a nonzero flag reports
/// through the context and sets the hit byte to 1, otherwise 0.
#[allow(clippy::too_many_arguments)]
pub fn linear_cast_wheel(
    contact_position: &[f32; 4],
    global_pen: f32,
    global_bound: f32,
    self_pen: f32,
    self_pen_fixed: f32,
    cast: &mut dyn FnMut(&CastInput) -> i32,
    report_hit: &mut dyn FnMut(),
    hit_out: &mut u8,
) {
    let mut input = CastInput {
        max_pen: global_pen,
        max_pen_fixed: global_pen,
        to: *contact_position,
        unk24: global_bound,
        unk4c: global_bound,
        flag50: 0,
    };
    input.max_pen = self_pen;
    input.max_pen_fixed = self_pen_fixed;
    let flag = cast(&input);
    if flag != 0 {
        report_hit();
        *hit_out = 1;
    } else {
        *hit_out = 0;
    }
}

/// Wheel phantom collect: each wheel's phantom is appended to the
/// output, growing it (through the seam) whenever the count reaches the
/// masked capacity.
pub fn wheel_phantom_collect(
    phantoms: &[usize],
    out: &mut Vec<usize>,
    capacity_state: i32,
    resize: &mut dyn FnMut(),
) {
    for p in phantoms {
        if out.len() as i32 == (capacity_state & 0x3fff_ffff) {
            resize();
        }
        out.push(*p);
    }
}

/// Initialize wheel collisions: when the state array is empty it is
/// sized to the wheel count and each wheel's collision shape is created
/// from its friction and sphere radius; the chassis collidable is
/// installed in the reject listener; then every wheel is set up, its
/// AABB computed, a phantom created over it and given the reject
/// listener.
#[allow(clippy::too_many_arguments)]
pub fn initialize_wheel_collisions(
    wheel_count: i32,
    current_size: i32,
    chassis_collidable: usize,
    shapes: &mut Vec<usize>,
    phantoms: &mut Vec<usize>,
    create_shape: &mut dyn FnMut(i32) -> usize,
    setup_wheel: &mut dyn FnMut(i32),
    wheel_aabb: &mut dyn FnMut(i32) -> ([f32; 4], [f32; 4]),
    create_phantom: &mut dyn FnMut(&([f32; 4], [f32; 4])) -> usize,
    add_listener: &mut dyn FnMut(usize),
    set_chassis: &mut dyn FnMut(usize),
) {
    if current_size == 0 {
        for i in 0..wheel_count {
            shapes.push(create_shape(i));
        }
    }
    set_chassis(chassis_collidable);
    for i in 0..wheel_count {
        setup_wheel(i);
        let aabb = wheel_aabb(i);
        let phantom = create_phantom(&aabb);
        phantoms.push(phantom);
        add_listener(phantom);
    }
}

/// Clone with chassis: the new collide copies each wheel's shape
/// (referenced), installs the supplied phantom (referenced), points the
/// phantom at the source's reject listener and then at the new one's,
/// and sets the new listener's chassis collidable — inside the loop, as
/// written; the wheel count and both penetration limits copy across at
/// the end.
#[allow(clippy::too_many_arguments)]
pub fn clone_with_chassis(
    shapes: &[usize],
    new_phantoms: &[usize],
    wheel_count: u32,
    max_pen: f32,
    max_pen_fixed: f32,
    new_chassis_collidable: usize,
    add_ref: &mut dyn FnMut(usize),
    set_listener_from: &mut dyn FnMut(usize),
    set_listener_new: &mut dyn FnMut(usize),
    set_chassis: &mut dyn FnMut(usize),
) -> (Vec<usize>, Vec<usize>, u32, f32, f32) {
    let mut new_shapes = Vec::new();
    let mut new_phantom_list = Vec::new();
    for i in 0..shapes.len() {
        new_shapes.push(shapes[i]);
        add_ref(shapes[i]);
        let phantom = new_phantoms[i];
        new_phantom_list.push(phantom);
        add_ref(phantom);
        set_listener_from(phantom);
        set_listener_new(phantom);
        set_chassis(new_chassis_collidable);
    }
    (
        new_shapes,
        new_phantom_list,
        wheel_count,
        max_pen,
        max_pen_fixed,
    )
}

/// Sin/cos kernel: the angle and scales are built from the global
/// double constants (passed in) with the original's exact expression
/// shapes; the rotated x combines cos * x + sin * y in double precision;
/// a small x clamps to zero; the exponential quotient chain follows,
/// with the negative-x branch scaling by the last constant; the result
/// is the exponential term times the quotient.
#[allow(clippy::too_many_arguments)]
pub fn sincos_kernel(
    x_in: f32,
    y: f32,
    angle_num: f64,
    angle_pi: f64,
    angle_den: f64,
    scaleb_num: f64,
    scaleb_den: f64,
    scalec_num: f64,
    scalec_den: f64,
    scaled_den: f64,
    exp_num: f64,
    clamp_min: f32,
    neg_mul: f64,
) -> f32 {
    let a = (angle_num * angle_pi / angle_den) as f32;
    let scale_b = (scaleb_num / scaleb_den) as f32;
    let scale_c = (scalec_num * scalec_num / scalec_den) as f32;
    let scale_d = (scale_c as f64 / scaled_den) as f32;
    let radius_sq = x_in * x_in + y * y;
    let cos_angle = (a as f64).cos() as f32;
    let d_cos_term = cos_angle as f64 * x_in as f64;
    let sin_angle = (a as f64).sin() as f32;
    let mut x = ((sin_angle * y) as f64 + d_cos_term) as f32;
    if x < clamp_min {
        x = 0.0;
    }
    let mut q = (exp_num / ((radius_sq as f64) * ((scale_c * scale_c) as f64))) as f32;
    q = (q as f64).exp() as f32;
    let d_numerator = q as f64 * (x as f64 * x as f64) * scale_b as f64;
    q = (d_numerator / ((radius_sq as f64) * (radius_sq as f64) * (radius_sq as f64))) as f32;
    let exp_term = -radius_sq * scale_d * scale_d;
    let exp_result = (exp_term as f64).exp() as f32;
    if x < 0.0 {
        q = (q as f64 * neg_mul) as f32;
    }
    exp_result * q
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_props_diagonal() {
        let mut r = MassProperties::default();
        assert_eq!(box_mass_properties(&[1.0, 2.0, 3.0, 0.0], 6.0, 8.0, &mut r), 0);
        assert_eq!(r.inertia[0], (4.0 + 9.0) * 2.0);
        assert_eq!(r.buffer_size, 48.0);
        assert_eq!(box_mass_properties(&[1.0, 1.0, 1.0, 0.0], 0.0, 8.0, &mut r), 1);
    }

    #[test]
    fn inertia_shift_symmetric() {
        let mut m = [0.0f32; 12];
        inertia_shift(&[1.0, 2.0, 3.0], 2.0, &mut m);
        assert_eq!(m[0], -2.0 * (9.0 + 4.0));
        assert_eq!(m[1], 4.0);
        assert_eq!(m[4], 4.0);
    }

    #[test]
    fn transmission_writeback() {
        let mut fields = Transmission {
            gear_capacity: 3,
            gear2: 1,
            gear3: 2,
            extra: 0.5,
            ..Default::default()
        };
        vehicle_transmission_update(0.1, 7, &mut fields, &mut |_, s| {
            s.gear_capacity = 9;
        });
        assert_eq!(fields.gear_capacity, 9);
        assert_eq!(fields.gear_count, 0);
    }

    #[test]
    fn arrays_destroy_local_skip() {
        let mut second = RealArray {
            count: 3,
            cap_state: i32::MIN | 5,
            data: 0x10,
        };
        let mut first = RealArray {
            count: 2,
            cap_state: i32::MIN | 2,
            data: 0x20,
        };
        let mut frees = 0;
        vehicle_arrays_destroy(&mut second, &mut first, &mut |_, _| frees += 1);
        assert_eq!(frees, 0);
        assert_eq!(second.cap_state, i32::MIN);
    }
}
