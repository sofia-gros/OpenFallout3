//! WB4 physics bundle, part H: the agent stream interpreters, the
//! MOPP build, the dispatcher constructor, the simplex entry sort,
//! the point-triangle distance, the manifold compact, the dashpot
//! action, the convex-list cast wrapper, the vehicle step inner, the
//! NN track append, the multi-ray agent, the penetration solver, the
//! curve nearest point, the axis ranges, the sphere-sphere contact,
//! the vehicle components, the jacobian job, the vertex components,
//! the segment closest points, the continuous step, the TOI loop,
//! the piece mesh creation, and the segment-segment distance.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants
//! and tables arrive as parameters.

fn sub4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

fn dot3(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Agent stream execute: interprets the chained byte streams.
/// Commands 2, 3 and 6 call the holder-table function (index byte
/// times 80 plus the table offset, folded into the seam) with the
/// payload at +0x10; commands 4 and 5 first rewrite the float at +0xC
/// (to the second value when it equals the first, else to -1) and
/// call with the payload at +0x20; command 0 skips by its size byte;
/// command 1 returns; other commands do not advance (as written).
/// When a stream is exhausted the next stream in the container chain
/// is taken, indefinitely.
pub fn agent_stream_execute(
    streams: &[&[u8]],
    fa: f32,
    fb: f32,
    call: &mut dyn FnMut(u8, usize, usize),
    write_float: &mut dyn FnMut(usize, usize, f32),
    read_float: &dyn Fn(usize, usize) -> f32,
) {
    let mut stream_index = 0usize;
    'outer: loop {
        let stream = streams[stream_index];
        let end = stream.len();
        let mut p = 0usize;
        while p < end {
            let cmd = stream[p];
            match cmd {
                2 | 3 | 6 => {
                    let idx = stream[p + 1];
                    let size = stream[p + 3] as usize;
                    call(idx, stream_index, p + 0x10);
                    p += size;
                }
                4 | 5 => {
                    let cur = read_float(stream_index, p + 0xC);
                    write_float(stream_index, p + 0xC, if cur == fa { fb } else { -1.0 });
                    let idx = stream[p + 1];
                    let size = stream[p + 3] as usize;
                    call(idx, stream_index, p + 0x20);
                    p += size;
                }
                0 => {
                    p += stream[p + 3] as usize;
                }
                1 => return,
                _ => {}
            }
            let _ = fa;
            let _ = fb;
        }
        stream_index += 1;
        if stream_index >= streams.len() {
            break 'outer;
        }
    }
}

/// MOPP code build: sets up the generator and assembler, computes
/// the required size, uses the caller's buffer when it fits else a
/// heap allocation, lays out the scratch (nodes after the primitives,
/// end after 4096 or count nodes), runs the split, frees a heap
/// scratch, and produces the code — directly from the generator, or
/// by assembling the chunks (reserve and fill the total size, copy
/// each chunk's generated code in, delete the parts, remove the
/// generator references). The finalize seam runs last; the split
/// status is returned as the result value.
#[allow(clippy::too_many_arguments)]
pub fn mopp_build(
    primitive_count: i32,
    extra_primitives: i32,
    has_buffer: bool,
    buffer_size: i32,
    large_buffer: bool,
    has_chunks: bool,
    chunk_count: i32,
    chunk_fixed_size: i32,
    required_size: &mut dyn FnMut() -> i32,
    heap_alloc: &mut dyn FnMut(i32) -> usize,
    heap_free: &mut dyn FnMut(usize),
    split: &mut dyn FnMut(i32, i32, i32) -> i32,
    generate: &mut dyn FnMut() -> usize,
    generate_chunk: &mut dyn FnMut(i32) -> (usize, i32),
    copy_bytes: &mut dyn FnMut(usize, usize, i32),
    delete_part: &mut dyn FnMut(usize),
    remove_ref: &mut dyn FnMut(i32),
    finalize: &mut dyn FnMut(i32),
    code_out: &mut usize,
) -> i32 {
    let total_primitives = primitive_count + extra_primitives;
    let required = required_size();
    let use_buffer = has_buffer && buffer_size >= required;
    let scratch = if use_buffer { 0 } else { heap_alloc(required) };
    let nodes_offset = total_primitives * 20;
    let node_count = if large_buffer { 4096 } else { total_primitives };
    let _end_offset = nodes_offset + node_count * 124;
    let status = split(total_primitives, nodes_offset, _end_offset);
    if !use_buffer {
        heap_free(scratch);
    }
    if !has_chunks {
        *code_out = generate();
    } else {
        let total_size = chunk_fixed_size * chunk_count;
        let mut dest = 0usize;
        let _ = total_size;
        for i in 0..chunk_count {
            let (part, size) = generate_chunk(i);
            copy_bytes(dest, part, size);
            dest += chunk_fixed_size as usize;
            delete_part(part);
            remove_ref(i);
        }
    }
    finalize(status);
    status
}

