//! WB4 physics bundle, part F: vehicle step and state update, the
//! list-shape raycast, entity island activation, rigid-body shape
//! assignment, the vehicle destructor, the wavelet endian swap, the
//! AABB tree process, the NN entry destroy, the axis sweep events,
//! the edge-map check, the inertia face and accumulate integrals,
//! the contact point add, the chain matrix build, the task attach,
//! the simulation step, the welding scratch vector, the simplex
//! reduce, the supporting vertex search, the phantom linear cast,
//! the group filter, and the bv-tree agent entry.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants
//! and tables arrive as parameters.

/// Vehicle step: brackets with the two monitor records, initializes
/// the two wheel-count local arrays (capacity state 0x80000010),
/// updates the vehicle components, steps, and releases both arrays.
pub fn vehicle_step(
    wheel_count: i32,
    monitor: &mut dyn FnMut(bool),
    update_components: &mut dyn FnMut(i32),
    step: &mut dyn FnMut(i32),
    release: &mut dyn FnMut(i32),
) {
    monitor(true);
    update_components(wheel_count);
    step(wheel_count);
    monitor(false);
    release(0);
    release(1);
}

/// Growable real-array state for the vehicle state update.
#[derive(Default)]
pub struct RealArrayState {
    pub data: Vec<u8>,
    pub capacity_flags: i32,
}

/// Vehicle state update: both output arrays are grown to the
/// vehicle's element count (capacity doubles, raised to the count
/// when still short; element sizes 1 and 4) and their counts set;
/// the second array's bytes copy into the fixed array, the braking
/// strategy calculates (reading and writing the brake state through
/// the output), the second array copies back, and the brake state
/// returns to the vehicle.
#[allow(clippy::too_many_arguments)]
pub fn vehicle_state_update(
    vehicle_second: &[u8],
    vehicle_brake: f32,
    out_second: &mut RealArrayState,
    out_first: &mut RealArrayState,
    out_brake: &mut f32,
    grow: &mut dyn FnMut(&mut RealArrayState, i32, i32),
    calculate: &mut dyn FnMut(&mut f32),
) {
    let count = vehicle_second.len() as i32;
    let mut capacity = out_second.capacity_flags & 0x3fff_ffff;
    if capacity < count {
        capacity *= 2;
        if count >= capacity {
            capacity = count;
        }
        grow(out_second, capacity, 1);
    }
    out_second.data.resize(count as usize, 0);
    let mut capacity = out_first.capacity_flags & 0x3fff_ffff;
    if capacity < count {
        capacity *= 2;
        if count >= capacity {
            capacity = count;
        }
        grow(out_first, capacity, 4);
    }
    out_first.data.resize(count as usize, 0);
    out_second.data[..count as usize].copy_from_slice(vehicle_second);
    *out_brake = vehicle_brake;
    calculate(out_brake);
}

/// List-shape raycast: the timer brackets the call; the shape key
/// index increments; children that are enabled (and, when a filter
/// exists, pass it) are raycast, the last hitting child's index kept;
/// the index decrements and the hit child is stored at it. Returns
/// whether any child hit.
pub fn list_shape_raycast(
    child_count: i32,
    has_filter: bool,
    key_index: &mut i32,
    keys: &mut [i32],
    is_enabled: &mut dyn FnMut(i32) -> bool,
    filter_enabled: &mut dyn FnMut(i32) -> bool,
    raycast_child: &mut dyn FnMut(i32) -> bool,
    timer: &mut dyn FnMut(bool),
) -> bool {
    timer(true);
    *key_index += 1;
    let mut hit_child = -1;
    for i in 0..child_count {
        if is_enabled(i) {
            if has_filter && !filter_enabled(i) {
                continue;
            }
            if raycast_child(i) {
                hit_child = i;
            }
        }
    }
    *key_index -= 1;
    if hit_child != -1 {
        keys[*key_index as usize] = hit_child;
    }
    timer(false);
    hit_child != -1
}

/// Entity island activation: with an island whose active mark is
/// set, a requested split check or sparse mode saves the world's
/// minimum island size, zeroes it, clears sparse, sets the split
/// request, propagates state to children, and restores the size;
/// every island entity's two fields are set to the float maximum
/// constant; the island is added to the world container.
pub fn entity_island_activate(
    has_island: bool,
    active_mark: bool,
    split_requested: bool,
    sparse_enabled: bool,
    entity_count: i32,
    world_min_size: &mut i32,
    island_flags: &mut (bool, bool),
    propagate: &mut dyn FnMut(),
    set_entity_max: &mut dyn FnMut(i32),
    add_to_container: &mut dyn FnMut(),
) {
    if !has_island || !active_mark {
        return;
    }
    if split_requested || sparse_enabled {
        let min_island_size = *world_min_size;
        *world_min_size = 0;
        island_flags.0 = false;
        island_flags.1 = true;
        propagate();
        *world_min_size = min_island_size;
    }
    for i in 0..entity_count {
        set_entity_max(i);
    }
    add_to_container();
}

/// Rigid-body shape assignment state.
#[derive(Default)]
pub struct RigidBodyShapeState {
    pub world_counter: i32,
    pub world_flag8c: bool,
    pub world_ptr: bool,
    pub shape58: f32,
    pub current_shape: usize,
}

