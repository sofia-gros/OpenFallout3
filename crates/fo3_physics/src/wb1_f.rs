//! Continuation bundle WB1, constraint and dynamics bodies.

/// The ray-context setup: the out context is stored in the
/// global sink, the four argument addresses are recorded, and
/// the out context is returned.
pub fn ray_context_setup(out_b: usize, addrs: [usize; 4], sink: &mut usize, record: &mut [usize; 4]) -> usize {
    *sink = out_b;
    *record = addrs;
    out_b
}

/// The multisphere ray query: set up the two key contexts, run
/// the helper, and store whether its result is not −1.
pub fn multisphere_ray_query(
    spheres: usize,
    disp: usize,
    input: usize,
    p3: usize,
    setup: &mut dyn FnMut(usize, usize, usize) -> usize,
    helper: &mut dyn FnMut(usize, usize, usize, usize, usize, usize) -> i32,
) -> bool {
    let r = setup(input, spheres, disp);
    let v = helper(spheres, input, r, p3, 0, 0);
    v != -1
}

/// The sampled-heightfield local: table pointer, the argument's
/// word at 4, and the argument itself; the call also receives
/// the member value and zero.
pub fn sampled_heightfield_call(
    a1: i32,
    a2: i32,
    arg3: usize,
    arg3_word4: usize,
    table: usize,
    member_value: f32,
    call: &mut dyn FnMut(i32, i32, f32, f32, usize, usize, usize),
) {
    call(a1, a2, member_value, 0.0, table, arg3_word4, arg3);
}

/// The heightfield ray offset: the input's base is copied; when
/// the member at 0x24 is positive the offset is negated; both y
/// fields gain the offset; the worker call follows.
pub fn heightfield_ray_offset(
    f30: f32,
    f34: f32,
    member_0x24: f32,
    base_y: f32,
    base_end_y: f32,
    arg2: usize,
    arg3: usize,
    call: &mut dyn FnMut(f32, f32, usize, bool, f32, usize),
) {
    let mut a = f30;
    if member_0x24 > 0.0 {
        a = -a;
    }
    let y = base_y + a;
    let end_y = base_end_y + a;
    call(y, end_y, arg2, true, f34, arg3);
}

/// The tri-sampled key lookup: the virtual call gets the limit
/// (b − 0x24); out-of-range results give −1; the inline object
/// case clears the field and returns n + 0x24, otherwise the
/// field stores n and the result is 0x30.
pub fn tri_sampled_key(
    object: usize,
    owner: usize,
    a: i32,
    b: i32,
    field_0x1c: &mut i32,
    virtual6: &mut dyn FnMut(usize, i32, i32) -> i32,
) -> i32 {
    let limit = b - 0x24;
    let n = virtual6(object, a, limit);
    if n < 0 || n > limit {
        return -1;
    }
    if object == owner + 0x24 {
        *field_0x1c = 0;
        return n + 0x24;
    }
    *field_0x1c = n;
    0x30
}

/// The unary-action sweep: the global array's size is
/// re-evaluated every iteration; non-null elements are called.
pub fn unary_action_sweep(
    array: usize,
    size: &mut dyn FnMut(usize) -> u32,
    element_at: &mut dyn FnMut(usize, u32) -> usize,
    call_element: &mut dyn FnMut(usize),
) {
    let mut i = 0u32;
    while i < size(array) {
        let e = element_at(array, i);
        if e != 0 {
            call_element(e);
        }
        i += 1;
    }
}

/// Swaps the three ints with the argument's three ints.
pub fn swap_three_ints(own: &mut [i32; 3], other: &mut [i32; 3]) {
    for i in 0..3 {
        let t = own[i];
        own[i] = other[i];
        other[i] = t;
    }
}

/// Appends an item: the three values plus the counter's current
/// value (post-incremented).
pub fn append_callback_item(counter: &mut i32, a: i32, b: i32, c: i32) -> [i32; 4] {
    let item = [a, b, c, *counter];
    *counter += 1;
    item
}

/// The end-of-step callback construction values: eleven words
/// with the sentinel 0x80000000 at positions 4, 7 and 10.
pub fn end_of_step_callback_values() -> [i32; 11] {
    let mut v = [0i32; 11];
    v[4] = i32::MIN;
    v[7] = i32::MIN;
    v[10] = i32::MIN;
    v
}

/// Decrements every byte above the threshold (except the 0xff
/// sentinel), scanning in reverse.
pub fn decrement_bytes_above(bytes: &mut [u8], threshold: u32) {
    let mut i = bytes.len() as i32 - 1;
    while i >= 0 {
        let c = bytes[i as usize];
        if c != 0xff && (c as i32) > (threshold as i32) {
            bytes[i as usize] -= 1;
        }
        i -= 1;
    }
}

