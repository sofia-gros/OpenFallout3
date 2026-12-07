//! Continuation bundle WB2, physics-side bodies: memory stream
//! reads, animation access, matrix operations and reflection.

/// The memory-stream read with swap: copy the clamped range,
/// advance, then run the buffer swap over the FULL requested
/// length; returns the copied count.
pub fn mem_stream_read_swap(
    stream: usize,
    buffer: usize,
    length: u32,
    arg_a: usize,
    arg_b: usize,
    position: &mut u32,
    size: u32,
    copy: &mut dyn FnMut(usize, usize, u32),
    swap: &mut dyn FnMut(usize, u32, usize, usize),
) -> u32 {
    if length == 0 {
        return 0;
    }
    let pos = *position;
    let available = size - pos;
    let mut copied = length;
    if copied > available {
        copied = available;
    }
    copy(buffer, stream + (pos as usize), copied);
    *position += copied;
    swap(buffer, length, arg_a, arg_b);
    copied
}

/// The animation copy values: six fields copied in order.
pub fn animation_copy_values(src: &[usize; 6]) -> [usize; 6] {
    *src
}

/// The wavelet time-to-index conversion: the last index scales
/// the normalized time; overflow clamps to the last-but-one
/// index with fraction 1.
pub fn wavelet_time_to_index(time: f32, duration: f32, track_count: u32) -> (u32, f32) {
    let last = track_count - 1;
    let x = time / duration * (last as f32);
    let mut index = x as u32;
    if index > last - 1 {
        index = last - 1;
        return (index, 1.0);
    }
    (index, x - (index as f32))
}

/// The chunk range computation: the start offset adds the
/// dynamic dof count to the block offset; the size is the next
/// offset difference, or the track remainder for the last
/// block.
pub fn wavelet_chunk_range(
    offsets: &[u32],
    block: u32,
    num_indices: u32,
    num_tracks: u32,
) -> (u32, u32) {
    let start = offsets[block as usize];
    let size = if block != num_indices - 1 {
        offsets[(block + 1) as usize] - offsets[block as usize]
    } else {
        num_tracks - offsets[block as usize]
    };
    (start, size)
}

/// The DMA descriptor fill: two fixed descriptors, the slot
/// chunk into the third, and the next slot's chunk into the
/// fourth when the mode is 4.
pub fn dma_descriptor_fill(
    offset: u32,
    slot_size: u32,
    num_slots: u32,
    mode: i32,
    fill_chunk: &mut dyn FnMut(u32, i32),
) -> u32 {
    let slot = offset / slot_size;
    fill_chunk(slot, 2);
    if mode == 4 {
        let next = (slot + 1) % num_slots;
        fill_chunk(next, 3);
    }
    slot
}

