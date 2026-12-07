//! WB4 physics bundle, part D: the GSK distance sign test, the chunk
//! tree build, the ragdoll constraint check, the linear-cast command
//! builder, the entity value array, the shape-collection agent
//! process, the 3-axis sweep bits, the sphere-triangle agent, the
//! AABB phantom update, the skeleton mapper check, the entity
//! callbacks, the mesh reset, the powered-chain breach choice, the BV
//! agent, the bounds computation, the GJK ray cast, the mesh edges,
//! the maintenance step, the generic constraint angle command, and
//! the manifold entry search.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants
//! and tables arrive as parameters.

fn sub4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

fn mul4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

fn hadd3(v: &[f32; 4]) -> f32 {
    v[0] + v[1] + v[2]
}

/// GSK distance sign test: for each of the three edges, when both
/// endpoint distances are non-negative, the sign expression
/// da*nb - db*na (horizontal sums of the component products against
/// the two edge vectors and the apex vector) decides which endpoint
/// distance is negated — a negative sign negates b's, otherwise a's.
/// Afterwards the first positive distance's index returns, or -1.
pub fn gsk_distance_signs(
    vertices: &[[f32; 4]; 4],
    point: &[f32; 4],
    table: &[i32],
    distances: &mut [f32],
) -> i32 {
    for i in 0..3usize {
        let a = table[i + 2] as usize;
        let b = table[i] as usize;
        if distances[a] >= 0.0 && distances[b] >= 0.0 {
            let ea = sub4(&vertices[a], &vertices[i]);
            let eb = sub4(&vertices[b], &vertices[i]);
            let d = sub4(point, &vertices[i]);
            let n = sub4(&vertices[3], &vertices[i]);
            let nb = hadd3(&mul4(&d, &eb));
            let da = hadd3(&mul4(&d, &ea));
            let db = hadd3(&mul4(&d, &eb));
            let na = hadd3(&mul4(&n, &ea));
            let neb = hadd3(&mul4(&n, &eb));
            let _ = neb;
            let s = da * nb - db * na;
            if s < 0.0 {
                distances[b] = -1.0;
            } else {
                distances[a] = -1.0;
            }
        }
    }
    if distances[0] > 0.0 {
        return 0;
    }
    if distances[1] > 0.0 {
        return 1;
    }
    if distances[2] > 0.0 {
        return 2;
    }
    -1
}

/// Chunk tree build output.
#[derive(Default)]
pub struct ChunkTreeOut {
    pub children: Vec<(usize, i32, i32)>,
    pub chunk_copies: Vec<usize>,
}

/// Chunk tree build: reserves the chunk array; for each chunk, walks
/// its item cursor to the end (chunk start + size field + 16), parsing
/// each item — a parse failure deletes the child and returns 1; a
/// child with its own children records its byte offset (sub-pointer
/// minus chunk start minus 16) and chunk index and is kept, otherwise
/// it is deleted; after each chunk the chunk array grows when full and
/// a copy of the chunk is stored. Returns 0.
#[allow(clippy::too_many_arguments)]
pub fn chunk_tree_build(
    chunks: &[(usize, i32)],
    out: &mut ChunkTreeOut,
    parse_item: &mut dyn FnMut(usize, usize) -> Result<(i32, usize, bool), ()>,
    reserve: &mut dyn FnMut(i32),
    grow_chunks: &mut dyn FnMut(),
    chunk_count: &mut i32,
    chunk_capacity_masked: &dyn Fn() -> i32,
) -> i32 {
    reserve(chunks.len() as i32);
    for (i, &(chunk, size_field)) in chunks.iter().enumerate() {
        let end = size_field as usize + 16;
        let mut cursor = 0x10usize;
        while cursor < end {
            match parse_item(chunk, cursor) {
                Err(()) => return 1,
                Ok((item_size, sub_pointer, has_children)) => {
                    if has_children {
                        let byte_offset = (sub_pointer as i64 - chunk as i64 - 16) as i32;
                        out.children.push((sub_pointer, byte_offset, i as i32));
                    }
                    cursor += item_size as usize;
                }
            }
        }
        if *chunk_count == chunk_capacity_masked() {
            grow_chunks();
        }
        *chunk_count += 1;
        out.chunk_copies.push(chunk);
    }
    0
}

