//! Continuation bundle WB1, chain data, entity, motion, world
//! and MOPP bodies.

/// The powered-chain destructor: every entry's three objects
/// are released when non-null.
pub fn powered_chain_release(entries: &[[usize; 3]], release: &mut dyn FnMut(usize)) {
    for entry in entries {
        for object in entry {
            if *object != 0 {
                release(*object);
            }
        }
    }
}

/// The stiff-spring chain info: with the flag set, out[1] is the
/// stored word and out[0] is it times eight; otherwise zeros.
pub fn stiff_spring_chain_info(flag: bool, stored: u32, out: &mut [u32; 2]) {
    if flag {
        out[1] = stored;
        out[0] = stored * 8;
    } else {
        out[1] = 0;
        out[0] = 0;
    }
}

/// The constraint construction kit: build both temporaries from
/// the offset vectors, run both member calls, set both bytes,
/// return the first result.
pub fn construction_kit_build(
    a1: usize,
    a2: usize,
    a3: usize,
    make_temp: &mut dyn FnMut(usize, usize),
    call_first: &mut dyn FnMut(usize) -> i32,
    call_second: &mut dyn FnMut(usize),
    bytes: &mut [u8; 2],
) -> i32 {
    make_temp(a1 + 0xe0, a3);
    make_temp(a2 + 0xe0, a3);
    let result = call_first(a1);
    call_second(a2);
    bytes[0] = 1;
    bytes[1] = 1;
    result
}

/// The water form initialization: opacity 0x4B, cleared flags and
/// sound, material id (0, 0), the settings call, three zeroed
/// form pointers.
pub fn water_form_init(
    state: &mut [i32; 3],
    forms: &mut [usize; 3],
    set_material: &mut dyn FnMut(i32, i32),
    settings_call: &mut dyn FnMut(),
) {
    state[0] = 0x4B;
    state[1] = 0;
    state[2] = 0;
    set_material(0, 0);
    settings_call();
    *forms = [0; 3];
}

/// Removes the reference from each of the two slots that equals
/// the argument's target pointer, zeroing the slot.
pub fn remove_reference_from_slots(
    slots: &mut [usize; 2],
    target: usize,
    remove_reference: &mut dyn FnMut(usize),
) {
    for slot in slots.iter_mut() {
        if *slot == target && *slot != 0 {
            remove_reference(*slot);
            *slot = 0;
        }
    }
}

/// The motor clone: allocate from the thread heap with the
/// recorded size/alignment, stamp the size, copy-construct.
pub fn motor_clone(
    size: i32,
    alignment: i32,
    allocate: &mut dyn FnMut(i32, i32) -> usize,
    stamp_size: &mut dyn FnMut(usize, i32),
    copy_construct: &mut dyn FnMut(usize, usize),
    source: usize,
) -> usize {
    let mem = allocate(size, alignment);
    stamp_size(mem, size);
    copy_construct(mem, source);
    mem
}

/// The solver-setup stream check: when the template is at the
/// start, one extra block is counted; the blocks must fit in
/// the available bytes minus 16.
pub fn solver_setup_stream_check(template: usize, start: usize, end: usize, num_blocks: i32) -> bool {
    let available = (end as i64 - template as i64) as i32;
    let mut num_blocks = num_blocks;
    if template == start {
        num_blocks += 1;
    }
    if num_blocks * 128 > available - 16 {
        return false;
    }
    true
}

/// The entity range call: the float at +0x18 is read twice into
/// the range, then slot 0x1c runs with the range and flag 1.
pub fn entity_range_call(
    object: usize,
    a0: i32,
    a1: i32,
    owner: usize,
    read_float: &mut dyn FnMut(usize) -> f32,
    call: &mut dyn FnMut(usize, i32, i32, usize, f32, f32, i32),
) {
    let b = read_float(object + 0x18);
    let a = read_float(object + 0x18);
    call(object, a0, a1, owner, b, a, 1);
}

