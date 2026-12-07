//! Continuation bundle WB2, broadphase, filter and shape bodies.

/// The sweep pair export: grow the out array when short, set
/// its count, then emit every unflagged node in order.
pub fn sweep_pair_export(
    out_capacity: u32,
    length: i32,
    base: i32,
    node_flags: &[u32],
    grow: &mut dyn FnMut(i32, i32),
    set_count: &mut dyn FnMut(i32),
    emit: &mut dyn FnMut(i32, i32),
) {
    if (out_capacity & 0x3fff_ffff) < ((length - base) as u32) {
        grow(length - base, 0x20);
    }
    set_count(length - base);
    let mut pair_index = 0;
    for (i, flags) in node_flags.iter().enumerate() {
        if (flags & 1) == 0 {
            emit(i as i32, pair_index);
            pair_index += 1;
        }
    }
}

/// The cache overlap build: map each collidable to its node
/// through the broad-phase handle id, then run the worker.
pub fn cache_overlap_build(
    ids: &[i32],
    node_base: usize,
    call: &mut dyn FnMut(&[usize], u32),
    arg2: u32,
) {
    let nodes: Vec<usize> = ids.iter().map(|id| node_base + (*id as usize)).collect();
    call(&nodes, arg2);
}

/// The typed dispatcher pair loop: pairs are processed in
/// forward order while the counter decrements; enabled pairs
/// go to the handler for their type combination.
pub fn typed_dispatcher_pairs(
    pairs: &[(usize, usize, i32, i32)],
    is_enabled: &mut dyn FnMut(usize, usize) -> bool,
    add_pair: &mut dyn FnMut(i32, i32, i32),
) {
    let mut remaining = pairs.len() as i32;
    let mut index = 0;
    while {
        remaining -= 1;
        remaining >= 0
    } {
        let (a, b, type_a, type_b) = pairs[index];
        if is_enabled(a, b) {
            add_pair(type_a, type_b, index as i32);
        }
        index += 1;
    }
}

/// The recursive bit merge: OR the source bits into the
/// destination, then recurse into every entry pointing at the
/// destination.
pub fn merge_bits_recursive(
    bits: &mut [u32],
    entries: &[(u32, u32)],
    dst: u32,
    src: u32,
    depth: i32,
) {
    bits[dst as usize] |= bits[src as usize];
    for (field0, field4) in entries {
        if *field4 == dst {
            merge_bits_recursive(bits, entries, *field0, *field4, depth + 1);
        }
    }
}

/// The group filter query: container filter infos fall back to
/// the root collidable's info on the sentinel value.
pub fn group_filter_query(
    info_a: u32,
    info_b: u32,
    sentinel: u32,
    root_info: &mut dyn FnMut(bool) -> u32,
    should_collide: &mut dyn FnMut(u32, u32) -> bool,
) -> bool {
    let info_a = if info_a == sentinel { root_info(true) } else { info_a };
    let info_b = if info_b == sentinel { root_info(false) } else { info_b };
    should_collide(info_a, info_b)
}

/// The filter list destruction: release every filter, zero the
/// count, deallocate unless owned, reset the state and the
/// class table.
pub fn filter_list_destroy(
    data: &mut [usize],
    cap_state: i32,
    state: &mut [i32; 3],
    remove_reference: &mut dyn FnMut(usize),
    deallocate: &mut dyn FnMut(usize, i32),
    set_table: &mut dyn FnMut(usize),
    base_table: usize,
) {
    for slot in data.iter_mut() {
        if *slot != 0 {
            remove_reference(*slot);
        }
        *slot = 0;
    }
    state[0] = 0;
    if (cap_state & (0x8000_0000u32 as i32)) == 0 {
        deallocate(data.as_ptr() as usize, (cap_state & 0x3fff_ffff) * 4);
    }
    state[1] = 0;
    state[2] = 0x8000_0000u32 as i32;
    set_table(base_table);
}