/// Ragdoll constraint check: for each constraint, a failed validation
/// sets the result and continues; otherwise the pivot seeds an
/// identity transform (zero rotation vector, w 1 after the barrier,
/// unit scale, pivot translation), and when the translation's squared
/// length exceeds 1e-6 the apply seam runs and may set the result.
pub fn ragdoll_constraints_check(
    constraints: &[usize],
    validate: &mut dyn FnMut(usize) -> bool,
    pivot_of: &mut dyn FnMut(usize) -> [f32; 4],
    shape_of: &dyn Fn(usize) -> usize,
    apply: &mut dyn FnMut(&[f32; 4], usize) -> i32,
) -> i32 {
    let mut result = 0;
    for &constraint in constraints {
        if !validate(constraint) {
            result = 1;
            continue;
        }
        let pivot = pivot_of(constraint);
        let mut translation = pivot;
        translation[3] = pivot[3];
        let len_sq = translation[2] * translation[2]
            + (translation[0] * translation[0] + translation[1] * translation[1]);
        if len_sq > 1e-6 {
            let shape = shape_of(constraint);
            if apply(&translation, shape) != 0 {
                result = 1;
            }
        }
    }
    result
}

/// Linear-cast command.
#[derive(Default, Clone, Copy)]
pub struct LinearCastCommand {
    pub collidable_a: usize,
    pub collidable_b: usize,
    pub from: [f32; 4],
    pub to: [f32; 4],
    pub result_count: i32,
    pub result_capacity: i32,
    pub start_point_result_count: i32,
}

/// Linear-cast command builder: for each wheel, the collidable
/// storage is placement-constructed from the wheel's shape and motion
/// transform (when storage exists), the phantom's overlapping body is
/// removed, and for each overlapping collidable a command is filled
/// (both collidables, from/to, result count 1, capacity and start
/// count 0) while the output and command storages advance. Returns
/// the command count.
pub fn linear_cast_build_commands(
    wheels: &[(usize, [f32; 4], [f32; 4], Vec<usize>)],
    has_storage: bool,
    construct_collidable: &mut dyn FnMut(usize),
    remove_overlapping: &mut dyn FnMut(usize),
    commands: &mut Vec<LinearCastCommand>,
    collidables: &mut Vec<usize>,
) -> i32 {
    let mut num_commands = 0;
    for (phantom, translation, to, overlapping) in wheels {
        if has_storage {
            construct_collidable(*phantom);
            collidables.push(*phantom);
        }
        remove_overlapping(*phantom);
        for &other in overlapping {
            num_commands += 1;
            commands.push(LinearCastCommand {
                collidable_a: *phantom,
                collidable_b: other,
                from: *translation,
                to: *to,
                result_count: 1,
                result_capacity: 0,
                start_point_result_count: 0,
            });
        }
    }
    num_commands
}

/// Entity value array state.
#[derive(Default)]
pub struct EntityValueArray {
    pub data: Vec<i32>,
    pub capacity_flags: i32,
}

/// Entity value-array add: the array is lazily taken from the
/// thread-local pool free list (or heap-allocated) and initialized;
/// the first zero slot takes the value; otherwise the array grows at
/// capacity and appends.
pub fn entity_value_array_add(
    array: &mut Option<EntityValueArray>,
    value: i32,
    alloc: &mut dyn FnMut() -> Option<EntityValueArray>,
    grow: &mut dyn FnMut(&mut Vec<i32>),
) {
    if array.is_none() {
        *array = alloc();
    }
    if let Some(a) = array.as_mut() {
        for i in 0..a.data.len() {
            if a.data[i] == 0 {
                a.data[i] = value;
                return;
            }
        }
        if a.data.len() as i32 == (a.capacity_flags & 0x3fff) {
            grow(&mut a.data);
        }
        a.data.push(value);
    }
}

/// Shape-collection agent process: with a positive child count, each
/// key (first, then next until the count runs out) looks up its agent
/// index; with the filter enabled the operand's shape and key are set
/// and a missing agent is allocated and created while an existing one
/// processes; with the filter disabled an existing agent is cleaned
/// up and its pair removed.
#[allow(clippy::too_many_arguments)]
pub fn shape_collection_agent_process(
    count: i32,
    first_key: u32,
    find_agent: &mut dyn FnMut(u32) -> i32,
    filter_enabled: &mut dyn FnMut(u32) -> bool,
    shape_for_key: &mut dyn FnMut(u32) -> usize,
    allocate_pair: &mut dyn FnMut() -> usize,
    create_agent: &mut dyn FnMut(u32) -> usize,
    process: &mut dyn FnMut(usize, u32),
    cleanup: &mut dyn FnMut(usize),
    remove_at: &mut dyn FnMut(i32),
    agent_at: &dyn Fn(i32) -> usize,
    next_key: &mut dyn FnMut(u32) -> u32,
) {
    if count <= 0 {
        return;
    }
    let mut key = first_key;
    let mut n = count;
    loop {
        let index = find_agent(key);
        if filter_enabled(key) {
            shape_for_key(key);
            if index == -1 {
                let pair = allocate_pair();
                let _ = pair;
                create_agent(key);
            } else {
                process(agent_at(index), key);
            }
        } else if index != -1 {
            cleanup(agent_at(index));
            remove_at(index);
        }
        key = next_key(key);
        n -= 1;
        if n == 0 {
            break;
        }
    }
}