/// The entity deferred operation: inside a locked world the
/// operation is queued, otherwise the direct call runs.
pub fn entity_deferred_op(
    world: usize,
    lock_count: i32,
    entity: usize,
    queue_op: &mut dyn FnMut(usize, usize),
    direct: &mut dyn FnMut(usize),
) {
    if world != 0 && lock_count != 0 {
        queue_op(world, entity);
        return;
    }
    direct(entity);
}

/// The key-array lookup: first matching key's value, else zero.
pub fn key_array_lookup(entries: &[(i32, i32)], key: i32) -> i32 {
    for (k, v) in entries {
        if *k == key {
            return *v;
        }
    }
    0
}

/// The scaled minimum depth: below 0.5 the depth is the minimum
/// times 0.2 (computed in double precision), else 0.1.
pub fn scaled_minimum_depth(extent: [f32; 3]) -> f32 {
    let minimum = extent[0].min(extent[1]).min(extent[2]);
    if minimum < 0.5 {
        (minimum as f64 * 0.2) as f32
    } else {
        0.1
    }
}

/// The motion mass setter: zero mass maps to zero inverse mass,
/// otherwise the reciprocal; slot 4 of the table receives it.
pub fn motion_set_mass(mass: f32, slot4: &mut dyn FnMut(f32)) {
    let inv_mass = if mass == 0.0 { 0.0 } else { 1.0 / mass };
    slot4(inv_mass);
}

/// The motion mass getter: zero inverse mass gives zero,
/// otherwise the reciprocal.
pub fn motion_get_mass(inv_mass: f32) -> f32 {
    if inv_mass == 0.0 {
        return 0.0;
    }
    1.0 / inv_mass
}

/// The min-of-three store: the minimum of elements 0, 5 and 10
/// is stored into all three target floats.
pub fn set_min_of_three(src: &[f32], targets: &mut [f32; 3]) {
    let a = src[0];
    let b = src[5];
    let c = if a < b { a } else { b };
    let third = src[10];
    let min_all = if c < third { c } else { third };
    *targets = [min_all; 3];
}

/// The fixed rigid motion init: run the init, install the
/// table, set byte 8 to 5, return this.
pub fn fixed_rigid_motion_init(
    object: usize,
    a: i32,
    b: i32,
    table: usize,
    init: &mut dyn FnMut(i32, i32),
    set_table: &mut dyn FnMut(usize, usize),
    write_byte: &mut dyn FnMut(usize, u8),
) -> usize {
    init(a, b);
    set_table(object, table);
    write_byte(object + 8, 5);
    object
}

/// The simulation-island merge: the max of the two counters,
/// the sums, and the other's last value as the return.
pub fn island_merge(own: &mut [i32; 4], other: &[i32; 4]) -> i32 {
    let mut incoming = other[0];
    let current = own[0];
    if current > incoming {
        incoming = current;
    }
    own[0] = incoming;
    own[1] += other[1];
    own[2] += other[2];
    let last = other[3];
    own[3] += last;
    last
}

/// The simulation-type dispatch: type 0 runs all three steps,
/// types 1–3 run only their own; returns the type.
pub fn simulation_dispatch(
    sim_type: u32,
    delta: f32,
    step_a: &mut dyn FnMut(f32),
    step_b: &mut dyn FnMut(),
    step_c: &mut dyn FnMut(),
) -> u32 {
    if sim_type == 0 || sim_type == 1 {
        step_a(delta);
    }
    if sim_type == 0 || sim_type == 2 {
        step_b();
    }
    if sim_type == 0 || sim_type == 3 {
        step_c();
    }
    sim_type
}

/// The world-agent utility sweep: every context entry's item is
/// passed to the owner with the constant 4.
pub fn world_agent_util_sweep(owner: usize, items: &[usize], call: &mut dyn FnMut(usize, usize, i32)) {
    for item in items {
        call(owner, *item, 4);
    }
}

