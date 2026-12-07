//! Continuation bundle WB2, constraint and solver bodies.

/// Copies a channel value: mode bits 1 select value1, anything
/// else value2.
pub fn copy_channel_value(modes: u32, channel: i32, value1: f32, value2: f32) -> f32 {
    if ((modes >> (channel * 2)) & 3) == 1 {
        value1
    } else {
        value2
    }
}

/// The twin action entity swap: remove and release the old
/// entity (through the world when present), store and retain
/// the new one, then register with the world.
pub fn twin_action_set_entity(
    current: &mut usize,
    world: usize,
    new_entity: usize,
    remove_from_entity: &mut dyn FnMut(usize, usize),
    remove_reference: &mut dyn FnMut(usize),
    retain_reference: &mut dyn FnMut(usize),
    register: &mut dyn FnMut(usize, usize),
) {
    if *current != 0 {
        if world != 0 {
            remove_from_entity(world, *current);
        }
        remove_reference(*current);
        *current = 0;
    }
    *current = new_entity;
    retain_reference(new_entity);
    if world != 0 {
        register(world, new_entity);
    }
}

/// The callback target dispatch: the outer object (this − 4) is
/// passed to the three receiver calls, with null-guarded field
/// addresses, then destroyed with flag 1.
pub fn callback_target_dispatch(
    outer: usize,
    first_addr: usize,
    second_addr: usize,
    call_a: &mut dyn FnMut(usize),
    call_b: &mut dyn FnMut(usize),
    call_c: &mut dyn FnMut(usize),
    destroy: &mut dyn FnMut(usize, i32),
) {
    call_a(outer);
    call_b(if outer != 0 { first_addr } else { 0 });
    call_c(if outer != 0 { second_addr } else { 0 });
    if outer != 0 {
        destroy(outer, 1);
    }
}

/// The record append: grow at capacity, then store the three
/// values into the next slot.
pub fn append_record(
    count: &mut u32,
    capacity_bits: u32,
    grow: &mut dyn FnMut(),
    store: &mut dyn FnMut(u32, usize, usize, usize),
    first: usize,
    second: usize,
    third: usize,
) {
    if *count == (capacity_bits & 0x3fff_ffff) {
        grow();
    }
    let index = *count;
    *count = index + 1;
    store(index, first, second, third);
}

/// The contact pair processing: build the record and dispatch
/// it, then notify each contact with listeners.
pub fn process_contact_pair(
    first_contact: usize,
    second_contact: usize,
    first_listeners: i32,
    second_listeners: i32,
    owner: usize,
    first_input: usize,
    second_input: usize,
    dispatch: &mut dyn FnMut(usize, [usize; 6]),
    notify: &mut dyn FnMut(usize, &[usize; 6]),
) {
    let record = [0xffff, second_input, first_contact, second_contact, owner, first_input];
    dispatch(owner, record);
    if first_listeners != 0 {
        notify(first_contact, &record);
    }
    if second_listeners != 0 {
        notify(second_contact, &record);
    }
}

/// The contact field advance check: sums through the data
/// field; over the limit returns 1 without storing.
pub fn contact_field_advance(
    field4: i32,
    limit_word: u16,
    current: &mut i32,
    value: i32,
) -> i32 {
    let mut field4 = field4;
    let mut limit = limit_word as i32;
    field4 += value;
    let sum = *current + field4;
    limit -= 2;
    if sum > limit {
        return 1;
    }
    *current = (((*current as u8).wrapping_add(value as u8)) as u16) as i32;
    0
}

/// The contact pair process with context: create the first
/// object, derive the second by XOR, run the context, notify
/// both flagged objects, and produce the result output.
pub fn contact_pair_process(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: &[i32],
    a5: f32,
    a6: i32,
    a7: i32,
    a9: i32,
    member58: usize,
    member5c: usize,
    create: &mut dyn FnMut(i32, i32, i32, i32) -> usize,
    run: &mut dyn FnMut(&mut [i32; 2], &mut f32) -> i32,
    notify: &mut dyn FnMut(usize),
    flag_of: &mut dyn FnMut(usize) -> u16,
    out_call: &mut dyn FnMut(i32, i32),
) -> (i32, f32) {
    let o = create(a1, a2, 7, a9);
    let p = o ^ member58 ^ member5c;
    let mut ctx = [0i32; 2];
    let mut f = 0.0f32;
    let result = run(&mut ctx, &mut f);
    if flag_of(o) != 0 {
        notify(o);
    }
    if flag_of(p) != 0 {
        notify(p);
    }
    if result == 1 {
        out_call(a4[1], a9);
    }
    (result, f)
}

