//! Fourth group: vertex/key creation loops, position-key
//! insertion, registration variant, float-block copy, light
//! equality, polynomial evaluation, TCB tangent computation
//! (vector and quaternion forms) and spline passes.

use crate::wv_b33::m01::{KeyOpRow, OpRef};
use crate::wv_b33::m02::BezPosKey;
use crate::wv_b33::model::{Vec3, Vec4};

/// Canon line 2128: create `count` vertex records through the
/// allocation seam and initialise each with `v`, in index order.
pub fn create_vertex_records(
    v: i32,
    count: u32,
    allocate_array: &mut dyn FnMut(u32) -> u32,
    init_element: &mut dyn FnMut(u32, u32, i32),
) -> u32 {
    let items = allocate_array(count);
    for i in 0..count {
        init_element(items, i, v);
    }
    items
}

/// Canon line 5275: apply the animation entry to each of `count`
/// entries, in index order.
pub fn apply_to_entries(
    target: i32,
    entries: u32,
    count: u32,
    entry_size: u32,
    apply_entry: &mut dyn FnMut(i32, u32),
) {
    for i in 0..count {
        apply_entry(target, entries + i * entry_size);
    }
}

/// A linear position key: time and position (16 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LinPosKey {
    pub time: f32,
    pub pos: Vec3,
}

/// Canon line 2157: insert a linear position key. No tangent work
/// and no sort follow the insertion in this variant.
pub fn insert_lin_pos_key(
    keys: &mut Vec<LinPosKey>,
    time: f32,
    find_index: &mut dyn FnMut(f32, &[LinPosKey]) -> Option<usize>,
    pos_at_time: &mut dyn FnMut(f32, &[LinPosKey]) -> Vec3,
    release_old_array: &mut dyn FnMut(),
) -> bool {
    let old_count = keys.len();
    let idx = match find_index(time, keys) {
        Some(i) => i,
        None => return false,
    };
    let mut new_keys: Vec<LinPosKey> = Vec::with_capacity(old_count + 1);
    new_keys.extend_from_slice(&keys[..idx]);
    new_keys.push(LinPosKey::default());
    new_keys.extend_from_slice(&keys[idx..]);
    let pos = pos_at_time(time, keys);
    new_keys[idx].time = time;
    new_keys[idx].pos = pos;
    release_old_array();
    *keys = new_keys;
    true
}

/// Canon line 5400: register the linear-position operation row
/// (seven stores in canon order).
pub fn register_lin_pos_ops(row: &mut KeyOpRow) {
    row.slots = [
        OpRef::FillDerived,
        OpRef::InterpVec,
        OpRef::VecDifference,
        OpRef::ZeroPointInit,
        OpRef::EqualAlt,
        OpRef::Interpolate,
        OpRef::InsertLinPosKey,
    ];
}

/// Canon line 2186: forward to the result object's method with
/// both source pointers advanced by 4 bytes.
pub fn dispatch_offset_pair(
    value: f32,
    first: u32,
    second: u32,
    result: u32,
    method: &mut dyn FnMut(u32, f32, u32, u32),
) {
    method(result, value, first + 4, second + 4);
}

/// Canon line 239: copy the 19-float block. Canon copies indices
/// 0..4 first (index 0 and 4 as float copies, the rest as word
/// copies), then indices 5..18 after a 16-float pointer advance;
/// the net effect is an in-order bit copy of indices 0..=18, which
/// is what runs here.
pub fn copy_float_block(dest: &mut [f32], src: &[f32]) {
    for i in 0..19usize {
        dest[i] = f32::from_bits(src[i].to_bits());
    }
}

/// A light record for the light-equality helper.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LightRecord {
    pub dimmer: f32,
    pub param1: f32,
    pub param2: f32,
    pub ambient: Vec3,
    pub diffuse: Vec3,
    pub specular: Vec3,
    pub light_vector: Vec3,
}