/// The closest ray hit collect: only a closer source replaces
/// the stored hit, its chain and the last node.
pub fn closest_ray_hit_collect(
    src: &[f32; 8],
    dst: &mut [f32; 9],
    hit_fraction: &mut f32,
    node: usize,
    collect_reversed: &mut dyn FnMut(usize),
    last_of: &mut dyn FnMut(usize) -> usize,
) {
    if src[4] < dst[4] {
        dst[0] = src[0];
        dst[1] = src[1];
        dst[2] = src[2];
        dst[3] = src[3];
        dst[4] = src[4];
        dst[5] = src[5];
        dst[6] = src[6];
        dst[7] = src[7];
        collect_reversed(node);
        dst[8] = last_of(node) as f32;
        *hit_fraction = src[4];
    }
}

/// Finds the first non-degenerate triangle index, or −1.
pub fn first_non_degenerate(
    triangles: &[[i32; 3]],
    vertices: &[[f32; 4]],
    global: usize,
    is_degenerate: &mut dyn FnMut(&[f32; 4], &[f32; 4], &[f32; 4], usize) -> bool,
) -> i32 {
    for (i, tri) in triangles.iter().enumerate() {
        if !is_degenerate(&vertices[tri[0] as usize], &vertices[tri[1] as usize], &vertices[tri[2] as usize], global) {
            return i as i32;
        }
    }
    -1
}

/// Finds the next non-degenerate triangle after the old key,
/// or the all-ones sentinel.
pub fn next_non_degenerate(
    triangles: &[[i32; 3]],
    vertices: &[[f32; 4]],
    old_key: u32,
    global: usize,
    is_degenerate: &mut dyn FnMut(&[f32; 4], &[f32; 4], &[f32; 4], usize) -> bool,
) -> u32 {
    let mut i = (old_key as i32) + 1;
    while (i as usize) < triangles.len() {
        let tri = &triangles[i as usize];
        if !is_degenerate(&vertices[tri[0] as usize], &vertices[tri[1] as usize], &vertices[tri[2] as usize], global) {
            return i as u32;
        }
        i += 1;
    }
    0xffff_ffff
}

/// Builds a triangle shape in the caller's buffer and sets its
/// three vertices from the triangle's indices.
pub fn get_triangle_shape(
    buffer: usize,
    radius: f32,
    welding_info: i32,
    welding_type: i32,
    vertices: &[[f32; 4]],
    tri: [i32; 3],
    construct: &mut dyn FnMut(usize, f32, i32, i32),
    set_vertex: &mut dyn FnMut(usize, i32, &[f32; 4]),
) -> usize {
    construct(buffer, radius, welding_info, welding_type);
    for k in 0..3 {
        set_vertex(buffer, k as i32, &vertices[tri[k] as usize]);
    }
    buffer
}

/// The MOPP BV tree process: build the body from the cd-body
/// and the contained shape, then run the VM call.
pub fn mopp_bvtree_process(
    cd_body: usize,
    cd_body_field: usize,
    child: usize,
    member_0x10: usize,
    input: usize,
    collector: usize,
    vm_call: &mut dyn FnMut(usize, usize, usize, [usize; 4], usize),
) {
    let container = if child != 0 { child } else { 0 };
    let body = [child, 0, cd_body_field, cd_body];
    vm_call(container, member_0x10, input, body, collector);
}

/// The convex-translate ray cast: shift the ray by the
/// translation, cast against the contained shape between the
/// level changes, and set key 0 on a hit.
pub fn convex_translate_raycast(
    from: [f32; 4],
    to: [f32; 4],
    translation: [f32; 4],
    change_level: &mut dyn FnMut(i32),
    ray_cast: &mut dyn FnMut([f32; 4], [f32; 4]) -> bool,
    set_key: &mut dyn FnMut(i32),
) -> bool {
    let sub_from = [
        from[0] - translation[0],
        from[1] - translation[1],
        from[2] - translation[2],
        from[3] - translation[3],
    ];
    let sub_to = [
        to[0] - translation[0],
        to[1] - translation[1],
        to[2] - translation[2],
        to[3] - translation[3],
    ];
    change_level(1);
    let hit = ray_cast(sub_from, sub_to);
    change_level(-1);
    if hit {
        set_key(0);
    }
    hit
}