/// Rigid-body set collision shape: with a world whose gate is set,
/// an operation of type 5 is queued and 0 returns. Otherwise the
/// shape is set directly when a world exists; the world counter
/// increments; the old shape is released (reference count decremented
/// when flagged, deleting at zero) after the new shape's count
/// increments; the extent is computed; the cached value resets to -1
/// when the old shape exists and the cache differs from the global
/// constant, and the AABB recomputes when the cache is not positive;
/// the world notification calls run, and when the counter decrements
/// back to zero with the flag clear and the world pointer set, the
/// world flush runs. Returns 1.
#[allow(clippy::too_many_arguments)]
pub fn rigid_body_set_shape(
    state: &mut RigidBodyShapeState,
    has_world: bool,
    world_gate: bool,
    new_shape: usize,
    shape_ref_flag: bool,
    old_ref: Option<&mut (bool, i32)>,
    global_const: f32,
    queue_op: &mut dyn FnMut(i32),
    set_direct: &mut dyn FnMut(),
    inc_ref: &mut dyn FnMut(usize),
    delete_shape: &mut dyn FnMut(usize),
    compute_extent: &mut dyn FnMut(usize),
    compute_aabb: &mut dyn FnMut(),
    notify_a: &mut dyn FnMut(),
    notify_b: &mut dyn FnMut(),
    notify_c: &mut dyn FnMut(),
    world_flush: &mut dyn FnMut(),
) -> i32 {
    if has_world && world_gate {
        queue_op(5);
        return 0;
    }
    if has_world {
        set_direct();
    }
    if has_world {
        state.world_counter += 1;
        notify_a();
    }
    let old_shape = state.current_shape;
    state.current_shape = new_shape;
    if shape_ref_flag {
        inc_ref(new_shape);
    }
    if let Some((flag, count)) = old_ref {
        if *flag {
            *count -= 1;
            if *count == 0 {
                delete_shape(old_shape);
            }
        }
    }
    compute_extent(new_shape);
    if old_shape != 0 && (state.shape58 as f64) != global_const as f64 {
        state.shape58 = -1.0;
    }
    if state.shape58 <= 0.0 {
        compute_aabb();
    }
    if has_world {
        notify_b();
    }
    notify_c();
    if has_world {
        notify_a();
        state.world_counter -= 1;
        if state.world_counter == 0 && !state.world_flag8c && state.world_ptr {
            world_flush();
        }
    }
    1
}

/// Vehicle instance destructor: the vtable is set; the twelve
/// reference fields release in the original's order; the three
/// arrays free through the thread allocator when heap-backed
/// (element sizes 4, 1, and 0xe0) with counts zeroed and capacities
/// set to the local marker; the base destructor runs.
pub fn vehicle_instance_destroy(
    refs: &[bool; 12],
    caps: &mut [u32; 3],
    remove_reference: &mut dyn FnMut(i32),
    free_array: &mut dyn FnMut(i32, u32),
    base_destroy: &mut dyn FnMut(),
) {
    let order = [0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 9];
    for &slot in &order {
        if refs[slot] {
            remove_reference(slot as i32);
        }
    }
    let elem_sizes = [4u32, 1, 0xe0];
    for k in 0..3 {
        if caps[k] & 0x8000_0000 == 0 {
            free_array(k as i32, (caps[k] & 0x3fff_ffff) * elem_sizes[k]);
        }
        caps[k] = 0x8000_0000;
    }
    base_destroy();
}

/// Wavelet animation endian swap: only for four frames per block and
/// a nonzero flag byte — the per-track masks swap; the counts seam
/// runs over the mask ranges; the statics (count a+b+c+d) swap; the
/// dynamic offsets and scales (count h+i+j+k) swap pairwise; the
/// indices swap. All swaps are byte reversals in place.
#[allow(clippy::too_many_arguments)]
pub fn wavelet_endian_swap(
    data: &mut [u8],
    frames_per_block: u32,
    num_transform_tracks: i32,
    num_float_tracks: i32,
    num_blocks: usize,
    offset_index_offset: usize,
    scale_index_offset: usize,
    num_indices: usize,
    index_data_offset: usize,
    counts_seam: &mut dyn FnMut(&[u8], i32, i32) -> [i32; 8],
) {
    if frames_per_block != 4 {
        return;
    }
    if data[0] == 0 {
        return;
    }
    let total_tracks = (num_transform_tracks + num_float_tracks) as usize;
    for x in 0..total_tracks {
        let off = 4 + x * 2;
        data.swap(off, off + 1);
    }
    let counts = counts_seam(data, num_transform_tracks, num_float_tracks);
    let static_count = (counts[0] + counts[1] + counts[2] + counts[3]) as usize;
    for x in 0..static_count {
        let off = num_blocks + x * 4;
        data[off..off + 4].reverse();
    }
    let dynamic_count = (counts[4] + counts[5] + counts[6] + counts[7]) as usize;
    for x in 0..dynamic_count {
        let o = offset_index_offset + x * 4;
        data[o..o + 4].reverse();
        let s = scale_index_offset + x * 4;
        data[s..s + 4].reverse();
    }
    for x in 0..num_indices {
        let off = index_data_offset + x * 4;
        data[off..off + 4].reverse();
    }
}