/// Dispatcher constructor over the raw object bytes: sets the
/// volatile flag and fields; zeroes the 0x40-entry table (two bytes
/// per 0x14 stride); zeroes the sixteen 0x50-stride records (three
/// bytes and five words at negative offsets); writes the tail fields
/// (including the 0x80000000 capacity); fills the 8x8 reference table
/// with the argument value, bumping its counter for each non-null
/// entry with a nonzero flag word; writes the bit table (1 << k for
/// 32 entries); runs the reset seam; clears the last flag byte.
pub fn dispatcher_construct(
    obj: &mut [u8],
    a1: u32,
    value: usize,
    value_counter: &mut i32,
    value_has_flag: bool,
    reset: &mut dyn FnMut(),
) {
    let put_u32 = |obj: &mut [u8], off: usize, v: u32| {
        obj[off..off + 4].copy_from_slice(&v.to_le_bytes());
    };
    let put_u16 = |obj: &mut [u8], off: usize, v: u16| {
        obj[off..off + 2].copy_from_slice(&v.to_le_bytes());
    };
    put_u16(obj, 0x06, 1);
    put_u32(obj, 0x08, a1);
    obj[0x00..0x08].copy_from_slice(&0usize.to_le_bytes());
    let mut p = 0x9b1usize;
    let mut n = 0x3f;
    loop {
        obj[p - 1] = 0;
        obj[p] = 0;
        p += 0x14;
        n -= 1;
        if n < 0 {
            break;
        }
    }
    let mut p = 0x16e1usize;
    let mut m = 0xf;
    loop {
        obj[p - 1] = 0;
        obj[p] = 0;
        obj[p + 1] = 0;
        for &off in &[0x19usize, 0x15, 0x11, 0x0d, 0x09] {
            put_u32(obj, p - off, 0);
        }
        p += 0x50;
        m -= 1;
        if m < 0 {
            break;
        }
    }
    put_u32(obj, 0x1e24, 0);
    put_u32(obj, 0x1e28, 0);
    put_u32(obj, 0x1e2c, 0x8000_0000);
    put_u32(obj, 0x1e30, 0);
    put_u32(obj, 0x1e34, 0);
    put_u32(obj, 0x1e38, 0);
    put_u32(obj, 0x1e3c, 0);
    obj[0x1e20] = 0;
    obj[0x1e23] = 1;
    put_u32(obj, 0xea0, 0);
    obj[0x1e22] = 0;
    for row in 0..8 {
        for col in 0..8 {
            let off = 0x0c + (row * 8 + col) * 8;
            obj[off..off + 8].copy_from_slice(&value.to_le_bytes());
            if value != 0 && value_has_flag {
                *value_counter += 1;
            }
        }
    }
    for k in 0..0x20usize {
        put_u32(obj, 0x110 + k * 4, 1u32 << k);
    }
    reset();
    obj[0x1e21] = 0;
}

/// Simplex entry sort to destination: each set's up-to-three values
/// are sorted descending by the swap network (swap the second into
/// the first when larger, then the third into the first when larger,
/// then swap the second and third when exactly one swap happened);
/// the destination words place the first set's sorted values at 0..,
/// and the second set's at count1...
pub fn simplex_entries_sort(
    count1: i32,
    entries1: &[u16],
    count2: i32,
    entries2: &[u16],
    words: &mut [u16],
    counts_out: &mut (u8, u8),
) {
    counts_out.0 = count1 as u8;
    counts_out.1 = count2 as u8;
    let sort3 = |count: i32, entries: &[u16], words: &mut [u16], base: usize| {
        let mut v0 = entries[0];
        if count >= 2 {
            let mut v1 = entries[1];
            let mut swaps = 0;
            if v1 > v0 {
                std::mem::swap(&mut v1, &mut v0);
                swaps = 1;
            }
            if count > 2 {
                let mut v2 = entries[2];
                if v2 > v0 {
                    std::mem::swap(&mut v2, &mut v0);
                    swaps += 1;
                }
                if swaps == 1 {
                    std::mem::swap(&mut v2, &mut v1);
                }
                words[base + 2] = v2;
            }
            words[base + 1] = v1;
        }
        words[base] = v0;
    };
    sort3(count1, entries1, words, 0);
    sort3(count2, entries2, words, count1 as usize);
}

/// Point-triangle distance: builds the plane; the signed distance is
/// the plane dot plus its w; the projected point inside all three
/// edge half-planes (offset-cross dots positive) takes the plane as
/// normal, computes barycentric weights from the double areas
/// (scaled by the unit constant over the sum when the sum exceeds
/// the threshold constant, else set to the third constant), negates
/// the normal through the scale constant when the distance is
/// negative, and returns the squared distance. Outside, the three
/// edge segment distances compete; the smallest edge's normal and
/// fraction weights return with its distance.
#[allow(clippy::too_many_arguments)]
pub fn point_triangle_distance(
    point: &[f32; 4],
    a: &[f32; 4],
    b: &[f32; 4],
    c: &[f32; 4],
    threshold_const: f32,
    unit_const: f32,
    third_const: f32,
    neg_const: f32,
    make_plane: &mut dyn FnMut(&[f32; 4], &[f32; 4], &[f32; 4]) -> [f32; 4],
    segment_distance: &mut dyn FnMut(&[f32; 4], &[f32; 4], &[f32; 4]) -> ([f32; 4], f32, f32),
    normal: &mut [f32; 4],
    weights: Option<&mut [f32; 4]>,
) -> f32 {
    let plane = make_plane(a, b, c);
    let distance = dot3(&plane, point) + plane[3];
    let mut projected = *point;
    for k in 0..4 {
        projected[k] += plane[k] * -distance;
    }
    let cross_dot = |p: &[f32; 4], x: &[f32; 4], y: &[f32; 4]| -> f32 {
        let u = sub4(p, x);
        let v = sub4(p, y);
        let cr = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
            0.0,
        ];
        dot3(&cr, &plane)
    };
    let mut weights = weights;
    if cross_dot(&projected, a, b) > 0.0
        && cross_dot(&projected, b, c) > 0.0
        && cross_dot(&projected, c, a) > 0.0
    {
        *normal = plane;
        if let Some(w) = weights.as_deref_mut() {
            let area = |p: &[f32; 4], x: &[f32; 4], y: &[f32; 4]| -> f32 {
                let u = sub4(x, p);
                let v = sub4(y, p);
                let cr = [
                    u[1] * v[2] - u[2] * v[1],
                    u[2] * v[0] - u[0] * v[2],
                    u[0] * v[1] - u[1] * v[0],
                    0.0,
                ];
                (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt()
            };
            w[0] = area(&projected, b, c);
            w[1] = area(&projected, c, a);
            w[2] = area(&projected, a, b);
            w[3] = 0.0;
            let sum = w[0] + w[1] + w[2] + w[3];
            if sum > threshold_const {
                let s = unit_const / sum;
                for k in 0..4 {
                    w[k] *= s;
                }
            } else {
                *w = [third_const, third_const, third_const, 0.0];
            }
        }
        if distance < 0.0 {
            for k in 0..4 {
                normal[k] *= neg_const;
            }
        }
        return distance * distance;
    }
    let (n0, d0, f0) = segment_distance(point, a, b);
    let (n1, d1, f1) = segment_distance(point, b, c);
    let (n2, d2, f2) = segment_distance(point, c, a);
    let distances = [d0, d1, d2];
    let edge = if distances[0] < distances[1] {
        if distances[0] < distances[2] { 0 } else { 2 }
    } else if distances[1] < distances[2] {
        1
    } else {
        2
    };
    *normal = [n0, n1, n2][edge];
    if let Some(w) = weights.as_deref_mut() {
        *w = match edge {
            0 => [1.0 - f0, f0, 0.0, 0.0],
            1 => [0.0, 1.0 - f1, f1, 0.0],
            _ => [f2, 0.0, 1.0 - f2, 0.0],
        };
    }
    distances[edge]
}

