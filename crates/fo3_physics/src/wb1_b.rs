//! Continuation bundle WB1, physics-side bodies: tree-node
//! filters, temp-effect destruction, file transfer callbacks,
//! memory streams, wavelet buffers, footstep info, skeleton
//! utils and matrix norms.

/// Gets or creates the child; when it exists, its filter value is
/// taken from the node's source (or zero); the follow-up always
/// runs on the node.
pub fn tree_node_child_filter(
    node: usize,
    get_or_create: &mut dyn FnMut() -> usize,
    get_source: &mut dyn FnMut(usize) -> usize,
    read_filter: &mut dyn FnMut(usize) -> u32,
    write_filter: &mut dyn FnMut(usize, u32),
    follow_up: &mut dyn FnMut(usize),
) {
    let child = get_or_create();
    if child != 0 {
        let source = get_source(node);
        let value = if source != 0 { read_filter(source) } else { 0 };
        write_filter(child, value);
    }
    follow_up(node);
}

/// The temp-effect destruction: base call, class table installed,
/// word at offset 12 zeroed; returns this.
pub fn temp_effect_destroy(object: usize, table: usize, base_call: &mut dyn FnMut(usize), set_table: &mut dyn FnMut(usize, usize), zero_word: &mut dyn FnMut(usize)) -> usize {
    base_call(object);
    set_table(object, table);
    zero_word(object + 0x0c);
    object
}

/// The object-reference construction sequence: initialize, then
/// four class-table installs each followed by its counter
/// increment, with the field resets in the recorded order.
pub fn object_refr_construct(
    state: &mut [usize; 4],
    counters: &mut [i32; 4],
    tables: [usize; 4],
    initialize: &mut dyn FnMut(),
) {
    initialize();
    state[0] = tables[0];
    state[1] = 0;
    state[2] = 0;
    counters[0] += 1;
    state[0] = tables[1];
    counters[1] += 1;
    state[0] = tables[2];
    counters[2] += 1;
    state[3] = 0;
    state[0] = tables[3];
    counters[3] += 1;
    state[3] = 0;
}

/// The script-world entity move: save the position, set the new
/// one, run both calls under the lock count, release when the
/// count reaches zero and the flags allow, then restore.
pub fn script_world_move(
    motion_pos: &mut [f32; 4],
    pos: &[f32; 4],
    lock_count: &mut i32,
    flag_0x8c: u8,
    flag_0x80: usize,
    call_a: &mut dyn FnMut(),
    call_b: &mut dyn FnMut(),
    release: &mut dyn FnMut(),
) {
    let saved = *pos;
    *motion_pos = *pos;
    *lock_count += 1;
    call_a();
    call_b();
    *lock_count -= 1;
    if *lock_count == 0 && flag_0x8c == 0 && flag_0x80 != 0 {
        release();
    }
    *motion_pos = saved;
}

/// The file-transfer callback pair selection: swapping installs
/// the swap pair, otherwise the plain pair.
pub fn file_transfer_callbacks(enable_swap: bool, slots: &mut [usize; 2], swap_pair: [usize; 2], plain_pair: [usize; 2]) {
    if enable_swap {
        *slots = swap_pair;
    } else {
        *slots = plain_pair;
    }
}

/// The memory-object construction: the first word takes the
/// global value, the name is the empty sentinel, the rest zero.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct MemObjectState {
    pub first_word: u32,
    pub name: usize,
    pub controller: usize,
    pub extra_data: usize,
    pub extra_data_size: i32,
    pub extra_data_capacity: i32,
}

pub fn new_mem_object(global_word: u32, empty_sentinel: usize) -> MemObjectState {
    MemObjectState { first_word: global_word, name: empty_sentinel, ..Default::default() }
}

/// The memory-stream relative seek: the new position must stay
/// within [0, size); both position words are updated.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct MemStreamState {
    pub pad_0x00: [u8; 0x04],
    pub position_copy: u32,
    pub pad_0x08: [u8; 0x0c],
    pub position: u32,
    pub pad_0x18: [u8; 0x04],
    pub size: u32,
}

impl MemStreamState {
    pub fn seek_relative(&mut self, delta: i32) {
        let value = self.position as i32 + delta;
        if value >= 0 && (value as u32) < self.size {
            self.position = value as u32;
            self.position_copy = value as u32;
        }
    }

    /// Reads up to count bytes, clamped to the available range;
    /// returns the number read.
    pub fn read(&mut self, count: u32, available: u32, copy: &mut dyn FnMut(u32)) -> u32 {
        let mut count = count;
        if count > available {
            count = available;
        }
        copy(count);
        self.position += count;
        count
    }
}