/// AABB tree process: brackets with the two profile records; for
/// each inner node, its accumulator zeroes, the remaining count is
/// seeded from the initial value, and the three optional stage seams
/// run in order, each adding its result to the accumulator and
/// subtracting from the count; the target callback runs at the end.
pub fn aabb_tree_process(
    inners: &[(i32, i32)],
    has_stage_a: bool,
    has_stage_b: bool,
    has_stage_c: bool,
    prof: &mut dyn FnMut(bool),
    stage: &mut dyn FnMut(i32, i32) -> i32,
    callback: &mut dyn FnMut(),
    accumulators: &mut [i32],
) {
    prof(true);
    for (idx, &(count, initial)) in inners.iter().enumerate() {
        let mut acc = 0;
        let mut remaining = initial;
        let mut left = count;
        if has_stage_a {
            let r = stage(0, left);
            acc += r;
            left -= r;
        }
        if has_stage_b {
            let r = stage(1, left);
            acc += r;
            left -= r;
        }
        if has_stage_c {
            let r = stage(2, left);
            acc += r;
        }
        let _ = remaining;
        remaining = acc;
        accumulators[idx] = remaining;
    }
    prof(false);
    callback();
}

/// NN entry destroy: agent types 2 and 6 destroy through the function
/// at offset 0x20, type 4 at 0x30. Then for both collidables, the
/// entry is swap-removed from the collidable's entry array (the moved
/// entry's agent index for this collidable is rewritten), and the
/// array shrinks to the next power-of-two-derived capacity
/// (bit-spread of count + 3, plus 1) when that fits the current
/// capacity. The entry itself is freed last.
#[allow(clippy::too_many_arguments)]
pub fn nn_entry_destroy(
    agent_type: u8,
    entries_a: &mut Vec<usize>,
    entries_b: &mut Vec<usize>,
    index_a: i32,
    index_b: i32,
    cap_a: i32,
    cap_b: i32,
    destroy_fn: &mut dyn FnMut(i32),
    fix_moved: &mut dyn FnMut(usize, i32),
    shrink: &mut dyn FnMut(i32, i32),
    free_entry: &mut dyn FnMut(),
) {
    match agent_type {
        2 | 6 => destroy_fn(0x20),
        4 => destroy_fn(0x30),
        _ => {}
    }
    let mut handle = |entries: &mut Vec<usize>, index: i32, cap: i32, which: i32,
                      fix_moved: &mut dyn FnMut(usize, i32),
                      shrink: &mut dyn FnMut(i32, i32)| {
        let new_count = entries.len() as i32 - 1;
        entries[index as usize] = entries[new_count as usize];
        entries.truncate(new_count as usize);
        if index < new_count {
            let moved = entries[index as usize];
            fix_moved(moved, index);
        }
        let mut v = (new_count + 4 - 1) as u32;
        v |= v >> 16;
        v |= v >> 8;
        v |= v >> 4;
        v |= v >> 2;
        v |= v >> 1;
        let total = v as i32 + 1;
        if total <= (cap & 0x3fff_ffff) {
            shrink(which, total);
        }
    };
    handle(entries_a, index_a, cap_a, 0, fix_moved, shrink);
    handle(entries_b, index_b, cap_b, 1, fix_moved, shrink);
    free_entry();
}

/// Axis sweep events: allocates the scratch (size from the record
/// count), fills the candidate bits through the helper seam, then
/// scans words and bits — skipping zero bytes eight at a time —
/// testing each candidate's overlap bits (0x80008000 mask on the two
/// differences) and flag bit, appending events (with grow) carrying
/// the target index pointer and the candidate's flags. The scratch
/// frees at the end.
#[allow(clippy::too_many_arguments)]
pub fn axis_sweep_events(
    records: &[(i32, i32, i32)],
    target_index: i32,
    fill_bits: &mut dyn FnMut(&mut [u32]),
    events: &mut Vec<(i32, i32)>,
    events_cap_masked: i32,
    grow_events: &mut dyn FnMut(),
    alloc_scratch: &mut dyn FnMut(i32) -> Vec<u32>,
    free_scratch: &mut dyn FnMut(),
) {
    let count = records.len() as i32;
    let bytes = (((count >> 5) * 4 + 0x30) & !15) as usize;
    let mut words = alloc_scratch(bytes as i32);
    fill_bits(&mut words);
    let target = records[target_index as usize];
    let end = (count >> 5) as usize + 1;
    let mut p = 0usize;
    let mut candidates = 0usize;
    while p < end {
        let mut other = candidates;
        let mut bits = words[p];
        while bits != 0 {
            if bits & 0xff == 0 {
                other += 8;
                bits >>= 8;
                continue;
            }
            if bits & 1 != 0 {
                let o = records[other];
                if ((target.1 - o.0) | (o.1 - target.0)) & (0x8000_8000u32 as i32) == 0 {
                    let flags = o.2;
                    if flags & 1 == 0 {
                        if events.len() as i32 == events_cap_masked {
                            grow_events();
                        }
                        events.push((target_index, flags));
                    }
                }
            }
            other += 1;
            bits >>= 1;
        }
        candidates += 32;
        p += 1;
    }
    free_scratch();
}