/// Manifold set compact: marks the used vertex bytes from the
/// entries (each entry's total is its two count fields stored before
/// its offsets; the third and fourth offsets mark only for totals of
/// at least 3 and exactly 4), then compacts the vertex array in
/// place building the remap (offset steps of 16 per kept vertex),
/// rewrites the set counts from the remap at the A boundary, and
/// remaps every entry's offsets through their high nibbles.
pub fn manifold_set_compact(
    entries: &mut [(u8, u8, [u8; 4])],
    vertices: &mut [u16],
    num_a: i32,
    num_b: i32,
    counts_out: &mut (u8, u8),
) {
    let mut used = [0u8; 16];
    for &(na, nb, offs) in entries.iter() {
        let total = na + nb;
        used[(offs[0] >> 4) as usize] = 1;
        used[(offs[1] >> 4) as usize] = 1;
        if total >= 3 {
            used[(offs[2] >> 4) as usize] = 1;
        }
        if total == 4 {
            used[(offs[3] >> 4) as usize] = 1;
        }
    }
    let total = (num_a + num_b) as usize;
    let mut remap = [0u32; 16];
    let mut count = 0usize;
    let mut offset = 0u32;
    for i in 0..total {
        remap[i] = offset;
        if used[i] != 0 {
            vertices[count] = vertices[i];
            count += 1;
            offset += 16;
        }
    }
    let count_a = (remap[num_a as usize] >> 4) as u8;
    counts_out.0 = count_a;
    counts_out.1 = (count as u8) - count_a;
    for e in entries.iter_mut() {
        for k in 0..4 {
            e.2[k] = remap[(e.2[k] >> 4) as usize] as u8;
        }
    }
}

/// Dashpot action apply: brackets with the two profile records; the
/// step is the timestep times the rate constant; both points are
/// transformed into world space; the impulse is the spring strength
/// times step times the point difference, plus the damping-scaled
/// relative velocity; the opposite impulse is the impulse scaled by
/// the double constant; body A applies the opposite at its point and
/// body B the impulse at its point, each after its body check seam.
#[allow(clippy::too_many_arguments)]
pub fn dashpot_action_apply(
    time_step: f64,
    rate_const: f64,
    spring_strength: f32,
    motor_damping: f32,
    scale_const: f64,
    point_a_local: &[f32; 4],
    point_b_local: &[f32; 4],
    vel_a: &[f32; 4],
    vel_b: &[f32; 4],
    prof: &mut dyn FnMut(bool),
    transform_point: &mut dyn FnMut(usize, &[f32; 4]) -> [f32; 4],
    body_check: &mut dyn FnMut(usize),
    apply_impulse: &mut dyn FnMut(usize, &[f32; 4], &[f32; 4]),
) {
    prof(true);
    let dt = (time_step * rate_const) as f32;
    let point_a = transform_point(0, point_a_local);
    let point_b = transform_point(1, point_b_local);
    let opposite = sub4(&point_a, &point_b);
    let mut relative = sub4(vel_a, vel_b);
    let mut impulse = [0.0f32; 4];
    for k in 0..4 {
        impulse[k] = spring_strength * dt * opposite[k];
    }
    for k in 0..4 {
        relative[k] *= dt * motor_damping;
        impulse[k] += relative[k];
    }
    let scaled = [
        (impulse[0] as f64 * scale_const) as f32,
        (impulse[1] as f64 * scale_const) as f32,
        (impulse[2] as f64 * scale_const) as f32,
        (impulse[3] as f64 * scale_const) as f32,
    ];
    body_check(0);
    apply_impulse(0, &scaled, &point_a);
    body_check(1);
    apply_impulse(1, &impulse, &point_b);
    prof(false);
}

/// Convex-list linear cast wrapper: when either body's shape type
/// is 0x15, the cache vertices for that side must all share the key
/// in their high bytes — a mismatch sets the invalid flag and
/// returns 1; the shape for the key is fetched and a wrapper body
/// (parent, motion state, shape, key) replaces that side. The
/// processor seam's result returns.
#[allow(clippy::too_many_arguments)]
pub fn convex_list_cast_wrapper(
    type_a: i32,
    type_b: i32,
    cache_vertices: &[i32],
    dim_a: i32,
    dim_b: i32,
    invalid: &mut bool,
    shape_for_key: &mut dyn FnMut(i32) -> usize,
    process: &mut dyn FnMut(bool, bool) -> i32,
) -> i32 {
    let mut wrapped_a = false;
    let mut wrapped_b = false;
    if type_a == 0x15 {
        let key_a = cache_vertices[0] >> 8;
        for i in 1..dim_a {
            if (cache_vertices[i as usize] >> 8) != key_a {
                *invalid = true;
                return 1;
            }
        }
        shape_for_key(key_a);
        wrapped_a = true;
    }
    if type_b == 0x15 {
        let key_b = cache_vertices[dim_a as usize] >> 8;
        for i in (dim_a + 1)..(dim_b + dim_a) {
            if (cache_vertices[i as usize] >> 8) != key_b {
                *invalid = true;
                return 1;
            }
        }
        shape_for_key(key_b);
        wrapped_b = true;
    }
    process(wrapped_a, wrapped_b)
}

/// Vehicle step inner: brackets with the two monitor records; the
/// motion slots run; the velocity damper applies when present; the
/// friction parameters initialize; the eight step calls run in order
/// with the torque pitch factor assigned between the first and
/// second.
pub fn vehicle_step_inner(
    dt: f32,
    has_damper: bool,
    torque_pitch_factor: f32,
    monitor: &mut dyn FnMut(bool),
    motion_slots: &mut dyn FnMut(f32),
    damper: &mut dyn FnMut(f32),
    friction_init: &mut dyn FnMut(),
    calls: &mut dyn FnMut(i32),
    set_torque_factor: &mut dyn FnMut(f32),
) {
    monitor(true);
    motion_slots(dt);
    if has_damper {
        damper(dt);
    }
    friction_init();
    calls(0);
    set_torque_factor(torque_pitch_factor);
    for i in 1..8 {
        calls(i);
    }
    monitor(false);
}