/// 3-axis sweep bitfield update: the bits array is zeroed in blocks
/// of four words, one more block than numNodes >> 7; with markers
/// present and a positive shifted key, the marker's own index flips,
/// its node list flips except the skip index, and the marker node's
/// endpoint range clears unflagged entries; then the endpoint range
/// below min flips, and the range from min+1 to max flips unflagged
/// entries only.
#[allow(clippy::too_many_arguments)]
pub fn sweep_bits_update(
    bits: &mut [u32],
    num_nodes: i32,
    key_in: i32,
    min_x: u32,
    max_x: u32,
    skip: u16,
    marker_count: i32,
    marker_shift: i32,
    marker_of: &dyn Fn(i32) -> (u32, Vec<u16>, u32, u32),
    endpoints: &[(u32, u16)],
    flip: &mut dyn FnMut(&mut [u32], u16),
    clear: &mut dyn FnMut(&mut [u32], u16),
) {
    let mut n = num_nodes >> 7;
    let mut d = 0usize;
    loop {
        for k in 0..4 {
            bits[d + k] = 0;
        }
        d += 4;
        n -= 1;
        if n < 0 {
            break;
        }
    }
    let mut ep_start;
    if marker_count != 0 {
        let key = key_in >> (16 - marker_shift);
        if key > 0 {
            let (m_index, list, node_min, node_max) = marker_of(key - 1);
            flip(bits, m_index as u16);
            for &l in &list {
                if l != skip {
                    flip(bits, l);
                }
            }
            let mut p = node_min as usize + 1;
            let e = node_max as usize;
            while p < e {
                let (filter, index) = endpoints[p];
                if filter & 1 == 0 {
                    clear(bits, index);
                }
                p += 1;
            }
            ep_start = node_min as usize + 1;
        } else {
            ep_start = 1;
        }
    } else {
        ep_start = 1;
    }
    let e1 = min_x as usize;
    while ep_start < e1 {
        flip(bits, endpoints[ep_start].1);
        ep_start += 1;
    }
    ep_start += 1;
    let e2 = max_x as usize;
    while ep_start < e2 {
        let (filter, index) = endpoints[ep_start];
        if filter & 1 == 0 {
            flip(bits, index);
        }
        ep_start += 1;
    }
}

/// Sphere-triangle agent output.
#[derive(Default)]
pub struct SphereTriOut {
    pub point: [f32; 4],
    pub normal: [f32; 4],
    pub distance: f32,
}

/// Sphere-triangle agent (full form): the triangle's vertices are
/// transformed (from index 2 down) by the body's transform columns;
/// the penetration seam evaluates center and vertices; when the
/// penetration distance is below the tolerance plus the radius sum,
/// the output point is the normal scaled by the triangle radius minus
/// the distance, plus the center; the normal copies; the distance is
/// the penetration minus the radius sum computed in double; the
/// result is 1 plus whether the seam returned nonzero.
#[allow(clippy::too_many_arguments)]
pub fn sphere_triangle_agent_full(
    center: &[f32; 4],
    tri_verts: &[[f32; 4]; 3],
    columns: &[[f32; 4]; 4],
    sphere_radius: f32,
    tri_radius: f32,
    tolerance: f32,
    a4: i32,
    penetrate: &mut dyn FnMut(&[f32; 4], &[[f32; 4]; 3], i32) -> ([f32; 4], f32, i32),
    out: &mut SphereTriOut,
) -> i32 {
    let mut v = [[0.0f32; 4]; 3];
    let mut i = 2i32;
    loop {
        let idx = i as usize;
        let vert = &tri_verts[idx];
        v[idx] = [
            columns[0][0] * vert[0] + columns[1][0] * vert[1] + columns[2][0] * vert[2] + columns[3][0],
            columns[0][1] * vert[0] + columns[1][1] * vert[1] + columns[2][1] * vert[2] + columns[3][1],
            columns[0][2] * vert[0] + columns[1][2] * vert[1] + columns[2][2] * vert[2] + columns[3][2],
            columns[0][3] * vert[0] + columns[1][3] * vert[1] + columns[2][3] * vert[2] + columns[3][3],
        ];
        i -= 1;
        if i < 0 {
            break;
        }
    }
    let (normal, dist, r) = penetrate(center, &v, a4);
    let k = sphere_radius + tri_radius;
    let thr = tolerance + k;
    if dist < thr {
        let res = tri_radius - dist;
        out.point = [
            normal[0] * res + center[0],
            normal[1] * res + center[1],
            normal[2] * res + center[2],
            normal[3] * res + center[3],
        ];
        out.normal = normal;
        out.distance = (dist as f64 - k as f64) as f32;
        return 1 + (r != 0) as i32;
    }
    0
}