/// Canon line 2226: light equality — base equality first, then
/// dimmer, both parameters and the four vectors, in canon order.
pub fn is_light_equal(
    a: &LightRecord,
    b: &LightRecord,
    base_equal: &mut dyn FnMut(&LightRecord, &LightRecord) -> bool,
) -> bool {
    if !base_equal(a, b) {
        return false;
    }
    a.dimmer == b.dimmer
        && a.param1 == b.param1
        && a.param2 == b.param2
        && a.ambient == b.ambient
        && a.diffuse == b.diffuse
        && a.specular == b.specular
        && a.light_vector == b.light_vector
}

/// Canon line 2258: allocate an array of 76-byte bezier keys
/// through the array-allocation seam and return its handle.
pub fn allocate_bezier_keys(
    count: u32,
    allocate_array: &mut dyn FnMut(u32, usize) -> u32,
) -> u32 {
    allocate_array(count, 76)
}

/// The four control vectors of the polynomial key record.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PolyKey {
    pub c1: Vec3,
    pub c2: Vec3,
    pub c3: Vec3,
    pub c4: Vec3,
}

/// Canon line 2280: nested polynomial evaluation —
/// out = c1 + (c2 + (c3 + c4 * t) * t) * t. The trailing int
/// argument of canon is unused.
pub fn evaluate_poly_key(t: f32, key: &PolyKey) -> Vec3 {
    fn scale(v: Vec3, t: f32) -> Vec3 {
        v * t
    }
    fn add(a: Vec3, b: Vec3) -> Vec3 {
        a + b
    }
    add(
        key.c1,
        scale(
            add(key.c2, scale(add(key.c3, scale(key.c4, t)), t)),
            t,
        ),
    )
}

/// An object with a position and two velocity vectors.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MovingObject {
    pub pos: Vec3,
    pub vel_a: Vec3,
    pub vel_b: Vec3,
}

/// Canon line 2309: interpolated position —
/// out = pos + (vel_a * 2 + vel_b * (3 * t)) * t; returns the out
/// pointer (here, the written value).
pub fn compute_interpolated_position(t: f32, obj: &MovingObject, out: &mut Vec3) -> Vec3 {
    let r = obj.pos + (obj.vel_a * 2.0 + obj.vel_b * (3.0 * t)) * t;
    *out = r;
    r
}

/// Canon line 2344: rotated offset variant — the amount is scaled
/// by the pinned double constant 6.0, the start vector (transform
/// words 13..15) is scaled by the pinned double constant 2.0, and
/// the end vector (words 16..18) by the scaled amount.
pub fn evaluate_rotated_offset_b(amount: f32, transform: &[f32]) -> Vec3 {
    let amount = (amount as f64 * 6.0f64) as f32;
    let start = Vec3::new(transform[13], transform[14], transform[15]);
    let end = Vec3::new(transform[16], transform[17], transform[18]);
    let scaled_start = Vec3::new(
        (start.x as f64 * 2.0) as f32,
        (start.y as f64 * 2.0) as f32,
        (start.z as f64 * 2.0) as f32,
    );
    scaled_start + end * amount
}

/// A TCB key over vectors: value, the two tangents it computes,
/// and the tension/continuity/bias triple.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TcbVecKey {
    pub value: Vec3,
    pub in_tangent: Vec3,
    pub out_tangent: Vec3,
    pub tension: f32,
    pub continuity: f32,
    pub bias: f32,
}

