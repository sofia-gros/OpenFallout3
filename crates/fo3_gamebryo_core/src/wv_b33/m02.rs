//! Second group: cubic/TCB evaluation, tangent computation, key
//! load/save loops, TCB key insertion, op-table registration
//! variants, keyed sampling and rotation-key passes.

use crate::wv_b33::m01::{KeyOpRow, OpRef};
use crate::wv_b33::model::Vec3;

/// A 64-byte TCB key: time, position, in/out tangents and the six
/// derived fields the tangent pass computes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TcbKey {
    pub time: f32,
    pub pos: Vec3,
    pub in_tan: Vec3,
    pub out_tan: Vec3,
    pub extra: [f32; 6],
}

/// Canon line 928: cubic key evaluation,
/// result = value + (b + (c + coefficient * t) * t) * t.
pub fn evaluate_cubic_key(
    time: f32,
    value: Vec3,
    b: Vec3,
    c: Vec3,
    coefficient: Vec3,
) -> Vec3 {
    value + (b + (c + coefficient * time) * time) * time
}

/// Canon line 936: TCB position evaluation. The two address-bound
/// double constants are pinned from the executable: 3.0 for the
/// time scale and 2.0 for the default scale; both multiplications
/// are performed in double and narrowed to float, as in canon.
pub fn evaluate_tcb_position(time: f32, key: &TcbKey) -> Vec3 {
    let scaled = (3.0f64 * time as f64) as f32;
    let from_scaled = Vec3::new(
        key.extra[3] * scaled,
        key.extra[4] * scaled,
        key.extra[5] * scaled,
    );
    let from_default = Vec3::new(
        (2.0f64 * key.extra[0] as f64) as f32,
        (2.0f64 * key.extra[1] as f64) as f32,
        (2.0f64 * key.extra[2] as f64) as f32,
    );
    let direction = from_scaled + from_default;
    let offset = direction * time;
    key.out_tan + offset
}

/// Canon line 954: rotated offset evaluation. The angle is scaled
/// by the pinned double constant 6.0 in double precision; the base
/// components are the transform words 10..12 scaled by the pinned
/// double constant 2.0. `mode` is unused, as in canon.
pub fn evaluate_rotated_offset(radians: f32, transform: &[f32]) -> Vec3 {
    let radians = (radians as f64 * 6.0f64) as f32;
    let offset = Vec3::new(
        radians * transform[13],
        radians * transform[14],
        radians * transform[15],
    );
    let base = Vec3::new(
        (transform[10] as f64 * 2.0f64) as f32,
        (transform[11] as f64 * 2.0f64) as f32,
        (transform[12] as f64 * 2.0f64) as f32,
    );
    base + offset
}

/// Canon line 4684: compute the six derived fields of every key
/// except the last. Per key, with the pinned double constants 2.0
/// (tcb) and 3.0 (scale) applied in double and narrowed to float:
/// extra[0..3] = delta * 3.0 - (next.in + out * 2.0), then
/// extra[3..6] = (next.in + out) - delta * 2.0, where delta is
/// next.pos - pos. The canon stride argument is unused by the body.
pub fn compute_tcb_key_tangents(keys: &mut [TcbKey]) {
    let count = keys.len();
    if count == 0 {
        return;
    }
    let mut remaining = (count - 1) as i32;
    if remaining != 0 {
        let mut i = 0usize;
        loop {
            let out = keys[i].out_tan;
            let next_in = keys[i + 1].in_tan;
            let delta = keys[i + 1].pos - keys[i].pos;
            let scaled_out = Vec3::new(
                (out.x as f64 * 2.0) as f32,
                (out.y as f64 * 2.0) as f32,
                (out.z as f64 * 2.0) as f32,
            );
            let next_in_scaled = next_in + scaled_out;
            let scaled_delta = Vec3::new(
                (delta.x as f64 * 3.0) as f32,
                (delta.y as f64 * 3.0) as f32,
                (delta.z as f64 * 3.0) as f32,
            );
            let first = scaled_delta - next_in_scaled;
            keys[i].extra[0] = first.x;
            keys[i].extra[1] = first.y;
            keys[i].extra[2] = first.z;
            let scaled_delta_again = Vec3::new(
                (delta.x as f64 * 2.0) as f32,
                (delta.y as f64 * 2.0) as f32,
                (delta.z as f64 * 2.0) as f32,
            );
            let next_in_out = next_in + out;
            let second = next_in_out - scaled_delta_again;
            keys[i].extra[3] = second.x;
            keys[i].extra[4] = second.y;
            keys[i].extra[5] = second.z;
            i += 1;
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
}

/// A bezier position key: time, position and two vector tangents.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BezPosKey {
    pub time: f32,
    pub pos: Vec3,
    pub in_tan: Vec3,
    pub out_tan: Vec3,
}

/// Canon line 1006: load `count` bezier position keys; each key
/// loads itself, then its in-tangent, then its out-tangent.
pub fn load_bez_pos_keys(
    count: u32,
    load_key: &mut dyn FnMut(&mut BezPosKey),
    load_vec: &mut dyn FnMut(&mut Vec3),
) -> Vec<BezPosKey> {
    let mut keys = vec![BezPosKey::default(); count as usize];
    for key in keys.iter_mut() {
        load_key(key);
        load_vec(&mut key.in_tan);
        load_vec(&mut key.out_tan);
    }
    keys
}

/// A key with two colours, saved by the key-array saver.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColorKeyPair {
    pub color0: [f32; 4],
    pub color1: [f32; 4],
}