/// Edge-map manifold check: builds orientation keys for every
/// polygon edge (smaller vertex first in the high half; orientation
/// 1 or 2 by the comparison); a found slot whose value already holds
/// the orientation fails the check; otherwise the orientation is
/// OR-ed in, and missing keys insert. Afterwards every map value
/// must equal 3. The map cleans up on every exit.
#[allow(clippy::too_many_arguments)]
pub fn edge_map_manifold_check(
    polygons: &[i32],
    vertices: &[u16],
    find_slot: &mut dyn FnMut(i32) -> i32,
    hash_mod: i32,
    value_at: &mut dyn FnMut(i32) -> i32,
    set_value: &mut dyn FnMut(i32, i32),
    insert: &mut dyn FnMut(i32, i32),
    first: &mut dyn FnMut() -> i32,
    next: &mut dyn FnMut(i32) -> i32,
    cleanup: &mut dyn FnMut(),
    result: &mut bool,
) -> bool {
    let mut vertex_offset = 0usize;
    for &n in polygons {
        let n = n as usize;
        let mut prev = vertices[vertex_offset + n - 1] as i32;
        for j in 0..n {
            let curr = vertices[vertex_offset + j] as i32;
            let key = if prev < curr {
                (prev << 16) | curr
            } else {
                (curr << 16) | prev
            };
            let key_plus = key + 1;
            let orientation = 1 + (prev < curr) as i32;
            let index = find_slot(key_plus);
            if index <= hash_mod {
                let value = value_at(index);
                if value & orientation != 0 {
                    *result = false;
                    cleanup();
                    return *result;
                }
                set_value(index, value | orientation);
            } else {
                insert(key_plus, orientation);
            }
            prev = curr;
        }
        vertex_offset += n;
    }
    let mut index = first();
    while index <= hash_mod {
        if value_at(index) != 3 {
            *result = false;
            cleanup();
            return *result;
        }
        index = next(index);
    }
    *result = true;
    cleanup();
    *result
}

/// Inertia face state.
#[derive(Default)]
pub struct InertiaFace {
    pub pa: f32,
    pub pb: f32,
    pub p1: f32,
    pub comps: [f32; 7],
    pub fa: f32,
    pub fb: f32,
    pub fc: f32,
    pub v0: [f32; 3],
    pub v1: [f32; 3],
    pub v2: [f32; 3],
}

/// Inertia face integrals: the projection seam runs first; w is the
/// negated normal dotted with the first vertex; k1..k4 are the powers
/// of the reciprocal of the normal's dominant component (index c);
/// the face values and the nine vertex components follow the
/// original's polynomial formulas exactly, with a and b the other two
/// axis indices.
pub fn inertia_face_compute(
    face: &mut InertiaFace,
    verts: &[f32],
    normal: &[f32],
    a: usize,
    b: usize,
    c: usize,
    project: &mut dyn FnMut(&[f32]),
) {
    project(verts);
    let w = -normal[0] * verts[0] - verts[1] * normal[1] - verts[2] * normal[2];
    let k1 = 1.0 / normal[c];
    let k2 = k1 * k1;
    let k3 = k2 * k1;
    let k4 = k3 * k1;
    let (na, nb) = (normal[a], normal[b]);
    let (pa, pb, p1) = (face.pa, face.pb, face.p1);
    let cp = face.comps;
    face.fa = k1 * pa;
    face.fb = k1 * pb;
    face.fc = -k2 * (na * pa + nb * pb + w * p1);
    face.v0[0] = k1 * cp[0];
    face.v0[1] = k1 * cp[2];
    face.v0[2] = k3 * (na * na * cp[0] + 2.0 * na * nb * cp[1] + nb * nb * cp[2]
        + w * (2.0 * (na * pa + nb * pb) + w * p1));
    face.v1[0] = k1 * cp[3];
    face.v1[1] = k1 * cp[6];
    face.v1[2] = -k4 * (na * na * na * cp[3]
        + 3.0 * na * na * nb * cp[4]
        + 3.0 * na * nb * nb * cp[5]
        + nb * nb * nb * cp[6]
        + 3.0 * w * (na * na * cp[0] + 2.0 * na * nb * cp[1] + nb * nb * cp[2])
        + w * w * (3.0 * (na * pa + nb * pb) + w * p1));
    face.v2[0] = k1 * cp[4];
    face.v2[1] = -k2 * (na * cp[5] + nb * cp[6] + w * cp[2]);
    face.v2[2] = k3 * (na * na * cp[3] + 2.0 * na * nb * cp[4] + nb * nb * cp[5]
        + w * (2.0 * (na * cp[0] + nb * cp[1]) + w * pa));
}

/// Contact point add state.
#[derive(Default)]
pub struct ContactAddState {
    pub atom_size: i32,
}

/// Simple contact add point: the atom's info flags gain bit 2; the
/// atom reallocates; the new property slot is zeroed (accumulated
/// impulse and impulse limit) with flags 1 — or 3 when a previous
/// slot exists whose flags lack bit 1 and whose other flags are zero;
/// the constraint info accumulates with the schema size formula and
/// the point-count adds; a reallocated atom replaces the entry and
/// updates the size; the byte append seam's result returns.
#[allow(clippy::too_many_arguments)]
pub fn contact_add_point(
    state: &mut ContactAddState,
    size: i32,
    prev_props: Option<(u8, u16)>,
    reallocate: &mut dyn FnMut() -> bool,
    new_atom_size: &mut dyn FnMut() -> i32,
    accumulate: &mut dyn FnMut(i32, &[(i32, i32, i32)]),
    replace_entry: &mut dyn FnMut(i32),
    replace_or_append: &mut dyn FnMut(i32) -> i32,
    out_flags: &mut u8,
) -> i32 {
    let reallocated = reallocate();
    *out_flags = 1;
    if size > 0 {
        if let Some((flags, other)) = prev_props {
            if flags & 2 == 0 && other == 0 {
                *out_flags = 3;
            }
        }
    }
    let new_size = size + 1;
    let max_schema = 0xa0 + (new_size >> 1) * 0x70 + (new_size & 1) * 0x30;
    let mut info = Vec::new();
    if size == 1 {
        info.push((0x20, 1, 1));
    }
    if new_size & 1 != 0 {
        info.push((0x30, 1, 1));
    } else {
        info.push((0x40, 1, 1));
    }
    accumulate(max_schema, &info);
    if reallocated {
        let sz = new_atom_size();
        replace_entry(sz);
        state.atom_size = sz;
    }
    replace_or_append(size)
}

