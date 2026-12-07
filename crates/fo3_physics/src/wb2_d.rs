//! Continuation bundle WB2, agent and machine bodies.

/// The GSK separating normal: build the relative transform,
/// run the solver, rotate the normal into body A's frame, and
/// set its w to the solver w minus both sphere radii.
pub fn gsk_separating_normal(
    body_a: usize,
    body_b: usize,
    solver: usize,
    build_transform: &mut dyn FnMut(usize, usize),
    solve: &mut dyn FnMut(usize, usize, usize, &mut [f32; 4]),
    rotate: &mut dyn FnMut(usize, &[f32; 4]) -> [f32; 4],
    radius_a: f32,
    radius_b: f32,
) -> [f32; 4] {
    build_transform(body_a, body_b);
    let mut normal = [0.0f32; 4];
    solve(body_a, body_b, solver, &mut normal);
    let mut out = rotate(body_a, &normal);
    out[3] = normal[3] - radius_a - radius_b;
    out
}

/// Removes the potential with the given id: entries are 8-byte
/// records starting after the header; a match removes by index.
pub fn gskf_remove_potential(ids: &[u16], id: u16, remove: &mut dyn FnMut(i32)) {
    let mut i = 0;
    if !ids.is_empty() {
        loop {
            if ids[i] == id {
                remove(i as i32);
                return;
            }
            i += 1;
            if i >= ids.len() {
                break;
            }
        }
    }
}

/// The convex-list dispatch gate: only when the byte at 0x84 is
/// clear, build the local, query the agent's slot 0x14 and
/// dispatch.
pub fn convex_list_dispatch(
    gate_byte: u8,
    arg1: i32,
    agent_ptr: usize,
    arg3: i32,
    member_0x08: i32,
    arg4: i32,
    agent_slot14: &mut dyn FnMut(usize) -> i32,
    dispatch: &mut dyn FnMut([i32; 5], i32),
) {
    if gate_byte == 0 {
        let local = [arg1, agent_ptr as i32, arg3, member_0x08, arg4];
        let result = agent_slot14(agent_ptr);
        dispatch(local, result);
    }
}

/// The convex-list agent construction: base init, table
/// install, the copied word and flags, the transform build and
/// the member init with both first elements; both floats take
/// the global value.
pub fn convex_list_agent_construct(
    object: usize,
    a: &[i32],
    b: &[i32],
    c: i32,
    d: usize,
    table: usize,
    global_float: f32,
    base_init: &mut dyn FnMut(&[i32], &[i32], usize),
    set_table: &mut dyn FnMut(usize, usize),
    write_fields: &mut dyn FnMut(usize, i32, u8, u8, f32, f32),
    member_init: &mut dyn FnMut(usize, i32, i32),
) -> usize {
    base_init(a, b, d);
    set_table(object, table);
    write_fields(object, c, 1, 0, global_float, global_float);
    member_init(object, a[0], b[0]);
    object
}

/// The agent-3 function table: thirteen fields installed in
/// order (two pointers, five zeros, five more pointers, flag 1).
pub fn agent3_table_init(fields: &mut [usize; 13], entries: [usize; 7]) {
    fields[0] = entries[0];
    fields[1] = entries[1];
    fields[2] = 0;
    fields[3] = 0;
    fields[4] = 0;
    fields[5] = 0;
    fields[6] = 0;
    fields[7] = entries[2];
    fields[8] = entries[3];
    fields[9] = entries[4];
    fields[10] = entries[5];
    fields[11] = entries[6];
    fields[12] = 1;
}

/// The collection-collection local build: both objects are
/// dereferenced, their slot 0x14 results captured, and the
/// worker called with the assembled local.
pub fn collection_local_build(
    a2: usize,
    first_obj_ptr: usize,
    second_obj_ptr: usize,
    a5: usize,
    a6: usize,
    a7: usize,
    deref: &mut dyn FnMut(usize) -> usize,
    slot14: &mut dyn FnMut(usize) -> usize,
    call: &mut dyn FnMut(usize, [usize; 7]),
) {
    let first = deref(first_obj_ptr);
    let second = deref(second_obj_ptr);
    let mut s = [0usize; 7];
    s[0] = first_obj_ptr;
    s[1] = second_obj_ptr;
    s[4] = a5;
    s[5] = a6;
    s[6] = a7;
    s[2] = slot14(first);
    s[3] = slot14(second);
    call(a2, s);
}