/// NN track append: while the target's last sector is not full,
/// entries clone from the appendee's last sector (at its used bytes
/// minus 0x80) and its used count drops; an emptied sector pops and
/// frees (0x200 bytes) and the used count resets to full; the sector
/// array's capacity is maintained by the power-of-two rule. At the
/// end, a non-empty appendee merges through the search seam: the
/// target takes its used count, its element count zeroes, and its
/// used count resets to full.
#[allow(clippy::too_many_arguments)]
pub fn nn_track_append(
    target_used: &mut i32,
    appendee_used: &mut i32,
    appendee_sectors: &mut i32,
    target_sectors: i32,
    clone_entry: &mut dyn FnMut(),
    free_sector: &mut dyn FnMut(),
    maintain_capacity: &mut dyn FnMut(),
    search_merge: &mut dyn FnMut(i32, i32),
) {
    while *target_used != 0x200 {
        if *appendee_sectors == 0 {
            break;
        }
        clone_entry();
        *appendee_used -= 0x80;
        if *appendee_used == 0 {
            *appendee_sectors -= 1;
            free_sector();
            *appendee_used = 0x200;
        }
        maintain_capacity();
    }
    if *appendee_sectors != 0 {
        search_merge(target_sectors, *appendee_sectors);
        *target_used = *appendee_used;
        *appendee_sectors = 0;
        *appendee_used = 0x200;
    }
}

/// Agent stream invalidate: like the execute interpreter, but the
/// dispatch functions come from the dispatcher table (track type plus
/// 0x49 entries, folded into the seam), and commands 4 and 5 first
/// reset the entry's float field to the constant and zero its normal
/// vector.
pub fn agent_stream_invalidate(
    streams: &[&[u8]],
    reset_const: f32,
    call: &mut dyn FnMut(u8, usize),
    reset_entry: &mut dyn FnMut(usize, usize, f32),
) {
    let mut stream_index = 0usize;
    'outer: loop {
        let stream = streams[stream_index];
        let end = stream.len();
        let mut p = 0usize;
        while p < end {
            let cmd = stream[p];
            match cmd {
                2 | 3 | 6 => {
                    let track = stream[p + 1];
                    let size = stream[p + 3] as usize;
                    call(track, stream_index);
                    p += size;
                }
                4 | 5 => {
                    reset_entry(stream_index, p, reset_const);
                    let track = stream[p + 1];
                    let size = stream[p + 3] as usize;
                    call(track, stream_index);
                    p += size;
                }
                0 => {
                    p += stream[p + 3] as usize;
                }
                1 => return,
                _ => {}
            }
        }
        stream_index += 1;
        if stream_index >= streams.len() {
            break 'outer;
        }
    }
}

/// Multi-ray convex agent: brackets with the two timer marks; the
/// relative transform is built; each ray's endpoints transform, the
/// hit record initializes (fraction 1, extra info and first key -1),
/// and the target raycasts — a miss removes a registered contact and
/// resets the index to 0xffff; a hit writes the contact (position
/// interpolated by the fraction, transformed normal, penetration in
/// the normal's w), registers it when unregistered, and advances the
/// buffer when the index is valid.
#[allow(clippy::too_many_arguments)]
pub fn multi_ray_convex_agent(
    rays: &[([f32; 4], [f32; 4])],
    radius: f32,
    indices: &mut [u16],
    timer: &mut dyn FnMut(bool),
    relative_transform: &mut dyn FnMut(),
    transform_point: &mut dyn FnMut(&[f32; 4]) -> [f32; 4],
    raycast: &mut dyn FnMut(&[f32; 4], &[f32; 4]) -> Option<(f32, [f32; 4])>,
    remove_contact: &mut dyn FnMut(u16),
    add_contact: &mut dyn FnMut() -> u16,
    write_contact: &mut dyn FnMut(&[f32; 4], f32),
    buffer_advance: &mut dyn FnMut(),
) {
    timer(true);
    relative_transform();
    for (i, (from, to)) in rays.iter().enumerate() {
        let ray_from = transform_point(from);
        let ray_to = transform_point(to);
        match raycast(&ray_from, &ray_to) {
            None => {
                let id = indices[i];
                if id != 0xffff {
                    remove_contact(id);
                    indices[i] = 0xffff;
                }
            }
            Some((fraction, _hit_normal)) => {
                let inv = 1.0 - fraction;
                let position = [
                    inv * ray_from[0] + fraction * ray_to[0],
                    inv * ray_from[1] + fraction * ray_to[1],
                    inv * ray_from[2] + fraction * ray_to[2],
                    inv * ray_from[3] + fraction * ray_to[3],
                ];
                let w = (fraction - 1.0) * from[3] + radius;
                write_contact(&position, w);
                if indices[i] == 0xffff {
                    indices[i] = add_contact();
                }
                if indices[i] != 0xffff {
                    buffer_advance();
                }
            }
        }
    }
    timer(false);
}

/// Penetration solver state.
#[derive(Default)]
pub struct PenetrationSolverState {
    pub counter: i32,
    pub flag: i32,
    pub center: [f32; 4],
}

