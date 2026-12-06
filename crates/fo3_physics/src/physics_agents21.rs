//! Transform-agent dispatch bodies and mesh-welding utility
//! bodies (normals, splices, record sort, key insertion).

/// A four-float vector value.
pub type Vec4 = [f32; 4];

/// The transform closest-points body: compose the child transform
/// from the body's motion state and the shape's motion transform,
/// build the child body pointing at the contained shape, and call
/// the agent.
pub fn transform_closest_points(
    body_a: usize,
    body_b: usize,
    input: usize,
    collector: usize,
    motion_state: usize,
    shape_motion_transform: usize,
    contained_shape: usize,
    agent: usize,
    compose: &mut dyn FnMut(usize, usize, &mut [f32; 16]),
    agent_call: &mut dyn FnMut(usize, usize, usize, usize, usize),
) {
    let mut transform = [0f32; 16];
    compose(motion_state, shape_motion_transform, &mut transform);
    let transform_addr = &transform as *const [f32; 16] as usize;
    // Child body fields: motion state = the local transform, parent
    // = body A, shape = contained shape, key = 0 — passed through
    // the seam as the composed values.
    agent_call(agent, transform_addr, body_a, contained_shape, collector);
    let _ = (body_b, input);
}

/// The dispatch-data block: temp pointer at 8, input at 0x0c, the
/// object's word at 0x14 first, zero at 4.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct DispatchData {
    pub word_0x00: usize,
    pub word_0x04: i32,
    pub temp: usize,
    pub input: usize,
}

/// Builds the temp transform and the dispatch data, then calls
/// the handler's dispatch with the three arguments.
pub fn transform_dispatch(
    input: usize,
    object: usize,
    object_transform: usize,
    input_transform: usize,
    object_word_0x14: usize,
    handler: usize,
    a1: i32,
    a2: i32,
    a3: i32,
    compose: &mut dyn FnMut(usize, usize, &mut [f32; 12]),
    dispatch: &mut dyn FnMut(usize, &DispatchData, i32, i32, i32),
) {
    let mut temp = [0f32; 12];
    compose(input_transform, object_transform, &mut temp);
    let data = DispatchData {
        word_0x00: object_word_0x14,
        word_0x04: 0,
        temp: &temp as *const [f32; 12] as usize,
        input,
    };
    dispatch(handler, &data, a1, a2, a3);
    let _ = object;
}

/// The returning variant of the dispatch build.
pub fn transform_dispatch_returning(
    input: usize,
    object_transform: usize,
    input_transform: usize,
    object_word_0x14: usize,
    handler: usize,
    a1: i32,
    a2: i32,
    a3: i32,
    compose: &mut dyn FnMut(usize, usize, &mut [f32; 12]),
    dispatch: &mut dyn FnMut(usize, &DispatchData, i32, i32, i32) -> i32,
) -> i32 {
    let mut temp = [0f32; 12];
    compose(input_transform, object_transform, &mut temp);
    let data = DispatchData {
        word_0x00: object_word_0x14,
        word_0x04: 0,
        temp: &temp as *const [f32; 12] as usize,
        input,
    };
    dispatch(handler, &data, a1, a2, a3)
}

/// The wrapper call: the call data carries the fourth argument as
/// its value, the shared bound value and the descriptor address;
/// the worker is called with the first two arguments swapped.
pub fn transform_wrapper_call(
    first: usize,
    second: usize,
    third: u32,
    fourth: u32,
    bound_value: usize,
    descriptor: usize,
    worker: &mut dyn FnMut(usize, usize, u32, u32, usize, usize),
) {
    worker(second, first, third, fourth, bound_value, descriptor);
}

