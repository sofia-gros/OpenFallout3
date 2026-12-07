//! Continuation bundle WB2, core-side bodies: RTTI search,
//! memory manager, collision objects, actor pose, traversal
//! contexts and texture helpers.

/// Searches the node list for a controller whose RTTI chain
/// contains the target RTTI.
pub fn find_controller_by_rtti(
    first_node: usize,
    target_rtti: usize,
    next_of: &mut dyn FnMut(usize) -> usize,
    rtti_of: &mut dyn FnMut(usize) -> usize,
    base_of: &mut dyn FnMut(usize) -> usize,
) -> usize {
    let mut node = first_node;
    while node != 0 {
        let mut r = rtti_of(node);
        while r != 0 {
            if r == target_rtti {
                return node;
            }
            r = base_of(r);
        }
        node = next_of(node);
    }
    0
}

/// The memory-manager slot release: when the element's guard is
/// set, decrement its count and destroy at zero; then the
/// manager count is decremented and the last element moves into
/// the freed slot.
pub fn memory_slot_release(
    items: &mut Vec<usize>,
    index: usize,
    count: &mut u32,
    guard_of: &mut dyn FnMut(usize) -> i32,
    dec_count: &mut dyn FnMut(usize) -> i32,
    destroy: &mut dyn FnMut(usize, i32),
) {
    let elem = items[index];
    if guard_of(elem) != 0 {
        if dec_count(elem) == 0 {
            destroy(elem, 1);
        }
    }
    *count -= 1;
    let last = items[*count as usize];
    items[index] = last;
}

/// The collision object update: with kind 7 and a live node
/// field, the sub-object call runs; otherwise the transform is
/// rebuilt from the body and submitted.
pub fn collision_object_update(
    body: usize,
    node: usize,
    kind: u8,
    node_field: usize,
    sub_object: usize,
    sub_call: &mut dyn FnMut(usize),
    get_rotation: &mut dyn FnMut(usize),
    get_translation: &mut dyn FnMut(usize),
    submit: &mut dyn FnMut(usize),
) {
    if body == 0 || node == 0 {
        return;
    }
    if kind == 7 && node_field != 0 {
        if sub_object != 0 {
            sub_call(sub_object);
        }
        return;
    }
    get_rotation(body);
    get_translation(body);
    submit(body);
}

/// The collision state tail call: when the target's flag bit 6
/// is set, the member's tail runs; otherwise the state update.
pub fn collision_state_tail(
    target: usize,
    target_flags: u32,
    member: usize,
    param: i32,
    tail: &mut dyn FnMut(usize),
    update_state: &mut dyn FnMut(i32),
) {
    if target != 0 {
        let flags = target_flags >> 6;
        if (flags as u8) & 1 != 0 {
            if member != 0 {
                tail(member);
            }
            return;
        }
    }
    update_state(param);
}

/// The weapon object point: through the two-level chain (or the
/// global zero vector), or the constant point when there is no
/// chain head.
pub fn weapon_object_point(
    head: usize,
    chain: &mut dyn FnMut(usize) -> usize,
    set_point: &mut dyn FnMut(usize, usize),
    out: usize,
    global_vector: usize,
    zero_words: [i32; 3],
    write_words: &mut dyn FnMut(usize, [i32; 3]),
) -> usize {
    if head != 0 {
        let q = chain(head);
        let r = if q != 0 { q + 0x1B0 } else { global_vector };
        set_point(out, r);
        return out;
    }
    write_words(out, zero_words);
    out
}

/// The rigid-body transform set: guarded by this and the body,
/// the guard call runs before and after the body set.
pub fn rigid_body_transform_set(
    object: usize,
    body: usize,
    value: usize,
    guard: &mut dyn FnMut(usize),
    set: &mut dyn FnMut(usize, usize),
) {
    if object != 0 && body != 0 {
        guard(object);
        set(body, value);
        guard(object);
    }
}

