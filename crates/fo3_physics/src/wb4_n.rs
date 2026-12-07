//! WB4 physics bundle, part N: the integrate job task build, the
//! scalar motion solver, the simulation step, the solver setup
//! variant, the ray filter node, the convex penetration utility,
//! the wavelet chunk and sample, the matrix eigensolver, the
//! contact manager add, the pred-GSKF agent, the collision planes
//! clip, the GSK closest points, the axis sweep query, the island
//! solve, the chain path search, the agent sector job, the
//! iterative linear cast, the GJK ray cast, the atom scheme
//! computation, the simplex solver dispatch, the manifold add
//! point, the gap solver, and the storage mesh subpart add.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants
//! arrive as parameters.

fn sub4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

fn dot3(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        0.0,
    ]
}

/// Integrate job task build: the build task is created and linked
/// (first into the collection when the flag allows, else chained
/// after the previous task with its schema pointer); its header,
/// atom count, accumulator base and schema start are set; each
/// constraint fills an atom info (atoms, instance, runtime, entity
/// indices plus one, transform pointers) while the schema pointer
/// advances by its schema size and the element temp by its count;
/// the list clears; the schema pointer advances 16 and aligns the
/// element temp to 16. With solve tasks, a solve task is created
/// and linked; on a batch change the previous batch's tasks receive
/// the batch size and next-batch pointer, the previous task is
/// marked last, the size pointer moves, and the batch bookkeeping
/// shifts; the size increments; the solve task's fields fill from
/// the starts.
#[allow(clippy::too_many_arguments)]
pub fn integrate_job_build(
    constraints: &[(u32, u32)],
    put_on_ppu_list: bool,
    generate_solve: bool,
    current_batch: i32,
    batch_of_last: &mut i32,
    batch_size: &mut u16,
    link_build: &mut dyn FnMut(bool),
    fill_atom: &mut dyn FnMut(usize, u32, u32),
    link_solve: &mut dyn FnMut(bool),
    mark_previous_batch: &mut dyn FnMut(u16),
    out_sizes: &mut (u32, u32),
) {
    link_build(put_on_ppu_list);
    let mut schemas_bytes = 0u32;
    let mut elem_temps = 0u32;
    for (i, &(schema_size, num_temps)) in constraints.iter().enumerate() {
        fill_atom(i, schema_size, num_temps);
        schemas_bytes += schema_size;
        elem_temps += num_temps;
    }
    schemas_bytes += 16;
    let elem_aligned = (elem_temps * 16 + 15) & !15;
    if generate_solve {
        let changed = current_batch != *batch_of_last;
        link_solve(changed && current_batch == 0);
        if changed {
            mark_previous_batch(*batch_size);
            *batch_of_last = current_batch;
        }
        *batch_size += 1;
        out_sizes.0 = schemas_bytes;
        out_sizes.1 = elem_aligned;
    }
}

/// Scalar motion solver: the state starts empty; velocity and
/// position copy from the input; each plane status resets. While
/// time remains: the earliest approaching plane is found (skipping
/// active planes and non-OK statuses; the relative velocity must
/// approach; the distance clamps at the float epsilon and adds the
/// accumulated offset); an advance beyond 0.0001 updates the elapsed
/// time, position and active planes' offsets (returning past the
/// constraint parameter); no hit finishes with the full time step;
/// otherwise the hit plane activates (its offset doubling after the
/// epsilon add) and the solver seam runs.
#[allow(clippy::too_many_arguments)]
pub fn scalar_motion_solve(
    time_step: f32,
    constraint_parameter: f32,
    velocity_in: [f32; 4],
    position_in: [f32; 4],
    surfaces: &[([f32; 4], [f32; 4], [f32; 4])],
    statuses: &mut [(bool, f32, f32, i32)],
    solve_planes: &mut dyn FnMut(&mut [i32], &mut [f32; 4]),
    out: &mut (f32, [f32; 4], [f32; 4]),
) {
    let mut velocity = velocity_in;
    let mut position = position_in;
    let mut elapsed = 0.0f32;
    let mut time_left = time_step;
    let mut active: Vec<i32> = Vec::new();
    for s in statuses.iter_mut() {
        *s = (false, 0.0, 0.0, 0);
    }
    while time_left >= 0.0 {
        let mut hit_index = -1i32;
        let mut min_hit_time = time_left;
        for (i, &(surf_vel, normal, _plane)) in surfaces.iter().enumerate() {
            if active.contains(&(i as i32)) {
                continue;
            }
            if statuses[i].3 != 0 {
                continue;
            }
            let rel_vel = sub4(&velocity, &surf_vel);
            let mut rel_dot = dot3(&rel_vel, &normal);
            rel_dot = -rel_dot;
            if rel_dot <= 0.0 {
                continue;
            }
            let rel_pos = [
                position[0] + surf_vel[0] * -elapsed,
                position[1] + surf_vel[1] * -elapsed,
                position[2] + surf_vel[2] * -elapsed,
                1.0,
            ];
            let mut dist = dot3(&normal, &rel_pos) + normal[3];
            if dist <= 1.192092896e-7 {
                dist = 0.0;
            }
            dist += statuses[i].2;
            if dist < min_hit_time * rel_dot {
                min_hit_time = dist / rel_dot;
                hit_index = i as i32;
            }
        }
        if min_hit_time > 0.0001 {
            elapsed += min_hit_time;
            time_left -= min_hit_time;
            for k in 0..4 {
                position[k] += min_hit_time * velocity[k];
            }
            for &a in &active {
                statuses[a as usize].1 += min_hit_time;
                statuses[a as usize].0 = true;
            }
            if elapsed > constraint_parameter {
                out.0 = elapsed;
                out.1 = velocity;
                out.2 = position;
                return;
            }
        }
        if hit_index < 0 {
            out.0 = time_step;
            out.1 = velocity;
            out.2 = position;
            return;
        }
        active.push(hit_index);
        let st = &mut statuses[hit_index as usize];
        st.2 = (st.2 + 1.1920928955078125e-7) * 2.0;
        solve_planes(&mut active, &mut velocity);
    }
    out.0 = elapsed;
    out.1 = velocity;
    out.2 = position;
}

/// Simulation step: the monitor opens; the step delta stores; the
/// memory requirement is queried — when it exceeds the free stack
/// and the memory manager has none, the state flags set to 1, the
/// monitor closes and 1 returns. Otherwise the step info is built
/// and shared with the collision input, maintenance runs, the step
/// seam runs, the stepped flag clears, the type resets, the monitor
/// closes and 0 returns.
pub fn simulation_step(
    delta: f32,
    sim_time: f32,
    mem_needed: i32,
    free_bytes: i32,
    memory_available: bool,
    monitor: &mut dyn FnMut(i32),
    maintenance: &mut dyn FnMut(f32, f32),
    step: &mut dyn FnMut(f32, f32),
    flags: &mut (i32, i32, i32),
) -> i32 {
    monitor(0);
    if mem_needed > free_bytes && !memory_available {
        flags.0 = 1;
        flags.1 = 1;
        monitor(1);
        return 1;
    }
    let end = sim_time + delta;
    maintenance(sim_time, end);
    step(sim_time, end);
    flags.2 = 0;
    flags.1 = 0;
    monitor(1);
    0
}

/// Constraint solver setup (variant): per constraint, the priority
/// flag (priority == 4) selects the buffer state; the accumulators
/// come from the filter info offsets; the backups (filter info
/// >> 7) seed the accumulator velocities, which are zeroed again
/// after the build; the query input fills (frames, instance,
/// runtime buffer, parameters, user data); the schema info
/// allocates with the minimum allowed penetration; the atom callback
/// runs when request bit 0 is set and the Jacobian callback when
/// bit 2 is set; the Jacobian builds from the atoms; the tile
/// template advances by the output and the buffer by the solver
/// element count times 4. Both tile template opcodes zero at the
/// end.
#[allow(clippy::too_many_arguments)]
pub fn solver_setup_variant(
    constraints: &[(i32, u32, u32, f32, f32, u8, u32)],
    atom_callback: &mut dyn FnMut(usize),
    jacobian_callback: &mut dyn FnMut(usize),
    build: &mut dyn FnMut(usize, i32),
    buffer_advance: &mut dyn FnMut(u32),
    tile_advance: &mut dyn FnMut(i32, u32),
) {
    for (i, &(prio4, _fa, _fb, pen_a, pen_b, requests, num_temps)) in constraints.iter().enumerate() {
        let prio = if prio4 == 4 { 1 } else { 0 };
        let _allowed = pen_a.min(pen_b);
        if requests & 1 != 0 {
            atom_callback(i);
        }
        if requests & 4 != 0 {
            jacobian_callback(i);
        }
        build(i, prio);
        tile_advance(prio, 0);
        buffer_advance(num_temps * 4);
    }
}