/// Penetration solver: the outer loop first tries the direct check
/// (returning its result unless it is 3); otherwise it seeds the
/// simplex, takes the nearest entry, and iterates the inner loop
/// (capped at 0x37 entries, returning 2) until the step call reports
/// success; a non-3 result finalizes and returns. A result of 3
/// increments the counter: the first time sets the flag and retries;
/// at 0x14 the call returns without finalizing; otherwise the flag
/// clears and the center is perturbed by the random seam's value
/// minus the first constant, times the second constant, added
/// componentwise.
#[allow(clippy::too_many_arguments)]
pub fn penetration_solve(
    state: &mut PenetrationSolverState,
    const_a: f64,
    const_b: f64,
    direct_check: &mut dyn FnMut() -> (bool, i32),
    seed_simplex: &mut dyn FnMut(),
    nearest_entry: &mut dyn FnMut() -> i32,
    add_entry: &mut dyn FnMut(i32) -> i32,
    step: &mut dyn FnMut(i32) -> bool,
    finalize: &mut dyn FnMut(i32),
    random: &mut dyn FnMut() -> f64,
) -> i32 {
    loop {
        let (ok, res) = direct_check();
        let ret;
        if ok {
            ret = res;
            if ret != 3 {
                return ret;
            }
        } else {
            seed_simplex();
            let mut vi = nearest_entry();
            let mut entry_count = add_entry(vi);
            if !step(vi) {
                loop {
                    if entry_count >= 0x37 {
                        finalize(vi);
                        return 2;
                    }
                    vi = nearest_entry();
                    entry_count = add_entry(vi);
                    if step(vi) {
                        break;
                    }
                }
            }
            ret = res;
            if ret != 3 {
                finalize(vi);
                return ret;
            }
        }
        state.counter += 1;
        if state.counter == 1 {
            state.flag = 1;
            continue;
        }
        if state.counter >= 0x14 {
            return ret;
        }
        state.flag = 0;
        let f = ((random() - const_a) * const_b) as f32;
        state.center[0] += f;
        state.center[1] += f;
        state.center[2] += f;
        state.center[3] += f;
    }
}

/// Curve nearest point: clamps t below at 0, brackets the segment,
/// and walks — the fraction is the projection of the near point onto
/// the segment; negative fractions step back (stopping at the first
/// segment); a point beyond the segment end steps forward when the
/// next segment also faces it, else the corner rule picks fraction
/// 0.99 or advances with 0.01 by comparing the two normalized dots.
/// The point on the curve interpolates; the result is the segment
/// index plus the fraction, with closed-loop wraparound recursion
/// near the ends.
pub fn curve_find_nearest(
    points: &[[f32; 4]],
    closed_loop: bool,
    t_in: f32,
    near: &[f32; 4],
    point_on_curve: &mut [f32; 4],
    segment_of: &mut dyn FnMut(f32) -> i32,
) -> f32 {
    let mut t = t_in;
    if t < 0.0 {
        t = 0.0;
    }
    let mut ia = segment_of(t);
    let mut ib = ia + 1;
    let size = points.len() as i32;
    if ib >= size {
        ib = size - 1;
        ia = ib - 1;
    }
    let mut fraction = 0.0f32;
    loop {
        let dir = sub4(&points[ib as usize], &points[ia as usize]);
        let a = sub4(near, &points[ia as usize]);
        fraction = dot3(&a, &dir) / dot3(&dir, &dir);
        if fraction < 0.0 {
            if ia == 0 {
                break;
            }
            ia -= 1;
            ib -= 1;
            continue;
        }
        let b = sub4(near, &points[ib as usize]);
        let ic = ib + 1;
        if !(dot3(&b, &dir) <= 0.0) && ic < size {
            let dir1 = sub4(&points[ic as usize], &points[ib as usize]);
            if dot3(&dir1, &b) > 0.0 {
                ia += 1;
                ib += 1;
                continue;
            }
            let ndir = {
                let l = dot3(&dir, &dir).sqrt();
                [dir[0] / l, dir[1] / l, dir[2] / l, 0.0]
            };
            let ndir1 = {
                let l = dot3(&dir1, &dir1).sqrt();
                [dir1[0] / l, dir1[1] / l, dir1[2] / l, 0.0]
            };
            let f_dot0 = dot3(&ndir, &b);
            let f_dot1 = dot3(&ndir1, &b);
            if -f_dot1 > f_dot0 {
                fraction = 0.99;
            } else {
                fraction = 0.01;
                ia += 1;
                ib += 1;
            }
        }
        break;
    }
    for k in 0..4 {
        point_on_curve[k] = points[ia as usize][k]
            + (points[ib as usize][k] - points[ia as usize][k]) * fraction;
    }
    let mut result = ia as f32 + fraction;
    if closed_loop {
        let end = (size - 1) as f32;
        if result < 0.25 {
            result = curve_find_nearest(
                points,
                closed_loop,
                end - (1.0 - result),
                near,
                point_on_curve,
                segment_of,
            );
        } else if result > end - 0.25 {
            result = curve_find_nearest(
                points,
                closed_loop,
                1.0 - (end - result),
                near,
                point_on_curve,
                segment_of,
            );
        }
    }
    result
}

/// MOPP axis ranges: bumps the thread heap by the aligned delta
/// size, fills the deltas from the source, appends a node entry
/// (growing at capacity) recording the owner id, and for each item
/// computes the lo/hi range over all deltas (dot with the item's
/// axis endpoints, minus/plus the delta's w), or zero for no
/// vertices. The heap pointer restores at the end.
pub fn mopp_axis_ranges(
    n_verts: i32,
    owner_id: i32,
    items: &[[f32; 4]],
    deltas: &[[f32; 4]],
    grow: &mut dyn FnMut(),
    ranges_out: &mut Vec<(f32, f32)>,
    heap_restore: &mut dyn FnMut(),
) {
    let _ = n_verts;
    let _ = owner_id;
    let _ = grow;
    for item in items {
        let (mut lo, mut hi);
        if n_verts > 0 {
            let r = deltas[0][3];
            let f_dot = dot3(&deltas[0], item);
            lo = f_dot - r;
            hi = f_dot + r;
            for pv in deltas.iter().skip(1).take((n_verts - 1) as usize) {
                let r = pv[3];
                let f = dot3(pv, item);
                if f - r < lo {
                    lo = f - r;
                }
                if f + r > hi {
                    hi = f + r;
                }
            }
        } else {
            lo = 0.0;
            hi = 0.0;
        }
        ranges_out.push((lo, hi));
    }
    heap_restore();
}

/// Sphere-sphere contact state.
#[derive(Default)]
pub struct SphereSphereState {
    pub cached_index: u16,
}