/// The Havok data save sequence: the data call brackets the list
/// save when the mode is not 1; links are saved per node.
pub fn havok_data_save(
    data: usize,
    mode: u8,
    data_call: &mut dyn FnMut(usize),
    list_save: &mut dyn FnMut(),
    save_count: &mut dyn FnMut(),
    save_links: &mut dyn FnMut(),
    save_value: &mut dyn FnMut(),
) {
    if data != 0 && mode != 1 {
        data_call(data);
    }
    list_save();
    save_count();
    save_links();
    save_value();
    if data != 0 && mode != 1 {
        data_call(data);
    }
}

/// The log print: with a sink present, format and forward to the
/// sink's output function when set; otherwise zero.
pub fn log_print(
    sink: usize,
    output_fn: usize,
    text: usize,
    a1: i32,
    a2: i32,
    format: &mut dyn FnMut(usize),
    output: &mut dyn FnMut(usize, i32, i32) -> i32,
) -> i32 {
    if sink != 0 {
        format(text);
        if output_fn != 0 {
            return output(text, a1, a2);
        }
    }
    0
}

/// The pose update loop: each node's transform is converted,
/// its translation scaled, and stored; then the state is
/// finalized and copied out.
pub fn pose_update_loop(
    count: i32,
    scale: f32,
    convert: &mut dyn FnMut(i32, &mut [f32; 4]),
    set_local: &mut dyn FnMut(i32, &[f32; 4]),
    finalize: &mut dyn FnMut(),
    copy_out: &mut dyn FnMut(i32),
) {
    for i in 0..count {
        let mut translation = [0.0f32; 4];
        convert(i, &mut translation);
        for c in translation.iter_mut() {
            *c *= scale;
        }
        set_local(i, &translation);
    }
    finalize();
    copy_out(count);
}

/// The boolean float query field values in offset order
/// (0x00..0x60 as words; floats stored as bit patterns). The two
/// global triples repeat at 0x38 and 0x44.
pub fn boolean_float_query_values(globals: [u32; 3]) -> [u32; 25] {
    let mut v = [0u32; 25];
    v[3] = 0x49;
    v[4] = (-1i32) as u32;
    v[14] = globals[0];
    v[15] = globals[1];
    v[16] = globals[2];
    v[17] = globals[0];
    v[18] = globals[1];
    v[19] = globals[2];
    v
}

/// The extra-data event send: when forced or the info flag bit
/// 1 is set, build the event (value, 0, 0x11, flag byte) and
/// send it through the global handler.
pub fn extra_data_event(
    object: usize,
    a1: u8,
    a2: u8,
    a3: u8,
    info_flags: i32,
    has_info: bool,
    handler: usize,
    send: &mut dyn FnMut(usize, [i32; 4], usize),
) -> bool {
    let mut r = false;
    if object != 0 {
        if a3 != 0 || (has_info && (info_flags & 2) != 0) {
            let event = [0, a2 as i32, 0x11, a1 as i32];
            r = true;
            if handler != 0 {
                send(object, event, handler);
            }
        }
    }
    r
}

/// The actor pose update: compose the transform, convert it,
/// run the pose update, swap the type word around the call, and
/// notify the sub-object.
pub fn actor_pose_update(
    object: usize,
    type_word: &mut i32,
    sub_object: usize,
    compose: &mut dyn FnMut(usize),
    convert: &mut dyn FnMut(usize),
    pose_update: &mut dyn FnMut(),
    type_call: &mut dyn FnMut(i32),
    notify: &mut dyn FnMut(usize),
) {
    compose(object);
    convert(object + 0x10);
    pose_update();
    let saved = *type_word;
    *type_word = 1;
    type_call(0);
    *type_word = saved;
    if sub_object != 0 {
        notify(sub_object);
    }
}

/// The entity/phantom value query: the entity path wins; the
/// phantom path falls back to its inner object.
pub fn entity_phantom_query(
    object: usize,
    entity: usize,
    phantom: usize,
    phantom_inner: usize,
    table: usize,
    query: &mut dyn FnMut(usize, usize) -> i32,
    inner_query: &mut dyn FnMut(usize, i32) -> i32,
) -> i32 {
    let mut result = 0;
    if entity != 0 {
        let v = query(entity, table);
        if v != 0 {
            result = v;
        }
    } else if phantom != 0 {
        let v = query(phantom, table);
        if v != 0 {
            result = v;
        } else if phantom_inner != 0 {
            result = inner_query(phantom_inner, 0);
        }
    }
    result
}