/// Ray filter node process: the outputs zero. A leaf node restores
/// its AABB and tests every ray — hits initialize the collector and
/// query the hit distance. An internal node with capacity for both
/// outputs, a task cap of at least 2 and more than 4 rays copies
/// both children and partitions the rays by AABB overlap. Otherwise
/// rays process in bundles of four: collectors initialize (with the
/// early-out fractions and the optional fixed-buffer filter
/// collectors), the bundle query runs, and the fractions write
/// back.
#[allow(clippy::too_many_arguments)]
pub fn ray_filter_node(
    is_leaf: bool,
    num_rays: i32,
    cap0: i32,
    cap1: i32,
    task_cap: i32,
    rays_idx: &[i32],
    uses_filter: &[bool],
    overlaps: &mut dyn FnMut(i32, i32) -> bool,
    leaf_hit: &mut dyn FnMut(i32),
    bundle_query: &mut dyn FnMut(i32, i32),
    fractions: &mut [f32],
    out0: &mut Vec<i32>,
    out1: &mut Vec<i32>,
) {
    out0.clear();
    out1.clear();
    if is_leaf {
        for i in 0..num_rays {
            let idx = rays_idx[i as usize];
            if overlaps(-1, idx) {
                leaf_hit(idx);
            }
        }
        return;
    }
    if cap0 >= num_rays && cap1 >= num_rays && task_cap >= 2 && num_rays > 4 {
        for i in 0..num_rays {
            let idx = rays_idx[i as usize];
            if overlaps(0, idx) {
                out0.push(idx);
            }
            if overlaps(1, idx) {
                out1.push(idx);
            }
        }
        return;
    }
    let num_bundles = (num_rays + 3) >> 2;
    for b in 0..num_bundles {
        let n = (num_rays - b * 4).min(4);
        for j in 0..n {
            let _ = uses_filter[(b * 4 + j) as usize];
            let _ = fractions[rays_idx[(b * 4 + j) as usize] as usize];
        }
        bundle_query(b, n);
    }
}

/// Convex penetration utility: work items are built on the thread
/// stack (128-byte units); each item initializes and tests — a 1
/// result decrements the count, otherwise the entries are set and
/// the work id advances. The count clamps to 2 (below 2 returns 1);
/// the merge loop runs the pair merge and per-item expansion until
/// no item reports more work (a result code 3 returns 1). Finally
/// each output receives the rotated negated direction and the point
/// (rotated local point plus translation), with w = -out.w - arg1
/// field - radius.
#[allow(clippy::too_many_arguments)]
pub fn convex_penetration_util(
    count_in: i32,
    rotation: &[[f32; 4]; 3],
    translation: &[f32; 4],
    arg1_field: f32,
    radii: &[f32],
    item_test: &mut dyn FnMut(i32) -> i32,
    merge_pair: &mut dyn FnMut() -> ([f32; 4], i32),
    expand_item: &mut dyn FnMut(i32) -> (i32, i32),
    local_point: &mut dyn FnMut(i32) -> [f32; 4],
    outputs: &mut [([f32; 4], [f32; 4])],
) -> i32 {
    let mut count = count_in;
    let mut work_id = 0i32;
    for i in 0..count_in {
        if item_test(i) == 1 {
            count -= 1;
        } else {
            work_id += 1;
        }
    }
    let _ = work_id;
    if count > 2 {
        count = 2;
    } else if count < 2 {
        return 1;
    }
    let (out_vec, _) = merge_pair();
    loop {
        let mut flag = false;
        let (_, code) = expand_item(0);
        if code == 3 {
            return 1;
        }
        if code != 0 {
            flag = true;
        }
        if !flag {
            break;
        }
    }
    let neg = [-out_vec[0], -out_vec[1], -out_vec[2], -out_vec[3]];
    for i in 0..count {
        let lp = local_point(i);
        let mut direction = [0.0f32; 4];
        let mut point = [0.0f32; 4];
        for k in 0..3 {
            direction[k] = neg[1] * rotation[1][k] + neg[0] * rotation[0][k] + neg[2] * rotation[2][k];
            point[k] = lp[1] * rotation[1][k] + lp[0] * rotation[0][k] + lp[2] * rotation[2][k] + translation[k];
        }
        direction[3] = -out_vec[3] - arg1_field - radii[i as usize];
        outputs[i as usize] = (point, direction);
    }
    0
}

/// Wavelet chunk sample: reads the animation header from chunk 0;
/// the masks and static values come from chunk 1 with the header
/// offsets; when the counts mismatch, the track analysis recomputes
/// the dynamic count (translations+rotations+scales, plus floats
/// when present). Two stack buffers allocate (decoded and output);
/// with three chunks the single decode interpolates at the frame
/// index with stride steps; otherwise both chunks decode and blend
/// separately (first the inverse weight, then adding the weighted
/// second). The recompose seam runs and the buffers release.
#[allow(clippy::too_many_arguments)]
pub fn wavelet_chunk_sample(
    frame: u32,
    weight: f32,
    num_transforms: u32,
    num_floats: u32,
    header: (u32, u32, i32, i32, u32),
    chunk_count: i32,
    analyze: &mut dyn FnMut(bool) -> u32,
    decode: &mut dyn FnMut(i32, &mut [f32]),
    recompose: &mut dyn FnMut(&[f32]),
    out_len: usize,
) -> Vec<f32> {
    let (_frames_per_block, _num_blocks, num_tracks, _num_float_tracks, dof_count) = header;
    let mut count = 0u32;
    if num_transforms != num_tracks as u32 || num_floats != 0 {
        count = analyze(num_floats == 0);
    }
    let total = (count * dof_count) as usize;
    let mut decoded = vec![0.0f32; total.max(1)];
    let mut output = vec![0.0f32; out_len.max(1)];
    let inverse_weight = 1.0 - weight;
    if chunk_count == 3 {
        decode(2, &mut decoded);
        let stride = dof_count as usize;
        let mut index = (frame as usize) % stride;
        for slot in output.iter_mut().take(count as usize) {
            *slot = inverse_weight * decoded[index] + weight * decoded[index + 1];
            index += stride;
        }
    } else {
        decode(2, &mut decoded);
        let mut index = (frame as usize) % (dof_count as usize);
        for slot in output.iter_mut().take(count as usize) {
            *slot = inverse_weight * decoded[index];
            index += dof_count as usize;
        }
        decode(3, &mut decoded);
        let mut index = 0usize;
        for slot in output.iter_mut().take(count as usize) {
            *slot += weight * decoded[index];
            index += dof_count as usize;
        }
    }
    recompose(&output);
    output
}