/// The vector fill loop: each group of three vectors takes the
/// zero vector, the global vector and the broadcast global
/// scalar.
pub fn vector_fill_loop(
    dest: &mut [[f32; 4]],
    count: u32,
    global_vector: [f32; 4],
    global_scalar: f32,
) {
    if count > 0 {
        let mut i = 0usize;
        let mut remaining = count;
        loop {
            dest[i] = [0.0; 4];
            dest[i + 1] = global_vector;
            dest[i + 2] = [global_scalar; 4];
            i += 3;
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
}

/// The footstep array destruction: eleven releases in reverse
/// order, the last five with kind 4 and the first six with
/// kind 1 (indices 10 down to 0).
pub fn footstep_release_all(release: &mut dyn FnMut(i32, i32)) {
    for index in (5..=10).rev() {
        release(index, 4);
    }
    for index in (0..=4).rev() {
        release(index, 1);
    }
}

/// The owned-array destruction: install the first table, free
/// the array unless the ownership bit is set, reset the fields,
/// install the base table.
pub fn owned_array_destroy(
    data: usize,
    cap_bits: u32,
    state: &mut [usize; 3],
    set_table: &mut dyn FnMut(usize),
    table_first: usize,
    table_base: usize,
    free_array: &mut dyn FnMut(usize, u32),
) {
    set_table(table_first);
    state[0] = 0;
    if (cap_bits & 0x8000_0000) == 0 {
        free_array(data, (cap_bits & 0x3fff_ffff) * 4);
    }
    state[1] = 0;
    state[2] = 0x8000_0000;
    set_table(table_base);
}

/// The shape inner pointer: types 0 and 8 use the first field,
/// types 1, 2, 6 and 7 the second; anything else reports an
/// error and gives null.
pub fn shape_inner_pointer(shape_type: i32, shape: usize, report_error: &mut dyn FnMut()) -> usize {
    match shape_type {
        0 => shape + 0x20,
        1 | 2 | 6 | 7 => shape + 0x50,
        8 => shape + 0x20,
        _ => {
            report_error();
            0
        }
    }
}

/// The best-actor selection: five scored candidates in order;
/// the last score, when it beats the best, discards the
/// selection entirely (returns null).
pub fn select_best_actor(scores: [f32; 6], actors: [usize; 5]) -> usize {
    let mut best = 0.0f32;
    let mut sel = 0usize;
    for i in 0..5 {
        let v = scores[i];
        if v > best {
            sel = actors[i];
            best = v;
        }
    }
    if scores[5] > best {
        return 0;
    }
    sel
}

/// Finds the largest absolute off-diagonal element (i < j),
/// reporting its row and column.
pub fn matrix_max_off_diagonal(m: &[[f32; 3]; 3]) -> (i32, i32, f32) {
    let mut max_val = 0.0f32;
    let mut row_out = 0;
    let mut col_out = 0;
    for i in 0..3 {
        for j in 0..3 {
            if i < j {
                let v = m[i][j].abs();
                if v >= max_val {
                    row_out = i;
                    max_val = v;
                    col_out = j;
                }
            }
        }
    }
    (row_out as i32, col_out as i32, max_val)
}

/// Subtracts the columns of the other matrix; returns the OTHER
/// matrix pointer value.
pub fn matrix4_subtract_columns(rows: &mut [[f32; 4]; 4], other: &[[f32; 4]; 4]) -> usize {
    for r in 0..4 {
        for c in 0..4 {
            rows[r][c] -= other[r][c];
        }
    }
    other.as_ptr() as usize
}

/// Scales every row by the vector's first component.
pub fn matrix4_scale_rows_by_x(rows: &mut [[f32; 4]; 4], v: &[f32; 4]) {
    for row in rows.iter_mut() {
        for c in 0..4 {
            row[c] *= v[0];
        }
    }
}

/// The matrix product through the transposed left operand:
/// destination[row][col] is the dot of the input row with the
/// transposed column.
pub fn matrix4_multiply_transposed(left: &[[f32; 4]; 4], input: &[[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let mut columns = [[0.0f32; 4]; 4];
    for r in 0..4 {
        for c in 0..4 {
            columns[c][r] = left[r][c];
        }
    }
    let mut dest = [[0.0f32; 4]; 4];
    for row in 0..4 {
        for col in 0..4 {
            let mut sum = 0.0f32;
            for k in 0..4 {
                sum += input[row][k] * columns[col][k];
            }
            dest[row][col] = sum;
        }
    }
    dest
}

/// The approximate-identity check on the fourth column: the
/// absolute differences against the reference must all be
/// within the reference's first value; only three lanes are
/// masked.
pub fn matrix4_column_is_identity(data: &[f32; 16], ref_a: f32, ref_b: f32) -> bool {
    let column = [data[3], data[7], data[11], data[15]];
    let reference = [ref_a, ref_a, ref_a, ref_b];
    let mut mask = 0;
    for i in 0..4 {
        if (column[i] - reference[i]).abs() <= ref_a {
            mask |= 1 << i;
        }
    }
    (mask & 7) == 7
}

/// The matrix transpose, written out.
pub fn matrix4_transpose(data: &[f32; 16]) -> [f32; 16] {
    let mut out = [0.0f32; 16];
    for r in 0..4 {
        for c in 0..4 {
            out[c * 4 + r] = data[r * 4 + c];
        }
    }
    out
}

/// The straight 16-float copy.
pub fn matrix4_copy(data: &[f32; 16]) -> [f32; 16] {
    *data
}

/// Copies the source rows into a temporary, scales it by the
/// global value, then multiplies into the destination.
pub fn matrix4_scaled_multiply(
    dst: usize,
    src: &[[f32; 4]; 4],
    global_value: f32,
    scale_temp: &mut dyn FnMut(&[[f32; 4]; 4], f32),
    multiply: &mut dyn FnMut(usize, &[[f32; 4]; 4]),
) {
    let temp = *src;
    scale_temp(&temp, global_value);
    multiply(dst, &temp);
}

/// The matrix-6 block transpose: the diagonal blocks copy
/// straight, the off-diagonal blocks swap.
pub fn matrix6_transpose_blocks(blocks: &[[usize; 2]; 2], set_from: &mut dyn FnMut(usize, usize)) {
    set_from(blocks[0][0], blocks[0][0]);
    set_from(blocks[0][1], blocks[1][0]);
    set_from(blocks[1][0], blocks[0][1]);
    set_from(blocks[1][1], blocks[1][1]);
}

/// The vector subtract groups: two group subtracts at offsets
/// 0 and 3, then six single subtracts.
pub fn vector_subtract_groups(
    dst: usize,
    src: usize,
    subtract_group: &mut dyn FnMut(usize, usize),
    subtract: &mut dyn FnMut(usize, usize),
) {
    subtract_group(dst, src);
    subtract_group(dst + 3, src + 3);
    for i in 6..12 {
        subtract(dst + i, src + i);
    }
}

/// The vector difference: the source vector (or the global zero
/// when there is no source) minus the built result vector.
pub fn subtract_vectors(
    holder_base: usize,
    object: usize,
    source: usize,
    build_result: &mut dyn FnMut(usize, usize) -> [f32; 4],
    source_vector: &mut dyn FnMut(usize) -> [f32; 4],
    guard: &mut dyn FnMut(),
) -> [f32; 4] {
    let res = build_result(holder_base + 0xb0, object + 0x570);
    let mut vec = [0.0f32; 4];
    if source != 0 {
        guard();
        vec = source_vector(source);
        guard();
    }
    [vec[0] - res[0], vec[1] - res[1], vec[2] - res[2], vec[3] - res[3]]
}

/// The 3x3 vector transform: y-row plus x-row plus z-row, in
/// that accumulation order.
pub fn vector_transform_3x3(matrix: &[f32; 12], v: &[f32; 4]) -> [f32; 4] {
    let mut result = [0.0f32; 4];
    for i in 0..4 {
        result[i] = v[1] * matrix[4 + i] + v[0] * matrix[i];
        result[i] += v[2] * matrix[8 + i];
    }
    result
}

/// The class signature computation: write each class in the
/// inheritance chain into the CRC unless only the local class
/// is requested.
pub fn compute_signature(
    first: usize,
    local_only: bool,
    write_class: &mut dyn FnMut(usize, &mut u32),
    parent_of: &mut dyn FnMut(usize) -> usize,
    crc_finish: &mut dyn FnMut(u32) -> u32,
) -> u32 {
    let mut crc = 0u32;
    let recurse = !local_only;
    let mut c = first;
    while c != 0 {
        write_class(c, &mut crc);
        if !recurse {
            break;
        }
        c = parent_of(c);
    }
    crc_finish(crc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wavelet_index() {
        assert_eq!(wavelet_time_to_index(0.5, 1.0, 11), (5, 0.0));
        assert_eq!(wavelet_time_to_index(1.0, 1.0, 11), (9, 1.0));
    }

    #[test]
    fn best_actor_quirk() {
        assert_eq!(select_best_actor([1.0, 5.0, 2.0, 0.0, 0.0, 3.0], [10, 20, 30, 40, 50]), 20);
        assert_eq!(select_best_actor([1.0, 5.0, 2.0, 0.0, 0.0, 9.0], [10, 20, 30, 40, 50]), 0);
    }
}