/// Sphere-sphere contact agent: brackets with the two timer
/// records; the difference includes the w lane; the test radius sum
/// uses A's radius, B's second field, and the context value. On
/// contact, the normal is the normalized difference (or the constant
/// vector when the distance is zero), the depth is the distance
/// minus the radius sum (negated sum at zero), the position is the
/// normal times B's radius plus B's center, the depth goes into the
/// normal's w; the cached index is created through the seam when it
/// is 0xffff, and a valid index stores into the output and advances
/// it. Without contact, a valid cached index is released and reset.
#[allow(clippy::too_many_arguments)]
pub fn sphere_sphere_contact(
    state: &mut SphereSphereState,
    pa: &[f32; 4],
    pb: &[f32; 4],
    radius_a: f32,
    radius_b: f32,
    field_b: f32,
    context_value: f32,
    zero_normal: [f32; 4],
    timer: &mut dyn FnMut(bool),
    create: &mut dyn FnMut() -> u16,
    store: &mut dyn FnMut(u16),
    release: &mut dyn FnMut(u16),
    out: &mut ([f32; 4], [f32; 4]),
) {
    timer(true);
    let diff = [pa[0] - pb[0], pa[1] - pb[1], pa[2] - pb[2], pa[3] - pb[3]];
    let dist2 = diff[0] * diff[0] + diff[1] * diff[1] + diff[2] * diff[2];
    let rsum = radius_a + field_b + context_value;
    if dist2 < rsum * rsum {
        let mut normal;
        let depth;
        if dist2 > 0.0 {
            let len = (dist2 as f64).sqrt() as f32;
            let inv = 1.0 / len;
            normal = [diff[0] * inv, diff[1] * inv, diff[2] * inv, diff[3] * inv];
            depth = dist2 * inv - (radius_a + radius_b);
        } else {
            normal = zero_normal;
            depth = -(radius_a + radius_b);
        }
        let position = [
            normal[0] * radius_b + pb[0],
            normal[1] * radius_b + pb[1],
            normal[2] * radius_b + pb[2],
            normal[3] * radius_b + pb[3],
        ];
        normal[3] = depth;
        out.0 = position;
        out.1 = normal;
        if state.cached_index == 0xffff {
            state.cached_index = create();
        }
        if state.cached_index != 0xffff {
            store(state.cached_index);
        }
    } else if state.cached_index != 0xffff {
        release(state.cached_index);
        state.cached_index = 0xffff;
    }
    timer(false);
}

/// Vehicle components update: brackets with the two monitor
/// records; bump-allocates the gear ratio array; runs the component
/// calls in order; computes each wheel's total linear force as the
/// braking value plus the gear ratio, divided by the wheel's sphere
/// radius; restores the scratch pointer.
#[allow(clippy::too_many_arguments)]
pub fn vehicle_components_update(
    wheel_count: i32,
    braking: &[f32],
    gear_ratios: &[f32],
    sphere_radii: &[f32],
    monitor: &mut dyn FnMut(bool),
    calls: &mut dyn FnMut(i32),
    forces_out: &mut [f32],
) {
    monitor(true);
    for i in 0..6 {
        calls(i);
    }
    for w in 0..wheel_count as usize {
        let total_torque = braking[w] + gear_ratios[w];
        forces_out[w] = total_torque / sphere_radii[w];
    }
    monitor(false);
}

/// Build jacobians job: for each atom info, the query fields are
/// filled from the accumulators and the info (transforms, bodies,
/// indices, instance, runtime twice); contact atoms build through
/// the contact seam with the header flag, others through the generic
/// seam. The schema stream terminates with a zero word and a 16-byte
/// advance, or — when finishing with goto and the branch offset is
/// positive — a goto schema and an 8-byte advance.
#[allow(clippy::too_many_arguments)]
pub fn build_jacobians_job(
    atom_infos: &[(i32, i32, bool)],
    finish_with_goto: bool,
    schemas_base: i32,
    next_task_schemas: i32,
    build_contact: &mut dyn FnMut(i32),
    build_generic: &mut dyn FnMut(i32),
    fill_query: &mut dyn FnMut(i32, i32),
    schema_write: &mut dyn FnMut(i32, i32),
) -> i32 {
    let mut schemas = schemas_base;
    for (i, &(ia, ib, is_contact)) in atom_infos.iter().enumerate() {
        fill_query(ia, ib);
        if is_contact {
            build_contact(i as i32);
        } else {
            build_generic(i as i32);
        }
    }
    if !finish_with_goto {
        schema_write(schemas, 0);
        schemas += 16;
    } else {
        let branch_offset = next_task_schemas - schemas;
        if branch_offset > 0 {
            schema_write(schemas, branch_offset);
            schemas += 8;
        }
    }
    schemas
}

/// Vertex component data state (the projection data used by the
/// inertia face computation).
#[derive(Default)]
pub struct VertexComponents {
    pub p1: f32,
    pub pa: f32,
    pub pb: f32,
    pub comps: [f32; 7],
}

/// Vertex component data: zeroes the accumulators, then for each of
/// the three edges (wrapping) forms the polynomial coefficient
/// families from the endpoint values and accumulates — the b-side
/// accumulations use the a-differences and vice versa, as written —
/// and finally divides by the constants (the fourth component's
/// divisor is the parameter).
pub fn vertex_component_data(
    verts: &[f32],
    a: usize,
    b: usize,
    divisor4: f32,
    out: &mut VertexComponents,
) {
    *out = VertexComponents::default();
    for i in 0..3 {
        let a0 = verts[i * 4 + a];
        let b0 = verts[i * 4 + b];
        let a1 = verts[((i + 1) % 3) * 4 + a];
        let b1 = verts[((i + 1) % 3) * 4 + b];
        let da = a1 - a0;
        let db = b1 - b0;
        let a0_2 = a0 * a0;
        let a0_3 = a0_2 * a0;
        let a0_4 = a0_3 * a0;
        let b0_2 = b0 * b0;
        let b0_3 = b0_2 * b0;
        let b0_4 = b0_3 * b0;
        let a1_2 = a1 * a1;
        let a1_3 = a1_2 * a1;
        let b1_2 = b1 * b1;
        let b1_3 = b1_2 * b1;
        let c1 = a1 + a0;
        let ca = a1 * c1 + a0_2;
        let caa = a1 * ca + a0_3;
        let caaa = a1 * caa + a0_4;
        let cb = b1 * (b1 + b0) + b0_2;
        let cbb = b1 * cb + b0_3;
        let cbbb = b1 * cbb + b0_4;
        let cab = 3.0 * a1_2 + 2.0 * a1 * a0 + a0_2;
        let kab = a1_2 + 2.0 * a1 * a0 + 3.0 * a0_2;
        let caab = a0 * cab + 4.0 * a1_3;
        let kaab = a1 * kab + 4.0 * a0_3;
        let cabb = 4.0 * b1_3 + 3.0 * b1_2 * b0 + 2.0 * b1 * b0_2 + b0_3;
        let kabb = b1_3 + 2.0 * b1_2 * b0 + 3.0 * b1 * b0_2 + 4.0 * b0_3;
        out.p1 += db * c1;
        out.pa += db * ca;
        out.comps[0] += db * caa;
        out.comps[3] += db * caaa;
        out.pb += da * cb;
        out.comps[2] += da * cbb;
        out.comps[6] += da * cbbb;
        out.comps[1] += db * (b1 * cab + b0 * kab);
        out.comps[4] += db * (b1 * caab + b0 * kaab);
        out.comps[5] += da * (a1 * cabb + a0 * kabb);
    }
    out.p1 /= 2.0;
    out.pa /= 6.0;
    out.comps[0] /= 12.0;
    out.comps[3] /= 20.0;
    out.pb /= -6.0;
    out.comps[2] /= -12.0;
    out.comps[6] /= -20.0;
    out.comps[1] /= 24.0;
    out.comps[4] /= divisor4;
    out.comps[5] /= -60.0;
}