/// Walks the constraint chain while the node type is at least
/// 23, OR-ing each node's call result.
pub fn constraint_chain_walk(
    first_node: usize,
    payload: usize,
    node_type: &mut dyn FnMut(usize) -> i32,
    node_next: &mut dyn FnMut(usize) -> usize,
    node_call: &mut dyn FnMut(usize, usize) -> i32,
) -> i32 {
    let mut node = first_node;
    let mut result = 0;
    while node_type(node) >= 23 {
        result |= node_call(node, payload);
        node = node_next(node);
    }
    result
}

/// The parametric-curve slot sweep: six slots starting at +0x88;
/// each non-null slot is passed to the global handler with the
/// data and second argument (the third argument is not used).
pub fn parametric_curve_slots(
    slots: &[usize; 6],
    data: usize,
    a2: usize,
    handler: usize,
    call: &mut dyn FnMut(usize, usize, usize, usize),
) {
    for slot in slots {
        if *slot != 0 {
            call(handler, *slot, data, a2);
        }
    }
}

/// The point-to-path data fill: six words written into the
/// target in the recorded order.
pub fn point_to_path_fill(target: &mut [i32; 6], owner_plus_0x0c: i32) {
    target[4] = owner_plus_0x0c;
    target[5] = 0xc;
    target[0] = 0;
    target[1] = 0x180;
    target[2] = 7;
    target[3] = 8;
}

/// The point-to-path destroy: install the first table, release
/// the object reference when present, install the base table.
pub fn point_to_path_destroy(
    object_ref: usize,
    table: &mut usize,
    table_first: usize,
    table_base: usize,
    remove_reference: &mut dyn FnMut(usize),
) {
    *table = table_first;
    if object_ref != 0 {
        remove_reference(object_ref);
    }
    *table = table_base;
}

/// The constraint info pair: with the flag set, writes (count,
/// size) as (out[1], out[0]); otherwise both zero.
pub fn constraint_info(flag: u8, out: &mut [i32; 2], count_value: i32, size_value: i32) {
    if flag != 0 {
        out[1] = count_value;
        out[0] = size_value;
    } else {
        out[1] = 0;
        out[0] = 0;
    }
}

/// The two-transform validity check (short-circuit AND of the
/// two 0.001-tolerance checks).
pub fn two_transforms_valid(
    first: usize,
    second: usize,
    is_valid: &mut dyn FnMut(usize, f32) -> bool,
) -> bool {
    is_valid(first, 0.001) && is_valid(second, 0.001)
}

/// The ball-socket chain construction values, followed by the
/// bridge-atom initialization call.
pub fn ballsocket_chain_values(init_bridge: &mut dyn FnMut()) -> [f32; 4] {
    let values = [0.6, 1.0, 1.1920929e-08, 0.1];
    init_bridge();
    values
}

/// The powered chain construction values (offsets 0x24..0x3c),
/// followed by the link initialization call.
pub fn powered_chain_values(init_link: &mut dyn FnMut()) -> [f32; 7] {
    let values = [0.6, 1.0, 1.1920929e-08, 1.0, 1.1920929e-08, 1.0, 0.1];
    init_link();
    values
}

/// The chain-instance construction: store the data, add its
/// reference, zero both actor entries, create the action.
pub fn chain_instance_construct(
    data: usize,
    entries: &mut [usize; 2],
    add_ref: &mut dyn FnMut(usize),
    make_action: &mut dyn FnMut(usize) -> usize,
    object: usize,
    action_slot: &mut usize,
) {
    add_ref(data);
    *entries = [0, 0];
    *action_slot = make_action(object);
}

/// The powered-chain data transform: the out block takes
/// z*s1, w*s1, y, pointA and pointB; the destination takes
/// s2 * x.
pub fn powered_chain_transform(
    src: &[f32; 6],
    s: &[f32; 3],
    out: &mut [f32; 5],
    dst_h: &mut f32,
) {
    out[0] = src[2] * s[1];
    out[1] = src[3] * s[1];
    out[2] = src[1];
    out[3] = src[4];
    out[4] = src[5];
    *dst_h = s[2] * src[0];
}

/// The powered-chain stride computation.
pub fn powered_chain_stride(size: i32) -> (i32, i32) {
    let mut stride = size * 6;
    let result_stride = stride;
    stride += size * 2;
    let aligned = (size + 3) & !3;
    (result_stride, aligned + stride * 8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_pairs() {
        let mut out = [0; 2];
        constraint_info(1, &mut out, 6, 0x30);
        assert_eq!(out, [0x30, 6]);
        constraint_info(0, &mut out, 6, 0x30);
        assert_eq!(out, [0, 0]);
    }

    #[test]
    fn stride_math() {
        assert_eq!(powered_chain_stride(4), (24, 4 + 32 * 8));
    }
}