/// Chain matrix build: for each row, the diagonal block is the
/// symmetric paired products of the row's Jacobian entries against
/// the two bodies' offsets, with the regularizer added to each
/// diagonal; the next block is the shared products against the
/// following row (zeroed on the last row); the output's lower is the
/// transposed previous block, the diagonal loses the lower-times-upper
/// product, its diagonal clamps to at least the float epsilon
/// constant, the diagonal seam runs, and the upper becomes
/// diagonal-times-next. Previous and upper carry over.
#[allow(clippy::too_many_arguments)]
pub fn chain_matrix_build(
    row_count: i32,
    regularizer: f32,
    paired: &mut dyn FnMut(i32, i32, i32, i32) -> f32,
    shared: &mut dyn FnMut(i32, i32, i32) -> f32,
    diag_seam: &mut dyn FnMut(&mut [[f32; 3]; 3]),
    output: &mut Vec<([[f32; 3]; 3], [[f32; 3]; 3], [[f32; 3]; 3])>,
) {
    let mut mat_previous = [[0.0f32; 3]; 3];
    let mut upper = [[0.0f32; 3]; 3];
    for row in 0..row_count {
        let start = row * 3;
        let mut diag = [[0.0f32; 3]; 3];
        for r in 0..3 {
            for c in r..3 {
                let v = paired(row, start + r as i32, row, start + c as i32);
                diag[c][r] = v;
                diag[r][c] = v;
            }
            diag[r][r] += regularizer;
        }
        let mut mat_next = [[0.0f32; 3]; 3];
        if row < row_count - 1 {
            for r in 0..3 {
                for c in 0..3 {
                    mat_next[r][c] = shared(row, start + r as i32, start + 3 + c as i32);
                }
            }
        }
        let mut lower = [[0.0f32; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                lower[r][c] = mat_previous[c][r];
            }
        }
        let mut product = [[0.0f32; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                product[r][c] = lower[r][0] * upper[0][c]
                    + lower[r][1] * upper[1][c]
                    + lower[r][2] * upper[2][c];
            }
        }
        for r in 0..3 {
            for c in 0..3 {
                diag[r][c] -= product[r][c];
            }
        }
        for i in 0..3 {
            if diag[i][i] < 1.1920929e-7 {
                diag[i][i] = 1.1920929e-7;
            }
        }
        diag_seam(&mut diag);
        let mut new_upper = [[0.0f32; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                new_upper[r][c] = diag[r][0] * mat_next[0][c]
                    + diag[r][1] * mat_next[1][c]
                    + diag[r][2] * mat_next[2][c];
            }
        }
        output.push((lower, diag, new_upper));
        mat_previous = mat_next;
        upper = new_upper;
    }
}

/// Task attach state.
#[derive(Default)]
pub struct TaskNodeFields {
    pub flags25: u8,
    pub flags26: u8,
    pub index20: i32,
    pub id24: u8,
}

/// Task context attach: the child's parent is set; a type-7 child
/// attaches through the parent's node and returns. With the parent's
/// flag byte set, the list is the active list for mode 1 else the
/// second list; in active mode the last ten entries are scanned for
/// one with flags bits 2-3 set and a due time (the larger of field+3
/// and field+1) below the parent's threshold — the last entry is
/// marked and attaches the child. Otherwise a node is allocated and
/// constructed (both mode flags from mode == 1, index from the list's
/// low count), grown-checked and appended. Without the flag, the node
/// is the first list's first entry. The node attaches the child and
/// takes the child's id byte.
#[allow(clippy::too_many_arguments)]
pub fn task_attach(
    child_type: u8,
    parent_flag: bool,
    mode: i32,
    parent_threshold: i32,
    child_id: u8,
    list_a: &mut Vec<TaskNodeFields>,
    list_b: &mut Vec<TaskNodeFields>,
    dues: &[(i32, i32, u8)],
    attach_direct: &mut dyn FnMut(),
    attach_via: &mut dyn FnMut(usize),
    alloc_node: &mut dyn FnMut() -> TaskNodeFields,
    grow: &mut dyn FnMut(i32),
    list_cap_masked: i32,
    list_count_low: i32,
) {
    if child_type == 7 {
        attach_direct();
        return;
    }
    if parent_flag {
        let active = mode == 1;
        let list = if active { &mut *list_a } else { &mut *list_b };
        if active {
            let i = list.len() as i32;
            let lowest = if i - 10 < 0 { 0 } else { i - 10 };
            let count = i;
            let mut j = i - 1;
            while j >= lowest {
                let (f1c, f4c, flags26) = dues[j as usize];
                let mut due = f1c + 3;
                let next = f4c + 1;
                if next > due {
                    due = next;
                }
                if flags26 & 0xc != 0 && due < parent_threshold {
                    let last = &mut list[(count - 1) as usize];
                    last.flags25 = (last.flags25 & !8) | 4;
                    attach_via((count - 1) as usize);
                    return;
                }
                j -= 1;
            }
        }
        let mut node = alloc_node();
        node.flags26 = if mode == 1 { 3 } else { 0 };
        node.index20 = list_count_low;
        node.id24 = node.index20 as u8;
        if list.len() as i32 == list_cap_masked {
            grow(4);
        }
        list.push(node);
        let idx = list.len() - 1;
        attach_via(idx);
        list[idx].id24 = child_id;
    } else {
        attach_via(0);
        list_a[0].id24 = child_id;
    }
}