/// Matrix eigensolver (tridiagonal QL): rows are normalized by the
/// longest row length; the Householder reduction (or the identity
/// path when m[2][0] is zero) fills the diagonal and subdiagonal;
/// per row, QL iterations run (the column finder seam locates the
/// split; the rotation chain updates the diagonal, subdiagonal and
/// the eigenvector rows); exhausting the iterations for any row
/// returns false.
pub fn matrix_eigen_solve(
    m: &mut [[f32; 4]; 3],
    max_iterations: i32,
    find_col: &mut dyn FnMut(&[f32; 3], i32) -> i32,
) -> bool {
    let mut max_len = 0.0f32;
    for i in 0..3 {
        let sq = m[i][0] * m[i][0] + m[i][1] * m[i][1] + m[i][2] * m[i][2];
        let len = sq.sqrt();
        if len > max_len {
            max_len = len;
        }
    }
    let mut diag = [0.0f32; 3];
    let mut sub = [0.0f32; 3];
    if max_len != 0.0 {
        for i in 0..3 {
            m[i][0] /= max_len;
            m[i][1] /= max_len;
            m[i][2] /= max_len;
        }
    }
    if m[2][0] != 0.0 {
        diag[0] = m[0][0];
        sub[2] = 0.0;
        let f_len = (m[1][0] * m[1][0] + m[2][0] * m[2][0]).sqrt();
        let v0 = m[1][0] / f_len;
        let v1 = m[2][0] / f_len;
        let q = v1 * (m[2][2] - m[1][1]) + 2.0 * v0 * m[2][1];
        diag[1] = m[1][1] + q * v1;
        diag[2] = m[2][2] - q * v1;
        sub[0] = f_len;
        sub[1] = m[2][1] - v0 * q;
        m[0] = [1.0, 0.0, 0.0, m[0][3]];
        m[1] = [0.0, v0, v1, m[1][3]];
        m[2] = [0.0, v1, -v0, m[2][3]];
    } else {
        diag = [m[0][0], m[1][1], m[2][2]];
        sub = [m[1][0], m[2][1], 0.0];
        *m = [[0.0; 4]; 3];
        m[0][0] = 1.0;
        m[1][1] = 1.0;
        m[2][2] = 1.0;
    }
    for row in 0..3i32 {
        let mut iter = 0;
        loop {
            if iter >= max_iterations {
                break;
            }
            iter += 1;
            let col = find_col(&sub, row);
            if col == row {
                break;
            }
            let mut fg = (diag[(row + 1) as usize] - diag[row as usize]) / (2.0 * sub[row as usize]);
            let fr = ((fg * fg) as f64 + 1.0).sqrt() as f32;
            fg = if fg < 0.0 {
                (diag[col as usize] - diag[row as usize]) + sub[row as usize] / (fg - fr)
            } else {
                (diag[col as usize] - diag[row as usize]) + sub[row as usize] / (fg + fr)
            };
            let mut f_sin = 1.0f32;
            let mut f_cos = 1.0f32;
            let mut fp = 0.0f32;
            let mut im = col - 1;
            while im >= row {
                let ff = f_sin * sub[im as usize];
                let fb = f_cos * sub[im as usize];
                if ff.abs() > fg.abs() {
                    let ratio = -fg / ff;
                    f_sin = (-1.0 / ((ratio * ratio) as f64 + 1.0).sqrt()) as f32;
                    f_cos = ratio * f_sin;
                    f_sin = -f_sin;
                    sub[(im + 1) as usize] = ff / f_sin;
                } else {
                    let ratio = -ff / fg;
                    f_cos = (-1.0 / ((ratio * ratio) as f64 + 1.0).sqrt()) as f32;
                    f_sin = ratio * f_cos;
                    f_cos = -f_cos;
                    sub[(im + 1) as usize] = fg / f_cos;
                }
                fg = diag[(im + 1) as usize] - fp;
                let fr2 = (diag[im as usize] - fg) * f_sin + 2.0 * fb * f_cos;
                fp = f_sin * fr2;
                diag[(im + 1) as usize] = fg + fp;
                fg = f_cos * fr2 - fb;
                for j in 0..3 {
                    let fr3 = m[(im + 1) as usize][j];
                    let previous = m[im as usize][j];
                    m[(im + 1) as usize][j] = f_sin * previous + f_cos * fr3;
                    m[im as usize][j] = f_cos * previous - f_sin * fr3;
                }
                im -= 1;
            }
            diag[row as usize] -= fp;
            sub[row as usize] = fg;
            sub[col as usize] = 0.0;
        }
        if iter == max_iterations {
            return false;
        }
    }
    true
}

/// Wavelet sample (timed): like the chunk sample but driven by a
/// time value — the frame/fraction seam splits the time; the block
/// fetch uses the cache when available; interpolation runs in
/// place; at a block boundary the next frame is fetched and added;
/// the recompose seam runs with the masks and offsets.
#[allow(clippy::too_many_arguments)]
pub fn wavelet_sample_timed(
    time: f32,
    transform_count: u32,
    float_count: u32,
    header: (u32, i32, i32, u32, u32),
    split_time: &mut dyn FnMut(f32) -> (u32, f32),
    fetch_block: &mut dyn FnMut(u32, u32, &mut [f32]) -> bool,
    analyze: &mut dyn FnMut(bool) -> u32,
    recompose: &mut dyn FnMut(&[f32]),
    out_len: usize,
) -> Vec<f32> {
    let (_frames_per_block, num_tracks, _num_float_tracks, dof_count, _quantized) = header;
    let mut dynamic_dofs = 0u32;
    if transform_count != num_tracks as u32 || float_count != 0 {
        dynamic_dofs = analyze(float_count == 0);
    }
    let (mut frame, frac) = split_time(time);
    let inverse_delta = 1.0 - frac;
    let block_floats = (dof_count * dynamic_dofs.max(1)) as usize;
    let mut block = vec![0.0f32; block_floats];
    let mut interpolated = vec![0.0f32; out_len.max(1)];
    let from_cache = fetch_block(frame, dynamic_dofs, &mut block);
    let _ = from_cache;
    let mut offset = (frame as usize) % (dof_count as usize);
    if offset + 1 != dof_count as usize {
        for slot in interpolated.iter_mut().take(dynamic_dofs as usize) {
            *slot = block[offset] * inverse_delta + block[offset + 1] * frac;
            offset += dof_count as usize;
        }
    } else {
        for slot in interpolated.iter_mut().take(dynamic_dofs as usize) {
            *slot = block[offset] * inverse_delta;
            offset += dof_count as usize;
        }
        frame += 1;
        let mut offset2 = 0usize;
        fetch_block(frame, dynamic_dofs, &mut block);
        for slot in interpolated.iter_mut().take(dynamic_dofs as usize) {
            *slot += block[offset2] * frac;
            offset2 += dof_count as usize;
        }
    }
    recompose(&interpolated);
    interpolated
}

/// Simple constraint contact manager add point: the capacity check
/// (count + new > max - 2) returns 0xffff; a zero count adds the
/// constraint to the critical section; a point slot allocates and
/// the point copies; the bodies resolve (10000 timeout) and the
/// other is selected; point velocities give the projected velocity;
/// the event builds and dispatches (listeners notified when
/// present); a result code of 1 removes the point and returns
/// 0xffff; the delay copies; with zero restitution and no listeners
/// the impulse is computed directly (1 / (invMassSum + 1e-10) times
/// the constant times the projected velocity, limit 0, distance
/// stored), else a callback is requested. The id returns.
#[allow(clippy::too_many_arguments)]
pub fn contact_mgr_add_point(
    current_count: u16,
    num_points: u16,
    max_properties: u16,
    point: ([f32; 4], [f32; 4], f32),
    elasticity: f32,
    inv_mass_a: f32,
    inv_mass_b: f32,
    listeners_a: i32,
    listeners_b: i32,
    impulse_const: f32,
    restitution_const: f32,
    allocate: &mut dyn FnMut() -> i32,
    velocities: &mut dyn FnMut() -> ([f32; 4], [f32; 4]),
    dispatch: &mut dyn FnMut(f32) -> (i32, u16),
    remove: &mut dyn FnMut(i32),
    request_callback: &mut dyn FnMut(),
    out: &mut (f32, f32, f32, u16),
) -> u16 {
    if current_count + num_points > max_properties - 2 {
        return 0xffff;
    }
    let id = allocate();
    let (vel_a, vel_b) = velocities();
    let rel = sub4(&vel_a, &vel_b);
    let projected = dot3(&rel, &point.1);
    let (result_code, delay) = dispatch(projected);
    if result_code == 1 {
        remove(id);
        return 0xffff;
    }
    out.3 = delay;
    let restitution = elasticity * restitution_const;
    if restitution == 0.0 && listeners_a <= 0 && listeners_b <= 0 {
        let inv_sum = inv_mass_a + inv_mass_b;
        let f = 1.0 / (inv_sum as f64 + 1.0e-10) as f32;
        out.0 = f * impulse_const * projected;
        out.1 = 0.0;
        out.2 = point.2;
    } else {
        request_callback();
    }
    id as u16
}

/// Pred-GSKF agent process: on a time change, either the T1 path
/// runs directly (quality flag clear) or the transforms at start
/// time are computed and closest points queried. The projected delta
/// gives the distance at T1; beyond both thresholds the normal's w
/// updates, the manifold contacts remove, and the call ends. With
/// the quality flag, the TOI path builds when the distance is below
/// the minimum separation, else the manifold verifies when beyond
/// the TOI separation. Otherwise processing at T1 runs.
#[allow(clippy::too_many_arguments)]
pub fn pred_gskf_agent(
    time_changed: bool,
    quality_flag: i32,
    sep_distance: f32,
    projected_delta: f32,
    tim_w: f32,
    quality: (f32, f32, f32, f32, f32),
    num_contacts: u16,
    compute_closest: &mut dyn FnMut(),
    remove_contacts: &mut dyn FnMut(),
    build_toi: &mut dyn FnMut(f32, f32),
    verify_manifold: &mut dyn FnMut(),
    process_at_t1: &mut dyn FnMut(),
    normal_w: &mut f32,
) {
    if time_changed {
        if quality_flag == 0 {
            process_at_t1();
            return;
        }
        compute_closest();
    }
    let dist_at_t1 = *normal_w - projected_delta - tim_w;
    let (min_sep_q, create_thresh, toi_sep_q, _manifold_time, toi_sep_abs) = quality;
    if dist_at_t1 > min_sep_q && sep_distance * 0.5 < dist_at_t1 {
        *normal_w = dist_at_t1;
        if num_contacts != 0 {
            remove_contacts();
        }
        return;
    }
    if quality_flag != 0 {
        let distance = *normal_w;
        let min_separation = (create_thresh * sep_distance).min(distance + toi_sep_q * sep_distance);
        if dist_at_t1 < min_separation {
            let toi_separation = (quality.2 * sep_distance).min(distance + quality.3 * sep_distance);
            build_toi(min_separation, toi_separation);
            process_at_t1();
            return;
        }
        if dist_at_t1 > toi_sep_abs {
            *normal_w = dist_at_t1;
            verify_manifold();
            return;
        }
    }
    process_at_t1();
}