/// The audio pair fetch: the holder is fetched twice, once per
/// output, each reading through its member with index * 16.
pub fn audio_pair_fetch(
    index: i32,
    fetch: &mut dyn FnMut(i32) -> i32,
) -> [i32; 2] {
    let a = fetch(index * 16);
    let b = fetch(index * 16);
    [a, b]
}

/// Releases every entry whose id is not the sentinel, then
/// zeroes the count and both flag bytes.
pub fn release_all_entries(
    ids: &[u16],
    arg: usize,
    state: &mut [i32; 3],
    release: &mut dyn FnMut(u16, usize),
) {
    for id in ids {
        if *id != 0xffff {
            release(*id, arg);
        }
    }
    state[0] = 0;
    state[1] = 0;
    state[2] = 0;
}

/// Pushes a vector triple into the three arrays at the current
/// index and advances it.
pub fn push_vector_triple(
    arrays: &mut [&mut Vec<[f32; 4]>; 3],
    index: &mut i32,
    src: &[[f32; 4]; 3],
) {
    let idx = *index as usize;
    for (array, value) in arrays.iter_mut().zip(src.iter()) {
        if array.len() <= idx {
            array.resize(idx + 1, [0.0; 4]);
        }
        array[idx] = *value;
    }
    *index += 1;
}

/// The MOPP code generator construction: allocate the data from
/// the thread heap, store the logical size, zero the used count.
pub fn mopp_code_generator_init(size: i32, allocate: &mut dyn FnMut(i32) -> usize) -> (usize, i32, i32) {
    let data = allocate(size);
    (data, size, 0)
}

/// The MOPP destroy sequence: install the first table, free the
/// buffer through the holder when present, clear the buffer
/// through a second holder fetch, install the base table.
pub fn mopp_destroy(
    buffer_ptr: usize,
    set_table: &mut dyn FnMut(usize),
    table_first: usize,
    table_base: usize,
    free_buffer: &mut dyn FnMut(usize),
    clear_buffer: &mut dyn FnMut(),
) {
    set_table(table_first);
    if buffer_ptr != 0 {
        free_buffer(buffer_ptr);
    }
    clear_buffer();
    set_table(table_base);
}

/// The assembler item free: only for an unflagged item while the
/// owner is enabled; both pointers are freed and zeroed.
pub fn assembler_item_free(
    item_flag: bool,
    owner_enabled: bool,
    pointers: &mut [usize; 2],
    free: &mut dyn FnMut(usize),
) {
    if !item_flag && owner_enabled {
        free(pointers[0]);
        free(pointers[1]);
        pointers[0] = 0;
        pointers[1] = 0;
    }
}

/// The cached mediator enumeration: walk the collection writing
/// (handle, index) records.
pub fn cached_mediator_enumerate(
    count: i32,
    begin: &mut dyn FnMut() -> usize,
    next: &mut dyn FnMut(usize) -> usize,
    write_record: &mut dyn FnMut(usize, i32),
) {
    let mut current = begin();
    for i in 0..count {
        write_record(current, i);
        current = next(current);
    }
}

/// The shape mediator source init: set the flag, destroy the
/// base, store the source and its second value; returns this.
pub fn shape_mediator_init_from_source(
    object: usize,
    source: usize,
    state: &mut [usize; 3],
    base_destroy: &mut dyn FnMut(usize),
    second_of: &mut dyn FnMut(usize) -> usize,
) -> usize {
    state[0] = 1;
    base_destroy(object);
    state[1] = source;
    state[2] = second_of(source);
    object
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaled_depth() {
        assert_eq!(scaled_minimum_depth([0.25, 1.0, 2.0]), 0.05);
        assert_eq!(scaled_minimum_depth([1.0, 1.0, 1.0]), 0.1);
    }

    #[test]
    fn island_merge_values() {
        let mut own = [5, 1, 2, 3];
        let other = [2, 10, 20, 7];
        assert_eq!(island_merge(&mut own, &other), 7);
        assert_eq!(own, [5, 11, 22, 10]);
    }
}
