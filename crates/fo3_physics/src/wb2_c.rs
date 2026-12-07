//! Continuation bundle WB2, geometry and mesh bodies.

/// The class-enum stream write: the name with its hash, each
/// item's name, hash and value, and finally the item count.
pub fn class_enum_write(
    name: usize,
    items: &[(usize, i32)],
    hash: &mut dyn FnMut(usize) -> u32,
    write_name: &mut dyn FnMut(usize, u32),
    write_int: &mut dyn FnMut(i32),
) {
    let h = hash(name);
    write_name(name, h);
    for (item_name, value) in items {
        let h = hash(*item_name);
        write_name(*item_name, h);
        write_int(*value);
    }
    write_int(items.len() as i32);
}

/// The traverse-node visit: mark the node with flag 4; when its
/// name matches the global, set the definition's field byte to
/// 0x19 on member 2.
pub fn traverse_node_visit(
    node: usize,
    global_name: usize,
    get_flags: &mut dyn FnMut(usize) -> u32,
    set_flags: &mut dyn FnMut(usize, u32),
    name_of: &mut dyn FnMut(usize) -> usize,
    member_of: &mut dyn FnMut(usize, i32) -> usize,
    definition_offset: &mut dyn FnMut() -> usize,
    write_byte: &mut dyn FnMut(usize, u8),
) {
    let flags = get_flags(node);
    if (flags & 4) == 0 {
        set_flags(node, flags | 4);
        if name_of(node) == global_name {
            let member = member_of(node, 2);
            let offset = definition_offset();
            write_byte(member + offset, 0x19);
        }
    }
}

/// The AABB tree construction with reciprocal refinement: the
/// three vectors are stored, the reciprocal of the shuffled
/// third vector is refined by one Newton step into the fourth
/// slot, and the scalars are set (0x7fff variant).
pub fn aabb_tree_construct_refined(
    vectors: &[[f32; 4]; 3],
    shuffle_global: [f32; 4],
    shuffle: &mut dyn FnMut(&[f32; 4], &[f32; 4]) -> [f32; 4],
    out: &mut [[f32; 4]; 4],
    scalars: &mut [i32; 3],
) {
    *out = [vectors[0], vectors[1], vectors[2], [0.0; 4]];
    let v = vectors[2];
    let shuffled = shuffle(&v, &shuffle_global);
    let mut r = [0.0f32; 4];
    for i in 0..4 {
        r[i] = 1.0 / shuffled[i];
    }
    let mut refined = [0.0f32; 4];
    for i in 0..4 {
        let r2 = r[i] * shuffled[i] * r[i];
        refined[i] = (r[i] + r[i]) - r2;
    }
    out[3] = refined;
    scalars[0] = 0;
    scalars[1] = 0;
    scalars[2] = 0x7fff;
}

/// The iterative tree traversal with an explicit stack: leaf
/// nodes (high flag) pop the stack; internal nodes descend to
/// the child and push the sibling.
pub fn aabb_tree_traverse(
    root: usize,
    flags_of: &mut dyn FnMut(usize) -> u32,
    child_of: &mut dyn FnMut(usize) -> usize,
    sibling_of: &mut dyn FnMut(usize) -> i32,
    get_node: &mut dyn FnMut(usize) -> usize,
) {
    if root == 0 {
        return;
    }
    let mut node = root;
    let mut stack: Vec<usize> = Vec::new();
    loop {
        if flags_of(node) & 0x8000_0000 != 0 {
            if stack.is_empty() {
                break;
            }
            node = stack.pop().unwrap();
            continue;
        }
        node = get_node(child_of(node));
        let sibling_index = sibling_of(node);
        let sibling = if sibling_index != 0x7fff_ffff {
            get_node(sibling_index as usize)
        } else {
            0
        };
        stack.push(sibling);
    }
}

/// The unit-vector test: the largest absolute component must
/// be within the tolerance of 1.
pub fn is_unit_vector(v: &[f32; 3], tolerance: f32) -> i32 {
    let a = [v[0].abs(), v[1].abs(), v[2].abs()];
    let mut max_abs = if a[0] > a[1] { a[0] } else { a[1] };
    if a[2] > max_abs {
        max_abs = a[2];
    }
    let deviation = (max_abs - 1.0).abs();
    if deviation < tolerance {
        return 1;
    }
    0
}

/// The OBB volume: orthonormalize the axes, compute extents,
/// return y * x * z of the extents.
pub fn obb_volume(
    axes: &[[f32; 4]; 3],
    compute: &mut dyn FnMut(&[[f32; 4]; 3]) -> [f32; 4],
    normalize: &mut dyn FnMut(&mut [f32; 4]),
    dot: &mut dyn FnMut(&[f32; 4], &[f32; 4]) -> f32,
) -> f32 {
    let mut tmp = *axes;
    normalize(&mut tmp[0]);
    let projection = dot(&tmp[0], &axes[1]);
    for i in 0..4 {
        tmp[1][i] = axes[1][i] - projection * axes[0][i];
    }
    normalize(&mut tmp[1]);
    tmp[2] = [
        tmp[0][1] * tmp[1][2] - tmp[0][2] * tmp[1][1],
        tmp[0][2] * tmp[1][0] - tmp[0][0] * tmp[1][2],
        tmp[0][0] * tmp[1][1] - tmp[0][1] * tmp[1][0],
        0.0,
    ];
    normalize(&mut tmp[2]);
    let extents = compute(&tmp);
    extents[1] * extents[0] * extents[2]
}