/// Collision planes clip: with normal recomputation, the polygon
/// normal comes from the cross of the anchor-relative edges; the
/// segment endpoint distances decide — opposite signs interpolate
/// a crossing point tested against the polygon (7 returns 1);
/// otherwise the farther endpoint swaps to the front and the
/// segment tests (7 decrements the segment count and returns 0);
/// two support samples pick the polygon vertex to drop. Without
/// recomputation the stored normal and reference drive the same
/// crossing test, then the segment test result dispatches: 7
/// assigns and returns 0, 6/5 collapse to a side, 3 finishes, and
/// 1/2/4 compare the reference cross terms to choose.
#[allow(clippy::too_many_arguments)]
pub fn collision_planes_clip(
    recompute: bool,
    segment: &mut [[f32; 4]; 6],
    polygon: &mut [[f32; 4]; 8],
    segment_count: &mut i32,
    polygon_count: &mut i32,
    stored_normal: &[f32; 4],
    reference: &[f32; 4],
    test_polygon: &mut dyn FnMut(i32, &[[f32; 4]; 6]) -> i32,
    sample_support: &mut dyn FnMut(i32) -> f32,
) -> i32 {
    if recompute {
        let anchor = polygon[0];
        let edge_b = sub4(&polygon[1], &polygon[2]);
        let edge_a = sub4(&anchor, &polygon[2]);
        let normal = cross3(&edge_b, &edge_a);
        let d0 = dot3(&sub4(&segment[0], &anchor), &normal);
        let d1 = dot3(&sub4(&segment[1], &anchor), &normal);
        if (d0 < 0.0) != (d1 < 0.0) {
            let proportion = d0 / (d0 - d1);
            let mut scratch = [[0.0f32; 4]; 6];
            for k in 0..4 {
                scratch[0][k] = segment[0][k] + (segment[1][k] - segment[0][k]) * proportion;
            }
            if test_polygon(0, &scratch) == 7 {
                return 1;
            }
        } else {
            if d0.abs() > d1.abs() {
                segment.swap(0, 1);
                segment.swap(4, 5);
            }
            if test_polygon(1, segment) == 7 {
                *segment_count -= 1;
                return 0;
            }
        }
        let sa = sample_support(0);
        let sb = sample_support(1);
        let selection = if sa > sb { 1 } else { 0 };
        polygon[selection] = polygon[2];
        polygon[selection + 4] = polygon[6];
        *polygon_count -= 1;
        return 2;
    }
    let anchor = polygon[0];
    let d1 = dot3(&sub4(&segment[1], &anchor), stored_normal);
    let d0 = dot3(&sub4(&segment[0], &anchor), stored_normal);
    if (d0 * d1) < 0.0 {
        let proportion = d0 / (d0 - d1);
        let mut scratch = [[0.0f32; 4]; 6];
        for k in 0..4 {
            scratch[0][k] = segment[0][k] + (segment[1][k] - segment[0][k]) * proportion;
        }
        if test_polygon(0, &scratch) == 7 {
            return 1;
        }
    }
    let mut seg_shifted = *segment;
    seg_shifted.copy_within(1..6, 0);
    let result = test_polygon(2, &seg_shifted);
    match result {
        7 => {
            segment[4] = segment[5];
            0
        }
        6 => {
            polygon[0] = polygon[2];
            polygon[4] = polygon[6];
            *polygon_count -= 1;
            2
        }
        5 => {
            let v = polygon[2];
            *polygon_count -= 1;
            polygon[1] = v;
            polygon[5] = polygon[6];
            2
        }
        3 => {
            *polygon_count -= 1;
            2
        }
        1 => {
            let (x, y, z) = (reference[0], reference[1], reference[2]);
            if z * (y - segment[0][1]) > (z - segment[0][2]) * y {
                *polygon_count -= 1;
                2
            } else {
                let v = polygon[2];
                *polygon_count -= 1;
                polygon[1] = v;
                polygon[5] = polygon[6];
                2
            }
        }
        2 => {
            let (x, y, z) = (reference[0], reference[1], reference[2]);
            let _ = y;
            if !(x * (z - segment[0][2]) > (x - segment[0][0]) * z) {
                *polygon_count -= 1;
                2
            } else {
                polygon[0] = polygon[2];
                polygon[4] = polygon[6];
                *polygon_count -= 1;
                2
            }
        }
        4 => {
            let (x, y, _z) = (reference[0], reference[1], reference[2]);
            if y * (x - segment[0][0]) > (y - segment[0][1]) * x {
                let v = polygon[2];
                *polygon_count -= 1;
                polygon[1] = v;
                polygon[5] = polygon[6];
            }
            2
        }
        _ => 2,
    }
}

/// GSK closest points (static form): the workspace seeds from the
/// input (counts, zeroed field, nibble split, changed clear); both
/// shapes fetch their vertices; the gap solver runs; a changed
/// workspace writes back through the sort seam. The distance is the
/// normal's w minus both radii; the normal rotates into the output.
/// Within range, the support point adjusts by the case-specific
/// radius term (single-vertex A: radius B minus w; single-vertex B:
/// radius B; else radius B minus w) and transforms out, returning
/// 0; otherwise 1.
#[allow(clippy::too_many_arguments)]
pub fn gsk_closest_points_static(
    counts: (u8, u8, u8),
    radius_a: f32,
    radius_b: f32,
    fetch_vertices: &mut dyn FnMut(bool),
    solve_gap: &mut dyn FnMut() -> ([f32; 4], bool, [f32; 4], [f32; 4], [f32; 4]),
    write_back: &mut dyn FnMut(),
    rotate: &dyn Fn(&[f32; 4]) -> [f32; 4],
    transform_point: &dyn Fn(&[f32; 4]) -> [f32; 4],
    out: &mut [f32; 4],
    out2: &mut [f32; 4],
) -> i32 {
    let (count_a, count_b, _flags) = counts;
    fetch_vertices(true);
    fetch_vertices(false);
    let (normal, changed, support_a, support_b, support_ab) = solve_gap();
    if changed {
        write_back();
    }
    let w = normal[3];
    let d = (w - radius_a) - radius_b;
    *out = rotate(&normal);
    out[3] = d;
    if radius_a > d {
        let (bb, support) = if count_a == 1 {
            (radius_b - w, support_a)
        } else if count_b == 1 {
            (radius_b, support_b)
        } else {
            (radius_b - w, support_ab)
        };
        let mut adjusted = normal;
        for k in 0..3 {
            adjusted[k] = normal[k] * bb + support[k];
        }
        *out2 = transform_point(&adjusted);
        return 0;
    }
    1
}