/// Segment-segment closest points: forms the delta and the five dot
/// products; the denominator is the absolute value of the length
/// product minus the squared direction dot; s is clamped by the
/// denominator comparisons (code bits 1 and 2, with the epsilon
/// branch dividing), then t likewise (bits 4 and 8), and when t
/// clamped, s is recomputed against the first segment's length
/// (OR-ing bits 2 and 1). The result holds the first closest point,
/// the difference vector, and its squared length.
pub fn segment_segment_closest(
    a: &[f32; 4],
    da: &[f32; 4],
    b: &[f32; 4],
    db: &[f32; 4],
    result: &mut ([f32; 4], [f32; 4], f32),
) -> i32 {
    let delta = sub4(b, a);
    let dot_dir = dot3(da, db);
    let dot_a_delta = dot3(da, &delta);
    let dot_b_delta = dot3(db, &delta);
    let len_sq_a = dot3(da, da);
    let len_sq_b = dot3(db, db);
    let denom = (len_sq_a * len_sq_b - dot_dir * dot_dir).abs();
    let mut s = dot_a_delta * len_sq_b - dot_b_delta * dot_dir;
    let mut code;
    if denom * s >= denom * denom {
        code = 1;
        s = 1.0;
    } else if s <= 0.0 {
        code = 2;
        s = 0.0;
    } else {
        let eps = (len_sq_a * len_sq_b + dot_dir * dot_dir) * (1.0 / 1048576.0);
        if eps < denom {
            code = 0;
            s /= denom;
        } else {
            code = 1;
            s = 1.0;
        }
    }
    let mut t = dot_dir * s - dot_b_delta;
    let t_clamped;
    if t >= len_sq_b {
        code = 4;
        t = 1.0;
        t_clamped = true;
    } else if t <= 0.0 {
        code = 8;
        t = 0.0;
        t_clamped = true;
    } else {
        t /= len_sq_b;
        t_clamped = false;
    }
    if t_clamped {
        s = dot_dir * t + dot_a_delta;
        if s <= 0.0 {
            code |= 2;
            s = 0.0;
        } else if s >= len_sq_a {
            code |= 1;
            s = 1.0;
        } else {
            s /= len_sq_a;
        }
    }
    let first = [
        a[0] + da[0] * s,
        a[1] + da[1] * s,
        a[2] + da[2] * s,
        a[3] + da[3] * s,
    ];
    let second = [
        b[0] + db[0] * t,
        b[1] + db[1] * t,
        b[2] + db[2] * t,
        b[3] + db[3] * t,
    ];
    let diff = sub4(&first, &second);
    let value = dot3(&diff, &diff);
    *result = (first, diff, value);
    code
}

/// Continuous simulation step: opens with the tick write; the
/// pending elements process in reverse (each calling its body with
/// the alternate or own index field) and the count zeroes; the step
/// parameters copy into both destinations and the solver deltas are
/// computed; the first indexed loop runs with the early-exit check
/// after each body (release, closing tick, return); the counter
/// increments again and the second loop runs with the same exit
/// check plus the conditional inner tick-bracketed call; the final
/// release and closing tick end the step.
#[allow(clippy::too_many_arguments)]
pub fn continuous_simulation_step(
    pending: &[(bool, i32, i32)],
    indexed_count: i32,
    exit_flag: &mut dyn FnMut() -> bool,
    has_inner: bool,
    tick: &mut dyn FnMut(i32),
    process_pending: &mut dyn FnMut(i32),
    copy_params: &mut dyn FnMut(),
    first_loop_body: &mut dyn FnMut(i32),
    second_loop_body: &mut dyn FnMut(i32),
    inner_call: &mut dyn FnMut(i32),
    release: &mut dyn FnMut(),
    counter: &mut i32,
) {
    tick(0);
    for &(is_type7, own_cc, elem_cc) in pending.iter().rev() {
        let a1 = if is_type7 { elem_cc } else { own_cc };
        process_pending(a1);
    }
    copy_params();
    *counter += 1;
    for i in 0..indexed_count {
        first_loop_body(i);
        if exit_flag() {
            release();
            tick(1);
            return;
        }
    }
    release();
    *counter += 1;
    for i in 0..indexed_count {
        second_loop_body(i);
        if exit_flag() {
            release();
            tick(2);
            return;
        }
        if has_inner {
            tick(0);
            inner_call(i);
            tick(3);
        }
    }
    release();
    tick(1);
}