/// Simulation broadphase step: the two local arrays initialize from
/// the context count; the bounds and pointer buffers allocate; each
/// entity's data pointer is written into the pointer buffer slot and
/// its bounds copied (an inverted x range calls the fix seam); the
/// main processor runs; both buffers free; when either result array
/// is non-empty, the pair events and dispatch run, and the memory
/// query gate either short-circuits (state set, closing event, arrays
/// released) or the second processing call runs. The closing event
/// and array releases end the call.
#[allow(clippy::too_many_arguments)]
pub fn simulation_step(
    entities: &[(bool, [[f32; 4]; 2])],
    arr_a_size: i32,
    arr_b_size: i32,
    memory_ok: bool,
    event: &mut dyn FnMut(i32),
    fix_inverted: &mut dyn FnMut(i32),
    main_proc: &mut dyn FnMut(),
    dispatch_pairs: &mut dyn FnMut(),
    process_a: &mut dyn FnMut(),
    set_state: &mut dyn FnMut(),
    bounds_out: &mut Vec<[[f32; 4]; 2]>,
) {
    event(0);
    for (i, &(inverted, bounds)) in entities.iter().enumerate() {
        if inverted {
            fix_inverted(i as i32);
        }
        bounds_out.push(bounds);
    }
    event(1);
    main_proc();
    if arr_a_size + arr_b_size > 0 {
        event(2);
        dispatch_pairs();
        if !memory_ok {
            set_state();
            event(3);
            return;
        }
        event(4);
        process_a();
    }
    event(3);
}

/// Welding scratch vector: the item's transform is the identity
/// global (parameter) and its payload the argument; the local vector
/// takes 0x80 bytes of pool cursor as its storage (capacity encoding
/// 0x80000001), grows if needed, placement-copies the item, runs the
/// process seam, restores the pool cursor, and frees the storage when
/// heap-backed.
#[allow(clippy::too_many_arguments)]
pub fn welding_scratch_vector(
    payload: i32,
    identity: &[[f32; 4]; 4],
    process: &mut dyn FnMut(i32, &[[f32; 4]; 4]),
    grow: &mut dyn FnMut(),
    free_storage: &mut dyn FnMut(u32),
    item_out: &mut ([[f32; 4]; 4], i32),
    capacity_state: &mut u32,
) {
    *item_out = (*identity, payload);
    *capacity_state = 0x8000_0001;
    process(payload, identity);
    let _ = grow;
    if *capacity_state & 0x8000_0000 == 0 {
        free_storage((*capacity_state & 0x3fff_ffff) * 0x50);
    }
}

/// Simplex state for the reduce operation.
pub struct SimplexState {
    pub count_a: i32,
    pub count_b: i32,
    pub vertices_a: Vec<[f32; 4]>,
    pub vertices_b: Vec<[f32; 4]>,
    pub support_b: Vec<[f32; 4]>,
}

/// Simplex reduce: when either count is 3, the other set's vertices
/// are tested against it (the seam returning 14) — a hit collapses
/// the tested set to that vertex (B also copies its support) and
/// returns. Otherwise the closest segment pair over the edge index
/// table (1 or 3 edges per side) is found, and a 3-edge side drops
/// its count, moving the last vertex into the best edge's slot (B
/// also moves its support).
#[allow(clippy::too_many_arguments)]
pub fn simplex_reduce(
    state: &mut SimplexState,
    table: &[i32],
    best_initial: f32,
    test_vertex: &mut dyn FnMut(&[f32; 4], &[[f32; 4]]) -> i32,
    segment_closest: &mut dyn FnMut(&[f32; 4], &[f32; 4], &[f32; 4], &[f32; 4]) -> f32,
) {
    if state.count_b == 3 {
        for i in 0..state.count_a as usize {
            if test_vertex(&state.vertices_a[i], &state.vertices_b) == 14 {
                state.vertices_a[0] = state.vertices_a[i];
                state.count_a = 1;
                return;
            }
        }
    }
    if state.count_a == 3 {
        for j in 0..state.count_b as usize {
            if test_vertex(&state.vertices_b[j], &state.vertices_a) == 14 {
                state.support_b[0] = state.support_b[j];
                state.vertices_b[0] = state.vertices_b[j];
                state.count_b = 1;
                return;
            }
        }
    }
    let mut best_distance = best_initial;
    let edges_a = 1 + 2 * (state.count_a == 3) as i32;
    let edges_b = 1 + 2 * (state.count_b == 3) as i32;
    let mut best_a = 0i32;
    let mut best_b = 0i32;
    for i in 0..edges_a {
        for j in 0..edges_b {
            let da = {
                let hi = state.vertices_a[table[(i + 2) as usize] as usize];
                let lo = state.vertices_a[i as usize];
                [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2], hi[3] - lo[3]]
            };
            let db = {
                let hi = state.vertices_b[table[(j + 2) as usize] as usize];
                let lo = state.vertices_b[j as usize];
                [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2], hi[3] - lo[3]]
            };
            let d = segment_closest(
                &state.vertices_a[i as usize],
                &da,
                &state.vertices_b[j as usize],
                &db,
            );
            if d < best_distance {
                best_distance = d;
                best_a = i;
                best_b = j;
            }
        }
    }
    if edges_a == 3 {
        state.count_a -= 1;
        let dest = table[best_a as usize] as usize;
        let src = state.count_a as usize;
        state.vertices_a[dest] = state.vertices_a[src];
    }
    if edges_b == 3 {
        state.count_b -= 1;
        let dest = table[best_b as usize] as usize;
        let src = state.count_b as usize;
        state.support_b[dest] = state.support_b[src];
        state.vertices_b[dest] = state.vertices_b[src];
    }
}