/// The convex vertices gather: each id selects a bundle and a
/// lane; the output takes the three lane values and the id in
/// its w.
pub fn convex_vertices_gather(
    ids: &[i32],
    bundles: &[([f32; 4], [f32; 4], [f32; 4])],
    out: &mut [[f32; 4]],
) {
    for (k, id) in ids.iter().enumerate() {
        let bundle = &bundles[(*id >> 2) as usize];
        let lane = (*id & 3) as usize;
        out[k] = [bundle.0[lane], bundle.1[lane], bundle.2[lane], *id as f32];
    }
}

/// The convex vertices expansion into the flat array.
pub fn convex_vertices_expand(
    bundles: &[([f32; 4], [f32; 4], [f32; 4])],
    count: i32,
    out: &mut Vec<[f32; 4]>,
) {
    out.clear();
    for i in 0..count {
        let a = (i / 4) as usize;
        let b = (i & 3) as usize;
        let bundle = &bundles[a];
        out.push([bundle.0[b], bundle.1[b], bundle.2[b], 0.0]);
    }
}

/// The shape transform sequence: get vertices, transform the
/// points, rebuild from them, transform the plane equations.
pub fn convex_vertices_transform(
    get_vertices: &mut dyn FnMut(),
    transform_points: &mut dyn FnMut(),
    rebuild: &mut dyn FnMut(),
    transform_planes: &mut dyn FnMut(),
) {
    get_vertices();
    transform_points();
    rebuild();
    transform_planes();
}

/// The display geometry statistics: three "Stream" arrays, the
/// display mesh child, and the shared follow-up.
pub fn display_geometry_stats(
    collector: usize,
    streams: [usize; 3],
    display_mesh: usize,
    global_class: usize,
    add_array: &mut dyn FnMut(usize, usize),
    add_child: &mut dyn FnMut(usize, usize, i32),
    follow_up: &mut dyn FnMut(usize, usize),
) {
    for stream in streams {
        add_array(collector, stream);
    }
    add_child(collector, display_mesh, 0);
    follow_up(collector, global_class);
}

/// The convex piece gather (reverse): each index selects a
/// matrix and one of its last three rows; the output's fourth
/// word is overwritten with the index pattern.
pub fn convex_piece_gather(
    indices: &[u16],
    matrices: &[[[f32; 4]; 5]],
    out: &mut [[f32; 4]],
) {
    for k in (0..indices.len()).rev() {
        let index = indices[k] as i32;
        let matrix = &matrices[(index / 3) as usize];
        let row = &matrix[(index % 3 + 2) as usize];
        out[k] = *row;
        out[k][3] = f32::from_bits((index as u32) | 0x3f00_0000);
    }
}

/// The LOD range load sequence.
pub fn lod_range_load(
    count: u32,
    load_base: &mut dyn FnMut(),
    load_center: &mut dyn FnMut(),
    allocate: &mut dyn FnMut(u32),
    load_range: &mut dyn FnMut(u32),
) {
    load_base();
    load_center();
    allocate(count);
    for i in 0..count {
        load_range(i);
    }
}

/// The mesh shape audit: zero scaling gives −1; a
/// non-degenerate first triangle gives 0; otherwise the second
/// virtual decides.
pub fn mesh_shape_audit(
    scaling_z_bits: u32,
    get_triangle: &mut dyn FnMut() -> [usize; 3],
    is_degenerate: &mut dyn FnMut(&[usize; 3]) -> bool,
    second_virtual: &mut dyn FnMut() -> i32,
) -> i32 {
    if scaling_z_bits == 0 {
        return -1;
    }
    let triangle = get_triangle();
    if !is_degenerate(&triangle) {
        return 0;
    }
    second_virtual()
}

/// The paged element access: page from the key's high bits,
/// element from the low bits, sized 1 or 2 bytes.
pub fn paged_element_get(
    key: u32,
    shift: i32,
    page_data: usize,
    capacity: u32,
    elem_size: u8,
    read_byte: &mut dyn FnMut(usize) -> i32,
    read_short: &mut dyn FnMut(usize) -> i32,
) -> i32 {
    if page_data != 0 {
        let p = page_data + ((key & (0xffff_ffffu32 >> shift)) * capacity) as usize;
        if elem_size == 1 {
            return read_byte(p);
        }
        return read_short(p);
    }
    -1
}