/// Canon line 1047: for each key, run its save entry, then save
/// colour 0, then colour 1.
pub fn save_key_array(
    keys: &[ColorKeyPair],
    save_entry: &mut dyn FnMut(&ColorKeyPair),
    save_color: &mut dyn FnMut(&[f32; 4]),
) {
    for key in keys {
        save_entry(key);
        save_color(&key.color0);
        save_color(&key.color1);
    }
}

/// Canon line 129: insert a TCB key. The index search, the position
/// interpolation and the scalar tangent repair are seams; the new
/// key's tangents start as the three words of the zero-point global
/// (seam value). After the insertion the derived-field pass of this
/// same wave runs over the whole array, as in canon.
#[allow(clippy::too_many_arguments)]
pub fn insert_tcb_key(
    keys: &mut Vec<TcbKey>,
    time: f32,
    zero_point_words: [u32; 3],
    find_index: &mut dyn FnMut(f32, &[TcbKey]) -> Option<usize>,
    interpolate_pos: &mut dyn FnMut(f32, &[TcbKey]) -> Vec3,
    repair_scalar: &mut dyn FnMut(f32, f32, f32, f32, f32, f32, f32, f32) -> (f32, f32, f32, f32),
    release_old_array: &mut dyn FnMut(),
) -> bool {
    let old_count = keys.len();
    let idx = match find_index(time, keys) {
        Some(i) => i,
        None => return false,
    };
    let mut new_keys: Vec<TcbKey> = Vec::with_capacity(old_count + 1);
    new_keys.extend_from_slice(&keys[..idx]);
    new_keys.push(TcbKey::default());
    new_keys.extend_from_slice(&keys[idx..]);
    let pos = interpolate_pos(time, keys);
    let zero_vec = Vec3::new(
        f32::from_bits(zero_point_words[0]),
        f32::from_bits(zero_point_words[1]),
        f32::from_bits(zero_point_words[2]),
    );
    new_keys[idx].time = time;
    new_keys[idx].pos = pos;
    new_keys[idx].in_tan = zero_vec;
    new_keys[idx].out_tan = zero_vec;
    if idx != 0 && idx != old_count {
        let prev = new_keys[idx - 1];
        let cur_pos = new_keys[idx].pos;
        let next = new_keys[idx + 1];
        let mut tan0 = prev.out_tan;
        let mut tan1 = next.in_tan;
        let mut a = Vec3::default();
        let mut b = Vec3::default();
        let (t0, av, bv, t1) = repair_scalar(
            prev.pos.x, prev.time, tan0.x, next.pos.x, next.time, tan1.x, time, cur_pos.x,
        );
        tan0.x = t0;
        a.x = av;
        b.x = bv;
        tan1.x = t1;
        let (t0, av, bv, t1) = repair_scalar(
            prev.pos.y, prev.time, tan0.y, next.pos.y, next.time, tan1.y, time, cur_pos.y,
        );
        tan0.y = t0;
        a.y = av;
        b.y = bv;
        tan1.y = t1;
        let (t0, av, bv, t1) = repair_scalar(
            prev.pos.z, prev.time, tan0.z, next.pos.z, next.time, tan1.z, time, cur_pos.z,
        );
        tan0.z = t0;
        a.z = av;
        b.z = bv;
        tan1.z = t1;
        new_keys[idx - 1].out_tan = tan0;
        new_keys[idx].in_tan = a;
        new_keys[idx].out_tan = b;
        new_keys[idx + 1].in_tan = tan1;
    }
    release_old_array();
    *keys = new_keys;
    compute_tcb_key_tangents(keys);
    true
}