/// The index-to-pointer computation in the contact manager.
pub fn contact_index_pointer(indices: &[u8], index: usize, base: usize, word_at_6: u16, byte_at_a: u8) -> usize {
    let value = indices[index];
    if value == 0xff {
        return 0;
    }
    let signed = (value as i8) as i16;
    base + 0x30 + ((word_at_6 as usize) << 5) + ((byte_at_a as i32) * (signed as i32)) as usize
}

/// The constraint atom accounting: walk the chain capturing
/// the last count, then subtract the tail atom's partial info
/// unless it is a terminator type.
pub fn constraint_atom_account(
    types: &[i32],
    counts: &[i32],
    info: &mut [i32; 3],
    partial: &mut dyn FnMut(i32, i32) -> [i32; 3],
) -> i32 {
    let mut i = 0;
    let mut count = 0;
    while types[i] >= 23 {
        count = counts[i];
        i += 1;
    }
    let tail_type = types[i];
    if tail_type != 22 && tail_type != 1 {
        let p = partial(i as i32, count);
        info[0] -= p[0];
        info[1] -= p[1];
        info[2] -= p[2];
    }
    0
}

/// The limited hinge data set: three-way branch on the stored
/// object and the key argument.
pub fn limited_hinge_set(
    stored: &mut usize,
    stored_key: &mut i32,
    a: i32,
    b: i32,
    create: &mut dyn FnMut(i32) -> usize,
    update: &mut dyn FnMut(usize, i32) -> usize,
    replace: &mut dyn FnMut(usize, usize, i32),
    release: &mut dyn FnMut(usize),
) {
    if *stored != 0 {
        if b == *stored_key {
            *stored = update(*stored, a);
        } else {
            let r = create(a);
            replace(r, *stored, b);
            release(*stored);
            *stored = r;
        }
    } else {
        let r = create(a);
        *stored_key = a;
        *stored = r;
    }
}

/// The hinge flag set with the nested pointer clear.
pub fn hinge_flag_set(
    bytes: &mut [u8],
    a: usize,
    value: bool,
    read_ptr: &mut dyn FnMut(usize) -> usize,
    zero_floats: &mut dyn FnMut(usize),
) {
    bytes[0xa2] = value as u8;
    bytes[0xb6] = (!value) as u8;
    if a != 0 {
        let p = read_ptr(a + 0x28);
        if p != 0 {
            let f = read_ptr(p + 0x1c);
            if f != 0 {
                zero_floats(f);
            }
        }
    }
}

/// The parametric curve value interpolation.
pub fn parametric_curve_value(t: f32, ids: &[f32], find_index: &mut dyn FnMut(f32) -> i32) -> f32 {
    let count = ids.len() as i32;
    let mut i = find_index(t);
    let interval;
    if i >= count - 1 {
        i = count - 1;
        interval = ids[i as usize] - ids[(i - 1) as usize];
    } else {
        if i < 0 {
            i = 0;
        }
        interval = ids[(i + 1) as usize] - ids[i as usize];
    }
    (t - (i as f32)) * interval + ids[i as usize]
}

/// The parametric curve point: interpolate between adjacent
/// points or take the last point.
pub fn parametric_curve_point(
    param: f32,
    points: &[[f32; 4]],
    find_index: &mut dyn FnMut(f32) -> i32,
) -> [f32; 4] {
    let i = if param < 0.0 { 0 } else { find_index(param) };
    let frac = param - (i as f32);
    let next = i + 1;
    if (next as usize) < points.len() {
        let a = points[i as usize];
        let b = points[next as usize];
        [
            a[0] + (b[0] - a[0]) * frac,
            a[1] + (b[1] - a[1]) * frac,
            a[2] + (b[2] - a[2]) * frac,
            a[3] + (b[3] - a[3]) * frac,
        ]
    } else {
        points[i as usize]
    }
}

/// The curve up vector: cross with the member vector when the
/// tangent is far enough from the global axis, else a computed
/// perpendicular; normalized at the end.
pub fn curve_up_vector(
    tangent: [f32; 4],
    member_vector: [f32; 4],
    global_axis: [f32; 4],
    perpendicular: &mut dyn FnMut([f32; 4]) -> [f32; 4],
) -> [f32; 4] {
    let dot = (global_axis[0] * tangent[0] + global_axis[1] * tangent[1] + global_axis[2] * tangent[2]) as f64;
    let mut out = if dot < 0.98 {
        [
            tangent[1] * member_vector[2] - tangent[2] * member_vector[1],
            tangent[2] * member_vector[0] - tangent[0] * member_vector[2],
            tangent[0] * member_vector[1] - tangent[1] * member_vector[0],
            0.0,
        ]
    } else {
        perpendicular(tangent)
    };
    let len = (out[0] * out[0] + out[1] * out[1] + out[2] * out[2]).sqrt();
    if len != 0.0 {
        out[0] /= len;
        out[1] /= len;
        out[2] /= len;
    }
    out
}