/// The script registration: build the data, add the (9,9)
/// entry, set both flags, add (8,9), (9,8), (8,8), and set the
/// script byte at 0x1e22.
pub fn collection_script_register(
    script: usize,
    init_data: &mut dyn FnMut(&mut [u8; 8]),
    add_entry: &mut dyn FnMut(usize, &[u8; 8], i32, i32),
    set_byte: &mut dyn FnMut(usize, u8),
) {
    let mut data = [0u8; 8];
    init_data(&mut data);
    add_entry(script, &data, 9, 9);
    data[1] = 1;
    data[2] = 1;
    add_entry(script, &data, 8, 9);
    add_entry(script, &data, 9, 8);
    add_entry(script, &data, 8, 8);
    set_byte(script + 0x1e22, 1);
}

/// The quicksort with the middle pivot and tail recursion on
/// the right partition.
pub fn quicksort_entries<T: Copy>(
    arr: &mut [T],
    low: i32,
    high: i32,
    less: &mut dyn FnMut(&T, &T) -> bool,
) {
    let mut low = low;
    let high = high;
    'begin: loop {
        let mut j = high;
        let mut i = low;
        let pivot = arr[((low + high) >> 1) as usize];
        loop {
            while less(&arr[i as usize], &pivot) {
                i += 1;
            }
            while less(&pivot, &arr[j as usize]) {
                j -= 1;
            }
            if j >= i {
                if j != i {
                    arr.swap(i as usize, j as usize);
                }
                j -= 1;
                i += 1;
            }
            if i > j {
                break;
            }
        }
        if low < j {
            quicksort_entries(arr, low, j, less);
        }
        if i < high {
            low = i;
            continue 'begin;
        }
        break;
    }
}

/// The oriented box construction through reinterpretation;
/// returns this.
pub fn oriented_box_construct(
    object: usize,
    centre: usize,
    extent: usize,
    axes: usize,
    construct: &mut dyn FnMut(usize, usize, usize, usize),
) -> usize {
    construct(object, centre, extent, axes);
    object
}

/// The convex-list agent-3 registration gate: a flagged byte
/// at +0x0b skips everything; otherwise the agent from the
/// argument block is named, used and finished.
pub fn convex_list_agent3_gate(
    b: usize,
    c: usize,
    flag_byte: u8,
    agent_of: &mut dyn FnMut(usize) -> usize,
    set_name: &mut dyn FnMut(usize),
    call: &mut dyn FnMut(usize, usize, usize),
    finish: &mut dyn FnMut(usize),
) {
    if flag_byte & 0x20 != 0 {
        return;
    }
    let agent = agent_of(c + 4);
    set_name(agent);
    call(b + 0x10, c, agent);
    finish(agent);
}

/// The stack-arguments call: when the object's flag byte is
/// clear, forward its fields to the worker.
pub fn stack_args_call(
    object: usize,
    flag_byte: u8,
    first: f32,
    second: f32,
    third: i32,
    call: &mut dyn FnMut(usize, f32, f32, i32),
) {
    if flag_byte & 0x20 == 0 {
        call(object + 0x10, first, second, third);
    }
}

/// The block pool initialization: zero the count, grow to 4,
/// expand once, allocate the first block and stamp its fields.
pub fn block_pool_init(
    blocks: usize,
    grow: &mut dyn FnMut(usize, i32),
    expand_one: &mut dyn FnMut(usize),
    allocate_block: &mut dyn FnMut(i32) -> usize,
    store_block: &mut dyn FnMut(usize, usize),
    stamp: &mut dyn FnMut(usize, [i32; 5]),
) {
    grow(blocks, 4);
    expand_one(blocks);
    let block = allocate_block(0x200);
    store_block(blocks, block);
    stamp(block, [0x10, 1, -1, -1, 0x10]);
}