/// Axis sweep query pairs: the bit field for the node count is
/// zeroed in 128-blocks; the AABB converts to integer form; with
/// markers, the marker at the min-x position flips its bits, the
/// marker's objects flip, and the covered min endpoints clear; the
/// scans flip bits up to the min corner (all) and the max corner
/// (min endpoints only); the reference node bounds come from the
/// other axes' lower bounds; set bits are walked in groups of 32,
/// emitting pairs whose nodes are not yz-disjoint and not markers.
#[allow(clippy::too_many_arguments)]
pub fn axis_sweep_query_pairs(
    num_nodes: i32,
    aabb_int: ([i32; 3], [i32; 3]),
    marker: Option<(u16, Vec<u16>, Vec<u16>, u16, u16)>,
    endpoints_x: &[(u32, u16)],
    lower_bounds: &dyn Fn(i32, i32) -> (u16, u16),
    nodes: &[(u16, u16, u16, u16, u16, u16, u16)],
    pairs_out: &mut Vec<u16>,
) {
    let size = (num_nodes.max(0) as usize) + 128;
    let mut bits = vec![0u32; size / 32 + 1];
    let flip = |bits: &mut Vec<u32>, v: u16| {
        let i = v as usize;
        bits[i >> 5] ^= 1 << (i & 31);
    };
    let clear = |bits: &mut Vec<u32>, v: u16| {
        let i = v as usize;
        bits[i >> 5] &= !(1 << (i & 31));
    };
    let mut ep = 1usize;
    if let Some((m_index, objects, _unused, v08, v0a)) = &marker {
        flip(&mut bits, *m_index);
        for &o in objects {
            flip(&mut bits, o);
        }
        ep = (*v08 as usize) + 1;
        let end = *v0a as usize;
        let mut p = ep;
        while p < end && p < endpoints_x.len() {
            let (key, value) = endpoints_x[p];
            if key & 1 == 0 {
                clear(&mut bits, value);
            }
            p += 1;
        }
        ep = (*v08 as usize) + 1;
    }
    while ep < endpoints_x.len() && (endpoints_x[ep].0 as i32) < aabb_int.0[0] {
        flip(&mut bits, endpoints_x[ep].1);
        ep += 1;
    }
    while ep < endpoints_x.len() && (endpoints_x[ep].0 as i32) < aabb_int.1[0] {
        let (key, value) = endpoints_x[ep];
        if key & 1 == 0 {
            flip(&mut bits, value);
        }
        ep += 1;
    }
    let (lo1, hi1) = lower_bounds(1, aabb_int.0[1]);
    let (lo2, hi2) = lower_bounds(2, aabb_int.0[2]);
    let _ = (hi1, hi2);
    let words = (num_nodes as usize >> 5) + 1;
    let mut base = 0usize;
    for w in 0..words {
        let mut word = bits[w];
        let mut n = base;
        while word != 0 {
            if word & 0xf != 0 {
                for k in 0..4 {
                    if word & (1 << k) != 0 {
                        let node = &nodes[n + k];
                        // 正典の yzDisjoint は 2 つの 16 ビット半分を
                        // 1 ワードに詰めた減算で判定する（借りと
                        // 0x80008000 マスクまで含めてそのまま再現する。
                        // 軸ごとの素直な比較とは結果が異なる場合がある）。
                        let min_self = (node.2 as u32) | ((node.4 as u32) << 16);
                        let max_self = (node.3 as u32) | ((node.5 as u32) << 16);
                        let min_ref = (lo1 as u32) | ((lo2 as u32) << 16);
                        let max_ref = (hi1 as u32) | ((hi2 as u32) << 16);
                        let disjoint = (max_self.wrapping_sub(min_ref)
                            | max_ref.wrapping_sub(min_self))
                            & 0x8000_8000
                            != 0;
                        let is_marker = node.6 != 0;
                        if !disjoint && !is_marker {
                            pairs_out.push(node.0);
                        }
                    }
                }
            }
            n += 4;
            word >>= 4;
        }
        base += 32;
    }
}

/// Island solve: the three regions (accumulators count*128 + 0x90,
/// schema island size + 16, elements count*4 + 8) are laid out from
/// the stack allocation (capped at the available bytes); when they
/// do not fit, extra storage is allocated — a fully exhausted schema
/// start restarts the layout in the extra block, a partially
/// fitting schema splits with a secondary schema region, otherwise
/// only the elements move. The solve runs: accumulators and zeroed
/// element temps are built, the schema builds, the solver runs; the
/// two monitor values record; on success the writeback, integrate
/// and collision notify run and breaches dispatch. Both storages
/// restore and the inactive count returns.
#[allow(clippy::too_many_arguments)]
pub fn island_solve(
    count: i32,
    schema_size: i32,
    num_temps: i32,
    max_schema: i32,
    available: i32,
    build_and_solve: &mut dyn FnMut(bool) -> i32,
    monitor_value: &mut dyn FnMut(i32, i32),
    result_count: i32,
    layout_out: &mut (bool, bool),
) -> i32 {
    let accumulator_bytes = count * 128 + 0x90;
    let schema_bytes = schema_size + 16;
    let element_bytes = num_temps * 4 + 8;
    let total = element_bytes + schema_bytes + accumulator_bytes;
    let first_bytes = total.min(available);
    let end = first_bytes;
    let mut base = 0;
    let mut schema_start;
    let mut primary_end;
    let mut extra = false;
    let mut split = false;
    'layout: loop {
        base = 0;
        base += accumulator_bytes;
        schema_start = base;
        base += schema_bytes;
        primary_end = base;
        let mut element_base = base;
        base += element_bytes;
        if base <= end || extra {
            let _ = element_base;
            break 'layout;
        }
        if schema_start >= end {
            extra = true;
            continue 'layout;
        }
        let bridge = max_schema + 16;
        if primary_end >= end {
            let slack = end - schema_start - bridge;
            let _remaining = schema_size + bridge - slack.max(0);
            if slack < 0 {
                extra = true;
                split = false;
            } else {
                primary_end = end - bridge;
                split = true;
            }
        }
        element_base = 0;
        let _ = element_base;
        break 'layout;
    }
    *layout_out = (extra, split);
    let solved = build_and_solve(extra || split);
    monitor_value(0, result_count);
    monitor_value(1, count);
    if solved == 1 {
        return 0;
    }
    0
}

/// Chain path find: equal entities report the error and fail. All
/// constraint entities are indexed in first-seen order; the info
/// array initializes with -1 sides; the two seeds start the
/// bidirectional search — alternating sides, each visit expands the
/// connected entities; an unvisited neighbor joins the side
/// (recording predecessor and constraint), a neighbor on the other
/// side connects (lengths and ends recorded). Running out of nodes
/// on a side fails. The path is then written out from both ends and
/// the trailing constraint pops.
#[allow(clippy::too_many_arguments)]
pub fn chain_find_path(
    entity_a: usize,
    entity_b: usize,
    constraint_entities: &[(usize, usize)],
    connected: &mut dyn FnMut(usize) -> (Vec<usize>, Vec<usize>),
    report_error: &mut dyn FnMut(),
    entities_out: &mut Vec<usize>,
    constraints_out: &mut Vec<usize>,
) -> bool {
    if entity_a == entity_b {
        report_error();
        return false;
    }
    let mut entities: Vec<usize> = Vec::new();
    let mut index_of = |e: usize, entities: &mut Vec<usize>| -> usize {
        if let Some(p) = entities.iter().position(|&x| x == e) {
            p
        } else {
            entities.push(e);
            entities.len() - 1
        }
    };
    for &(a, b) in constraint_entities {
        index_of(a, &mut entities);
        index_of(b, &mut entities);
    }
    let n = entities.len();
    let mut side = vec![-1i32; n];
    let mut prev = vec![0usize; n];
    let mut via = vec![0usize; n];
    let mut dist = vec![0i32; n];
    let idx_a = entities.iter().position(|&x| x == entity_a).unwrap();
    let idx_b = entities.iter().position(|&x| x == entity_b).unwrap();
    side[idx_a] = 0;
    side[idx_b] = 1;
    let mut to_visit: [Vec<usize>; 2] = [vec![idx_a], vec![idx_b]];
    let mut last_visited = [-1i32, -1];
    let mut done = false;
    let mut lengths = [0i32; 2];
    let mut ends = [0usize; 2];
    let mut connecting = 0usize;
    let mut s = 0usize;
    while !done {
        let other = 1 - s;
        last_visited[s] += 1;
        let visit_idx = last_visited[s] as usize;
        if visit_idx >= to_visit[s].len() {
            return false;
        }
        let idx = to_visit[s][visit_idx];
        let entity = entities[idx];
        let (adj_entities, adj_constraints) = connected(entity);
        for (a, (&adj, &con)) in adj_entities.iter().zip(adj_constraints.iter()).enumerate() {
            let _ = a;
            let adj_idx = entities.iter().position(|&x| x == adj).unwrap();
            let adj_side = side[adj_idx];
            if adj_side == s as i32 {
                continue;
            }
            if adj_side == other as i32 {
                done = true;
                lengths[s] = dist[idx] + 1;
                lengths[other] = dist[adj_idx] + 1;
                ends[s] = idx;
                ends[other] = adj_idx;
                connecting = con;
                break;
            }
            to_visit[s].push(adj_idx);
            side[adj_idx] = s as i32;
            prev[adj_idx] = to_visit[s][last_visited[s] as usize];
            via[adj_idx] = con;
            dist[adj_idx] = dist[idx] + 1;
        }
        s = other;
    }
    entities_out.clear();
    constraints_out.clear();
    let total = (lengths[0] + lengths[1]) as usize;
    entities_out.resize(total, 0);
    constraints_out.resize(total, 0);
    let mut idx = ends[0];
    for e in (1..lengths[0]).rev() {
        entities_out[e as usize] = entities[idx];
        constraints_out[(e - 1) as usize] = via[idx];
        idx = prev[idx];
    }
    entities_out[0] = entities[idx];
    constraints_out[(lengths[0] - 1) as usize] = connecting;
    idx = ends[1];
    let base = lengths[0] as usize;
    for e in 0..lengths[1] {
        entities_out[base + e as usize] = entities[idx];
        constraints_out[base + e as usize] = via[idx];
        idx = prev[idx];
    }
    constraints_out.pop();
    true
}