/// The point-to-path path swap: reference the new path, release
/// the old, store, and rebuild both local frames.
pub fn point_to_path_set_path(
    current: &mut usize,
    new_path: usize,
    pivot_a: [f32; 4],
    pivot_b: [f32; 4],
    add_ref: &mut dyn FnMut(usize),
    remove_ref: &mut dyn FnMut(usize),
    set_frame: &mut dyn FnMut(i32, [f32; 4]),
) {
    if new_path != 0 {
        add_ref(new_path);
    }
    if *current != 0 {
        remove_ref(*current);
    }
    *current = new_path;
    set_frame(0, pivot_a);
    set_frame(1, pivot_b);
}

/// The powered chain info computation.
pub fn powered_chain_info(count_addr: usize, count: i32) -> [i32; 6] {
    let mut info = [0i32; 6];
    info[4] = count_addr as i32;
    info[2] = 0;
    info[3] = 0;
    info[0] = 0;
    info[1] = 0x10;
    info[5] = 0xc;
    let mut total = count * 3;
    let mut size = (count * 0x534 + 0x53) & 0xffff_fff0u32 as i32;
    total *= 2;
    size += 0x10;
    info[1] = size;
    info[2] = total;
    info[3] = total;
    info
}

/// Sets a two-bit channel field to 2 in the chain data block.
pub fn chain_data_set_bit(data: &mut [u8], base_offset: usize, index: usize, bit: i32) {
    let mask = (3 << (bit * 2)) as u8;
    let value = (2 << (bit * 2)) as u8;
    let slot = &mut data[base_offset + index];
    *slot = (*slot & !mask) | value;
}

/// The stiff spring chain info fill.
pub fn stiff_spring_info(element_count: i32, atoms_size: i32) -> [i32; 4] {
    let mut schema = 16;
    schema += (element_count * 80 + 36 + 15) & !15;
    [schema, element_count, element_count, atoms_size]
}

/// The generic constraint basis build: three calls with the
/// second row set to each basis vector in turn; the source
/// counter advances by 3.
pub fn generic_constraint_basis(
    rows: &[[f32; 4]; 2],
    call: &mut dyn FnMut([[f32; 4]; 3]),
    counter: &mut i32,
) {
    let mut m = [rows[0], rows[1], [1.0, 0.0, 0.0, 0.0]];
    call(m);
    m[2] = [0.0, 1.0, 0.0, 0.0];
    call(m);
    m[2] = [0.0, 0.0, 1.0, 0.0];
    call(m);
    *counter += 3;
}

/// The generic constraint info out: pointer field, four zeros,
/// the size word, then the four stored words overwrite.
pub fn generic_constraint_info(object: usize, stored: [i32; 4]) -> [i32; 6] {
    let mut out = [0i32; 6];
    out[4] = (object + 0xc) as i32;
    out[5] = 0xc;
    out[0] = stored[0];
    out[1] = stored[1];
    out[2] = stored[2];
    out[3] = stored[3];
    out
}

/// The command interpreter step: advance the command pointer,
/// read the selected vector index, build the input and run it;
/// the state counter at 0x2e increments.
pub fn command_step(
    commands: &[i32],
    cursor: &mut usize,
    vectors: &[[f32; 4]],
    run: &mut dyn FnMut([f32; 4], [f32; 4], [f32; 4]),
    counter: &mut i32,
) {
    *cursor += 1;
    let selected = commands[*cursor];
    let input = [
        vectors[(selected + 2) as usize],
        vectors[0],
        vectors[1],
    ];
    run(input[0], input[1], input[2]);
    *counter += 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_value() {
        assert_eq!(copy_channel_value(0b01, 0, 10.0, 20.0), 10.0);
        assert_eq!(copy_channel_value(0b10, 0, 10.0, 20.0), 20.0);
        assert_eq!(copy_channel_value(0b0100, 1, 10.0, 20.0), 10.0);
    }

    #[test]
    fn chain_info() {
        let info = powered_chain_info(0x1000, 2);
        assert_eq!(info[4], 0x1000);
        assert_eq!(info[2], 12);
        assert_eq!(info[1], ((2 * 0x534 + 0x53) & -16) + 0x10);
    }
}