/// Canon line 5160: compute a vector TCB key's tangents from its
/// neighbours, in canon operation order. The final adjustment
/// divides in double precision, as in canon.
pub fn compute_tcb_vec_tangents(
    key: &mut TcbVecKey,
    previous: Vec3,
    next: Vec3,
    before: f32,
    after: f32,
) {
    let delta_prev = key.value - previous;
    let delta_next = next - key.value;
    let plus_bias = 1.0 + key.bias;
    let minus_bias = 1.0 - key.bias;
    let half_tension = (1.0 - key.tension) * 0.5;
    let plus_continuity = 1.0 + key.continuity;
    let a = half_tension * plus_continuity;
    let minus_continuity = 1.0 - key.continuity;
    let b = half_tension * minus_continuity;
    key.in_tangent = delta_prev * (b * plus_bias) + delta_next * (a * minus_bias);
    let out_next = b * minus_bias;
    let next_part = delta_next * out_next;
    let out_prev = a * plus_bias;
    let prev_part = delta_prev * out_prev;
    key.out_tangent = prev_part + next_part;
    let adjustment = (2.0f64 / (before + after) as f64) as f32;
    key.in_tangent = key.in_tangent * (before * adjustment);
    key.out_tangent = key.out_tangent * (after * adjustment);
}

/// A position spline key: the TCB vector key plus the two Hermite
/// tangents the spline pass derives.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PositionSplineKey {
    pub key: TcbVecKey,
    pub outgoing: Vec3,
    pub incoming: Vec3,
}

/// Canon line 5210: position spline pass. With at least two keys,
/// the first and last keys get their tangents from the vector TCB
/// computation with mirrored endpoints, interior keys go through
/// the Calc seam; then the Hermite tangents are derived for every
/// adjacent pair. (For count 0 the canon pair loop bound
/// underflows — out-of-bounds behaviour in the original; this
/// draft runs the pair loop count-1 times, i.e. not at all below
/// two keys.)
pub fn position_spline_pass(
    keys: &mut [PositionSplineKey],
    calc: &mut dyn FnMut(&TcbVecKey, &mut TcbVecKey, &TcbVecKey),
) {
    let count = keys.len();
    if count >= 2 {
        let mirrored = keys[0].key.value * 2.0 - keys[1].key.value;
        let next = keys[1].key.value;
        compute_tcb_vec_tangents(&mut keys[0].key, mirrored, next, 1.0, 1.0);
        for ui in 1..count - 1 {
            let (before, rest) = keys.split_at_mut(ui);
            let (cur, after) = rest.split_first_mut().unwrap();
            calc(&before[ui - 1].key, &mut cur.key, &after[0].key);
        }
        let last = count - 1;
        let prev = keys[last - 1].key.value;
        let mirrored_next = keys[last].key.value * 2.0 - prev;
        compute_tcb_vec_tangents(&mut keys[last].key, prev, mirrored_next, 1.0, 1.0);
    }
    if count >= 1 {
        for ui in 0..count - 1 {
            let pos = keys[ui].key.value;
            let next_pos = keys[ui + 1].key.value;
            let backward = keys[ui].key.in_tangent;
            let forward = keys[ui + 1].key.out_tangent;
            keys[ui].outgoing = (next_pos - pos) * 3.0 - (backward * 2.0 + forward);
            keys[ui].incoming = (backward + forward) - (next_pos - pos) * 2.0;
        }
    }
}

/// Canon line 4585: insert a bezier position key. The new key's
/// in-tangent is zeroed component by component; after the
/// insertion the sort seam runs over the whole array.
pub fn insert_bez_pos_key(
    keys: &mut Vec<BezPosKey>,
    time: f32,
    find_index: &mut dyn FnMut(f32, &[BezPosKey]) -> Option<usize>,
    pos_at_time: &mut dyn FnMut(f32, &[BezPosKey]) -> Vec3,
    release_old_array: &mut dyn FnMut(),
    sort_keys: &mut dyn FnMut(&mut [BezPosKey]),
) -> bool {
    let old_count = keys.len();
    let idx = match find_index(time, keys) {
        Some(i) => i,
        None => return false,
    };
    let mut new_keys: Vec<BezPosKey> = Vec::with_capacity(old_count + 1);
    new_keys.extend_from_slice(&keys[..idx]);
    new_keys.push(BezPosKey::default());
    new_keys.extend_from_slice(&keys[idx..]);
    let pos = pos_at_time(time, keys);
    new_keys[idx].time = time;
    new_keys[idx].pos = pos;
    new_keys[idx].in_tan.x = 0.0;
    new_keys[idx].in_tan.y = 0.0;
    new_keys[idx].in_tan.z = 0.0;
    release_old_array();
    *keys = new_keys;
    sort_keys(keys);
    true
}

