//! Fifth group: object field load/save wrappers and loops, key
//! equality variants, scalar TCB tangents and spline pass,
//! allocation helpers, threshold selectors and key-pair insertion.

use crate::wv_b33::m04::ThreeWordFields;
use crate::wv_b33::model::Vec3;

/// Canon line 3192: dispatch the base handler, then load the
/// three word fields (offsets 0x14, 0x18, 0x1c) in order.
pub fn load_obj_fields(
    fields: &mut ThreeWordFields,
    dispatch_base: &mut dyn FnMut(),
    load_field: &mut dyn FnMut(&mut u32),
) {
    dispatch_base();
    load_field(&mut fields.a);
    load_field(&mut fields.b);
    load_field(&mut fields.c);
}

/// Canon line 3223: load each entry's fields, advancing one entry
/// per iteration.
pub fn load_obj_field_range(
    entries: &mut [ThreeWordFields],
    dispatch_base: &mut dyn FnMut(),
    load_field: &mut dyn FnMut(&mut u32),
) {
    for entry in entries.iter_mut() {
        load_obj_fields(entry, dispatch_base, load_field);
    }
}

/// A five-float key for the equality variant below.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Key5 {
    pub value_x: f32,
    pub value_y: f32,
    pub value_z: f32,
    pub data6: f32,
    pub data7: f32,
}

/// Canon line 4840: key equality — base record equality first,
/// then the five floats in canon order.
pub fn key5_equal(
    a: &Key5,
    b: &Key5,
    base_equal: &mut dyn FnMut(&Key5, &Key5) -> bool,
) -> bool {
    if !base_equal(a, b) {
        return false;
    }
    a.value_x == b.value_x
        && a.value_y == b.value_y
        && a.value_z == b.value_z
        && a.data6 == b.data6
        && a.data7 == b.data7
}

/// Canon line 195: copy seven floats in index order.
pub fn copy_float7(dest: &mut [f32; 7], src: &[f32; 7]) {
    for i in 0..7 {
        dest[i] = src[i];
    }
}

/// Shape values for the scalar helper: start, extent, end.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShapeValues {
    pub start: f32,
    pub extent: f32,
    pub end: f32,
}

/// Canon line 3243: scalar helper over (input, left.start,
/// left.extent, right.start, right.end), in that argument order.
pub fn evaluate_shape_scalar(
    input: f32,
    left: &ShapeValues,
    right: &ShapeValues,
    helper: &mut dyn FnMut(f32, f32, f32, f32, f32) -> f32,
) -> f32 {
    helper(input, left.start, left.extent, right.start, right.end)
}

/// Canon line 3273: allocate an array of 28-byte elements through
/// the array-allocation seam and return its handle.
pub fn allocate_elem28_array(
    count: u32,
    allocate_array: &mut dyn FnMut(u32, usize) -> u32,
) -> u32 {
    allocate_array(count, 28)
}

/// A scalar TCB key: value, the TCB triple and the two derived
/// tangents.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScalarTcbKey {
    pub value: f32,
    pub tension: f32,
    pub continuity: f32,
    pub bias: f32,
    pub ds: f32,
    pub dd: f32,
}

/// Canon line 5376: compute a scalar key's tangents. The two
/// pinned double constants are 0.5 (tension scale) and 2.0 (the
/// adjustment numerator); both enter in double precision and
/// narrow to float at the stores, as in canon.
pub fn compute_scalar_tcb_tangents(
    key: &mut ScalarTcbKey,
    prev: f32,
    next: f32,
    prev_len: f32,
    next_len: f32,
) {
    let delta_prev = key.value - prev;
    let delta_next = next - key.value;
    let op_bias = key.bias + 1.0;
    let om_bias = 1.0 - key.bias;
    let om_tension = ((1.0 - key.tension) as f64 * 0.5f64) as f32;
    let op_continuity = key.continuity + 1.0;
    let a = op_continuity * om_tension;
    let om_continuity = 1.0 - key.continuity;
    let b = om_tension * om_continuity;
    let adj = (2.0f64 / (prev_len + next_len) as f64) as f32;
    let ds = b * op_bias * delta_prev + a * om_bias * delta_next;
    key.ds = prev_len * adj * ds;
    let dd = a * op_bias * delta_prev + b * om_bias * delta_next;
    key.dd = next_len * adj * dd;
}