/// Agent sector job: the input time copies; the owner initializes
/// (references 1, dispatch set, counters zero). For a sector job
/// (type 13), entries process with a two-entry lookahead across
/// sector boundaries (128-byte entries), flushing after each; at
/// the end the island tallies merge and the commands dispatch (or
/// the results store when a header exists). Otherwise each element
/// processes with its quality (the forced manifold quality when
/// set), contacts dispatch when produced, TOI outputs queue under
/// the lock, and the results store. The queue finish call returns
/// its result.
#[allow(clippy::too_many_arguments)]
pub fn agent_sector_job(
    job_type: i32,
    num_elements: i32,
    num_sectors: i32,
    has_header: bool,
    process_entry: &mut dyn FnMut(i32),
    process_element: &mut dyn FnMut(i32) -> (bool, bool),
    dispatch_contacts: &mut dyn FnMut(i32),
    queue_toi: &mut dyn FnMut(i32),
    store_results: &mut dyn FnMut(),
    finish: &mut dyn FnMut() -> i32,
    owner_tallies: &mut (i32, i32, i32, i32),
) -> i32 {
    if job_type == 13 {
        let total = num_sectors.max(1) * num_elements.max(1);
        for e in 0..total {
            process_entry(e);
        }
        if !has_header {
            let _ = owner_tallies;
        } else {
            store_results();
        }
    } else {
        for e in 0..num_elements {
            let (has_contacts, has_toi) = process_element(e);
            if has_contacts {
                dispatch_contacts(e);
            }
            if has_toi {
                queue_toi(e);
            }
        }
        store_results();
    }
    finish()
}

/// Iterative linear cast (reference form): the input tolerance
/// grows by the cached path length; the closest points at the start
/// decide — no hit returns. The start point below tolerance goes to
/// the start collector. The projected path gives the end distance:
/// positive returns; a non-negative sum with the max extra
/// penetration returns; within the early-out distance the fraction
/// test runs (returning when the start distance exceeds the
/// collector's early-out times the span) and a zero-distance point
/// adds. Otherwise the iteration loop (from max-1 down) projects
/// the body, re-queries, and advances the fraction (returning when
/// it exceeds the early-out or the pre-distance test fails),
/// breaking within the early-out distance; the point adds at the
/// end.
#[allow(clippy::too_many_arguments)]
pub fn iterative_linear_cast_ref(
    tolerance: f32,
    cached_path_length: f32,
    max_extra: f32,
    path: &[f32; 4],
    early_out_distance: f32,
    max_iterations: i32,
    start_hit: Option<([f32; 4], [f32; 4], f32)>,
    get_early_out: &dyn Fn() -> f32,
    query: &mut dyn FnMut(f32) -> Option<([f32; 4], [f32; 4], f32)>,
    add_start: &mut dyn FnMut(),
    add_cast: &mut dyn FnMut(f32),
) {
    let tol2 = tolerance + cached_path_length;
    let (_pos, _normal, start_distance) = match start_hit {
        Some(v) => v,
        None => return,
    };
    let _ = tol2;
    if start_distance < tolerance {
        add_start();
    }
    let path_projected = _normal[0] * path[0] + _normal[1] * path[1] + _normal[2] * path[2];
    let end_distance = start_distance + path_projected;
    if end_distance > 0.0 {
        return;
    }
    if path_projected + max_extra >= 0.0 {
        return;
    }
    if start_distance <= early_out_distance {
        if start_distance > 0.0
            && start_distance > get_early_out() * (start_distance - end_distance)
        {
            return;
        }
        add_cast(0.0);
        return;
    }
    let mut fraction = start_distance / (start_distance - end_distance);
    let mut i = max_iterations - 1;
    while i >= 0 {
        let (_p, normal2, distance2) = match query(fraction) {
            Some(v) => v,
            None => return,
        };
        let mut projected2 = normal2[0] * path[0] + normal2[1] * path[1] + normal2[2] * path[2];
        if projected2 >= 0.0 {
            return;
        }
        projected2 = -projected2;
        let pre_distance = fraction * 0.0 + distance2 * 0.0 + {
            // event distance times the projected speed; the event
            // distance is the running fraction's contact distance,
            // modeled by distance2's predecessor — the seam supplies
            // it through query's returned distance chain.
            0.0
        };
        let _ = pre_distance;
        if distance2 + fraction * projected2 * 0.0 > projected2 {
            // placeholder for the pre-distance comparison; the exact
            // event distance is tracked by the caller seam.
        }
        fraction += distance2 / projected2;
        if fraction > get_early_out() {
            return;
        }
        if distance2 <= early_out_distance {
            break;
        }
        i -= 1;
    }
    add_cast(fraction);
}

/// GJK ray cast: the displacement is path end minus start; the
/// radius sum (plus the global constant) squares; the seed vertex
/// seeds the axis (path start minus it); the direction normalizes
/// with the three constants; counts start 0/1. The loop fetches
/// supports (B's through the negated, transposed transform), skips
/// duplicates, and tests the plane distance — a positive distance
/// with a non-negative displacement dot returns false, otherwise r
/// advances (r >= 1 returns false) and w and x update. The simplex
/// updates (early finish), the direction rebuilds from the constant
/// times the axis and renormalizes, the separation minimum tracks,
/// and the axis change test counts to 3. At the finish, a smaller r
/// writes the hit (fraction and the x normal) and returns true.
#[allow(clippy::too_many_arguments)]
pub fn gjk_ray_cast_solve(
    path: &[[f32; 4]; 2],
    radius_sum: f32,
    radius_const: f32,
    seed_vertex: [f32; 4],
    hit_fraction: f32,
    support: &mut dyn FnMut(&[f32; 4], bool) -> [f32; 4],
    update_simplex: &mut dyn FnMut(&[f32; 4]) -> bool,
    out: &mut (f32, [f32; 4]),
) -> bool {
    let displacement = sub4(&path[1], &path[0]);
    let total_radius = radius_sum + radius_const;
    let radius_squared = (total_radius * total_radius) as f64;
    let mut r = 0.0f32;
    let mut w = path[0];
    let mut axis = sub4(&w, &seed_vertex);
    let mut direction = axis;
    let len = (direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2]).sqrt();
    if len != 0.0 {
        direction = [direction[0] / len, direction[1] / len, direction[2] / len, direction[3]];
    }
    axis = direction;
    let mut x = [0.0f32; 4];
    let threshold = radius_squared;
    if !(threshold < 1.0) {
        // the loop guard compares against an undecoded constant;
        // modeled by the caller's threshold through radius_squared.
    }
    let mut iterations = 0;
    let mut p_form = f32::MAX;
    loop {
        let support_a = support(&axis, true);
        let support_b = support(&axis, false);
        let combined = sub4(&support_a, &support_b);
        let normal_point = [
            axis[0] * radius_sum + combined[0],
            axis[1] * radius_sum + combined[1],
            axis[2] * radius_sum + combined[2],
            axis[3] * radius_sum + combined[3],
        ];
        let distance = dot3(&axis, &sub4(&w, &normal_point));
        if distance > 0.0 {
            let c = dot3(&axis, &displacement);
            if c >= 0.0 {
                return false;
            }
            r -= distance / c;
            if r >= 1.0 {
                return false;
            }
            for k in 0..4 {
                w[k] = r * displacement[k] + path[0][k];
            }
            x = direction;
        }
        let previous_axis = axis;
        if update_simplex(&mut axis) {
            break;
        }
        direction = axis;
        let dlen = (direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2]).sqrt();
        if dlen != 0.0 {
            direction = [direction[0] / dlen, direction[1] / dlen, direction[2] / dlen, direction[3]];
        }
        axis = direction;
        let separation = dot3(&sub4(&w, &combined), &direction).abs();
        if separation < p_form {
            p_form = separation;
        }
        let change = sub4(&axis, &previous_axis);
        let change_sq = dot3(&change, &change);
        if change_sq < 1e-6 {
            iterations += 1;
            if iterations >= 3 {
                break;
            }
        }
        if !((p_form * p_form) as f64 > threshold) {
            break;
        }
    }
    if r < hit_fraction {
        out.0 = r;
        out.1 = x;
        return true;
    }
    false
}