/// The cube box build: the radius vector broadcasts the longest
/// extent axis; lower and upper are center minus/plus radius.
pub fn cube_box_build(
    extent: [f32; 4],
    center: [f32; 4],
    longest_axis: usize,
    global_w: f32,
) -> ([f32; 4], [f32; 4]) {
    let size = extent[longest_axis];
    let radius = [size, size, size, global_w];
    let mut lower = [0.0f32; 4];
    let mut upper = [0.0f32; 4];
    for i in 0..4 {
        lower[i] = center[i] - radius[i];
        upper[i] = center[i] + radius[i];
    }
    (lower, upper)
}

/// The three-centroid average with the global scale.
pub fn centroid_average(a: [f32; 4], b: [f32; 4], c: [f32; 4], scale: f32) -> [f32; 4] {
    let mut out = [0.0f32; 4];
    for i in 0..4 {
        out[i] = (a[i] + b[i] + c[i]) * scale;
    }
    out
}

/// The four-vector average: (c + d) + (a + b), scaled.
pub fn four_vector_average(a: [f32; 4], b: [f32; 4], c: [f32; 4], d: [f32; 4], scale: f32) -> [f32; 4] {
    let mut out = [0.0f32; 4];
    for i in 0..4 {
        out[i] = ((c[i] + d[i]) + (a[i] + b[i])) * scale;
    }
    out
}

/// The nearest-distance update: the pair midpoint against the
/// stored vector; a closer squared distance replaces the best
/// and the tag. Always returns 1.0.
pub fn update_nearest_distance(
    pair: &[[f32; 4]; 2],
    own: [f32; 4],
    half_vector: [f32; 4],
    best: &mut f32,
    tag: &mut usize,
    pair_id: usize,
) -> f32 {
    let mut d = [0.0f32; 4];
    for i in 0..4 {
        let mid = (pair[0][i] + pair[1][i]) * half_vector[i];
        d[i] = own[i] - mid;
        d[i] = d[i] * d[i];
    }
    let dist_sq = d[2] + (d[1] + d[0]);
    if dist_sq < *best {
        *best = dist_sq;
        *tag = pair_id;
    }
    1.0
}

/// The mesh error check: with reporting on and an error
/// present, the message is built and reported; a true report
/// result breaks. Returns whether there was no error.
pub fn mesh_check_error(
    report: bool,
    get_error: &mut dyn FnMut(i32) -> i32,
    build_message: &mut dyn FnMut(),
    report_message: &mut dyn FnMut() -> bool,
    debug_break: &mut dyn FnMut(),
    destroy_message: &mut dyn FnMut(),
) -> bool {
    let error = get_error(1);
    if report && error != 0 {
        build_message();
        if report_message() {
            debug_break();
        }
        destroy_message();
    }
    error == 0
}

/// The not-implemented report: build the message, report it,
/// break when the report returns true, destroy, return zero.
pub fn report_not_implemented(
    build: &mut dyn FnMut(),
    message: &mut dyn FnMut() -> bool,
    debug_break: &mut dyn FnMut(),
    destroy: &mut dyn FnMut(),
) -> i32 {
    build();
    if message() {
        debug_break();
    }
    destroy();
    0
}

/// The generic append-with-growth used by the item and int
/// arrays: capacity doubles unless the new size exceeds it.
pub fn append_with_growth(
    count: &mut i32,
    cap_bits: u32,
    add: i32,
    element_size: i32,
    grow: &mut dyn FnMut(i32, i32),
    copy_items: &mut dyn FnMut(i32, i32),
) {
    let new_count = *count + add;
    if (cap_bits & 0x3fff_ffff) < (new_count as u32) {
        let mut new_cap = ((cap_bits & 0x3fff_ffff) * 2) as i32;
        if new_count >= new_cap {
            new_cap = new_count;
        }
        grow(new_cap, element_size);
    }
    copy_items(*count, add);
    *count = new_count;
}

/// The state block copy: ten fields in order; returns this.
pub fn state_block_copy(dst: &mut [usize; 10], src: &[usize; 10]) -> usize {
    *dst = *src;
    dst.as_ptr() as usize
}

/// Frees every item with the given size, then zeroes the length
/// and both extra words.
pub fn free_all_items(items: &[usize], size: i32, state: &mut [i32; 3], free: &mut dyn FnMut(usize, i32)) {
    for item in items {
        free(*item, size);
    }
    state[0] = 0;
    state[1] = 0;
    state[2] = 0;
}