/// The recursive node search: the node's own field wins;
/// otherwise, when the predicate passes, children are searched
/// in order (stopping at the first hit).
pub fn node_find_recursive(
    node: usize,
    field_0x1c: &mut dyn FnMut(usize) -> usize,
    pred: &mut dyn FnMut(usize) -> bool,
    children: &mut dyn FnMut(usize) -> Vec<usize>,
) -> usize {
    let mut r = field_0x1c(node);
    if r == 0 && pred(node) {
        for child in children(node) {
            if r != 0 {
                break;
            }
            if child != 0 {
                r = node_find_recursive(child, field_0x1c, pred, children);
            }
        }
    }
    r
}

/// The object-tree controller clear: find the controller by the
/// global RTTI and clear it, then recurse into the node's
/// children.
pub fn object_tree_clear(
    object: usize,
    rtti: usize,
    find: &mut dyn FnMut(usize, usize) -> usize,
    clear: &mut dyn FnMut(usize, usize),
    node_of: &mut dyn FnMut(usize) -> usize,
    children: &mut dyn FnMut(usize) -> Vec<usize>,
) {
    if object != 0 {
        let controller = find(object, rtti);
        if controller != 0 {
            clear(object, controller);
        }
        let node = node_of(object);
        if node != 0 {
            for child in children(node) {
                object_tree_clear(child, rtti, find, clear, node_of, children);
            }
        }
    }
}

/// The array clear: destroy each 8-byte element, capture the
/// flags, zero the count, free the block unless the high flag is
/// set, then reset the flags and pointer.
pub fn array_clear(
    base: usize,
    count: i32,
    flags: u32,
    state: &mut [usize; 3],
    destroy_element: &mut dyn FnMut(usize),
    free_block: &mut dyn FnMut(usize, u32),
) {
    for i in 0..count {
        destroy_element(base + (i as usize) * 8);
    }
    state[1] = 0;
    if flags & 0x8000_0000 == 0 {
        free_block(base, (flags & 0x3fff_ffff) * 8);
    }
    state[2] = 0x8000_0000;
    state[0] = 0;
}

/// Checks every float for an infinity/NaN exponent; writes 0 on
/// the first bad value, else 1.
pub fn floats_all_finite(src: &[f32]) -> u8 {
    let mut i = 0;
    if !src.is_empty() {
        loop {
            let bits = src[i].to_bits();
            if (bits & 0x7f80_0000) == 0x7f80_0000 {
                return 0;
            }
            i += 1;
            if i >= src.len() {
                break;
            }
        }
    }
    1
}

/// The traversal context send (flags 0xe variant): when the
/// object exists and is forced or enabled, build the context
/// and send it through the global handler.
pub fn traversal_send_value(
    object: usize,
    force: bool,
    enabled: bool,
    recurse: bool,
    value: bool,
    handler: usize,
    send: &mut dyn FnMut(usize, [usize; 4], usize),
) -> bool {
    let mut result = false;
    if object != 0 && (force || enabled) {
        result = true;
        let context = [0, recurse as usize, 0xe, value as usize];
        if handler != 0 {
            send(object, context, handler);
        }
    }
    result
}

/// The traversal context send (flags 5 variant with value and
/// option fields).
pub fn traversal_send_value_option(
    object: usize,
    force: bool,
    enabled: bool,
    recurse: bool,
    value: i32,
    option: bool,
    handler: usize,
    send: &mut dyn FnMut(usize, [usize; 5], usize),
) -> bool {
    let mut result = false;
    if object != 0 && (force || enabled) {
        result = true;
        let context = [0, recurse as usize, 5, value as usize, option as usize];
        if handler != 0 {
            send(object, context, handler);
        }
    }
    result
}