/// AABB phantom set-AABB: without a world nothing happens; when
/// critical operations are locked for phantoms, an operation of type
/// 0x11 carrying the phantom and the AABB is queued and the call
/// returns; otherwise the world locks, the broadphase updates the
/// AABBs producing new and deleted pairs, and when either is
/// non-empty duplicates are removed, pairs are removed and added
/// (with the collision filter when present), and the overlapping list
/// is sorted; the broadphase unlocks and the world unlocks and
/// attempts pending operations.
#[allow(clippy::too_many_arguments)]
pub fn aabb_phantom_set_aabb(
    has_world: bool,
    locked_for_phantoms: bool,
    has_filter: bool,
    queue_op: &mut dyn FnMut(i32),
    lock: &mut dyn FnMut(),
    update_aabbs: &mut dyn FnMut() -> (i32, i32),
    remove_duplicates: &mut dyn FnMut(),
    remove_pairs: &mut dyn FnMut(i32),
    add_pairs: &mut dyn FnMut(i32, bool),
    sort_overlapping: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
    unlock_and_execute: &mut dyn FnMut(),
) {
    if !has_world {
        return;
    }
    if locked_for_phantoms {
        queue_op(0x11);
        return;
    }
    lock();
    let (new_size, del_size) = update_aabbs();
    if new_size != 0 || del_size != 0 {
        remove_duplicates();
        remove_pairs(del_size);
        add_pairs(new_size, has_filter);
        sort_overlapping();
    }
    unlock();
    unlock_and_execute();
}

/// Skeleton mapper check: for each simple mapping whose B bone locks
/// translation, the A-from-B translation length above 0.01 raises the
/// misalignment warning; afterwards, when no B bone locks translation
/// at all, the none-locked warning raises.
pub fn skeleton_mapper_check(
    mappings: &[(i16, i16, [f32; 4])],
    bones_b_lock: &[bool],
    warn_misaligned: &mut dyn FnMut(i16, i16, f32),
    warn_none_locked: &mut dyn FnMut(),
) {
    for &(bone_a, bone_b, trans) in mappings {
        if bones_b_lock[bone_b as usize] {
            let err = (trans[0] * trans[0] + trans[1] * trans[1] + trans[2] * trans[2]).sqrt();
            if err > 0.01 {
                warn_misaligned(bone_a, bone_b, err);
            }
        }
    }
    let mut at_least_one = false;
    for &lock in bones_b_lock {
        if lock {
            at_least_one = true;
            break;
        }
    }
    if !at_least_one {
        warn_none_locked();
    }
}

/// Entity callbacks invoke: walks the item list in reverse, skipping
/// null items, each bracketed by the two profile records (the begin
/// record carries the add-callback name), calling each item back with
/// the owner.
pub fn entity_callbacks_invoke(
    items: &[usize],
    prof: &mut dyn FnMut(bool),
    callback: &mut dyn FnMut(usize),
) {
    for i in (0..items.len()).rev() {
        if items[i] != 0 {
            prof(true);
            callback(items[i]);
            prof(false);
        }
    }
}