/// Expands the AABB by one scaled, transformed vertex.
pub fn expand_aabb_with_vertex(
    vertex: [f32; 4],
    scaling: [f32; 4],
    transform: &mut dyn FnMut([f32; 4]) -> [f32; 4],
    aabb: &mut ([f32; 4], [f32; 4]),
) {
    let scaled = [
        vertex[0] * scaling[0],
        vertex[1] * scaling[1],
        vertex[2] * scaling[2],
        vertex[3] * scaling[3],
    ];
    let v = transform(scaled);
    for i in 0..4 {
        aabb.0[i] = aabb.0[i].min(v[i]);
        aabb.1[i] = aabb.1[i].max(v[i]);
    }
}

/// The compressed heightfield destruction: release the buffer
/// unless owned, reset, run the base, and optionally destroy
/// through the manager.
pub fn compressed_heightfield_destroy(
    object: usize,
    buffer: usize,
    cap_bits: u32,
    state: &mut [usize; 3],
    flags: u32,
    size_word: u16,
    release: &mut dyn FnMut(usize, u32),
    base_call: &mut dyn FnMut(usize),
    destroy: &mut dyn FnMut(usize, u16),
) -> usize {
    state[2] = 0;
    if (cap_bits & 0x8000_0000) == 0 {
        release(buffer, (cap_bits & 0x3fff_ffff) * 2);
    }
    state[0] = 0;
    state[1] = 0x8000_0000;
    base_call(object);
    if flags & 1 != 0 {
        destroy(object, size_word);
    }
    object
}

/// The tri-sampled next key computation.
pub fn tri_sampled_next_key(key: u32, limit_a: u32, limit_b: u32) -> i32 {
    if (key & 1) == 0 {
        return (key | 1) as i32;
    }
    let mut hi = key >> 16;
    let mut idx = ((key >> 1) & 0x7fff) + 1;
    let limit = limit_a - 1;
    if idx == limit {
        let limit2 = limit_b - 1;
        hi += 1;
        idx = 0;
        if hi == limit2 {
            return -1;
        }
    }
    (((hi << 15) + idx) * 2) as i32
}

/// The BV shape ray wrapper: bracket the child call with the
/// timers and the depth counter; a hit clears the slot.
pub fn bv_shape_ray_wrapper(
    ret: &mut u8,
    a: i32,
    input: usize,
    depth: &mut i32,
    slots: &mut [u8],
    timer: &mut dyn FnMut(i32),
    child_call: &mut dyn FnMut(&mut u8, i32, usize),
) -> usize {
    timer(1);
    *depth += 1;
    child_call(ret, a, input);
    *depth -= 1;
    if *ret != 0 {
        slots[(*depth + 8) as usize] = 0;
    }
    timer(2);
    ret as *mut u8 as usize
}

/// The BV shape ray body: build the child body from the parent
/// and cast the ray through the child shape.
pub fn bv_shape_ray_body(
    parent: usize,
    motion_state: usize,
    child_shape: usize,
    input: usize,
    collector: usize,
    cast_ray: &mut dyn FnMut(usize, [usize; 4], usize),
) {
    let body = [parent, motion_state, child_shape, 0];
    cast_ray(input, body, collector);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_key_values() {
        assert_eq!(tri_sampled_next_key(4, 10, 10), 5);
        assert_eq!(tri_sampled_next_key(1, 2, 5), 65536);
    }

    #[test]
    fn typed_pairs_order() {
        let pairs = [(1usize, 2usize, 3i32, 4i32), (5, 6, 7, 8)];
        let mut added = Vec::new();
        let mut enabled = |_: usize, _: usize| true;
        let mut add = |ta: i32, tb: i32, idx: i32| added.push((ta, tb, idx));
        typed_dispatcher_pairs(&pairs, &mut enabled, &mut add);
        assert_eq!(added, vec![(3, 4, 0), (7, 8, 1)]);
    }
}