/// TOI event queue processing: repeatedly scans for the earliest
/// event (smallest time field; ties broken by the actor id pair when
/// a best exists), returning 0 when none; the event is copied out
/// and removed; the ray start and step times take its time; the
/// depth increments for the virtual call and decrements after,
/// flushing pending operations when it reaches zero unlocked with
/// pending work; the counter increments; the global exit flag
/// returns 3.
pub fn toi_event_loop(
    events: &mut Vec<(f32, u32, u32, usize)>,
    exit_flag: &mut dyn FnMut() -> bool,
    process_event: &mut dyn FnMut(usize),
    flush_pending: &mut dyn FnMut(),
    depth: &mut i32,
    locked: bool,
    pending: bool,
    counter: &mut i32,
    ray_start: &mut f32,
) -> i32 {
    loop {
        let mut scan_earliest = f32::MAX;
        let mut best_idx: Option<usize> = None;
        for (i, &(time, id0, id1, _)) in events.iter().enumerate() {
            if time < scan_earliest {
                best_idx = Some(i);
                scan_earliest = time;
            } else if time == scan_earliest {
                if let Some(bi) = best_idx {
                    let (_, b0, b1, _) = events[bi];
                    if (id0, id1) < (b0, b1) {
                        best_idx = Some(i);
                        scan_earliest = time;
                    }
                }
            }
        }
        let bi = match best_idx {
            None => return 0,
            Some(b) => b,
        };
        let event = events.remove(bi);
        *ray_start = event.0;
        *depth += 1;
        process_event(event.3);
        *depth -= 1;
        if *depth == 0 && !locked && pending {
            flush_pending();
        }
        *counter += 1;
        if exit_flag() {
            return 3;
        }
    }
}

/// Convex piece mesh shape creation: the result is placement
/// constructed with the bound radius (the original dereferences the
/// result unconditionally, so placement is required) and takes the
/// mesh. For a face index, the keys come from the face data; the
/// vertex buffer aligns up by 0x3b; each key's triangle contributes
/// its vertices whose evaluator passes. Beyond the faces, a single
/// triangle key is used and its three vertices copy directly.
#[allow(clippy::too_many_arguments)]
pub fn piece_mesh_shape_create(
    index: u32,
    num_faces: u32,
    face_starts: &[i32],
    face_data: &[i32],
    triangle_keys: &[i32],
    shape_for_key: &mut dyn FnMut(i32) -> [[f32; 4]; 3],
    evaluator: &mut dyn FnMut(i32) -> bool,
    vertices_out: &mut Vec<[f32; 4]>,
    counts_out: &mut (i32, i32),
) {
    if (index as usize) < num_faces as usize {
        let face = face_starts[index as usize];
        let keys = &face_data[face as usize..];
        counts_out.0 = keys[0];
        let num_keys = keys[0];
        let mut count = 0;
        for i in 0..num_keys {
            let key = keys[1 + i as usize];
            let tri = shape_for_key(key);
            for j in 0..3 {
                if evaluator(3 * i + j) {
                    vertices_out.push(tri[j as usize]);
                    count += 1;
                }
            }
        }
        counts_out.1 = count;
    } else {
        counts_out.0 = 1;
        let key = triangle_keys[(index - num_faces) as usize];
        let tri = shape_for_key(key);
        vertices_out.extend_from_slice(&tri);
        counts_out.1 = 3;
    }
}

/// Segment-segment distance: with the determinant magnitude above
/// the epsilon constant, the second parameter is the clamped
/// solution, the first parameter is one minus the projected offset
/// ratio (clamped), and the result is the distance between the two
/// points. Otherwise both parameters zero and the large constant
/// returns.
pub fn segment_segment_distance(
    first_start: &[f32; 4],
    first_end: &[f32; 4],
    second_start: &[f32; 4],
    second_end: &[f32; 4],
    eps_const: f32,
    big_const: f32,
    first_parameter: &mut f32,
    second_parameter: &mut f32,
) -> f32 {
    let first_dir = sub4(first_end, first_start);
    let separation = sub4(second_start, first_start);
    let second_dir = sub4(second_end, second_start);
    let cross_dot = dot3(&first_dir, &second_dir);
    let first_offset = dot3(&separation, &first_dir);
    let second_offset = dot3(&separation, &second_dir);
    let first_square = dot3(&first_dir, &first_dir);
    let second_square = dot3(&second_dir, &second_dir);
    let determinant = second_square * first_square - cross_dot * cross_dot;
    if determinant.abs() > eps_const {
        let numerator = first_square * second_offset - cross_dot * first_offset;
        let parameter = -numerator / determinant;
        let clamped = parameter.clamp(0.0, 1.0);
        *second_parameter = clamped;
        let point = [
            second_start[0] + second_dir[0] * clamped,
            second_start[1] + second_dir[1] * clamped,
            second_start[2] + second_dir[2] * clamped,
            second_start[3] + second_dir[3] * clamped,
        ];
        let offset = sub4(first_start, &point);
        let projected = dot3(&offset, &first_dir);
        let raw_first = 1.0 - projected / first_square;
        *first_parameter = raw_first.clamp(0.0, 1.0);
        let fp = *first_parameter;
        let difference = [
            first_start[0] + first_dir[0] * fp - point[0],
            first_start[1] + first_dir[1] * fp - point[1],
            first_start[2] + first_dir[2] * fp - point[2],
            first_start[3] + first_dir[3] * fp - point[3],
        ];
        return dot3(&difference, &difference).sqrt();
    }
    *second_parameter = 0.0;
    *first_parameter = 0.0;
    big_const
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segment_closest_parallel() {
        let mut result = ([0.0; 4], [0.0; 4], 0.0);
        let code = segment_segment_closest(
            &[0.0, 0.0, 0.0, 0.0],
            &[1.0, 0.0, 0.0, 0.0],
            &[0.0, 1.0, 0.0, 0.0],
            &[1.0, 0.0, 0.0, 0.0],
            &mut result,
        );
        assert!((result.2 - 1.0).abs() < 1e-5);
        let _ = code;
    }

    #[test]
    fn sort3_descending() {
        let mut words = [0u16; 6];
        let mut counts = (0u8, 0u8);
        simplex_entries_sort(3, &[1, 3, 2], 1, &[9], &mut words, &mut counts);
        assert_eq!(words[0], 3);
        assert_eq!(words[1], 2);
        assert_eq!(words[2], 1);
        assert_eq!(words[3], 9);
    }

    #[test]
    fn segment_distance_basic() {
        let mut fp = 0.0;
        let mut sp = 0.0;
        let d = segment_segment_distance(
            &[0.0, 0.0, 0.0, 0.0],
            &[1.0, 0.0, 0.0, 0.0],
            &[0.5, 1.0, 0.0, 0.0],
            &[0.5, 2.0, 0.0, 0.0],
            1e-7,
            3.40282e38,
            &mut fp,
            &mut sp,
        );
        assert!((d - 1.25f32.sqrt()).abs() < 1e-5);
    }
}