/// The wavelet stream write: the size is the dof count times the
/// count, doubled twice; the control calls run in order and the
/// last one's result is returned.
pub fn wavelet_stream_write(
    dof_count: i32,
    count: i32,
    get_r1: &mut dyn FnMut() -> i32,
    ctrl_begin: &mut dyn FnMut(),
    ctrl_write: &mut dyn FnMut(i32, i32, i32),
    ctrl_end: &mut dyn FnMut() -> i32,
) -> i32 {
    let r1 = get_r1();
    let mut size = dof_count * count;
    size *= 2;
    size *= 2;
    ctrl_begin();
    ctrl_write(count, r1, size);
    ctrl_end()
}

/// Zeroes count ints (only when count is positive).
pub fn zero_int_array(values: &mut [i32]) {
    if !values.is_empty() {
        for v in values.iter_mut() {
            *v = 0;
        }
    }
}

/// Swaps the two bytes of a short.
pub fn byte_swap_u16(value: u16) -> u16 {
    value.swap_bytes()
}

/// Writes the buffer in blocks: the block count rounds up by dof,
/// each block writes blockBytes from successive data offsets.
pub fn wavelet_buffer_write(
    num_elements: i32,
    dof_count: i32,
    element_index: i32,
    data: usize,
    write: &mut dyn FnMut(usize, i32),
) {
    let num_blocks = (num_elements - 1) / dof_count + 1;
    let block_bytes = element_index * dof_count * 4;
    for i in 0..num_blocks {
        write(data + (i as usize), block_bytes);
    }
}

/// The footstep info reset fields.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct FootstepReset {
    pub word_0x00: i32,
    pub word_0x04: i32,
    pub word_0x08: i32,
}

pub fn reset_footstep() -> FootstepReset {
    FootstepReset { word_0x00: -1, word_0x04: 0, word_0x08: 0 }
}

/// The footstep analysis construction: six arrays are created
/// with the recorded fill values, three fields are stored (in the
/// order value2, value3, value1) and the five names are set.
pub fn footstep_construct(
    size: i32,
    value1: f32,
    value2: f32,
    value3: f32,
    names: [usize; 5],
    make_array: &mut dyn FnMut(i32, f32),
    store_field: &mut dyn FnMut(i32, f32),
    set_name: &mut dyn FnMut(i32, usize),
) {
    make_array(size, 3.40282e38);
    make_array(size, -3.40282e38);
    make_array(size, 3.40282e38);
    make_array(size, -3.40282e38);
    make_array(size, 0.0);
    make_array(size, 1.0);
    store_field(0x8c, value2);
    store_field(0x90, value3);
    store_field(0x94, value1);
    for (i, name) in names.iter().enumerate() {
        set_name(i as i32, *name);
    }
}

/// Creates an object, adds it to the indexed values, adds its
/// reference, and returns the last element.
pub fn create_and_add_object(
    construct: &mut dyn FnMut() -> usize,
    add_back: &mut dyn FnMut(usize),
    add_ref: &mut dyn FnMut(usize),
    last_element: &mut dyn FnMut() -> usize,
) -> usize {
    let p = construct();
    add_back(p);
    add_ref(p);
    last_element()
}

/// The allocator deleting-destructor shape: cleanup first, then
/// the holder's allocator frees when flag bit 0 is set.
pub fn allocator_destroy(object: usize, size: i32, flags: u32, cleanup: &mut dyn FnMut(usize), free: &mut dyn FnMut(usize, i32)) -> usize {
    cleanup(object);
    if flags & 1 != 0 {
        free(object, size);
    }
    object
}

/// ブロードフェーズのアロケータ値ペア取得。仮想テーブルポインタが
/// ある場合だけ、キー 0x1006 と 0x1007 で引いた2つの値を引数側の
/// 出力先へ順に書き込む。ポインタが無ければ何もしない。
pub fn broadphase_allocator_pair(
    table: usize,
    first_out: &mut i32,
    second_out: &mut i32,
    lookup: &mut dyn FnMut(usize, i32) -> i32,
) {
    if table != 0 {
        *first_out = lookup(table, 0x1006);
        *second_out = lookup(table, 0x1007);
    }
}

/// Zeroes the byte at offset 4 of every entry pointer.
pub fn skeleton_clear_entry_bytes(entries: &[usize], write_byte: &mut dyn FnMut(usize, u8)) {
    for entry in entries {
        write_byte(*entry + 4, 0);
    }
}