/// The selection packet send: status 0, the mode, opcode 0xd
/// and the selection flag.
pub fn selection_packet_send(
    object: i32,
    select: u8,
    mode: u8,
    override_check: u8,
    enabled: bool,
    handler: usize,
    send: &mut dyn FnMut(i32, [i32; 4], usize),
) -> bool {
    let mut result = false;
    if object != 0 {
        if override_check != 0 || enabled {
            result = true;
            let packet = [0, mode as i32, 0xd, (select != 0) as i32];
            if handler != 0 {
                send(object, packet, handler);
            }
        }
    }
    result
}

/// The traversal send (flags 1 variant): the result is the
/// force flag itself.
pub fn traversal_send_forced_result(
    object: usize,
    force: bool,
    enabled: bool,
    recurse: bool,
    handler: usize,
    send: &mut dyn FnMut(usize, [usize; 3], usize),
) -> bool {
    let mut result = false;
    if object != 0 && (force || enabled) {
        result = force;
        let context = [0, recurse as usize, 1];
        if handler != 0 {
            send(object, context, handler);
        }
    }
    result
}

/// The kind-to-string table: kinds 0..7 map to the eight global
/// strings; anything else gives null.
pub fn kind_string(kind: i32, table: [usize; 8]) -> usize {
    match kind {
        0..=7 => table[kind as usize],
        _ => 0,
    }
}

/// The rendered-menu construction fields and reference release:
/// the reference is decremented and freed at zero, then cleared.
pub fn rendered_menu_init(
    fields: &mut [i32; 7],
    reference: &mut usize,
    decrement: &mut dyn FnMut(usize) -> i32,
    free: &mut dyn FnMut(usize),
) {
    fields[0] = 0;
    fields[1] = 0;
    fields[2] = 1;
    fields[3] = 1;
    fields[4] = 1;
    fields[5] = 0;
    if *reference != 0 {
        if decrement(*reference) == 0 {
            free(*reference);
        }
        *reference = 0;
    }
    fields[6] = 0;
}

/// The texture fade factor: gated on the flag bit and the
/// positive far value; inside the range it fades linearly with
/// the parameter clamped to 1.
pub fn texture_fade_factor(flag_word: u32, value: f32, near: f32, far: f32) -> f32 {
    let ok = (flag_word & 1) > 0 && far > 0.0;
    let mut result = 1.0f32;
    if ok {
        if value < near {
            result = 1.0;
        } else if value >= far {
            result = 0.0;
        } else {
            let t = (value - near) / (far - near);
            result = 1.0 - (if 1.0 < t { 1.0 } else { t });
        }
    }
    result
}

/// The biped texture name check: empty names and missing
/// textures fail; an empty texture filename adopts the name; a
/// mismatching name fails; otherwise the worker runs.
pub fn biped_texture_check(
    name: usize,
    texture: usize,
    empty: usize,
    filename_of: &mut dyn FnMut(usize) -> usize,
    set_name: &mut dyn FnMut(usize, usize),
    worker: &mut dyn FnMut(usize) -> bool,
) -> bool {
    if name == empty {
        return false;
    }
    if texture == 0 {
        return false;
    }
    if filename_of(texture) == empty {
        set_name(texture, name);
    } else if name != filename_of(texture) {
        return false;
    }
    worker(texture)
}

/// The animation-group target call: install the table, read the
/// float field as int, get the sub-result, call with all three;
/// returns this.
pub fn anim_group_target(
    object: usize,
    table: usize,
    arg_object: usize,
    a: i32,
    set_table: &mut dyn FnMut(usize, usize),
    field_as_int: &mut dyn FnMut(usize) -> i32,
    sub_result: &mut dyn FnMut(usize) -> usize,
    call: &mut dyn FnMut(usize, i32, i32, usize),
) -> usize {
    set_table(object, table);
    let f = field_as_int(arg_object);
    let r = sub_result(arg_object);
    call(object, a, f, r);
    object
}