/// Canon line 431: register the TCB operation row (seven stores in
/// canon order).
pub fn register_tcb_key_ops(row: &mut KeyOpRow) {
    row.slots = [
        OpRef::FillDerivedB,
        OpRef::EvaluateCubic,
        OpRef::EvaluateTcb,
        OpRef::EvaluateScalar,
        OpRef::BezKeyEqual,
        OpRef::ComputeTangents,
        OpRef::InsertTcbKey,
    ];
}

/// Canon line 1075: build the identity four-vector through the
/// holder seam and copy it out.
pub fn make_identity_vec4(
    set: &mut dyn FnMut(f32, f32, f32, f32) -> crate::wv_b33::model::Vec4,
) -> crate::wv_b33::model::Vec4 {
    set(1.0, 0.0, 0.0, 0.0)
}

/// Canon line 1090: run the animation callback, then call the inner
/// object at byte offset +4 of the second argument.
pub fn dispatch_to_inner(
    a: u32,
    b: u32,
    call_callback: &mut dyn FnMut(u32, u32),
    inner_call: &mut dyn FnMut(u32, u32),
) {
    call_callback(a, b);
    inner_call(b + 4, a);
}

fn read_f32(buf: &[u8], off: usize) -> f32 {
    f32::from_le_bytes(buf[off..off + 4].try_into().unwrap())
}

fn read_u32(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(buf[off..off + 4].try_into().unwrap())
}

/// Canon line 1107: sample a keyed four-word value from a strided
/// key buffer. Count zero yields the seam-supplied default words;
/// out-of-range times clamp to the first/last key; otherwise the
/// sampling seam runs with a zero-initialised index.
#[allow(clippy::too_many_arguments)]
pub fn sample_keyed_vec4(
    keys: &[u8],
    time: f32,
    arg: u32,
    count: u32,
    stride: u8,
    default_words: [u32; 4],
    sample: &mut dyn FnMut(&mut [u32; 4], f32, &[u8], u32, u32, &mut u32, u8),
) -> [u32; 4] {
    let mut out = [0u32; 4];
    if count != 0 {
        let stride = stride as usize;
        if time < read_f32(keys, 0) {
            for i in 0..4 {
                out[i] = read_u32(keys, 4 + i * 4);
            }
            return out;
        }
        let last = (count as usize - 1) * stride;
        if read_f32(keys, last) < time {
            for i in 0..4 {
                out[i] = read_u32(keys, last + 4 + i * 4);
            }
            return out;
        }
        let mut idx = 0u32;
        sample(&mut out, time, keys, arg, count, &mut idx, stride as u8);
        return out;
    }
    default_words
}

/// Canon line 4974: fix each rotation key against its predecessor,
/// then clamp every key's first rotation component to [-1, 1]. Keys
/// live in a byte buffer with `key_size` stride; the first rotation
/// component sits at byte offset +4 of each key. For count 0 the
/// canon loop bound underflows (out-of-bounds behaviour in the
/// original); this draft follows canon for count >= 1 and does
/// nothing for count 0.
pub fn fix_rotation_keys(
    keys: &mut [u8],
    count: u32,
    key_size: u8,
    fix_key: &mut dyn FnMut(&mut [u8], usize, usize),
) {
    if count == 0 {
        return;
    }
    let stride = key_size as usize;
    for ui in 0..count - 1 {
        fix_key(keys, (ui as usize + 1) * stride, ui as usize * stride);
    }
    for ui in 0..count {
        let off = ui as usize * stride + 4;
        let w = read_f32(keys, off);
        if w < -1.0 {
            keys[off..off + 4].copy_from_slice(&(-1.0f32).to_le_bytes());
        } else if w > 1.0 {
            keys[off..off + 4].copy_from_slice(&1.0f32.to_le_bytes());
        }
    }
}

/// Sparse three-word copy record (words at offsets 0, 4 and 0x14).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CopyBlk36 {
    pub word0: u32,
    pub word1: u32,
    pub word5: u32,
}

/// Canon line 1167: copy the three present fields.
pub fn copy_blk36(dest: &mut CopyBlk36, src: &CopyBlk36) {
    dest.word0 = src.word0;
    dest.word1 = src.word1;
    dest.word5 = src.word5;
}

/// Canon line 1180: spawn-target call with the canon pointer
/// arithmetic on both buffers: (value, x+4, x+0x14, y+0x14, y+4).
pub fn call_spawn_target(
    value: f32,
    buffer_x: u32,
    buffer_y: u32,
    callee: &mut dyn FnMut(f32, u32, u32, u32, u32),
) {
    callee(value, buffer_x + 4, buffer_x + 0x14, buffer_y + 0x14, buffer_y + 4);
}