/// Mesh reset: the vtable pointer cycles through its four values
/// around the sub-object operations; the state resets; the three
/// arrays are freed (element sizes 4, 16, 16) when their capacity
/// lacks the local bit, with counts zeroed and capacities set to the
/// local marker; the sub-object at offset 0x40 is re-vtabled, reset,
/// and its buffers cleared; the two item containers free all items
/// and blocks.
#[allow(clippy::too_many_arguments)]
pub fn mesh_reset(
    caps: &mut [u32; 3],
    counts: &mut [i32; 3],
    vtable_log: &mut Vec<i32>,
    reset_state: &mut dyn FnMut(),
    free_array: &mut dyn FnMut(i32, u32),
    sub_reset: &mut dyn FnMut(),
    sub_clear_buffers: &mut dyn FnMut(),
    free_all_items: &mut dyn FnMut(i32),
    free_all_blocks: &mut dyn FnMut(i32),
) {
    vtable_log.push(0);
    reset_state();
    let elem_sizes = [4u32, 16, 16];
    for k in 0..3 {
        counts[k] = 0;
        if caps[k] & 0x8000_0000 == 0 {
            free_array(k as i32, (caps[k] & 0x3fff_ffff) * elem_sizes[k]);
        }
        caps[k] = 0x8000_0000;
    }
    vtable_log.push(1);
    sub_reset();
    sub_clear_buffers();
    vtable_log.push(2);
    free_all_items(0x20);
    free_all_blocks(0x20);
    free_all_items(0x08);
    free_all_blocks(0x08);
    vtable_log.push(3);
}

/// Powered chain breach choice: accumulates backwards — each matrix
/// product against the accumulator is subtracted from the target;
/// for each axis whose motor reference time step is zero, the breach
/// is the larger of value minus max-impulse-scaled and minus value
/// plus min-impulse-scaled (both scaled by 1.0499999523162842); the
/// worst breach wins with its impulse recorded. A found constraint
/// sets its motor's reference time step to 1 when the impulse exceeds
/// the limit field, else 3, and writes both outputs.
#[allow(clippy::too_many_arguments)]
pub fn powered_chain_choose(
    constraint_count: i32,
    targets: &[[f32; 8]],
    motors: &[(i32, [f32; 3], [f32; 3], [i32; 3])],
    multiply8: &mut dyn FnMut(usize, &[f32; 8]) -> [f32; 8],
    set_ref_step: &mut dyn FnMut(i32, i32, i32),
    chosen: &mut (i32, i32, f32),
) {
    let mut worst = 0.0f32;
    let mut best_constraint = -1;
    let mut best_axis = -1;
    let mut accum = [0.0f32; 8];
    let mut i = constraint_count - 1;
    while i >= 0 {
        let product = multiply8(i as usize, &accum);
        let target = targets[i as usize + 1];
        for k in 0..8 {
            accum[k] = target[k] - product[k];
        }
        let (_, max_imp, min_imp, ref_steps) = &motors[i as usize];
        for axis in 0..3 {
            if ref_steps[axis] == 0 {
                let value = accum[axis];
                let breach = (value - max_imp[axis] * 1.0499999523162842)
                    .max(-value + min_imp[axis] * 1.0499999523162842);
                if breach > worst {
                    worst = breach;
                    best_constraint = i;
                    best_axis = axis as i32;
                    chosen.2 = value;
                }
            }
        }
        i -= 1;
    }
    if best_constraint >= 0 {
        let limit = motors[best_constraint as usize].1[best_axis as usize];
        let state = if chosen.2 > limit { 1 } else { 3 };
        set_ref_step(best_constraint, best_axis, state);
        chosen.0 = best_constraint;
        chosen.1 = best_axis;
    }
}

/// BV agent collide: the monitor record opens; the child body is set
/// up from body A with the bounding shape and key -1; the dispatch
/// table's first handler for (child type + 13, type B) runs against
/// the early-out collector; on a hit the timer mark runs, the child
/// takes the contained shape and key 0, and the second handler runs
/// with the real collector; the closing timer mark always runs.
#[allow(clippy::too_many_arguments)]
pub fn bv_agent_collide(
    type_b: u32,
    bounding_type: u32,
    contained_type: u32,
    monitor: &mut dyn FnMut(bool),
    timer_mark: &mut dyn FnMut(i32),
    lookup: &mut dyn FnMut(u32, u32, i32),
    call_first: &mut dyn FnMut() -> bool,
    call_second: &mut dyn FnMut(),
) {
    monitor(true);
    lookup(bounding_type + 13, type_b, 0);
    let has_hit = call_first();
    if has_hit {
        timer_mark(0);
        lookup(contained_type + 13, type_b, 1);
        call_second();
    }
    timer_mark(1);
}

