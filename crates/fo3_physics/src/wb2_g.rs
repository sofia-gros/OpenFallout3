//! Continuation bundle WB2, entity, motion, phantom and world
//! bodies.

/// The stream item build: advance the stream, take the record
/// at the stream value + 5, read the cursor float and advance
/// it by 4, build the item and dispatch; the pool counter
/// increments.
pub fn stream_item_build(
    stream: &[i32],
    cursor: &mut usize,
    read_float: &mut dyn FnMut(usize) -> f32,
    dest_base: i32,
    pool_counter: &mut i32,
    dispatch: &mut dyn FnMut(i32, f32, i32),
) {
    let selected = stream[1];
    let v = read_float(*cursor);
    *cursor += 4;
    let dest = dest_base + *pool_counter * 8;
    dispatch(selected + 5, v, dest);
    *pool_counter += 1;
}

/// The malleable constraint copy: scale the buffer's spring
/// field, query the info, and dispatch on the atom type.
pub fn malleable_copy(
    buffer_value: f32,
    spring_strength: f32,
    info_type: i32,
    contact_type: i32,
    call_contact: &mut dyn FnMut(f32),
    call_other: &mut dyn FnMut(f32),
) {
    let scaled = spring_strength * buffer_value;
    if info_type == contact_type {
        call_contact(scaled);
    } else {
        call_other(scaled);
    }
}

/// The entity flag extraction: (flags >> 2) & 3, or zero when
/// there is no source.
pub fn entity_flag_extract(source_flags: Option<u8>) -> u8 {
    match source_flags {
        None => 0,
        Some(flags) => (flags >> 2) & 3,
    }
}

/// The contact point event fan-out: listeners are called in
/// reverse order, each bracketed by timers, then the array is
/// cleaned up.
pub fn contact_event_fanout(
    listeners: &[usize],
    event: usize,
    timer: &mut dyn FnMut(i32),
    callback: &mut dyn FnMut(usize, usize),
    cleanup: &mut dyn FnMut(),
) {
    let mut i = listeners.len() as i32 - 1;
    while i >= 0 {
        let listener = listeners[i as usize];
        if listener != 0 {
            timer(1);
            callback(listener, event);
            timer(2);
        }
        i -= 1;
    }
    cleanup();
}

/// The inverse max diagonal: the largest diagonal entry's
/// reciprocal (or zero), stored into all three components.
pub fn inverse_max_diagonal(diag: [f32; 3]) -> [f32; 3] {
    let a = diag[0].max(diag[1]).max(diag[2]);
    let inv = if a > 0.0 { 1.0 / a } else { 0.0 };
    [inv; 3]
}

/// The min diagonal: the smallest of elements 0, 5 and 10,
/// stored into all three components.
pub fn min_diagonal(src: &[f32]) -> [f32; 3] {
    let v0 = src[0];
    let v5 = src[5];
    let min_val = if v0 < v5 { v0 } else { v5 };
    let v10 = src[10];
    let result = if min_val < v10 { min_val } else { v10 };
    [result; 3]
}

/// The diagonal matrix out: twelve zeros with the saved value
/// on the three diagonal slots.
pub fn diagonal_matrix_out(saved: f32) -> [f32; 12] {
    let mut out = [0.0f32; 12];
    out[0] = saved;
    out[5] = saved;
    out[10] = saved;
    out
}

/// The phantom removed notification: listeners in reverse
/// order, then the listener array is cleared.
pub fn phantom_removed_notify(
    listeners: &[usize],
    phantom: usize,
    notify: &mut dyn FnMut(usize, usize),
    clear: &mut dyn FnMut(),
) {
    let mut i = listeners.len() as i32 - 1;
    while i >= 0 {
        let listener = listeners[i as usize];
        if listener != 0 {
            notify(listener, phantom);
        }
        i -= 1;
    }
    clear();
}

/// The shape phantom update: the sub call always runs; with
/// the outer present, the scaled temporary call follows.
pub fn shape_phantom_update(
    value: i32,
    outer: usize,
    inner_value: f32,
    global_scale: f32,
    sub_call: &mut dyn FnMut(i32),
    temp_call: &mut dyn FnMut(usize, f32),
    cleanup: &mut dyn FnMut(),
) {
    sub_call(value);
    if outer != 0 {
        let scaled = inner_value * global_scale;
        temp_call(value as usize, scaled);
        cleanup();
    }
}

/// The shape phantom vector set: copy the vector; with the
/// member present, run the scaled-sum call chain.
pub fn shape_phantom_set(
    src: [f32; 4],
    member: usize,
    member_value: f32,
    b: f32,
    call: &mut dyn FnMut(f32),
    follow: &mut dyn FnMut(),
) -> [f32; 4] {
    if member != 0 {
        let scaled = member_value * 0.5;
        let sum = scaled + b;
        call(sum);
        follow();
    }
    src
}

/// The command machine: process records until the end pointer;
/// tag 0 forwards, tag 1 calls, anything else returns.
pub fn command_machine(
    records: &[(i32, usize, usize)],
    context: i32,
    add_fwd: &mut dyn FnMut(i32, usize, usize),
    call: &mut dyn FnMut(i32, usize),
) {
    for (tag, x, y) in records {
        match tag {
            0 => add_fwd(context, *y, *x),
            1 => call(context, *x),
            _ => return,
        }
    }
}