/// A scalar spline key: time, value and the TCB fields.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScalarSplineKey {
    pub time: f32,
    pub key: ScalarTcbKey,
}

/// Canon line 3295: scalar spline pass — first key with a
/// mirrored predecessor, interior keys with their time deltas,
/// last key with a mirrored successor. Counts below two return
/// at once.
pub fn scalar_spline_pass(keys: &mut [ScalarSplineKey]) {
    let count = keys.len();
    if count < 2 {
        return;
    }
    let mirrored = 2.0 * keys[0].key.value - keys[1].key.value;
    let next = keys[1].key.value;
    compute_scalar_tcb_tangents(&mut keys[0].key, mirrored, next, 1.0, 1.0);
    let n = count - 1;
    if n > 1 {
        let mut i = 0usize;
        let mut remaining = n - 1;
        loop {
            let prev_v = keys[i].key.value;
            let next_v = keys[i + 2].key.value;
            let prev_len = keys[i + 1].time - keys[i].time;
            let next_len = keys[i + 2].time - keys[i + 1].time;
            compute_scalar_tcb_tangents(
                &mut keys[i + 1].key,
                prev_v,
                next_v,
                prev_len,
                next_len,
            );
            i += 1;
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    let prev_v = keys[count - 2].key.value;
    let last_v = keys[n].key.value;
    let mirrored_next = 2.0 * last_v - prev_v;
    compute_scalar_tcb_tangents(&mut keys[n].key, prev_v, mirrored_next, 1.0, 1.0);
}

/// Canon line 3487: base accumulation load through the owner,
/// then read the three word fields (offsets 0x08, 0x0c, 0x10)
/// from the owner's stream.
pub fn load_owner_fields(
    fields: &mut ThreeWordFields,
    load_base: &mut dyn FnMut(),
    read_field: &mut dyn FnMut(&mut u32),
) {
    load_base();
    read_field(&mut fields.a);
    read_field(&mut fields.b);
    read_field(&mut fields.c);
}

/// Canon line 3530: write an object's fields — the float write
/// runs first, then the three word fields go to the backing
/// stream in order.
pub fn write_obj_fields(
    fields: &ThreeWordFields,
    write_float: &mut dyn FnMut(),
    write_word: &mut dyn FnMut(u32),
) {
    write_float();
    write_word(fields.a);
    write_word(fields.b);
    write_word(fields.c);
}

/// Canon line 3553: allocate `count` keyframe elements through
/// the allocation seam and load each with the context, in index
/// order.
pub fn allocate_keyframe_elements(
    context: u32,
    count: u32,
    allocate_array: &mut dyn FnMut(u32) -> u32,
    load_element: &mut dyn FnMut(u32, u32, u32),
) -> u32 {
    let elements = allocate_array(count);
    if count > 0 {
        for i in 0..count {
            load_element(elements, i, context);
        }
    }
    elements
}

/// Canon line 3570: write `count` consecutive 0x1c-byte objects.
pub fn write_obj_range(
    stream: u32,
    mut obj: u32,
    count: u32,
    write_obj: &mut dyn FnMut(u32, u32),
) {
    let mut n = count;
    if n == 0 {
        return;
    }
    loop {
        write_obj(stream, obj);
        obj += 0x1c;
        n -= 1;
        if n == 0 {
            break;
        }
    }
}

/// A float-plus-word pair copied by the small copier.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FloatWordPair {
    pub f: f32,
    pub word: u32,
}

/// Canon line 72: copy both fields.
pub fn copy_float_word_pair(dest: &mut FloatWordPair, src: &FloatWordPair) {
    dest.f = src.f;
    dest.word = src.word;
}

/// A record with a byte at offset +4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteRecord {
    pub word0: u32,
    pub byte4: u8,
}