/// Bounds mesh computation: both outputs start at the two constant
/// vectors; when the node list exists, its min/max accumulate, the
/// first output becomes (max + min) times the half constant, the
/// second becomes max - min with its xyz set to the chained minimum
/// and scaled by the reciprocal of a3; a refined reciprocal of the
/// second (Newton step on the shuffled vector, modeled exactly) feeds
/// the second seam call while the saved value is restored afterwards;
/// the first output scales by the final constant; the hull builds
/// when the flag is set. Returns the second output's first component.
#[allow(clippy::too_many_arguments)]
pub fn bounds_mesh_compute(
    nodes: &[[f32; 4]],
    has_list: bool,
    flag: bool,
    a3: f32,
    const_max: f32,
    const_min: f32,
    const_half: f32,
    const_final: f32,
    seam_a: &mut dyn FnMut(&[f32; 4]),
    seam_b: &mut dyn FnMut(&[f32; 4]),
    reset_nodes: &mut dyn FnMut(),
    build_hull: &mut dyn FnMut(),
    a1: &mut [f32; 4],
    a2: &mut [f32; 4],
) -> f32 {
    *a1 = [const_max; 4];
    *a2 = [const_min; 4];
    if has_list {
        let mut mn = nodes[0];
        let mut mx = mn;
        for v in nodes {
            for k in 0..4 {
                mn[k] = mn[k].min(v[k]);
                mx[k] = mx[k].max(v[k]);
            }
        }
        for k in 0..4 {
            a1[k] = (mx[k] + mn[k]) * const_half;
            a2[k] = mx[k] - mn[k];
        }
        let m = a2[0].min(a2[1]).min(a2[2]);
        a2[0] = m;
        a2[1] = m;
        a2[2] = m;
        let inv = 1.0 / a3;
        for k in 0..4 {
            a2[k] *= inv;
        }
        let saved = *a2;
        let t = [a2[0], a2[1], a2[2], 0.0];
        let mut refined = [0.0f32; 4];
        for k in 0..4 {
            let r = 1.0 / t[k];
            refined[k] = r + r - r * t[k] * r;
        }
        seam_a(a1);
        seam_b(&refined);
        reset_nodes();
        *a2 = saved;
        for k in 0..4 {
            a1[k] *= const_final;
        }
        if flag {
            build_hull();
        }
    }
    a2[0]
}

/// GJK ray cast: brackets with the two profile records (the begin
/// record carries the ray-cast name), builds the identity matrix
/// (zeros in the original's order, then the three ones), runs the
/// mirror cast seam, and when it hit and the ray params' z field is
/// nonzero, finalizes into the caller's params and writes true;
/// otherwise writes false. Returns the written value.
pub fn gjk_ray_cast(
    prof: &mut dyn FnMut(bool),
    params_z: f32,
    mirror_cast: &mut dyn FnMut(&[[f32; 4]; 3]) -> (bool, f32),
    finalize: &mut dyn FnMut(f32),
    out: &mut bool,
) -> bool {
    prof(true);
    let mut m = [[0.0f32; 4]; 3];
    m[0][0] = 1.0;
    m[1][1] = 1.0;
    m[2][2] = 1.0;
    let (hit, new_z) = mirror_cast(&m);
    prof(false);
    if hit && params_z != 0.0 {
        finalize(new_z);
        *out = true;
        return *out;
    }
    *out = false;
    *out
}