/// The extra-data bound add: find the item with the key in the
/// list and add it as a bound; zero keys and empty lists exit
/// early.
pub fn extra_data_add_bound(
    key: u32,
    list_count: i32,
    items: &[usize],
    key_of: &mut dyn FnMut(usize) -> u32,
    add_bound: &mut dyn FnMut(usize),
) {
    if key == 0 {
        return;
    }
    if list_count == 0 {
        return;
    }
    for item in items {
        if *item != 0 && key_of(*item) == key {
            add_bound(*item);
            return;
        }
    }
}

/// The first non-null item in the array, or null.
pub fn first_non_null_item(items: &[usize]) -> usize {
    let mut i = 0;
    if i < items.len() {
        loop {
            if items[i] != 0 {
                return items[i];
            }
            i += 1;
            if i >= items.len() {
                break;
            }
        }
    }
    0
}

/// The link table resolve: read the key through the link's
/// node, clear the link, look the key up in the table's map,
/// and store the target's field; the follow-up always runs.
pub fn link_table_resolve(
    link: usize,
    node: usize,
    table: usize,
    arg: i32,
    read_key: &mut dyn FnMut(usize) -> usize,
    clear_link: &mut dyn FnMut(usize),
    map_get: &mut dyn FnMut(usize, usize) -> Option<usize>,
    target_field: &mut dyn FnMut(usize) -> usize,
    store_link: &mut dyn FnMut(usize, usize),
    follow_up: &mut dyn FnMut(i32, usize),
) {
    let key_value = if node != 0 { read_key(node) } else { 0 };
    clear_link(link);
    if key_value != 0 {
        if let Some(target) = map_get(table, key_value) {
            let value = if target != 0 { target_field(target) } else { 0 };
            store_link(link, value);
        }
    }
    follow_up(arg, table);
}

/// The output data fill: base fill first, three member values,
/// then either the inner object's copies or zeros.
pub fn output_data_fill(
    object: usize,
    inner: usize,
    base_fill: &mut dyn FnMut(),
    member_values: &mut dyn FnMut() -> [f32; 3],
    write_scalars: &mut dyn FnMut([f32; 3]),
    copy_inner: &mut dyn FnMut(usize),
    write_zeros: &mut dyn FnMut(),
) {
    base_fill();
    let values = member_values();
    write_scalars(values);
    if object != 0 && inner != 0 {
        copy_inner(inner);
        return;
    }
    write_zeros();
}

/// The sky entry store: allocate the index, store the value
/// read through the address and the metadata; return the index.
pub fn sky_entry_store(
    storage: usize,
    value_address: usize,
    metadata: i32,
    alloc_index: &mut dyn FnMut(usize) -> i32,
    read_value: &mut dyn FnMut(usize) -> i32,
    store: &mut dyn FnMut(usize, i32, i32, i32),
) -> i32 {
    let index = alloc_index(storage);
    let value = read_value(value_address);
    store(storage, index, value, metadata);
    index
}

/// The tree-node chain call: three nested optional links lead
/// to the target call; the base call's result is returned
/// regardless.
pub fn treenode_chain_call(
    stream: usize,
    link_a: usize,
    link_b: usize,
    link_c: usize,
    target: &mut dyn FnMut(usize),
    base_call: &mut dyn FnMut(usize) -> bool,
) -> bool {
    if link_a != 0 && link_b != 0 && link_c != 0 {
        target(stream);
    }
    base_call(stream)
}

/// The capsule geometry scale: a non-unit source scale scales
/// both vertices and the radius.
pub fn capsule_geometry_scale(
    matrix: usize,
    scale: f32,
    scale_vertices: &mut dyn FnMut(usize, f32),
    follow_up: &mut dyn FnMut(),
) {
    if matrix != 0 {
        if scale != 1.0 {
            scale_vertices(matrix, scale);
        }
    }
    follow_up();
}

/// The landscape specular exponents: only with exactly nine
/// textures are the nine bytes stored.
pub fn landscape_specular(texture_count: i32, values: [u8; 9], exponents: &mut [u8; 9]) {
    if texture_count == 9 {
        *exponents = values;
    }
}