/// The blend interpolator update: exactly one interpolator takes
/// the accumulated path; more take the normalized single path;
/// the last time is always stored.
pub fn blend_update(
    count: u8,
    time: f32,
    target: usize,
    value: usize,
    last_time: &mut f32,
    update_accumulated: &mut dyn FnMut(f32, usize, usize) -> bool,
    normalize: &mut dyn FnMut(),
    update_single: &mut dyn FnMut(f32, usize, usize) -> bool,
) -> bool {
    let mut success = false;
    if count == 1 {
        success = update_accumulated(time, target, value);
    } else if count > 0 {
        normalize();
        success = update_single(time, target, value);
    }
    *last_time = time;
    success
}

/// The triangle welding check: fetch the child triangle; when the
/// degeneracy check passes (returns zero through the flag byte),
/// process the three edges accumulating into the result.
pub fn triangle_welding_check(
    key: usize,
    outer: usize,
    p3: usize,
    epsilon: f32,
    get_triangle: &mut dyn FnMut(usize, usize) -> (Vec4, Vec4, Vec4),
    degenerate: &mut dyn FnMut(&Vec4, &Vec4, &Vec4, f32) -> bool,
    process_edge: &mut dyn FnMut(usize, usize, i32, &mut i32, usize),
) -> i16 {
    let (v0, v1, v2) = get_triangle(key, outer);
    if degenerate(&v0, &v1, &v2, epsilon) {
        return 0;
    }
    let mut result = 0i32;
    for i in 0..3 {
        process_edge(outer, key, i, &mut result, p3);
    }
    result as i16
}

/// The triangle normal: difference edges, cross, normalize.
pub fn triangle_normal(a: &Vec4, b: &Vec4, c: &Vec4) -> Vec4 {
    let e0 = [b[0] - a[0], b[1] - a[1], b[2] - a[2], 0.0];
    let e1 = [c[0] - b[0], c[1] - b[1], c[2] - b[2], 0.0];
    let mut n = [
        e0[1] * e1[2] - e0[2] * e1[1],
        e0[2] * e1[0] - e0[0] * e1[2],
        e0[0] * e1[1] - e0[1] * e1[0],
        0.0,
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len != 0.0 {
        n[0] /= len;
        n[1] /= len;
        n[2] /= len;
    }
    n
}

/// The dihedral angle: normals of the two triangles sharing the
/// first edge, then atan2 of the cross/dot products.
pub fn dihedral_angle(vertices: &[Vec4; 4]) -> (f32, f32, f32) {
    let n_a = triangle_normal(&vertices[0], &vertices[1], &vertices[2]);
    let n_b = triangle_normal(&vertices[1], &vertices[0], &vertices[3]);
    let mut edge = [
        vertices[1][0] - vertices[0][0],
        vertices[1][1] - vertices[0][1],
        vertices[1][2] - vertices[0][2],
        0.0,
    ];
    let len = (edge[0] * edge[0] + edge[1] * edge[1] + edge[2] * edge[2]).sqrt();
    if len != 0.0 {
        edge[0] /= len;
        edge[1] /= len;
        edge[2] /= len;
    }
    let c = [
        edge[1] * n_a[2] - edge[2] * n_a[1],
        edge[2] * n_a[0] - edge[0] * n_a[2],
        edge[0] * n_a[1] - edge[1] * n_a[0],
        0.0,
    ];
    let sin = c[0] * n_b[0] + c[1] * n_b[1] + c[2] * n_b[2];
    let cos = n_b[0] * n_a[0] + n_b[1] * n_a[1] + n_b[2] * n_a[2];
    (sin, cos, sin.atan2(cos))
}

/// The transform-and-process check: get the transform; a
/// degenerate triangle writes zero to the out word and returns 1;
/// otherwise process the three edges and return whether any
/// returned 1.
pub fn check_transform_and_process(
    p1: usize,
    outer: usize,
    p3: usize,
    out_word: &mut i16,
    get_transform: &mut dyn FnMut(usize, usize) -> (Vec4, Vec4, Vec4),
    degenerate: &mut dyn FnMut(&Vec4, &Vec4, &Vec4, f32) -> bool,
    process_edge: &mut dyn FnMut(usize, usize, i32, usize, &mut i32) -> i32,
) -> i32 {
    let (v0, v1, v2) = get_transform(p1, outer);
    if degenerate(&v0, &v1, &v2, 1.0e-7) {
        *out_word = 0;
        return 1;
    }
    let mut result = 0i32;
    let mut local = 0i32;
    for i in 0..3 {
        let ret = process_edge(outer, p1, i, p3, &mut result);
        if ret == 1 {
            local = ret;
        }
    }
    *out_word = result as i16;
    local
}

/// The array splice: compute the new size, grow capacity, move
/// the tail, construct the inserted elements in place, and store
/// the new count. Elements are twelve bytes.
pub fn splice_elements(
    elements: &mut Vec<[u8; 12]>,
    index: i32,
    num_delete: i32,
    inserts: &[[u8; 12]],
    grow: &mut dyn FnMut(i32),
) {
    let count = elements.len() as i32;
    let new_size = count - num_delete + inserts.len() as i32;
    grow(new_size);
    let tail_start = (index + num_delete) as usize;
    let tail: Vec<[u8; 12]> = elements[tail_start..].to_vec();
    elements.truncate((index + inserts.len() as i32) as usize);
    elements.extend_from_slice(&tail);
    for (i, elem) in inserts.iter().enumerate() {
        elements[(index as usize) + i] = *elem;
    }
    debug_assert_eq!(elements.len() as i32, new_size);
}

/// The record quicksort: middle pivot record copied out, two
/// finger partition, recurse both sides.
pub fn record_quicksort(
    records: &mut [usize],
    left: i32,
    right: i32,
    less: &mut dyn FnMut(usize, usize) -> bool,
) {
    let mut i = left;
    let mut j = right;
    let pivot = records[((left + right) >> 1) as usize];
    loop {
        while less(records[i as usize], pivot) {
            i += 1;
        }
        while less(pivot, records[j as usize]) {
            j -= 1;
        }
        if j >= i {
            if j != i {
                records.swap(i as usize, j as usize);
            }
            j -= 1;
            i += 1;
        }
        if i > j {
            break;
        }
    }
    if left < j {
        record_quicksort(records, left, j, less);
    }
    if i < right {
        record_quicksort(records, i, right, less);
    }
}

/// A welding key: time and two payload floats.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeldingKey {
    pub t: f32,
    pub a: f32,
    pub b: f32,
}