/// Three word fields loaded by the wrapper below.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThreeWordFields {
    pub a: u32,
    pub b: u32,
    pub c: u32,
}

/// Canon line 2394: base material load, then read the three word
/// fields in order.
pub fn load_material_fields(
    fields: &mut ThreeWordFields,
    load_base: &mut dyn FnMut(),
    read_u32: &mut dyn FnMut(&mut u32),
) {
    load_base();
    read_u32(&mut fields.a);
    read_u32(&mut fields.b);
    read_u32(&mut fields.c);
}

/// A key with two vector components and a scalar part, saved by
/// the key saver.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScalarKey {
    pub vector_y: f32,
    pub vector_z: f32,
    pub scalar: f32,
}

/// Canon line 2603: save one key — its save entry first, then the
/// three float fields in canon order.
pub fn save_scalar_key(
    key: &ScalarKey,
    save_entry: &mut dyn FnMut(&ScalarKey),
    save_float: &mut dyn FnMut(f32),
) {
    save_entry(key);
    save_float(key.vector_y);
    save_float(key.vector_z);
    save_float(key.scalar);
}

/// Canon line 2646: allocate `count` 76-byte elements through the
/// allocation seam and initialise each with the argument, in
/// index order.
pub fn allocate_element76_array(
    arg: i32,
    count: u32,
    allocate_array: &mut dyn FnMut(u32) -> u32,
    init_element: &mut dyn FnMut(u32, u32, i32),
) -> u32 {
    let items = allocate_array(count);
    if count > 0 {
        for i in 0..count {
            init_element(items, i, arg);
        }
    }
    items
}

/// Canon line 54: save a series of keys 0x4c bytes apart; the base
/// argument advances after each save.
pub fn save_key_series(
    arg: i32,
    mut base: i32,
    count: u32,
    save_key: &mut dyn FnMut(i32, i32),
) {
    if count > 0 {
        for _ in 0..count {
            save_key(arg, base);
            base += 0x4c;
        }
    }
}

/// A seven-field record copied by the record copier.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Record7 {
    pub time: f32,
    pub control: Vec3,
    pub coef_a: f32,
    pub b: f32,
    pub c: f32,
    pub start: Vec3,
    pub end: Vec3,
}

/// Canon line 2679: copy the record field by field.
pub fn copy_record7(dest: &mut Record7, src: &Record7) {
    dest.time = src.time;
    dest.control = src.control;
    dest.coef_a = src.coef_a;
    dest.b = src.b;
    dest.c = src.c;
    dest.start = src.start;
    dest.end = src.end;
}

/// Canon line 2697: spawn-target call with this variant's pointer
/// arithmetic: (value, first+4, first+0x20, second+0x30, second+4).
pub fn invoke_spawn_target(
    value: f32,
    first: u32,
    second: u32,
    callee: &mut dyn FnMut(f32, u32, u32, u32, u32),
) {
    callee(value, first + 4, first + 0x20, second + 0x30, second + 4);
}

/// A bezier rotation key: base part, three values and two
/// quaternions.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BezRotKey {
    pub value_x: f32,
    pub value_y: f32,
    pub value_z: f32,
    pub in_quat: Vec4,
    pub out_quat: Vec4,
}

/// Canon line 2732: bezier rotation key equality — base equality
/// first, then the three values and the two quaternions in order.
pub fn bez_rot_key_equal(
    a: &BezRotKey,
    b: &BezRotKey,
    base_equal: &mut dyn FnMut(&BezRotKey, &BezRotKey) -> bool,
) -> bool {
    if !base_equal(a, b) {
        return false;
    }
    a.value_x == b.value_x
        && a.value_y == b.value_y
        && a.value_z == b.value_z
        && a.in_quat == b.in_quat
        && a.out_quat == b.out_quat
}