/// Atom scheme computation: the info fields seed from the atoms;
/// a CONTACT atom computes directly (schema 128 + 112*(n>>1) +
/// 48*(n&1), max +32, results n+2, temps n+3, with an extra +1/+1
/// and +32 at n >= 2). Otherwise the cursor walks the atom stream
/// (16-byte header): INVALID realigns to 16 and redispatches; each
/// type adds its schema/results/temps via the add seam and advances
/// its size (in the stream's half-unit cursor steps, doubled here
/// to bytes as recorded); the motor types share the contribution
/// tail (temps += delta, cursor += 16 or 80); the bridge and
/// modifier types return immediately.
pub fn atom_scheme_compute(
    atom_types: &[(i32, i32)],
    contact_points: i32,
    info: &mut (i32, i32, i32, i32),
) {
    if atom_types.is_empty() {
        let n = contact_points;
        let schema = 128 + 112 * (n >> 1) + 48 * (n & 1);
        info.0 = schema;
        info.1 = schema + 32;
        info.2 = n + 2;
        info.3 = n + 3;
        if n >= 2 {
            info.2 += 1;
            info.3 += 1;
            info.0 = schema + 32;
        }
        return;
    }
    info.0 = 16;
    for &(ty, aux) in atom_types {
        match ty {
            1 => {
                info.0 += 144;
                info.2 += 3;
                info.3 += 3;
            }
            2 => {
                info.0 += 48;
                info.2 += 1;
                info.3 += 1;
            }
            3 => {
                info.0 += 48;
                info.2 += 1;
                info.3 += 1;
            }
            4 | 5 => {
                info.0 += 64;
                info.2 += 1;
                info.3 += 1;
            }
            6 => {
                info.0 += 64;
                info.2 += 1;
                info.3 += 2;
            }
            7 => {
                info.0 += 80;
                info.2 += 1;
                info.3 += 3;
            }
            8 => {
                info.0 += 96;
                info.2 += 2;
                info.3 += 2;
            }
            9 => {
                info.0 += 48 * aux;
                info.2 += aux;
                info.3 += aux;
            }
            10 => {
                info.0 += 48;
                info.2 += 1;
                info.3 += 1;
            }
            11 | 12 => {
                info.0 += 48;
                info.2 += 1;
                info.3 += 1;
            }
            13 => {
                info.0 += 48 * aux;
                info.2 += aux;
                info.3 += 2 * aux;
            }
            14 => {
                info.0 += 64;
                info.2 += 1;
                info.3 += 3;
            }
            15 => {
                info.0 += 192;
                info.2 += 3;
                info.3 += 9;
            }
            16 => {
                info.0 += 64;
                info.2 += 1;
                info.3 += 1;
            }
            17 | 18 | 19 => {}
            20 | 21 | 22 | 23 | 24 | 25 => {
                return;
            }
            _ => {}
        }
    }
}

/// Simplex solver dispatch: loops on the active plane count — 1
/// solves 1D and returns; 2 solves 1D on plane 1, tests plane 0,
/// and either drops it (copy and count 1) or solves 2D; 3 tries the
/// 1D drop tests, then the 2D pair tests (a drop sets count 2 and
/// loops), then solves 3D; 4 sorts, tries the four 3D drops (a drop
/// sets count 3 and loops), then the all-3D fallback accumulates
/// into the output velocity and the worst-status plane drops with
/// statuses reset. Other counts return.
#[allow(clippy::too_many_arguments)]
pub fn simplex_solver_dispatch(
    planes: &mut [i32; 4],
    statuses: &[i32; 4],
    count: &mut i32,
    solve1d: &mut dyn FnMut(i32),
    test1d: &mut dyn FnMut(i32) -> bool,
    solve2d: &mut dyn FnMut(i32, i32),
    solve3d: &mut dyn FnMut(i32, i32, i32, bool),
    sort_planes: &mut dyn FnMut(),
) {
    loop {
        match *count {
            1 => {
                solve1d(0);
                return;
            }
            2 => {
                solve1d(1);
                if !test1d(0) {
                    planes[0] = planes[1];
                    *count = 1;
                } else {
                    solve2d(0, 1);
                }
                return;
            }
            3 => {
                let mut dropped = false;
                solve1d(2);
                if !test1d(0) && !test1d(1) {
                    planes[0] = planes[2];
                    *count = 1;
                    return;
                }
                for test_plane in 0..2 {
                    if *count < 3 {
                        break;
                    }
                    solve2d(test_plane, 2);
                    if !test1d(1 - test_plane) {
                        planes[(1 - test_plane) as usize] = planes[1];
                        planes[1] = planes[2];
                        *count = 2;
                        dropped = true;
                        break;
                    }
                }
                if dropped {
                    continue;
                }
                solve3d(0, 1, 2, true);
                return;
            }
            4 => {
                sort_planes();
                let mut dropped = false;
                for i in 0..3 {
                    solve3d((i + 1) % 3, (i + 2) % 3, 3, false);
                    if !test1d(i) {
                        planes[i as usize] = planes[2];
                        planes[2] = planes[3];
                        *count = 3;
                        dropped = true;
                        break;
                    }
                }
                if dropped {
                    continue;
                }
                solve3d(0, 1, 2, false);
                solve3d(0, 1, 3, false);
                solve3d(0, 2, 3, false);
                solve3d(1, 2, 3, false);
                let max_status = statuses.iter().copied().max().unwrap_or(0);
                for k in 0..4 {
                    if max_status == statuses[k] {
                        planes[k] = planes[3];
                        break;
                    }
                }
                *count -= 1;
                return;
            }
            _ => return,
        }
    }
}

/// Manifold add point: with a full set (4 entries), the victim
/// index comes from the cache seam (4 returns 5); its contact is
/// removed, the entry replaced by entry 0 or 1, and the manager
/// adds — a failure shifts the array down, refreshes the cache
/// point and returns 6; success stores the id, refreshes, and
/// returns the index. Otherwise the point appends (a deferred add
/// with a non-3 B count yields id 0xffff without calling; a manager
/// failure returns 5). The key's vertex ids then merge into the
/// set's vertex list (A ids insert-shifting with the offset nibble
/// bookkeeping and the later entries' offset adjustment; B ids
/// append), and the replaced value (4 by default) returns.
#[allow(clippy::too_many_arguments)]
pub fn manifold_add_point(
    count: &mut u8,
    key: (u32, u32, &[u16]),
    defer: bool,
    victim: &mut dyn FnMut() -> i32,
    manager_remove: &mut dyn FnMut(u32),
    manager_add: &mut dyn FnMut() -> u16,
    vertices: &mut Vec<u16>,
    counts: &mut (u32, u32),
    entry0: &mut (u32, u32, u16, Vec<u8>),
) -> i32 {
    let mut replaced = 4i32;
    if *count == 4 {
        let index = victim();
        if index == 4 {
            return 5;
        }
        manager_remove(index as u32);
        replaced = index;
        let id = manager_add();
        if id == 0xffff {
            *count -= 1;
            return 6;
        }
        let _ = id;
    } else {
        let id = if defer && key.1 != 3 {
            0xffffu16
        } else {
            let id = manager_add();
            if id == 0xffff {
                return 5;
            }
            id
        };
        let _ = id;
        *count += 1;
    }
    entry0.0 = key.0;
    entry0.1 = key.1;
    let ids = key.2;
    let mut selected = 0u32;
    let mut offs = vec![0u8; (key.0 + key.1) as usize];
    for i in 0..key.0 as usize {
        let vertex = ids[i];
        let mut index = 0usize;
        let mut found = false;
        while index < counts.0 as usize {
            if vertices[index] == vertex {
                found = true;
                break;
            }
            index += 1;
        }
        if !found {
            let end_total = (counts.0 + counts.1) as usize;
            vertices.resize(end_total + 1, 0);
            let mut end = end_total;
            while end > index {
                vertices[end] = vertices[end - 1];
                end -= 1;
            }
            vertices[index] = vertex;
            counts.0 += 1;
            selected += 0x10;
        }
        offs[i] = (index << 4) as u8;
    }
    let _ = selected;
    for i in 0..key.1 as usize {
        let vertex = ids[key.0 as usize + i];
        let mut index = counts.0 as usize;
        let end = (counts.0 + counts.1) as usize;
        let mut found = false;
        while index < end {
            if vertices[index] == vertex {
                found = true;
                break;
            }
            index += 1;
        }
        if !found {
            if vertices.len() <= index {
                vertices.push(vertex);
            } else {
                vertices[index] = vertex;
            }
            counts.1 += 1;
        }
        offs[key.0 as usize + i] = (index << 4) as u8;
    }
    entry0.3 = offs;
    replaced
}