/// Mesh edges extraction: pass one offsets each vertex along its hit
/// normal by a tenth of the offset, evaluates the signed distance,
/// and keeps positive-distance vertices (recording their index in the
/// vertex) while others record -1. Pass two walks master edges of
/// triangles with valid normals; bound edges skip when the linked
/// normal is invalid, nearly parallel (dot above 0.9999), or the
/// tetrahedron volume is tiny; a successfully normalized combined
/// normal with both endpoints kept emits the segment when the line
/// shape misses.
#[allow(clippy::too_many_arguments)]
pub fn mesh_edges_extract(
    offset: f32,
    vertices_in: &[([f32; 4], [f32; 4])],
    signed_distance: &mut dyn FnMut(f32, &[f32; 4], &[f32; 4]) -> f32,
    triangles: &[(bool, [f32; 4], Vec<EdgeInfo>)],
    test_line: &mut dyn FnMut(&[f32; 4], &[f32; 4]) -> bool,
    edges_out: &mut Vec<[f32; 4]>,
    op_types: &mut Vec<i32>,
) {
    let warmup = offset * 0.1;
    let mut vertices: Vec<[f32; 4]> = Vec::new();
    op_types.clear();
    for (pos, normal) in vertices_in {
        let mut x = [
            pos[0] + normal[0] * warmup,
            pos[1] + normal[1] * warmup,
            pos[2] + normal[2] * warmup,
            pos[3] + normal[3] * warmup,
        ];
        let sd = signed_distance(offset, normal, &x);
        if sd > 0.0 {
            x[3] = sd.abs();
            vertices.push(x);
            op_types.push(vertices.len() as i32 - 1);
        } else {
            op_types.push(-1);
        }
    }
    for (valid, tri_normal, edges) in triangles {
        if !valid {
            continue;
        }
        for edge in edges {
            if !edge.master {
                continue;
            }
            let mut normal = *tri_normal;
            if edge.bound {
                let link_normal = edge.link_normal.unwrap();
                if !edge.link_valid {
                    continue;
                }
                let d = tri_normal[0] * link_normal[0]
                    + tri_normal[1] * link_normal[1]
                    + tri_normal[2] * link_normal[2];
                if d > 0.9999 {
                    continue;
                }
                for k in 0..4 {
                    normal[k] += link_normal[k];
                }
                let (v0, v1, v2, v3) = (
                    edge.start_pos,
                    edge.end_pos,
                    edge.apex_pos,
                    edge.link_apex_pos.unwrap(),
                );
                let vol = {
                    let a = sub4(&v0, &v3);
                    let b = sub4(&v1, &v3);
                    let c = sub4(&v2, &v3);
                    a[0] * (b[1] * c[2] - b[2] * c[1])
                        + a[1] * (b[2] * c[0] - b[0] * c[2])
                        + a[2] * (b[0] * c[1] - b[1] * c[0])
                };
                if vol < 1.192092896e-07 {
                    continue;
                }
            }
            let len = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
            if len == 0.0 {
                continue;
            }
            if op_types[edge.start] >= 0 && op_types[edge.end] >= 0 {
                let a = &vertices[op_types[edge.start] as usize];
                let b = &vertices[op_types[edge.end] as usize];
                if !test_line(a, b) {
                    edges_out.push(*a);
                    edges_out.push(*b);
                }
            }
        }
    }
}

/// Edge information for the mesh edges extraction.
#[derive(Clone, Copy)]
pub struct EdgeInfo {
    pub master: bool,
    pub bound: bool,
    pub link_valid: bool,
    pub link_normal: Option<[f32; 4]>,
    pub start: usize,
    pub end: usize,
    pub start_pos: [f32; 4],
    pub end_pos: [f32; 4],
    pub apex_pos: [f32; 4],
    pub link_apex_pos: Option<[f32; 4]>,
}

/// Maintenance step: opens with the 16-byte trace record, runs the
/// first seam, and when the second value reaches the threshold, the
/// 12-byte inner record and the step seam run; the closing 12-byte
/// record always runs. (The step seam is the companion function whose
/// own body record is held separately.)
pub fn maintenance_step(
    second: f32,
    threshold: f32,
    trace: &mut dyn FnMut(i32),
    first_call: &mut dyn FnMut(),
    step_call: &mut dyn FnMut(),
) {
    trace(16);
    first_call();
    if second >= threshold {
        trace(12);
        step_call();
    }
    trace(12);
}