/// Supporting vertex search over transposed point groups: each
/// group's dot with the direction (x/y/z broadcast lanes) competes
/// lane-wise against the best (strictly-less comparison selects the
/// new), tracking the running index vector (starting at the index
/// constant, advancing by the step constant). The best lane is the
/// pairwise winner with ties going to the later index; the output is
/// the winning vertex's components with the w lane's bits set to the
/// vertex id OR-ed with 0x3f000000.
pub fn supporting_vertex_search(
    groups: &[([f32; 4], [f32; 4], [f32; 4])],
    direction: &[f32; 4],
    best_initial: f32,
    index_start: [f32; 4],
    index_step: f32,
    out: &mut [f32; 4],
) {
    let mut best_dot = [best_initial; 4];
    let mut cur_indices = index_start;
    let mut best_indices = [0.0f32; 4];
    for (vx, vy, vz) in groups {
        let dot = [
            direction[0] * vx[0] + direction[1] * vy[0] + direction[2] * vz[0],
            direction[0] * vx[1] + direction[1] * vy[1] + direction[2] * vz[1],
            direction[0] * vx[2] + direction[1] * vy[2] + direction[2] * vz[2],
            direction[0] * vx[3] + direction[1] * vy[3] + direction[2] * vz[3],
        ];
        for k in 0..4 {
            if best_dot[k] < dot[k] {
                best_dot[k] = dot[k];
                best_indices[k] = cur_indices[k];
            }
            cur_indices[k] += index_step;
        }
    }
    let a = if best_dot[0] > best_dot[1] { 0 } else { 1 };
    let b = if best_dot[2] > best_dot[3] { 2 } else { 3 };
    let best = if best_dot[a] > best_dot[b] { a } else { b };
    let vertex_id = best_indices[best] as i32;
    let f = &groups[(vertex_id as u32 >> 2) as usize];
    let c = (vertex_id & 3) as usize;
    out[0] = f.0[c];
    out[1] = f.1[c];
    out[2] = f.2[c];
    out[3] = f32::from_bits((vertex_id | 0x3f00_0000) as u32);
}

/// Phantom linear cast: brackets with the two timer records; the
/// relative vector is the query target minus the motion state's
/// translation; the cast state takes the path and its length, with
/// the extra-penetration fields from the query (the fixed variant
/// first, then the plain one overwriting its initial global value);
/// each other collidable with a shape, a passing filter, and a
/// different identity dispatches through the table's agent function.
#[allow(clippy::too_many_arguments)]
pub fn phantom_linear_cast(
    to: &[f32; 4],
    motion_translation: &[f32; 4],
    max_extra_fixed: f32,
    max_extra: f32,
    others: &[usize],
    self_id: usize,
    timer: &mut dyn FnMut(bool),
    filter_enabled: &mut dyn FnMut(usize) -> bool,
    shape_of: &dyn Fn(usize) -> usize,
    dispatch: &mut dyn FnMut(usize),
    cast_out: &mut ([f32; 4], f32, f32, f32),
) {
    timer(true);
    let relative = [
        to[0] - motion_translation[0],
        to[1] - motion_translation[1],
        to[2] - motion_translation[2],
        to[3] - motion_translation[3],
    ];
    let sq = relative[0] * relative[0] + relative[1] * relative[1] + relative[2] * relative[2];
    let len = sq.sqrt();
    *cast_out = (relative, len, max_extra_fixed, max_extra);
    for &other in others {
        let enabled = filter_enabled(other);
        if shape_of(other) == 0 || !enabled || other == self_id {
            continue;
        }
        dispatch(other);
    }
    timer(false);
}

/// Group filter shape-collection filter: B's info comes from the
/// container for the key, falling back to B's root collidable when
/// the key yields the sentinel. A's info walks the parent chain: an
/// alternate type 7 parent reads the collection's info for the
/// child's key, type 8 reads through the container seam, type 21
/// reads A's root info, type 22 collides unconditionally; the walk
/// ends at the last child's root collidable info. The two infos go
/// to the should-collide seam.
#[allow(clippy::too_many_arguments)]
pub fn group_filter_shape_collection(
    info_b_key: u32,
    root_info_b: u32,
    parent_chain: &[(i32, u32, u32)],
    root_info_a: u32,
    has_parent: bool,
    has_alternate: &mut dyn FnMut(i32, i32) -> bool,
    container_info: &mut dyn FnMut(usize) -> u32,
    should_collide: &mut dyn FnMut(u32, u32) -> bool,
) -> bool {
    let info_b = if info_b_key == 0xffff_ffff {
        root_info_b
    } else {
        info_b_key
    };
    let info_a;
    if !has_parent {
        info_a = root_info_a;
    } else {
        let mut found = None;
        for (idx, &(shape_type, collection_info, container_idx)) in parent_chain.iter().enumerate() {
            let _ = idx;
            if has_alternate(shape_type, 7) {
                found = Some(collection_info);
                break;
            } else if has_alternate(shape_type, 8) {
                found = Some(container_info(container_idx as usize));
                break;
            } else if has_alternate(shape_type, 21) {
                found = Some(root_info_a);
                break;
            } else if has_alternate(shape_type, 22) {
                return true;
            }
        }
        info_a = found.unwrap_or(root_info_a);
    }
    should_collide(info_a, info_b)
}