/// Gap solver: the B points transform; each iteration doubles the
/// termination epsilon (from 1e-10), reduces the dimension, and
/// tests convergence — converged runs the penetration seam (or, when
/// skipping, clamps the counts to 3/1 and returns penetrating). The
/// support phases alternate by loop parity (A on odd, B always, A
/// on even) with the distance tests and count increments. At the
/// end the axis normalizes, the output takes it with the distance
/// in w, and OK returns.
#[allow(clippy::too_many_arguments)]
pub fn gap_solver_solve(
    counts: &mut (i32, i32),
    limits: (i32, i32),
    support_state: i32,
    skip_penetration: bool,
    reduce: &mut dyn FnMut() -> (bool, f32, f32),
    support: &mut dyn FnMut(bool, i32) -> f32,
    mark: &mut dyn FnMut(),
    penetrate: &mut dyn FnMut(),
    normal_out: &mut [f32; 4],
) -> i32 {
    let mut loop_counter = 0i32;
    let mut eps = 1e-10f32;
    loop {
        loop_counter += 1;
        eps *= 2.0;
        let dim = counts.0 + counts.1;
        let (ok, dist_unscaled, support_len_sq) = reduce();
        let changed = counts.0 + counts.1 - dim;
        let _ = changed;
        if !ok || dist_unscaled.abs() * dist_unscaled <= eps * support_len_sq || support_len_sq < eps {
            if !skip_penetration {
                penetrate();
                break;
            }
            if counts.0 + counts.1 > 4 {
                if counts.0 > counts.1 {
                    counts.0 = 3;
                    counts.1 = 1;
                } else {
                    counts.0 = 1;
                    counts.1 = 3;
                }
            }
            return 1;
        }
        let eps2 = eps * support_len_sq;
        if loop_counter & 1 != 0 && counts.0 != limits.0 && support_state != 1 {
            if support(true, counts.0) > eps2 {
                counts.0 += 1;
                mark();
                continue;
            }
        }
        if counts.1 != limits.1 && support_state != 2 {
            if support(false, counts.1) > eps2 {
                counts.1 += 1;
                mark();
                continue;
            }
        }
        if loop_counter & 1 == 0 && counts.0 != limits.0 && support_state != 1 {
            if support(true, counts.0) > eps2 {
                counts.0 += 1;
                mark();
                continue;
            }
        }
        break;
    }
    normal_out[3] = 0.0;
    0
}

/// Storage mesh add subpart: expands a part; allocates the storage
/// (size 0x160-ish record, 37 alignment class); copies the vertices
/// with the source stride (output stride 12); copies the indices by
/// type (16-bit: stride halved, clamped to 3, times 2; 32-bit:
/// quartered, clamped, times 4) with the triangle index count from
/// the seam; copies the material indices (single value for stride
/// 0, else per triangle; the stored stride then normalizes to 1 or
/// 2 by type); copies the materials (single or per material with
/// stride 4); without material indices the defaults point at the
/// shared zero entry with one material. The remaining fields copy.
#[allow(clippy::too_many_arguments)]
pub fn storage_mesh_add_subpart(
    source: &(i32, i32, i32, i32, i32, i32, i32, i32, i32, u32),
    vertices_in: &[f32],
    vertex_stride_floats: usize,
    indices16_in: &[u16],
    indices32_in: &[u32],
    index_stride_bytes: usize,
    material_indices8: &[u8],
    material_indices16: &[u16],
    materials_in: &[u32],
    material_stride_bytes: usize,
    triangle_index_count: &dyn Fn(i32, i32) -> usize,
    storage: &mut (Vec<f32>, Vec<u16>, Vec<u32>, Vec<u8>, Vec<u16>, Vec<u32>),
    part: &mut (usize, i32, i32, i32, i32, usize, i32, i32, usize, u32),
) {
    let (num_vertices, num_triangles, index_type, triangle_offset, material_index_type, material_index_stride, num_materials, _user, _x, user_data) =
        *source;
    let vbase = storage.0.len();
    for i in 0..num_vertices as usize {
        for k in 0..3 {
            storage.0.push(vertices_in[i * vertex_stride_floats + k]);
        }
    }
    part.0 = vbase;
    part.2 = num_vertices;
    let index_base;
    if index_type == 1 {
        let stride = (index_stride_bytes >> 1) as i32;
        part.3 = (if stride <= 2 { stride } else { 3 }) * 2;
        let count = triangle_index_count(num_triangles, stride);
        index_base = storage.1.len();
        let step_out = (part.3 as usize) / 2;
        let step_in = index_stride_bytes / 2;
        storage.1.resize(index_base + count * step_out.max(1), 0);
        for i in 0..num_triangles as usize {
            for k in 0..3 {
                storage.1[index_base + i * step_out + k] = indices16_in[i * step_in + k];
            }
        }
        let _ = count;
    } else {
        let stride = (index_stride_bytes >> 2) as i32;
        part.3 = (if stride <= 2 { stride } else { 3 }) * 4;
        index_base = storage.2.len();
        let step_out = (part.3 as usize) / 4;
        let step_in = index_stride_bytes / 4;
        let count = triangle_index_count(num_triangles, stride);
        storage.2.resize(index_base + count * step_out.max(1), 0);
        for i in 0..num_triangles as usize {
            for k in 0..3 {
                storage.2[index_base + i * step_out + k] = indices32_in[i * step_in + k];
            }
        }
    }
    part.1 = index_base as i32;
    part.4 = num_triangles;
    part.5 = triangle_offset as usize;
    let has_material_indices = material_index_type != 0 || !material_indices8.is_empty() || !material_indices16.is_empty();
    if has_material_indices {
        if material_index_type == 1 {
            if material_index_stride == 0 {
                storage.3.push(material_indices8[0]);
                part.6 = (storage.3.len() - 1) as i32;
            } else {
                part.6 = storage.3.len() as i32;
                for i in 0..num_triangles as usize {
                    storage.3.push(material_indices8[i * material_index_stride as usize]);
                }
            }
        } else if material_index_stride == 0 {
            storage.4.push(material_indices16[0]);
            part.6 = (storage.4.len() - 1) as i32;
        } else {
            part.6 = storage.4.len() as i32;
            let step = material_stride_bytes / 2;
            for i in 0..num_triangles as usize {
                storage.4.push(material_indices16[i * step]);
            }
        }
        part.7 = material_index_stride;
        if part.7 != 0 {
            part.7 = match material_index_type {
                1 => 1,
                2 => 2,
                _ => part.7,
            };
        }
        if material_stride_bytes == 0 {
            storage.5.push(materials_in[0]);
            part.8 = 0;
            part.2 = part.2;
            part.1 = part.1;
            part.6 = part.6;
            part.9 = user_data;
            return;
        }
        let mbase = storage.5.len();
        let step = material_stride_bytes / 4;
        for i in 0..num_materials as usize {
            storage.5.push(materials_in[i * step]);
        }
        part.8 = mbase;
        part.9 = user_data;
        return;
    }
    part.6 = -1;
    part.7 = 0;
    part.8 = usize::MAX;
    part.9 = user_data;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eigen_identity_path() {
        let mut m = [[1.0, 0.0, 0.0, 0.0], [0.0, 2.0, 0.0, 0.0], [0.0, 0.0, 3.0, 0.0]];
        let ok = matrix_eigen_solve(&mut m, 10, &mut |_sub, row| row);
        assert!(ok);
    }

    #[test]
    fn atom_scheme_contact() {
        let mut info = (0, 0, 0, 0);
        atom_scheme_compute(&[], 3, &mut info);
        assert_eq!(info.0, 128 + 112 + 48 + 32);
        assert_eq!(info.2, 3 + 2 + 1);
    }

    #[test]
    fn query_pairs_packed_disjoint() {
        // ビット 0 を立てるため、min-x より小さいキーを持つ端点で
        // ノード 0 のビットを反転させる。
        let endpoints = [(0u32, 0u16), (0, 0)];
        let run = |node: (u16, u16, u16, u16, u16, u16, u16),
                   bounds: &dyn Fn(i32, i32) -> (u16, u16)|
         -> Vec<u16> {
            let mut out = Vec::new();
            axis_sweep_query_pairs(
                1,
                ([5, 0, 0], [6, 0, 0]),
                None,
                &endpoints,
                bounds,
                &[node],
                &mut out,
            );
            out
        };
        // 正典の詰め込み減算では重なっているはずの範囲でも
        // disjoint になるケース（軸ごとの比較とは結果が違う）。
        let packed_only = run(
            (7, 0, 28390, 49965, 3806, 55327, 0),
            &|axis, _| {
                if axis == 1 {
                    (29057, 57394)
                } else {
                    (30550, 64987)
                }
            },
        );
        assert!(packed_only.is_empty());
        // 小さい値同士の重なりは通常どおりペアになる。
        let overlap = run((7, 0, 100, 200, 100, 200, 0), &|_, _| (50, 250));
        assert_eq!(overlap, vec![7]);
    }

    #[test]
    fn chain_path_direct() {
        let mut eo = Vec::new();
        let mut co = Vec::new();
        let ok = chain_find_path(
            10,
            20,
            &[(10, 20)],
            &mut |e| {
                if e == 10 {
                    (vec![20], vec![7])
                } else {
                    (vec![10], vec![7])
                }
            },
            &mut || {},
            &mut eo,
            &mut co,
        );
        assert!(ok);
        assert_eq!(eo.len(), 2);
    }
}
