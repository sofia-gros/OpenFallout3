//! Continuation bundle WB1, filters, shapes and misc bodies.

/// The list-agent-3 input: the shape type is queried from the
/// collidable's shape, the input block is filled in field order,
/// and the worker runs on the context.
pub fn list_agent3_input(
    context: i32,
    a: i32,
    collidable: usize,
    b: i32,
    c: i32,
    d: i32,
    get_shape_type: &mut dyn FnMut(usize) -> i32,
    call: &mut dyn FnMut(i32, i32, usize, i32, i32, i32, i32),
) {
    let shape_type = get_shape_type(collidable);
    call(context, a, collidable, b, c, shape_type, d);
}

/// The 1-n machine update: run the update, store result and the
/// saved value into the out block, return the result.
pub fn machine_1n_update(
    saved_value: i32,
    value: i32,
    out: &mut [i32; 2],
    update: &mut dyn FnMut(i32, i32) -> i32,
) -> i32 {
    let result = update(saved_value, value);
    out[0] = result;
    out[1] = saved_value;
    result
}

/// The item-stack pop loop: while the count is nonzero, take the
/// top item and call with item + base − 0x80 (the callee consumes
/// it).
pub fn item_stack_drain(
    stack: usize,
    a: i32,
    b: i32,
    count: &mut dyn FnMut(usize) -> i32,
    item_at: &mut dyn FnMut(usize, i32) -> i32,
    base: &mut dyn FnMut(usize) -> i32,
    call: &mut dyn FnMut(usize, i32, i32, i32),
) {
    if count(stack) != 0 {
        loop {
            let index = count(stack);
            let item = item_at(stack, index - 1);
            let arg = item + base(stack) - 0x80;
            call(stack, arg, a, b);
            if count(stack) == 0 {
                break;
            }
        }
    }
}

/// The index of the minimum of three values, with the original
/// comparison structure.
pub fn min_index_of_three(values: &[f32; 3]) -> (i32, f32) {
    if values[0] < values[1] {
        if values[0] < values[2] {
            return (0, values[0]);
        }
    } else if values[1] < values[2] {
        return (1, values[1]);
    }
    (2, values[2])
}

/// The default convex-list filter bit: index through the first
/// object's word 3 into the second object's table and extract
/// bit 9.
pub fn convex_list_filter_bit(p1: &[i32], p2: &[i32]) -> i32 {
    let idx = p1[3];
    let v = p2[(idx + 0x44) as usize] as u32;
    ((v >> 9) & 1) as i32
}

/// The group-filter mask merge: for each of the 32 bits, a set
/// bit in A ORs B into that mask and vice versa.
pub fn group_filter_merge_masks(masks: &mut [u32; 32], info_a: u32, info_b: u32) {
    for i in 0..32 {
        let mask = 1u32 << i;
        if info_a & mask != 0 {
            masks[i] |= info_b;
        }
        if info_b & mask != 0 {
            masks[i] |= info_a;
        }
    }
}

/// The group filter construction: mode 2, all 32 slots −1,
/// length zero.
pub fn group_filter_init(slots: &mut [i32; 32], mode: &mut i32, length: &mut i32) {
    *mode = 2;
    for slot in slots.iter_mut() {
        *slot = -1;
    }
    *length = 0;
}

/// Gets the object's value, then asks the owner (16 bytes before
/// this) whether the pair should collide; returns the input
/// pointer.
pub fn group_filter_get_and_dispatch(
    owner: usize,
    value: usize,
    data_value20: i32,
    input: i32,
    get_value: &mut dyn FnMut(i32) -> i32,
    should_collide: &mut dyn FnMut(usize, usize, i32, i32),
) -> usize {
    let result = get_value(input);
    should_collide(owner, value, data_value20, result);
    value
}

/// Installs the five group-filter table pointers in the recorded
/// order (slots 5, 4, 3, 2, 0).
pub fn group_filter_pointers_init(slots: &mut [usize; 6], tables: [usize; 5]) {
    slots[5] = tables[0];
    slots[4] = tables[1];
    slots[3] = tables[2];
    slots[2] = tables[3];
    slots[0] = tables[4];
}

/// The filter-list conjunction: filters are asked in REVERSE
/// order; the first disabled answer makes the whole query false.
pub fn filter_list_all_enabled(count: i32, is_enabled: &mut dyn FnMut(i32) -> bool) -> bool {
    let mut i = count - 1;
    while i >= 0 {
        if !is_enabled(i) {
            return false;
        }
        i -= 1;
    }
    true
}

/// The ray-caster reset: base destruction, four zeroed words,
/// returns this.
pub fn ray_caster_reset(object: usize, words: &mut [i32; 4], base_destroy: &mut dyn FnMut(usize)) -> usize {
    base_destroy(object);
    *words = [0; 4];
    object
}

/// The all-ray-hit sort gate: when more than one hit exists, the
/// sort runs over [0, count−1] with a zeroed flag word.
pub fn all_ray_hit_sort(count: i32, data: usize, sort: &mut dyn FnMut(usize, i32, i32, i32)) {
    if count > 1 {
        sort(data, 0, count - 1, 0);
    }
}