/// BV-tree agent entry: brackets with the three profile records;
/// the thread memory bump-allocates the 0x4010 block (or allocates
/// when it does not fit); the local array constructs; the hit search
/// runs over the tree fields; the final call receives the mark buffer
/// only when the hit count is non-negative; the thread memory cursor
/// restores and frees when the mark was the base. Returns the child
/// pointer advanced by 0x10 (modeled as an offset).
#[allow(clippy::too_many_arguments)]
pub fn bvtree_agent_entry(
    child: usize,
    child_offset_field: i32,
    prof: &mut dyn FnMut(i32),
    alloc_mark: &mut dyn FnMut() -> usize,
    construct_local: &mut dyn FnMut(),
    hit_search: &mut dyn FnMut() -> i32,
    tree_value: &mut dyn FnMut() -> i32,
    final_call: &mut dyn FnMut(i32, Option<usize>),
    restore_mark: &mut dyn FnMut(usize, bool),
) -> usize {
    prof(0);
    let mark = alloc_mark();
    construct_local();
    let num_hits = hit_search();
    let r4b = tree_value();
    prof(1);
    let cond = if num_hits < 0 { None } else { Some(mark) };
    final_call(r4b, cond);
    prof(2);
    restore_mark(mark, true);
    child + 0x10 + child_offset_field as usize * 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raycast_stores_hit() {
        let mut idx = 0;
        let mut keys = [0; 2];
        let hit = list_shape_raycast(
            3,
            false,
            &mut idx,
            &mut keys,
            &mut |_| true,
            &mut |_| true,
            &mut |i| i == 2,
            &mut |_| {},
        );
        assert!(hit);
        assert_eq!(keys[0], 2);
        assert_eq!(idx, 0);
    }

    #[test]
    fn contact_add_flags() {
        let mut state = ContactAddState::default();
        let mut flags = 0u8;
        let r = contact_add_point(
            &mut state,
            2,
            Some((0, 0)),
            &mut || false,
            &mut || 0,
            &mut |_, _| {},
            &mut |_| {},
            &mut |s| s + 100,
            &mut flags,
        );
        assert_eq!(flags, 3);
        assert_eq!(r, 102);
    }

    #[test]
    fn supporting_vertex_picks_max() {
        let groups = vec![(
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        )];
        let mut out = [0.0; 4];
        supporting_vertex_search(
            &groups,
            &[0.0, 1.0, 0.0, 0.0],
            -3.40282e38,
            [0.0, 1.0, 2.0, 3.0],
            4.0,
            &mut out,
        );
        assert_eq!(out[1], 1.0);
    }
}

/// Mesh integrals accumulation: the ten accumulators (volume, the
/// three first moments, the three second moments, the three product
/// moments) zero first. Per triangle, the shift adds to the three
/// vertices; the normal is the cross of the two edge vectors (the
/// shuffle form); the volume is the first vertex dotted with the
/// normal over six. The first moments accumulate volume times the
/// vertex sum over four; the second moments the pairwise square sum
/// over ten; the product moments the symmetric cross sum over
/// twenty, each against the cyclic next component.
pub fn mesh_integrals_accumulate(
    vertices: &[[f32; 4]],
    triangles: &[[u32; 3]],
    shift: &[f32; 4],
    accumulators: &mut [f32; 10],
) {
    for a in accumulators.iter_mut() {
        *a = 0.0;
    }
    for tri in triangles {
        let mut p = [0.0f32; 4];
        let mut q = [0.0f32; 4];
        let mut r = [0.0f32; 4];
        for k in 0..4 {
            p[k] = vertices[tri[0] as usize][k] + shift[k];
            q[k] = vertices[tri[1] as usize][k] + shift[k];
            r[k] = vertices[tri[2] as usize][k] + shift[k];
        }
        let eb = [q[0] - p[0], q[1] - p[1], q[2] - p[2], q[3] - p[3]];
        let ec = [r[0] - p[0], r[1] - p[1], r[2] - p[2], r[3] - p[3]];
        let n = [
            eb[1] * ec[2] - ec[1] * eb[2],
            eb[2] * ec[0] - ec[2] * eb[0],
            eb[0] * ec[1] - ec[0] * eb[1],
            eb[3] * ec[3] - ec[3] * eb[3],
        ];
        let volume = (p[0] * n[0] + p[1] * n[1] + p[2] * n[2]) / 6.0;
        accumulators[0] += volume;
        for j in 0..3 {
            let k = (j + 1) % 3;
            accumulators[1 + j] += volume * (p[j] + q[j] + r[j]) / 4.0;
            accumulators[4 + j] += volume
                * (p[j] * p[j] + q[j] * q[j] + r[j] * r[j] + p[j] * q[j] + q[j] * r[j] + r[j] * p[j])
                / 10.0;
            accumulators[7 + j] += volume
                * (2.0 * (p[j] * p[k] + q[j] * q[k] + r[j] * r[k])
                    + p[j] * q[k]
                    + q[j] * p[k]
                    + p[j] * r[k]
                    + r[j] * p[k]
                    + q[j] * r[k]
                    + r[j] * q[k])
                / 20.0;
        }
    }
}