/// The rotation-matrix Euler extraction, with the gimbal-lock
/// branches returning false.
pub fn rotation_matrix_euler(
    m: &[[f32; 3]; 3],
    asin: &mut dyn FnMut(f32) -> f32,
    atan2_like: &mut dyn FnMut(f32, f32) -> f32,
) -> (bool, [f32; 3]) {
    let y = -asin(m[2][1]);
    let half_pi = std::f32::consts::FRAC_PI_2;
    if y < half_pi {
        if y > -half_pi {
            let x = -atan2_like(-m[0][1], m[1][1]);
            let z = -atan2_like(-m[2][0], m[2][2]);
            return (true, [x, y, z]);
        }
        let f = atan2_like(m[0][2], m[0][0]);
        let z = 0.0;
        let x = f - z;
        return (false, [x, y, z]);
    }
    let f = atan2_like(m[0][2], m[0][0]);
    let z = 0.0;
    let x = z - f;
    (false, [x, y, z])
}

/// The world-space cell key: invalid coordinates give the
/// sentinel; otherwise the shifted cell coordinates pack into
/// one word.
pub fn worldspace_cell_key(
    coord: [f32; 3],
    is_finite: &mut dyn FnMut(f32) -> bool,
    is_subnormal: &mut dyn FnMut(f32) -> bool,
    float_to_int: &mut dyn FnMut(f32) -> i32,
) -> i32 {
    if !is_finite(coord[0])
        || !is_finite(coord[1])
        || !is_finite(coord[2])
        || is_subnormal(coord[0])
        || is_subnormal(coord[1])
        || is_subnormal(coord[2])
    {
        return 0x7fff_7fff;
    }
    let ix = float_to_int(coord[0]) >> 12;
    let iy = float_to_int(coord[1]) >> 12;
    ((ix as i16 as i32) << 16) | ((iy as i16 as u16) as i32)
}

/// The pixel-data buffer layout: aligned stride, row block,
/// then the two per-item blocks; returns the four pointers as
/// offsets.
pub fn pixel_data_buffers(count: i32, rows: i32, stride: i32) -> [i32; 4] {
    let stride = (stride + 3) & !3i32;
    let rows_bytes = rows * stride;
    let base = 0;
    let p54 = base + rows_bytes;
    let p58 = p54 + count * 4;
    let p5c = p58 + count * 4;
    [base, p54, p58, p5c]
}

/// The cache directory ensure: an empty path fails; an existing
/// directory passes; otherwise creation is attempted.
pub fn cache_dir_ensure(
    working_dir: usize,
    empty: usize,
    exists: &mut dyn FnMut(usize) -> bool,
    create: &mut dyn FnMut(usize) -> bool,
) -> bool {
    if working_dir != empty {
        if exists(working_dir) {
            return true;
        }
        return create(working_dir);
    }
    false
}

/// The owner allocation construction: allocate 64 bytes (tag
/// 39) from the global heap, stamp the size, construct the
/// object inside the pending scope, add it, then run the
/// reference release check.
pub fn owner_alloc_construct(
    a: i32,
    b: i32,
    c: f32,
    allocate: &mut dyn FnMut(i32, i32) -> usize,
    construct: &mut dyn FnMut(usize, i32, i32, f32) -> usize,
    add_element: &mut dyn FnMut(usize),
    release_check: &mut dyn FnMut(usize),
) {
    let allocation = allocate(64, 39);
    let object = construct(allocation, a, b, c);
    add_element(object);
    release_check(object);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fade_values() {
        assert_eq!(texture_fade_factor(1, 0.5, 1.0, 3.0), 1.0);
        assert_eq!(texture_fade_factor(1, 2.0, 1.0, 3.0), 0.5);
        assert_eq!(texture_fade_factor(1, 3.0, 1.0, 3.0), 0.0);
        assert_eq!(texture_fade_factor(0, 2.0, 1.0, 3.0), 1.0);
    }

    #[test]
    fn cell_key_sentinel() {
        let mut fin = |_: f32| false;
        let mut sub = |_: f32| false;
        let mut f2i = |v: f32| v as i32;
        assert_eq!(worldspace_cell_key([1.0, 2.0, 3.0], &mut fin, &mut sub, &mut f2i), 0x7fff_7fff);
    }
}