/// The simple-mesh stats: three named arrays are reported, then
/// the shared follow-up runs with the global class pointer.
pub fn simple_mesh_stats(
    collector: usize,
    vertices: usize,
    triangle_count: u32,
    material_ids: usize,
    global_class: usize,
    add_array: &mut dyn FnMut(usize, i32, usize, u32),
    follow_up: &mut dyn FnMut(usize, usize),
) {
    add_array(collector, 3, vertices, 3);
    add_array(collector, 3, triangle_count as usize, 3);
    add_array(collector, 3, material_ids, 3);
    follow_up(collector, global_class);
}

/// The convex-translate vertex fetch: the contained shape fills
/// the vertices, then the translation is added to each.
pub fn convex_translate_vertices(
    ids: &[u16],
    vertices: &mut [[f32; 4]],
    translation: [f32; 4],
    contained: &mut dyn FnMut(&[u16], &mut [[f32; 4]]),
) {
    contained(ids, vertices);
    for v in vertices.iter_mut() {
        for i in 0..4 {
            v[i] += translation[i];
        }
    }
}

/// The convex-translate support value: the member's support plus
/// the three-component dot product with the translation, summed
/// in the order z + (y + x).
pub fn convex_translate_support(a: &[f32; 4], translation: &[f32; 4], member_support: &mut dyn FnMut(&[f32; 4]) -> f32) -> f32 {
    let mut d = member_support(a);
    let m = [
        a[0] * translation[0],
        a[1] * translation[1],
        a[2] * translation[2],
        a[3] * translation[3],
    ];
    d += m[2] + (m[1] + m[0]);
    d
}

/// The convex-translate support point: the sub-shape writes the
/// point, then the translation is added.
pub fn convex_translate_support_point(
    a: usize,
    b: &mut [f32; 4],
    translation: [f32; 4],
    sub: &mut dyn FnMut(usize, &mut [f32; 4]),
) {
    sub(a, b);
    for i in 0..4 {
        b[i] += translation[i];
    }
}

/// The connectivity writer: append the count as a byte, then
/// every value as a short.
pub fn connectivity_write(
    values: &[i32],
    add_count: &mut dyn FnMut(u8),
    add_index: &mut dyn FnMut(u16),
) {
    add_count(values.len() as u8);
    for v in values {
        add_index(*v as u16);
    }
}

/// Extracts the strided column (elements 0, 4, 8) with a zero
/// fourth component.
pub fn convex_vertices_column(m: &[f32], out: &mut [f32; 4]) {
    out[0] = m[0];
    out[1] = m[4];
    out[2] = m[8];
    out[3] = 0.0;
}

/// Calls the worker with the two member pointers and the stored
/// float plus the delta.
pub fn convex_vertices_call(
    object: usize,
    a: usize,
    delta: f32,
    c: i32,
    stored_float: f32,
    call: &mut dyn FnMut(usize, usize, usize, f32, i32),
) {
    call(a, object + 0x20, object + 0x30, stored_float + delta, c);
}

/// The next-key computation: the max is the sum of the shape's
/// words at 0x24 and 0x18; key+1 wraps to −1 at the max.
pub fn convex_piece_next_key(key: i32, max_part_a: i32, max_part_b: i32) -> i32 {
    let max_key = max_part_a + max_part_b;
    let mut next = key + 1;
    if next >= max_key {
        next = -1;
    }
    next
}

/// The packed bit test: words hold 31 bits each; the header word
/// counts the leading entries.
pub fn convex_piece_bit_test(bits: &[u32], bit_index: u32) -> bool {
    let word_index = bit_index / 31;
    let bit_within = bit_index % 31;
    let mask = 1u32 << bit_within;
    (bits[(bits[0] + word_index + 1) as usize] & mask) != 0
}

/// Copies the vertices, stamping the sphere radius into each
/// fourth component; returns the destination.
pub fn copy_vertices_with_radius(src: &[[f32; 4]], dst: &mut [[f32; 4]], radius: f32) -> usize {
    for i in 0..src.len() {
        dst[i] = src[i];
        dst[i][3] = radius;
    }
    dst.as_ptr() as usize
}

/// The convex-piece destroy: two table installs (member pointer
/// first, then the class table), then the allocator free with
/// the stored size when flag bit 0 is set.
pub fn convex_piece_destroy(
    object: usize,
    size: i32,
    flags: u8,
    table_a: usize,
    table_b: usize,
    set_member: &mut dyn FnMut(usize, usize),
    set_table: &mut dyn FnMut(usize, usize),
    free: &mut dyn FnMut(usize, i32),
) -> usize {
    set_member(object, table_a);
    set_table(object, table_b);
    if flags & 1 != 0 {
        free(object, size);
    }
    object
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn min_index() {
        assert_eq!(min_index_of_three(&[3.0, 1.0, 2.0]), (1, 1.0));
        assert_eq!(min_index_of_three(&[1.0, 3.0, 2.0]), (0, 1.0));
        assert_eq!(min_index_of_three(&[3.0, 2.0, 1.0]), (2, 1.0));
        assert_eq!(min_index_of_three(&[2.0, 2.0, 1.0]), (2, 1.0));
    }

    #[test]
    fn bit_test_31() {
        let mut bits = [0u32; 4];
        bits[0] = 1;
        bits[2] = 1 << 5;
        assert!(convex_piece_bit_test(&bits, 5));
        assert!(!convex_piece_bit_test(&bits, 6));
    }
}