/// Canon line 3589: select a byte by threshold — below 1.0 takes
/// the first record's byte, otherwise the second's.
pub fn select_byte_by_threshold(
    threshold: f32,
    first: &ByteRecord,
    second: &ByteRecord,
) -> u8 {
    let src = if threshold < 1.0 { first } else { second };
    src.byte4
}

/// A four-float vector cleared by the Clear helper.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClearVec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

/// Canon line 323: clear all four components to zero.
pub fn clear_vec4(v: &mut ClearVec4) {
    v.w = 0.0;
    v.z = 0.0;
    v.y = 0.0;
    v.x = 0.0;
}

/// A record with a float at offset +4.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FloatRecord4 {
    pub word0: u32,
    pub value: f32,
}

/// Canon line 3669: select a float by threshold — below 1.0 takes
/// the first record's value, otherwise the second's.
pub fn select_float_by_threshold(t: f32, a: &FloatRecord4, b: &FloatRecord4) -> f32 {
    if t < 1.0 {
        a.value
    } else {
        b.value
    }
}

/// Canon line 3629: allocate an array of 8-byte elements through
/// the array-allocation seam and return its handle.
pub fn allocate_arr8_array(
    count: u32,
    allocate_array: &mut dyn FnMut(u32, usize) -> u32,
) -> u32 {
    allocate_array(count, 8)
}

/// Canon line 3704: insert an 8-byte key pair. Same insertion
/// trace as the float-key inserter, with the interpolation seam
/// carrying type word 5 and the release going to the second
/// allocator seam.
pub fn insert_key_pair(
    keys: &mut Vec<crate::wv_b33::m03::FloatKey8>,
    time: f32,
    find_index: &mut dyn FnMut(f32, &[crate::wv_b33::m03::FloatKey8]) -> Option<usize>,
    value_at_time: &mut dyn FnMut(f32, &[crate::wv_b33::m03::FloatKey8]) -> f32,
    release_old_array: &mut dyn FnMut(),
) -> bool {
    crate::wv_b33::m03::insert_float_key(
        keys,
        time,
        find_index,
        value_at_time,
        release_old_array,
    )
}

/// Canon line 612: allocate an array of 16-byte temporary elements
/// through the array-allocation seam and return its handle.
pub fn allocate_temp_array(
    count: u32,
    allocate_array: &mut dyn FnMut(u32, usize) -> u32,
) -> u32 {
    allocate_array(count, 16)
}

/// An integer three-vector held by the key-data records below.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IntVec3 {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

/// Canon line 3754: select a key vector by blend weight — below
/// 1.0 copies the first record's vector, otherwise the second's.
pub fn select_key_vec(weight: f32, a: IntVec3, b: IntVec3) -> IntVec3 {
    if weight < 1.0 {
        a
    } else {
        b
    }
}

/// Canon line 4874: key value difference, second variant —
/// result = a - b. The time argument is unused, as in canon.
pub fn key_value_difference_b(a: Vec3, b: Vec3) -> Vec3 {
    a - b
}

/// A position key for the insertion variant below: time and
/// position (16 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InsertPositionKey {
    pub time: f32,
    pub pos: Vec3,
}

/// Canon line 4623: insert a position key. Same insertion trace
/// as the linear position inserter, with the interpolation seam
/// carrying type word 5.
pub fn insert_position_key(
    keys: &mut Vec<InsertPositionKey>,
    time: f32,
    find_index: &mut dyn FnMut(f32, &[InsertPositionKey]) -> Option<usize>,
    pos_at_time: &mut dyn FnMut(f32, &[InsertPositionKey]) -> Vec3,
    release_old_array: &mut dyn FnMut(),
) -> bool {
    let old_count = keys.len();
    let idx = match find_index(time, keys) {
        Some(i) => i,
        None => return false,
    };
    let mut new_keys: Vec<InsertPositionKey> = Vec::with_capacity(old_count + 1);
    new_keys.extend_from_slice(&keys[..idx]);
    new_keys.push(InsertPositionKey::default());
    new_keys.extend_from_slice(&keys[idx..]);
    let pos = pos_at_time(time, keys);
    new_keys[idx].time = time;
    new_keys[idx].pos = pos;
    release_old_array();
    *keys = new_keys;
    true
}