/// The array assign: grow when the capacity is short (returning
/// the old buffer unless it is owned), then copy the pointers.
pub fn array_assign(
    capacity: i32,
    cap_state: u32,
    data: usize,
    source_count: i32,
    source_data: usize,
    return_memory: &mut dyn FnMut(usize, i32),
    allocate: &mut dyn FnMut(i32) -> usize,
    copy_ptrs: &mut dyn FnMut(usize, usize, i32),
    state: &mut [i32; 2],
) {
    let mut data = data;
    if capacity < source_count {
        if (cap_state & 0x8000_0000) == 0 {
            return_memory(data, capacity * 8);
        }
        let req_bytes = source_count * 8;
        data = allocate(req_bytes);
        state[1] = req_bytes / 8;
    }
    state[0] = source_count;
    copy_ptrs(data, source_data, source_count);
}

/// The clear-and-free buffer: capture the flags, zero the
/// count, free unless owned, set the owned state and null the
/// data.
pub fn clear_and_free_buffer(
    data: usize,
    flags: u32,
    count_word: &mut i32,
    state_word: &mut u32,
    data_slot: &mut usize,
    free: &mut dyn FnMut(usize, u32),
) {
    *count_word = 0;
    if (flags & 0x8000_0000) == 0 {
        free(data, (flags & 0x3fff_ffff) * 4);
    }
    *state_word = 0x8000_0000;
    *data_slot = 0;
}

/// The align-scene accumulation: when the pose collection
/// fails, 1; otherwise the identity-based accumulation of each
/// pose's clamped matrix; returns 0.
pub fn align_scene_accumulate(
    source: usize,
    index: i32,
    collect: &mut dyn FnMut(usize) -> Option<Vec<Vec<usize>>>,
    set_identity: &mut dyn FnMut(),
    apply: &mut dyn FnMut(usize),
) -> i32 {
    let poses = match collect(source) {
        Some(p) => p,
        None => return 1,
    };
    set_identity();
    for matrices in &poses {
        let count = matrices.len() as i32;
        let idx = if index < count { index } else { count - 1 };
        apply(matrices[idx as usize]);
    }
    0
}

/// The stream dispatch creation: with flags, classify and pick
/// the 56- or 64-byte maker; without flags, the 64-byte maker
/// with zero flags.
pub fn stream_dispatch_make(
    first: usize,
    second: usize,
    context: usize,
    flags: u32,
    classify: &mut dyn FnMut(usize, usize, usize) -> i32,
    make56: &mut dyn FnMut(usize, usize, usize, u32) -> usize,
    make64: &mut dyn FnMut(usize, usize, usize, u32) -> usize,
) -> usize {
    if flags != 0 {
        match classify(second, first, context) {
            1 => return make56(second, first, context, flags),
            0 | 2 => return make64(second, first, context, flags),
            _ => return 0,
        }
    }
    make64(second, first, context, 0)
}

/// The field swap: the nibbles of byte 0x0a swap, bytes 8 and 9
/// swap, the words at index 0 and (b8 + b9 − 1) swap using the
/// NEW byte values, and when the two bytes AND to 2 the words
/// at byte offsets 2 and 4 swap.
pub fn swap_fields(data: &mut [u8]) {
    let nib = data[0x0a];
    data[0x0a] = (nib << 4) | (nib >> 4);
    data.swap(8, 9);
    let b08 = data[8];
    let b09 = data[9];
    let index = ((b08 as usize) + (b09 as usize) - 1) * 2;
    let first = [data[0], data[1]];
    let temp = [data[index], data[index + 1]];
    data[0] = temp[0];
    data[1] = temp[1];
    data[index] = first[0];
    data[index + 1] = first[1];
    if (b08 & b09) == 2 {
        let a = [data[2], data[3]];
        data[2] = data[4];
        data[3] = data[5];
        data[4] = a[0];
        data[5] = a[1];
    }
}

/// The shape collection call: for each pair, the second entry's
/// object receives slot 7 with the argument; then this object
/// receives slot 0 with 1.
pub fn shape_collection_call(
    object: usize,
    entries: &[usize],
    count: i32,
    arg: i32,
    call_entry: &mut dyn FnMut(usize, i32),
    call_self: &mut dyn FnMut(usize, i32),
) {
    for i in 0..count {
        call_entry(entries[(i as usize) * 2 + 1], arg);
    }
    call_self(object, 1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_check() {
        assert_eq!(is_unit_vector(&[1.0, 0.0, 0.0], 0.01), 1);
        assert_eq!(is_unit_vector(&[2.0, 0.0, 0.0], 0.01), 0);
    }

    #[test]
    fn nearest_update() {
        let mut best = 10.0;
        let mut tag = 0;
        let pair = [[0.0; 4], [2.0, 0.0, 0.0, 0.0]];
        let r = update_nearest_distance(&pair, [0.0; 4], [0.5; 4], &mut best, &mut tag, 42);
        assert_eq!(r, 1.0);
        assert_eq!(best, 1.0);
        assert_eq!(tag, 42);
    }
}