/// A rotation key pair: the base quaternion and its derived one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RotKeyPair {
    pub q0: crate::wv_b33::model::Vec4,
    pub q1: crate::wv_b33::model::Vec4,
}

/// Canon line 1216: rotation tangent pass. Counts below two return
/// at once. The fix pass runs first (seam), then the derived
/// quaternion of the first key, of every interior key, and of the
/// last key are computed through the quaternion helper seam, in
/// canon order.
pub fn rotation_tangent_pass(
    keys: &mut [RotKeyPair],
    count: u32,
    flag: u32,
    fix_keys: &mut dyn FnMut(&mut [RotKeyPair], u32, u32),
    quat_helper: &mut dyn FnMut(
        &crate::wv_b33::model::Vec4,
        &crate::wv_b33::model::Vec4,
        &crate::wv_b33::model::Vec4,
    ) -> crate::wv_b33::model::Vec4,
) {
    if count < 2 {
        return;
    }
    fix_keys(keys, count, flag);
    let n = count as usize;
    keys[0].q1 = quat_helper(&keys[0].q0, &keys[0].q0, &keys[1].q0);
    let last = n - 1;
    if last > 1 {
        let mut i = 1usize;
        let mut remaining = last - 1;
        loop {
            keys[i].q1 = quat_helper(&keys[i - 1].q0, &keys[i].q0, &keys[i + 1].q0);
            i += 1;
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    keys[last].q1 = quat_helper(&keys[n - 2].q0, &keys[last].q0, &keys[last].q0);
}

/// Canon line 1283: apply the dispatch helper to each of `count`
/// elements, advancing the element pointer by 0x24 bytes per step.
pub fn apply_to_elements(
    base: u32,
    elems: u32,
    count: u32,
    call_callback: &mut dyn FnMut(u32, u32),
    inner_call: &mut dyn FnMut(u32, u32),
) {
    let mut n = count;
    if n > 0 {
        let mut cur = elems;
        loop {
            dispatch_to_inner(base, cur, call_callback, inner_call);
            cur += 0x24;
            n -= 1;
            if n == 0 {
                break;
            }
        }
    }
}

/// A helper record: a float head and a trailing word compared by
/// the equality helper.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HelperRecord {
    pub value: f32,
    pub tail: u32,
}

/// Canon line 447: helper equality — float-block comparison first,
/// then the trailing word.
pub fn helper_equal(
    a: &HelperRecord,
    b: &HelperRecord,
    floats_equal: &mut dyn FnMut(&HelperRecord, &HelperRecord) -> bool,
) -> bool {
    if !floats_equal(a, b) {
        return false;
    }
    a.tail == b.tail
}

/// Canon line 179: store the seam-supplied global byte; the three
/// integer arguments are unused, as in canon.
pub fn store_global_byte(dest: &mut u8, global_byte: u8) {
    *dest = global_byte;
}

/// Canon line 1318: register the curve operation row (seven stores
/// in canon order).
pub fn register_curve_ops(row: &mut KeyOpRow) {
    // This table family's store order is: fill-derived, curve A,
    // curve B, curve C, insert (the helper-equality entry point),
    // interpolate, cubic (null).
    row.slots = [
        OpRef::FillDerived,
        OpRef::CurveAltA,
        OpRef::CurveAltB,
        OpRef::CurveAltC,
        OpRef::HelperEqual,
        OpRef::Interpolate,
        OpRef::None,
    ];
}

/// Canon line 4997: sample a boolean key byte from a strided key
/// buffer. Out-of-range times read the byte at offset +4 of the
/// first/last key; otherwise the interpolation seam runs with a
/// zero-initialised index. Count zero yields the seam-supplied
/// global byte.
#[allow(clippy::too_many_arguments)]
pub fn sample_bool_key(
    keys: &[u8],
    time: f32,
    key_type: i32,
    count: u32,
    key_size: u8,
    global_byte: u8,
    interpolate: &mut dyn FnMut(f32, &[u8], i32, u32, &mut u32, u8) -> u8,
) -> u8 {
    if count != 0 {
        let stride = key_size as usize;
        if time < read_f32(keys, 0) {
            return keys[4];
        }
        let last = (count as usize - 1) * stride;
        if time > read_f32(keys, last) {
            return keys[last + 4];
        }
        let mut idx = 0u32;
        return interpolate(time, keys, key_type, count, &mut idx, key_size);
    }
    global_byte
}