/// The pair update: the b side updates first through self,
/// then the a side through the other updater; only changed
/// sides run.
pub fn pair_update(
    dest: &mut [i32; 2],
    src: &[i32; 2],
    flag: i32,
    y: i32,
    out_b: &mut [i32; 2],
    out_a: &mut [i32; 2],
    update_self: &mut dyn FnMut(i32, i32) -> i32,
    update_other: &mut dyn FnMut(i32, i32) -> i32,
) {
    let b = src[1];
    if dest[1] != b {
        dest[1] = b;
        out_b[0] = update_self(b, flag);
        out_b[1] = b;
    }
    let a = src[0];
    if dest[0] != a {
        dest[0] = a;
        out_a[0] = update_other(a, y);
        out_a[1] = a;
    }
}

/// The entry range shift: entries whose first field differs
/// from a by [0, limit) are shifted by (b − a).
pub fn entry_range_shift(entries: &mut [[i32; 2]], a: i32, b: i32, limit: i32) {
    for entry in entries.iter_mut() {
        let diff = entry[0] - a;
        if diff >= 0 && diff < limit {
            entry[0] = diff + b;
            entry[1] += b - a;
        }
    }
}

/// Finds an entry by key, clearing its two flag bytes on a
/// match; returns the index (or the count when absent).
pub fn find_entry_by_key(entries: &[[u8; 4]], key: u16, clear: &mut dyn FnMut(i32)) -> i32 {
    let mut i = 0;
    if !entries.is_empty() {
        loop {
            let entry_key = u16::from_le_bytes([entries[i][2], entries[i][3]]);
            if entry_key == key {
                clear(i as i32);
                return i as i32;
            }
            i += 1;
            if i >= entries.len() {
                break;
            }
        }
    }
    i as i32
}

/// The record release and size computation: release the
/// entries at +0x0c, compute the aligned record size from the
/// three count bytes, zero the out byte, and return the next
/// record pointer.
pub fn record_release_and_size(
    record: usize,
    count_bytes: [u8; 3],
    release: &mut dyn FnMut(usize),
    zero_out_byte: &mut dyn FnMut(),
) -> usize {
    release(record + 0x0c);
    let count = (count_bytes[0] as u32) + (count_bytes[1] as u32) + (count_bytes[2] as u32) * 4;
    let scaled = count * 2 + 4;
    let mut size = scaled + 27;
    size &= !0x0F;
    zero_out_byte();
    record + (size as usize)
}

/// The box manifold reset: eight entry values zeroed (stride
/// two shorts), count and both flags zeroed; returns this.
pub fn box_manifold_reset(object: usize, values: &mut [u16; 15], state: &mut [i32; 3]) -> usize {
    for i in 0..8 {
        values[i * 2] = 0;
    }
    state[0] = 0;
    state[1] = 0;
    state[2] = 0;
    object
}

/// The box point insertion: over 8 existing points fails; a
/// duplicate key fails; below 8 the key word is stored and the
/// index returned.
pub fn box_point_insert(
    count: u8,
    key_word: u32,
    contains: &mut dyn FnMut(u32) -> bool,
    store: &mut dyn FnMut(u8, u32),
) -> i32 {
    if count > 8 {
        return -1;
    }
    if contains(key_word) {
        return -1;
    }
    let idx = count;
    if idx < 8 {
        store(idx, key_word);
        return idx as i32;
    }
    -1
}

/// The two-phase entry removal shift over the int array.
pub fn entry_data_shift_remove(data: &mut [i32], first: i32, second: i32, length: &mut i32) {
    let mut p = first as usize;
    let p_end = (second - 1) as usize;
    while p < p_end {
        data[p] = data[p + 1];
        p += 1;
    }
    let count = *length;
    let p_last = (count - 2) as usize;
    *length = count - 2;
    while p < p_last {
        data[p] = data[p + 2];
        p += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quicksort_works() {
        let mut v = [5i32, 2, 9, 1, 7, 3];
        let mut less = |a: &i32, b: &i32| a < b;
        quicksort_entries(&mut v, 0, 5, &mut less);
        assert_eq!(v, [1, 2, 3, 5, 7, 9]);
    }

    #[test]
    fn shift_remove() {
        let mut data = [0, 1, 2, 3, 4, 5, 6, 7];
        let mut len = 8;
        entry_data_shift_remove(&mut data, 1, 4, &mut len);
        assert_eq!(len, 6);
        assert_eq!(&data[..4], &[0, 2, 3, 5]);
    }
}