/// Inserts a key: the insertion index is one past the first key
/// whose time is smaller, or the count when none is.
pub fn insert_welding_key(keys: &mut Vec<WeldingKey>, key: WeldingKey, insert_at: &mut dyn FnMut(&mut Vec<WeldingKey>, i32, WeldingKey)) {
    let mut n = keys.len() as i32;
    for i in 0..keys.len() {
        if keys[i].t < key.t {
            n = (i + 1) as i32;
            break;
        }
    }
    insert_at(keys, n, key);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_of_triangle() {
        let n = triangle_normal(&[0.0, 0.0, 0.0, 0.0], &[1.0, 0.0, 0.0, 0.0], &[1.0, 1.0, 0.0, 0.0]);
        assert_eq!(n, [0.0, 0.0, 1.0, 0.0]);
    }

    #[test]
    fn splice_moves_tail() {
        let mut v: Vec<[u8; 12]> = vec![[1; 12], [2; 12], [3; 12], [4; 12]];
        let mut grow = |_: i32| {};
        splice_elements(&mut v, 1, 1, &[[9; 12], [8; 12]], &mut grow);
        assert_eq!(v, vec![[1; 12], [9; 12], [8; 12], [3; 12], [4; 12]]);
    }

    #[test]
    fn record_sort() {
        let mut r = [4usize, 1, 3, 2];
        let mut less = |a: usize, b: usize| a < b;
        record_quicksort(&mut r, 0, 3, &mut less);
        assert_eq!(r, [1, 2, 3, 4]);
    }
}