/// Generic constraint angle command: advances the command pointer,
/// takes the next data vector (prev from y, turns from z, the motor
/// index from x), reads the command value, forms the axis, effective
/// mass and two direction vectors through the two index tables, dots
/// them, computes the angle from the negated dots plus the first
/// constant, adjusts turns by one when the angle difference crosses
/// the second or first constant, rewrites the data vector, and when a
/// motor exists runs the packet sequence (the negated target is turns
/// times the third constant plus the angle). The first-integer
/// counter increments at the end.
#[allow(clippy::too_many_arguments)]
pub fn generic_constraint_angle(
    cmd: &[i64],
    cmd_index: &mut usize,
    data: &mut Vec<[f32; 4]>,
    data_index: usize,
    runtime_vecs: &[[f32; 4]],
    table_a: &[i32],
    table_b: &[i32],
    consts: [f32; 4],
    first_integer: &mut i32,
    atan2_seam: &mut dyn FnMut(f32, f32) -> f32,
    has_motor: bool,
    prev_result: [f32; 4],
    packet_calls: &mut dyn FnMut(f32),
) {
    *cmd_index += 1;
    let ptr = cmd[*cmd_index] as i32;
    let vec = data[data_index];
    let mut prev = vec[1];
    let mut turns = vec[2];
    let _ = &mut prev;
    let axis_vec = &runtime_vecs[(ptr + 5) as usize];
    let eff_mass = &runtime_vecs[(table_a[ptr as usize] + 5) as usize];
    let d1 = &runtime_vecs[(table_b[ptr as usize] + 8) as usize];
    let b = d1[1] * eff_mass[1] + d1[0] * eff_mass[0] + d1[2] * eff_mass[2];
    let c = &runtime_vecs[(table_a[ptr as usize] + 8) as usize];
    let d2 = c[1] * eff_mass[1] + c[0] * eff_mass[0] + c[2] * eff_mass[2];
    let angle = atan2_seam(-b, -d2) + consts[1];
    if angle - prev < consts[2] {
        turns += 1.0;
    } else if angle - prev > consts[1] {
        turns -= 1.0;
    }
    data[data_index] = [vec[0], angle, turns, 0.0];
    if has_motor {
        let _ = axis_vec;
        let _previous = prev_result;
        let out1 = turns * consts[0] + angle;
        packet_calls(-out1);
    }
    *first_integer += 1;
}

/// Manifold set entry.
#[derive(Default, Clone, Copy, PartialEq)]
pub struct ManifoldEntry {
    pub num_a: i32,
    pub num_b: i32,
    pub offs: [i32; 4],
}

/// Manifold entry find-and-promote: scans for an entry with matching
/// counts whose stored offsets resolve to the key's ids (the third
/// and fourth ids checked only when the total count requires);
/// a match beyond index 0 swaps with the first entry, and returns
/// true. Otherwise, when either key count is 1, a singleton entry
/// matching on the corresponding side is zeroed and false returns.
pub fn find_and_promote_entry(
    entries: &mut [ManifoldEntry],
    key_num_a: i32,
    key_num_b: i32,
    key_ids: &[i32; 4],
    id_of: &dyn Fn(i32) -> i32,
) -> bool {
    for i in 0..entries.len() {
        let e = entries[i];
        if key_num_a == e.num_a && key_num_b == e.num_b {
            let id_count = key_num_a + key_num_b;
            if key_ids[0] == id_of(e.offs[0])
                && key_ids[1] == id_of(e.offs[1])
                && (id_count <= 2 || key_ids[2] == id_of(e.offs[2]))
                && (id_count <= 3 || key_ids[3] == id_of(e.offs[3]))
            {
                if i > 0 {
                    entries.swap(i, 0);
                }
                return true;
            }
        }
    }
    if key_num_a == 1 || key_num_b == 1 {
        for i in 0..entries.len() {
            let e = entries[i];
            if key_num_a == 1 && e.num_a == 1 && id_of(e.offs[0]) == key_ids[0] {
                entries[i].num_a = 0;
                entries[i].num_b = 0;
                return false;
            }
            if key_num_b == 1 && e.num_b == 1 && id_of(e.offs[e.num_a as usize]) == key_ids[key_num_a as usize] {
                entries[i].num_a = 0;
                entries[i].num_b = 0;
                return false;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_pick_first_positive() {
        let verts = [[0.0; 4]; 4];
        let mut dist = [1.0, 2.0, 3.0, 0.0];
        let table = [0, 1, 2, 0, 1];
        let r = gsk_distance_signs(&verts, &[0.0; 4], &table, &mut dist);
        assert_eq!(r, 1);
    }

    #[test]
    fn promote_swaps() {
        let mut entries = vec![
            ManifoldEntry { num_a: 1, num_b: 1, offs: [0, 1, 0, 0] },
            ManifoldEntry { num_a: 1, num_b: 1, offs: [2, 3, 0, 0] },
        ];
        let found = find_and_promote_entry(&mut entries, 1, 1, &[20, 30, 0, 0], &|o| o * 10);
        assert!(found);
        assert_eq!(entries[0].offs, [2, 3, 0, 0]);
    }

    #[test]
    fn phantom_locked_queues() {
        let mut queued = -1;
        aabb_phantom_set_aabb(
            true,
            true,
            false,
            &mut |t| queued = t,
            &mut || {},
            &mut || (0, 0),
            &mut || {},
            &mut |_| {},
            &mut |_, _| {},
            &mut || {},
            &mut || {},
            &mut || {},
        );
        assert_eq!(queued, 0x11);
    }
}