/// For each index, calls the worker on the three 0x30-strided
/// slots with the broadcast weight vector.
pub fn skeleton_slot_loop(
    indices: &[i16],
    b1: usize,
    b2: usize,
    b3: usize,
    weight: f32,
    call: &mut dyn FnMut(usize, usize, f32, usize),
) {
    for index in indices {
        let off = (*index as usize) * 0x30;
        call(b1 + off, b2 + off, weight, b3 + off);
    }
}

/// The three-check chain: returns 1 on the first passing check.
pub fn ragdoll_three_checks(
    a: usize,
    b: usize,
    c: usize,
    check1: &mut dyn FnMut(usize, usize) -> bool,
    check2: &mut dyn FnMut(usize, usize) -> bool,
    check3: &mut dyn FnMut(usize) -> bool,
) -> i32 {
    if check1(a, b) {
        return 1;
    }
    if check2(b, c) {
        return 1;
    }
    if check3(b) {
        return 1;
    }
    0
}

/// The Euclidean norm of the elements.
pub fn vector_norm(elements: &[f32]) -> f32 {
    let mut sum = 0.0f32;
    for e in elements {
        sum += e * e;
    }
    sum.sqrt()
}

/// The matrix norm over the twelve floats in column order: for
/// each of the three columns, accumulate the three row squares.
pub fn matrix_norm_12(m: &[f32; 12]) -> f32 {
    let mut sum = 0.0f32;
    for i in 0..3 {
        sum = m[i] * m[i] + sum;
        sum = m[i + 4] * m[i + 4] + sum;
        sum = m[i + 8] * m[i + 8] + sum;
    }
    sum.sqrt()
}

/// Copies the four rows in and runs the follow-up with the value.
pub fn matrix4_copy_rows_and_call(rows: &mut [[f32; 4]; 4], source: &[[f32; 4]; 4], value: f32, follow: &mut dyn FnMut(f32)) {
    *rows = *source;
    follow(value);
}

/// Adds the other matrix's rows into this one and returns the
/// OTHER matrix (as the original does).
pub fn matrix4_add_rows<'a>(rows: &mut [[f32; 4]; 4], other: &'a [[f32; 4]; 4]) -> &'a [[f32; 4]; 4] {
    for r in 0..4 {
        for c in 0..4 {
            rows[r][c] += other[r][c];
        }
    }
    other
}

/// Sets the projective diagonal entries: [11], [7], [3] to zero
/// and [15] to one, in that order.
pub fn matrix4_projective_diagonal(data: &mut [f32; 16]) {
    data[11] = 0.0;
    data[7] = 0.0;
    data[3] = 0.0;
    data[15] = 1.0;
}

/// Copies the four source rows, then writes the same projective
/// entries in the order 3, 7, 11, 15.
pub fn matrix4_copy_and_projective(rows: &mut [[f32; 4]; 4], source: &[[f32; 4]; 4]) {
    *rows = *source;
    let flat = unsafe { &mut *(rows as *mut [[f32; 4]; 4] as *mut [f32; 16]) };
    flat[3] = 0.0;
    flat[7] = 0.0;
    flat[11] = 0.0;
    flat[15] = 1.0;
}

/// The six-block add: three plain adds then three add4 calls, in
/// field order.
pub fn matrix6_block_add(dst: usize, src: usize, add: &mut dyn FnMut(usize, usize), add4: &mut dyn FnMut(usize, usize)) {
    add(dst, src);
    add(dst + 1, src + 1);
    add(dst + 2, src + 2);
    add4(dst + 3, src + 3);
    add4(dst + 4, src + 4);
    add4(dst + 5, src + 5);
}

/// The QS transform export: the target receives the rotation part
/// (values from index 4), then its floats at +0x30 take values
/// 0..4.
pub fn qs_transform_export(
    values: &[f32; 8],
    target: usize,
    call: &mut dyn FnMut(usize, usize),
    write_float: &mut dyn FnMut(usize, f32),
) {
    call(target, values.as_ptr() as usize + 16);
    for i in 0..4 {
        write_float(target + 0x30 + i * 4, values[i]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn norm_values() {
        assert_eq!(vector_norm(&[3.0, 4.0]), 5.0);
        assert_eq!(byte_swap_u16(0x1234), 0x3412);
    }

    #[test]
    fn seek_bounds() {
        let mut s = MemStreamState { position: 10, size: 20, ..Default::default() };
        s.seek_relative(5);
        assert_eq!(s.position, 15);
        s.seek_relative(10);
        assert_eq!(s.position, 15);
        s.seek_relative(-20);
        assert_eq!(s.position, 15);
    }
}