/// A TCB rotation key: rotation, time, the TCB triple as three
/// value fields, and the two derived tangent quaternions.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TcbRotKey {
    pub rotation: Vec4,
    pub time: f32,
    pub value_x: f32,
    pub value_y: f32,
    pub value_z: f32,
    pub in_tangent: Vec4,
    pub out_tangent: Vec4,
}

/// Quaternion operations received as seams for the tangent
/// computation below.
pub struct QuatOps<'a> {
    pub conj: &'a mut dyn FnMut(Vec4) -> Vec4,
    pub mul: &'a mut dyn FnMut(Vec4, Vec4) -> Vec4,
    pub log: &'a mut dyn FnMut(Vec4) -> Vec4,
    pub exp: &'a mut dyn FnMut(Vec4) -> Vec4,
}

/// Canon line 2764: compute a rotation key's TCB tangents from its
/// neighbours, in canon operation order.
pub fn compute_tcb_rot_tangents(
    key: &mut TcbRotKey,
    prev: &TcbRotKey,
    next: &TcbRotKey,
    ops: &mut QuatOps<'_>,
) {
    let log_prev = (ops.log)((ops.mul)((ops.conj)(prev.rotation), key.rotation));
    let log_next = (ops.log)((ops.mul)((ops.conj)(key.rotation), next.rotation));
    let inv_delta = 1.0f32 / (next.time - prev.time);
    let tension = 1.0 - key.value_x;
    let cont_minus = 1.0 - key.value_y;
    let cont_plus = 1.0 + key.value_y;
    let bias_minus = 1.0 - key.value_z;
    let bias_plus = 1.0 + key.value_z;
    let f = (key.time - prev.time) * inv_delta;
    let out_tangent_q = log_next * (f * tension * cont_minus * bias_minus)
        + log_prev * (f * tension * cont_plus * bias_plus);
    key.out_tangent = (ops.mul)(
        key.rotation,
        (ops.exp)((out_tangent_q - log_next) * 0.5),
    );
    let f = (next.time - key.time) * inv_delta;
    let in_tangent_q = log_next * (f * tension * cont_plus * bias_minus)
        + log_prev * (f * tension * cont_minus * bias_plus);
    key.in_tangent = (ops.mul)(
        key.rotation,
        (ops.exp)((log_prev - in_tangent_q) * 0.5),
    );
}

/// Canon line 2810: rotation tangent pass over an array — fix
/// pass first (seam), then tangents for the first key (against
/// itself and the second), every interior key, and the last key
/// (against the second-to-last and itself).
pub fn quad_tangent_pass(
    keys: &mut [TcbRotKey],
    flag: u32,
    fix_keys: &mut dyn FnMut(&mut [TcbRotKey], u32),
    ops: &mut QuatOps<'_>,
) {
    let count = keys.len();
    if count < 2 {
        return;
    }
    fix_keys(keys, flag);
    let first = keys[0];
    let second = keys[1];
    compute_tcb_rot_tangents(&mut keys[0], &first, &second, ops);
    let n = count - 1;
    if n > 1 {
        let mut i = 1usize;
        let mut remaining = n - 1;
        loop {
            let prev = keys[i - 1];
            let next = keys[i + 1];
            compute_tcb_rot_tangents(&mut keys[i], &prev, &next, ops);
            i += 1;
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    let prev = keys[count - 2];
    let last = keys[n];
    compute_tcb_rot_tangents(&mut keys[n], &prev, &last, ops);
}

/// Canon line 3008: save the extra fields — base save first, then
/// the three word fields, each with its 4-byte size argument.
pub fn save_extra_fields(
    fields: &ThreeWordFields,
    save_base: &mut dyn FnMut(),
    save_word: &mut dyn FnMut(u32, u32),
) {
    save_base();
    save_word(fields.a, 4);
    save_word(fields.b, 4);
    save_word(fields.c, 4);
}