/// The save buffer entry removal: find the entry (index −1
/// when absent), store zero at that index regardless, clear
/// the entry field, and update the flags.
pub fn save_buffer_remove_entry(
    entries: &[usize],
    target: usize,
    flags: &mut u8,
    store_entry: &mut dyn FnMut(i32, usize),
    clear_field: &mut dyn FnMut(usize),
) {
    let mut index = -1i32;
    for (i, entry) in entries.iter().enumerate() {
        if *entry == target {
            index = i as i32;
            break;
        }
    }
    store_entry(index, 0);
    clear_field(target);
    *flags = (*flags & 0xdd) | 0x11;
}

/// The world stream write: base first, five values in order,
/// the shape save, and the conditional sixth value.
pub fn world_write_to_stream(
    values: [usize; 5],
    shape: usize,
    extra_value: usize,
    base: &mut dyn FnMut(),
    serialize: &mut dyn FnMut(usize),
    save_shape: &mut dyn FnMut(usize),
) {
    base();
    for value in values {
        serialize(value);
    }
    save_shape(shape);
    if shape != 0 {
        serialize(extra_value);
    }
}

/// The entry array compaction: entries whose pair both map to
/// 0x10 in the table are swapped toward the front cursor.
pub fn entry_array_compact(
    entries: &mut [usize],
    index: &mut i32,
    table: &[u8],
    pair_keys: &mut dyn FnMut(usize) -> (usize, usize),
) {
    let mut i = *index;
    while (i as usize) < entries.len() {
        let (k0, k1) = pair_keys(entries[i as usize]);
        if table[k0] == 0x10 && table[k1] == 0x10 {
            let j = *index;
            *index += 1;
            entries.swap(j as usize, i as usize);
        }
        i += 1;
    }
}

/// The simulation command run: when the clamped time reaches
/// the free list and the node flag is set, the timed node call
/// runs; the content count is zeroed; returns zero.
pub fn simulation_command_run(
    command_id: u32,
    free_list: u32,
    node_flag: u8,
    node: usize,
    timer: &mut dyn FnMut(i32),
    call_node: &mut dyn FnMut(usize),
    content_count: &mut u32,
) -> i32 {
    if command_id >= free_list && node_flag != 0 {
        timer(1);
        call_node(node);
        timer(2);
    }
    *content_count = 0;
    0
}

/// The type-2 pair dispatch: each side with type 2 routes the
/// other side's owner through its owner's slot 0x24.
pub fn pair_type2_dispatch(
    type_a: i32,
    type_b: i32,
    dispatch: &mut dyn FnMut(bool),
) {
    if type_a == 2 {
        dispatch(true);
    }
    if type_b == 2 {
        dispatch(false);
    }
}

/// The type-3 pair dispatch: both type 3 returns at once;
/// otherwise each type-3 side routes the other.
pub fn pair_type3_dispatch(
    type_a: i32,
    type_b: i32,
    dispatch: &mut dyn FnMut(bool),
) {
    if type_a == 3 && type_b == 3 {
        return;
    }
    if type_a == 3 {
        dispatch(true);
    }
    if type_b == 3 {
        dispatch(false);
    }
}

/// The world agent invoke: the entry is reached through the
/// signed displacement in the root; its interface is invoked,
/// then the follow-up runs.
pub fn world_agent_invoke(
    owner: usize,
    root: usize,
    displacement: i8,
    entry_of: &mut dyn FnMut(usize) -> usize,
    invoke: &mut dyn FnMut(usize, usize),
    follow_up: &mut dyn FnMut(usize),
) {
    let entry = entry_of(root + (displacement as usize) + 0xb8);
    invoke(entry, owner);
    follow_up(owner);
}

/// The world callback timing: when the check passes, the
/// stamped or plain call runs, and the time is stored.
pub fn world_callback_time(
    object: usize,
    check: &mut dyn FnMut(usize) -> i32,
    tls_value: &mut dyn FnMut() -> usize,
    stamp: &mut dyn FnMut(i32),
    call: &mut dyn FnMut(usize),
    get_time: &mut dyn FnMut() -> u64,
) -> u64 {
    if check(object) == 0 {
        if tls_value() != 0 {
            stamp(1);
            call(object);
            stamp(2);
        } else {
            call(object);
        }
    }
    get_time()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_diag() {
        assert_eq!(inverse_max_diagonal([2.0, 4.0, 1.0]), [0.25; 3]);
        assert_eq!(inverse_max_diagonal([-1.0, 0.0, -2.0]), [0.0; 3]);
    }

    #[test]
    fn remove_entry_flags() {
        let mut flags = 0xffu8;
        let mut stored = (0i32, 1usize);
        let mut store = |i: i32, v: usize| stored = (i, v);
        let mut clear = |_: usize| {};
        save_buffer_remove_entry(&[10, 20], 20, &mut flags, &mut store, &mut clear);
        assert_eq!(stored, (1, 0));
        assert_eq!(flags, 0xdd | 0x11);
    }
}
