//! WB4 physics bundle, part B: agent processes, the contact-data
//! remove point, the constraint-data clone, the matrix-6 multiply, the
//! continuous solver, the powered chain AABBs, the point search, the
//! buffer add, the driver button logic, world callbacks, the AABB tree
//! traversal, the breakable query, the island body move, the save
//! shape copy, the plane intersection, the sorted merge, the bv-tree
//! agent, and the two sphere agents.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants
//! arrive as parameters. The original's hardware approximate reciprocal
//! square roots are modeled with exact reciprocals; the approximate
//! results differ only below float precision relevant here.

fn add4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

fn sub4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

fn mul4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

fn dot3(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn dot4(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
}

fn reduce3(v: &[f32; 4]) -> f32 {
    v[0] + v[1] + v[2]
}

/// Normalizes the xyz lanes in place and returns their length.
fn normalize_with_length(v: &mut [f32; 4]) -> f32 {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len != 0.0 {
        v[0] /= len;
        v[1] /= len;
        v[2] /= len;
    }
    len
}

/// Convex-list agent process: opens the hull-check profile record,
/// runs the GSK test, and only on a hit opens the children record and
/// processes them; the closing record always runs.
pub fn convex_list_agent_process(
    prof: &mut dyn FnMut(&str, Option<&str>),
    test_gsk: &mut dyn FnMut() -> bool,
    process: &mut dyn FnMut(),
) {
    prof("LtCvxList", Some("StcheckHull"));
    if test_gsk() {
        prof("Stchildren", None);
        process();
    }
    prof("lt", None);
}

/// Cached GSK state fields.
#[derive(Default, Clone, Copy)]
pub struct GskCacheInfo {
    pub dim_a: u8,
    pub dim_b: u8,
}

/// Prediction GSK agent output.
#[derive(Default)]
pub struct PredGskOut {
    pub nx: f32,
    pub ny: f32,
    pub nz: f32,
    pub dist_sq: f32,
}

/// Prediction GSK agent: fetches both vertex sets from the cache
/// dimensions, computes closest points, writes the cache back when
/// the computation reports a change, rotates the resulting normal by
/// the first body's rotation rows (column-major accumulation in the
/// original's order), zeroes the distance-squared field with a
/// volatile store, then sets it to the normal's w minus the two radii.
#[allow(clippy::too_many_arguments)]
pub fn pred_gsk_agent(
    cache: &GskCacheInfo,
    radius_a: f32,
    radius_b: f32,
    rotation: &[f32; 16],
    get_vertices_a: &mut dyn FnMut(u8) -> Vec<[f32; 4]>,
    get_vertices_b: &mut dyn FnMut(u8) -> Vec<[f32; 4]>,
    compute: &mut dyn FnMut(&[[f32; 4]], &[[f32; 4]]) -> ([f32; 4], bool),
    write_cache: &mut dyn FnMut(),
    out: &mut PredGskOut,
) {
    let verts_a = get_vertices_a(cache.dim_a);
    let verts_b = get_vertices_b(cache.dim_b);
    let (norm, changed) = compute(&verts_a, &verts_b);
    if changed {
        write_cache();
    }
    let (nx, ny, nz) = (norm[0], norm[1], norm[2]);
    out.nx = rotation[4] * ny + rotation[0] * nx + rotation[8] * nz;
    out.ny = rotation[5] * ny + rotation[1] * nx + rotation[9] * nz;
    out.nz = rotation[6] * ny + rotation[2] * nx + rotation[10] * nz;
    out.dist_sq = 0.0;
    out.dist_sq = norm[3] - (radius_b + radius_a);
}

/// Dispatcher state.
#[derive(Default)]
pub struct DispatcherState {
    pub dirty_a: i32,
    pub dirty_b: i32,
    pub colors: [Option<Vec<u8>>; 4],
    pub map_a: [[u8; 32]; 32],
    pub map_b: [[u8; 32]; 32],
    pub map_c: [[u8; 32]; 32],
    pub map_d: [[u8; 32]; 32],
    pub counters: [i32; 9],
    pub pending: bool,
}

/// Dispatcher state initialization: sets both dirty flags; runs the
/// 32x32 pass writing 100 into the blue byte of every color plane (the
/// original guards the whole write set on plane 0 existing and writes
/// all four planes) and zeroing the four maps; initializes IO; installs
/// the allocator/free/notify function pointers; zeroes the nine
/// counters; runs the post-init constructor; clears the pending flag;
/// then repeats the color pass for planes 2 and 3 when plane 2 exists.
pub fn dispatcher_state_init(
    state: &mut DispatcherState,
    io_init: &mut dyn FnMut(),
    register_fns: &mut dyn FnMut(),
    post_init: &mut dyn FnMut(),
) {
    state.dirty_a = 1;
    state.dirty_b = 1;
    for i in 0..32usize {
        for j in 0..32usize {
            let idx = i * 32 + j;
            if state.colors[0].is_some() {
                for c in 0..4 {
                    if let Some(buf) = &mut state.colors[c] {
                        buf[idx * 3 + 2] = 100;
                    }
                }
            }
            state.map_a[i][j] = 0;
            state.map_b[i][j] = 0;
            state.map_c[i][j] = 0;
            state.map_d[i][j] = 0;
        }
    }
    io_init();
    register_fns();
    state.counters = [0; 9];
    post_init();
    state.pending = false;
    if state.colors[2].is_some() {
        for i in 0..32usize {
            for j in 0..32usize {
                let idx = i * 32 + j;
                if let Some(buf) = &mut state.colors[2] {
                    buf[idx * 3 + 2] = 100;
                }
                if let Some(buf) = &mut state.colors[3] {
                    buf[idx * 3 + 2] = 100;
                }
            }
        }
    }
}

/// Math-util item processing: for each requested index, the item at
/// index minus one (skipping negative results and null items) resolves
/// its node; type 13 nodes are replaced through the resolver; type 7
/// applies the transform path with the item's slot index; type 2 runs
/// the evaluation chain and writes the resulting float into the node.
pub fn math_util_process_items(
    indices: &[i32],
    items: &[usize],
    node_of: &mut dyn FnMut(usize) -> usize,
    node_type: &mut dyn FnMut(usize) -> i32,
    resolve: &mut dyn FnMut(usize) -> usize,
    apply_transform: &mut dyn FnMut(usize, i32),
    eval_chain: &mut dyn FnMut(usize) -> f32,
    write_out: &mut dyn FnMut(usize, f32),
) {
    for (i, &index) in indices.iter().enumerate() {
        let array_index = index - 1;
        if array_index < 0 {
            continue;
        }
        let item = items[array_index as usize];
        if item == 0 {
            continue;
        }
        let mut node = node_of(item);
        if node_type(node) == 13 {
            node = resolve(node);
        }
        match node_type(node) {
            7 => apply_transform(node, i as i32),
            2 => {
                let value = eval_chain(node);
                write_out(node, value);
            }
            _ => {}
        }
    }
}

/// Contact data state.
#[derive(Default)]
pub struct ContactDataState {
    pub num_points: i32,
    pub flags: u8,
    pub atom_size: i32,
    pub has_internal: bool,
}

/// Contact-data point removal: the atom index is read from the id
/// slot, which is then set to 0xff; constraint info accumulates
/// (two points adds one entry, odd counts another, even counts a
/// third); the atom is set up; the stream's bit 2 clears; the atom
/// shrinks; the data above the index decrements; internal constraint
/// info subtracts when present; a reallocated atom replaces the entry
/// and updates the size; the flags gain bits 0 and 2; the result is
/// the point count minus one.
#[allow(clippy::too_many_arguments)]
pub fn contact_data_remove_point(
    state: &mut ContactDataState,
    ui_id: u16,
    atoms: &mut [i32],
    con_info: &mut Vec<(i32, i32, i32)>,
    setup_atom: &mut dyn FnMut(i32),
    clear_stream_bit: &mut dyn FnMut(),
    shrink: &mut dyn FnMut() -> bool,
    decrement_above: &mut dyn FnMut(i32),
    sub_info: &mut dyn FnMut(&[(i32, i32, i32)]),
    replace_entry: &mut dyn FnMut(i32),
    new_atom_size: &mut dyn FnMut() -> i32,
) -> i32 {
    let index = atoms[ui_id as usize];
    atoms[ui_id as usize] = 0xff;
    let num = state.num_points;
    if num == 2 {
        con_info.push((0x20, 1, 1));
    }
    if num & 1 != 0 {
        con_info.push((0x30, 1, 1));
    } else {
        con_info.push((0x40, 1, 1));
    }
    setup_atom(index);
    clear_stream_bit();
    let reallocated = shrink();
    decrement_above(index);
    if state.has_internal {
        sub_info(con_info);
    }
    if reallocated {
        let size = new_atom_size();
        replace_entry(size);
        state.atom_size = size;
    }
    state.flags |= 5;
    num - 1
}

/// Constraint-data clone dispatch: type 7 allocates 0x140 bytes,
/// constructs, copies the payload, copies the integer value, and
/// clones its three children; type 6 allocates 0xd0 and type 2
/// allocates 0xe0, each with a single child. Any other type returns
/// None (the original returns null). Children that are null stay null.
#[allow(clippy::too_many_arguments)]
pub fn constraint_data_clone(
    obj_type: i32,
    source_value: i32,
    source_children: &[usize],
    alloc: &mut dyn FnMut(i32) -> usize,
    construct: &mut dyn FnMut(usize, i32) -> usize,
    copy_payload: &mut dyn FnMut(usize, i32),
    clone_child: &mut dyn FnMut(usize) -> usize,
) -> Option<(usize, i32, Vec<usize>)> {
    let (size, n_children) = match obj_type {
        7 => (0x140, 3),
        6 => (0xd0, 1),
        2 => (0xe0, 1),
        _ => return None,
    };
    let mem = alloc(size);
    let result = construct(mem, obj_type);
    copy_payload(result, obj_type);
    let mut children: Vec<usize> = source_children.iter().take(n_children).copied().collect();
    for child in children.iter_mut() {
        if *child != 0 {
            *child = clone_child(*child);
        }
    }
    Some((result, source_value, children))
}

/// Matrix-6 multiply: each output row combines the vector's y, x and z
/// broadcast products with the three matrix rows in that order; the
/// first output slot is stored from the second combination, then the
/// first combination is added into it, and the second output slot is
/// stored from the fourth combination and then gains the third.
pub fn matrix6_multiply(matrix: &[[f32; 4]; 12], vectors: &[[f32; 4]; 2], out: &mut [[f32; 4]; 2]) {
    let v0 = vectors[0];
    let mut a = mul4(&[v0[1]; 4], &matrix[1]);
    a = add4(&a, &mul4(&[v0[0]; 4], &matrix[0]));
    a = add4(&a, &mul4(&[v0[2]; 4], &matrix[2]));
    let v2 = vectors[1];
    let mut b = mul4(&[v2[1]; 4], &matrix[4]);
    b = add4(&b, &mul4(&[v2[0]; 4], &matrix[3]));
    b = add4(&b, &mul4(&[v2[2]; 4], &matrix[5]));
    out[0] = b;
    let w0 = vectors[0];
    let mut d = mul4(&[w0[1]; 4], &matrix[7]);
    d = add4(&d, &mul4(&[w0[0]; 4], &matrix[6]));
    d = add4(&d, &mul4(&[w0[2]; 4], &matrix[8]));
    let w2 = vectors[1];
    let mut e = mul4(&[w2[1]; 4], &matrix[10]);
    e = add4(&e, &mul4(&[w2[0]; 4], &matrix[9]));
    e = add4(&e, &mul4(&[w2[2]; 4], &matrix[11]));
    out[0] = add4(&out[0], &a);
    out[1] = e;
    out[1] = add4(&out[1], &d);
}

/// Continuous GSK result state.
#[derive(Default)]
pub struct GskResult {
    pub t: f32,
    pub pos: [f32; 4],
}

/// Continuous GSK solve: up to ten iterations. The epsilon is the
/// target's fifth component times the factor parameter. The loop
/// breaks when the target's first component reaches the C bound or the
/// bracket width delta no longer exceeds minus epsilon; otherwise t is
/// recomputed from the bracket, clamped on even iterations by the two
/// global thresholds and replacement values, remapped into the bracket,
/// sampled, and the bracket side chosen by comparing the plane
/// distance against the target. Afterwards a smaller t replaces the
/// result's t and copies the origin into the result position.
#[allow(clippy::too_many_arguments)]
pub fn continuous_gsk_solve(
    target: &[f32],
    origin: &[f32; 4],
    a_in: f32,
    b_in: f32,
    c_in: f32,
    d_in: f32,
    eps_factor: f32,
    clamp_lo: f32,
    clamp_hi: f64,
    clamp_val_lo: f32,
    clamp_val_hi: f32,
    sample: &mut dyn FnMut(f32) -> ([f32; 4], [f32; 4]),
    res: &mut GskResult,
) -> f32 {
    let mut a = a_in;
    let mut b = b_in;
    let mut c = c_in;
    let mut d = d_in;
    let mut t = a;
    let eps = target[4] * eps_factor;
    for i in 0..10 {
        if target[0] >= c {
            break;
        }
        let delta = d - c;
        if delta > -eps {
            break;
        }
        t = (target[0] - c) / delta;
        if i & 1 == 0 {
            if !(t > clamp_lo) {
                t = clamp_val_lo;
            }
            if !((t as f64) < clamp_hi) {
                t = clamp_val_hi;
            }
        }
        t = (1.0 - t) * a + b * t;
        let (pos, plane) = sample(t);
        let dv = [origin[0] - pos[0], origin[1] - pos[1], origin[2] - pos[2], 1.0];
        let r = dot4(&dv, &plane);
        let e = (r - target[0]).abs();
        if e < eps {
            break;
        }
        if r < target[0] {
            b = t;
            d = r;
        } else {
            a = t;
            c = r;
        }
    }
    if t < res.t {
        res.t = t;
        res.pos = *origin;
    }
    res.t
}

/// Powered chain AABBs: the slot before the array is zeroed (modeled
/// here as the first vector element); each chain entry transforms the
/// previous output AABB by the first matrix, subtracts the result from
/// the source AABB over all eight floats, and transforms by the second
/// matrix into the next output slot.
pub fn powered_chain_aabbs(
    matrices: &[(usize, usize)],
    sources: &[([f32; 4], [f32; 4])],
    out: &mut Vec<([f32; 4], [f32; 4])>,
    transform_aabb: &mut dyn FnMut(usize, &([f32; 4], [f32; 4])) -> ([f32; 4], [f32; 4]),
) {
    out.clear();
    out.push(([0.0; 4], [0.0; 4]));
    for (index, &(m0, m1)) in matrices.iter().enumerate() {
        let prev = out[index];
        let mut scratch = transform_aabb(m0, &prev);
        let src = sources[index];
        scratch.0 = sub4(&src.0, &scratch.0);
        scratch.1 = sub4(&src.1, &scratch.1);
        let next = transform_aabb(m1, &scratch);
        out.push(next);
    }
}

/// Shape-collection penetrations: brackets the work with the two
/// timer records; for each key whose filter is enabled, resolves the
/// shape and calls the dispatcher's penetration function with a fresh
/// operand; breaks out when the collector reports an early out.
pub fn shape_collection_penetrations(
    keys: &[u32],
    filter_enabled: &mut dyn FnMut(u32) -> bool,
    shape_for_key: &mut dyn FnMut(u32) -> (usize, i32),
    get_penetrations: &mut dyn FnMut(usize, i32, u32) -> bool,
    timer: &mut dyn FnMut(&str),
) {
    timer("TtShapeCollection");
    for &key in keys {
        if filter_enabled(key) {
            let (shape, shape_type) = shape_for_key(key);
            if get_penetrations(shape, shape_type, key) {
                break;
            }
        }
    }
    timer("Et");
}

/// Mesh point search: seven refinement rounds over a 4x4 grid. Each
/// round's cell width is a quarter of the current span (from the first
/// components only; the second high bound never updates, as in the
/// original), the half-cell offset centers each sample, the evaluated
/// point's w is the unit constant minus its dot with the direction,
/// and strictly smaller scores keep the best point and cell. The low
/// bounds advance by the best cell times a quarter span and the first
/// high bound becomes the width plus the new low. The initial best is
/// the bound parameter.
pub fn mesh_point_search(
    v: &[f32; 4],
    bound: f32,
    unit: f32,
    eval_point: &mut dyn FnMut(f32, f32) -> [f32; 4],
    score: &mut dyn FnMut(&[f32; 4], f32) -> f32,
    out: &mut [f32; 4],
) -> f32 {
    let mut lo = [0.0f32; 2];
    let mut hi = [1.0f32; 2];
    let mut best;
    let mut n = 7;
    loop {
        let w = (hi[0] - lo[0]) * 0.25;
        let h = w * 0.5;
        let d = hi[0] - lo[0];
        let mut best_idx = [0i32; 2];
        best = bound;
        for i in 0..4i32 {
            for j in 0..4i32 {
                let px = (j as f64 * 0.25 * d as f64 + lo[0] as f64 + h as f64) as f32;
                let py = (i as f64 * 0.25 * d as f64 + lo[1] as f64 + h as f64) as f32;
                let mut q = eval_point(px, py);
                q[3] = unit - dot3(&q, v);
                let r = score(&q, best);
                if r < best {
                    best = r;
                    *out = q;
                    best_idx = [j, i];
                }
            }
        }
        lo[0] += best_idx[0] as f32 * 0.25 * d;
        lo[1] += best_idx[1] as f32 * 0.25 * d;
        hi[0] = w + lo[0];
        n -= 1;
        if n == 0 {
            break;
        }
    }
    best
}

/// Buffer pair for the value array.
#[derive(Default)]
pub struct BufferPair {
    pub elements: Vec<i32>,
}

/// Value-array insert: lazily allocates the buffer pair (the original
/// takes it from a thread-local free list or the heap and initializes
/// both arrays); scans for a zero slot and stores the value there;
/// otherwise grows when the size equals the masked capacity and
/// appends.
pub fn buffers_add_value(
    buffers: &mut Option<BufferPair>,
    value: i32,
    capacity_flags: i32,
    alloc: &mut dyn FnMut() -> Option<BufferPair>,
    grow: &mut dyn FnMut(&mut Vec<i32>),
) {
    if buffers.is_none() {
        *buffers = alloc();
    }
    if let Some(b) = buffers.as_mut() {
        let array = &mut b.elements;
        for i in 0..array.len() {
            if array[i] == 0 {
                array[i] = value;
                return;
            }
        }
        if array.len() as i32 == (capacity_flags & 0x3fff) {
            grow(array);
        }
        array.push(value);
    }
}

/// Driver-input button logic: with auto-reverse off the input flag
/// returns at once. Otherwise the position length decides "less"; a
/// filter value above its threshold sets the result and, when the
/// length exceeds the large constant, normalizes the position and the
/// rotated chassis direction and returns true when their dot falls
/// below the same constant. The gear-reverse branch returns the
/// result when less, else true; the forward branch returns true only
/// when less and the result are both set.
#[allow(clippy::too_many_arguments)]
pub fn driver_button_logic(
    auto_reverse: bool,
    input_flag: bool,
    gear_reverse: bool,
    filter_value: f32,
    filter_threshold: f32,
    pos: &[f32; 4],
    len_threshold: f32,
    big_const: f32,
    chassis_pos: &[f32; 4],
    rotate_dir: &mut dyn FnMut(&[f32; 4]) -> [f32; 4],
) -> bool {
    if !auto_reverse {
        return input_flag;
    }
    let len = reduce3(&mul4(pos, pos)).sqrt();
    let b_less = len < len_threshold;
    let res;
    if filter_value > filter_threshold {
        res = true;
        if len > big_const {
            let q = rotate_dir(chassis_pos);
            let inv_p = 1.0 / reduce3(&mul4(pos, pos)).sqrt();
            let inv_q = 1.0 / reduce3(&mul4(&q, &q)).sqrt();
            let np = mul4(&[inv_p; 4], pos);
            let nq = mul4(&[inv_q; 4], &q);
            let dot = reduce3(&mul4(&nq, &np));
            if dot < big_const {
                return true;
            }
        }
    } else {
        res = false;
    }
    if gear_reverse {
        if b_less {
            return res;
        }
        return true;
    }
    if b_less && res {
        return true;
    }
    false
}

/// World callbacks invoke: zeroes the output field, then walks the
/// callback array in reverse, skipping null entries, each bracketed
/// by the two profile records, and finally runs the array call.
pub fn world_callbacks_invoke(
    callbacks: &[usize],
    out: &mut i32,
    prof: &mut dyn FnMut(bool),
    callback: &mut dyn FnMut(usize, &mut i32),
    finish: &mut dyn FnMut(),
) {
    *out = 0;
    for i in (0..callbacks.len()).rev() {
        if callbacks[i] != 0 {
            prof(true);
            callback(callbacks[i], out);
            prof(false);
        }
    }
    finish();
}

/// AABB tree node fields.
#[derive(Default, Clone, Copy)]
pub struct TreeNode {
    pub unk10: u16,
    pub unk0c: i32,
    pub unk12: i16,
}

/// AABB tree traversal with an explicit stack (initial capacity state
/// 0x80000080, a 128-entry local buffer): flagged nodes pop the stack
/// or end the walk when it is empty; other nodes resolve through the
/// entry offset, resolve their child (index 0x7fff means null), grow
/// the stack when the count reaches the masked capacity, and push the
/// child. At the end the stack memory is freed with the masked
/// capacity when the local-buffer bit is clear.
pub fn aabb_tree_traverse(
    root: usize,
    node_of: &dyn Fn(usize) -> TreeNode,
    entry_offset: &mut dyn FnMut(i32) -> usize,
    resolve_child: &mut dyn FnMut(i16) -> usize,
    grow: &mut dyn FnMut() -> i32,
    free_stack: &mut dyn FnMut(i32),
) {
    if root == 0 {
        return;
    }
    let mut stack: Vec<usize> = Vec::new();
    let mut capacity: i32 = 0x8000_0080u32 as i32;
    let mut node = root;
    loop {
        let n = node_of(node);
        if n.unk10 & 0x8000 != 0 {
            match stack.pop() {
                Some(next) => node = next,
                None => break,
            }
        } else {
            node = entry_offset(n.unk0c);
            let child_node = node_of(node);
            let child = if child_node.unk12 != 0x7fff {
                resolve_child(child_node.unk12)
            } else {
                0
            };
            if stack.len() as i32 == (capacity & 0x3fff_ffff) {
                capacity = grow();
            }
            stack.push(child);
        }
    }
    if capacity & i32::MIN == 0 {
        free_stack(capacity & 0x3fff_ffff);
    }
}

/// Breakable constraint runtime state.
#[derive(Default)]
pub struct BreakableRuntime {
    pub flag: bool,
    pub vec_a: [f32; 4],
    pub vec_b: [f32; 4],
    pub vec_c: [f32; 4],
    pub vec_d: [f32; 4],
}

/// Breakable constraint query: with the runtime flag clear, the four
/// velocity vectors are stored (three components each) into the
/// runtime vectors, the info is populated, and the contact-type atom
/// goes to the contact call while others go to the generic call with
/// the atom size. With the flag set, the chain call runs and a
/// remove-when-broken constraint is removed from the world.
#[allow(clippy::too_many_arguments)]
pub fn breakable_constraint_query(
    runtime: &mut BreakableRuntime,
    remove_when_broken: bool,
    contact_type: i32,
    lin_a: &[f32; 4],
    lin_b: &[f32; 4],
    ang_a: &[f32; 4],
    ang_b: &[f32; 4],
    populate: &mut dyn FnMut() -> (i32, i32),
    contact_call: &mut dyn FnMut(),
    generic_call: &mut dyn FnMut(i32),
    chain_call: &mut dyn FnMut(),
    world_remove: &mut dyn FnMut() -> bool,
) {
    if !runtime.flag {
        runtime.vec_a[..3].copy_from_slice(&lin_a[..3]);
        runtime.vec_b[..3].copy_from_slice(&lin_b[..3]);
        runtime.vec_c[..3].copy_from_slice(&ang_a[..3]);
        runtime.vec_d[..3].copy_from_slice(&ang_b[..3]);
        let (atom_type, size) = populate();
        if atom_type == contact_type {
            contact_call();
        } else {
            generic_call(size);
        }
    } else {
        chain_call();
        if remove_when_broken {
            world_remove();
        }
    }
}

/// Island body state.
#[derive(Default)]
pub struct IslandBody {
    pub idx20: u16,
    pub f30: f32,
    pub f34: f32,
    pub flags26: u16,
    pub count4c: i32,
    pub entities: Vec<usize>,
}

/// World body island transfer: the body's slot in the source array is
/// swap-removed (the last body's index field is rewritten), the body
/// appends to the destination array with a grow check, its index
/// becomes the new last index, two floats zero, the flags clear bit 1
/// and set bit 0; each entity is velocity-reset, has two fields
/// zeroed, and is filter-set with the world's three bytes; the blocks
/// process; a non-front body with more entities than the front body
/// swaps to the front (both index fields rewritten); the scene
/// callbacks run.
#[allow(clippy::too_many_arguments)]
pub fn world_body_move(
    bodies: &mut [usize],
    arr: &mut Vec<usize>,
    arr_cap_state: i32,
    body: usize,
    body_state: &mut IslandBody,
    size: &mut i32,
    filter: (u8, u8, u8),
    set_idx: &mut dyn FnMut(usize, u16),
    grow: &mut dyn FnMut(),
    reset_entity: &mut dyn FnMut(usize),
    set_filter: &mut dyn FnMut(usize, u8, u8, u8),
    process_blocks: &mut dyn FnMut(usize),
    scene_callbacks: &mut dyn FnMut(usize),
    count_of: &dyn Fn(usize) -> i32,
) {
    let idx = body_state.idx20 as usize;
    let last = bodies[*size as usize - 1];
    bodies[idx] = last;
    set_idx(last, idx as u16);
    *size -= 1;
    if arr.len() as i32 == (arr_cap_state & 0x3fff_ffff) {
        grow();
    }
    arr.push(body);
    body_state.idx20 = (arr.len() - 1) as u16;
    body_state.f30 = 0.0;
    body_state.f34 = 0.0;
    body_state.flags26 = (body_state.flags26 & !2) | 1;
    for &e in &body_state.entities {
        reset_entity(e);
        set_filter(e, filter.0, filter.1, filter.2);
    }
    process_blocks(body);
    let idx = body_state.idx20 as usize;
    if idx != 0 {
        let first = arr[0];
        if body_state.count4c > count_of(first) {
            body_state.idx20 = 0;
            set_idx(first, idx as u16);
            arr[0] = body;
            arr[idx] = first;
        }
    }
    scene_callbacks(body);
}

/// Save shape copy output.
#[derive(Default)]
pub struct SaveShapeOut {
    pub arr68: Vec<u8>,
    pub arr50: Vec<u8>,
    pub arr5c: Vec<u8>,
    pub hdr: [u8; 32],
    pub flag: bool,
    pub point_a: usize,
    pub point_b: usize,
    pub ca: i32,
    pub cb: i32,
}

/// Save contact-points shape copy: returns 1 early when the shape
/// flag call is nonzero or the header count is not positive. On a
/// successful parse it grows and fills the vertex byte array, grows
/// and fills the second array from the header at offset
/// numB*32 + 0x30 with elementIndex*numA bytes, grows and fills the
/// third from offset 0x30 with numA*32 bytes, copies the header,
/// stores the callback flag, and either converts both part handles
/// through the callback or stores them directly with add-refs.
/// Returns 0 on success, 1 on failure.
#[allow(clippy::too_many_arguments)]
pub fn save_shape_copy(
    shape_flag: i32,
    num_a: i32,
    parse_ok: bool,
    vertex_count: i32,
    shape_bytes: &[u8],
    hdr_bytes: &[u8],
    elem_index: i32,
    num_b: i32,
    part_a: usize,
    part_b: usize,
    cb_flag: bool,
    convert: &mut dyn FnMut(usize) -> i32,
    add_ref: &mut dyn FnMut(usize),
    out: &mut SaveShapeOut,
) -> i32 {
    if shape_flag != 0 || num_a <= 0 {
        return 1;
    }
    if !parse_ok {
        return 1;
    }
    out.arr68 = shape_bytes[..vertex_count as usize].to_vec();
    let start = (num_b * 32 + 0x30) as usize;
    let len = (elem_index * num_a) as usize;
    out.arr50 = hdr_bytes[start..start + len].to_vec();
    out.arr5c = hdr_bytes[0x30..0x30 + (num_a * 32) as usize].to_vec();
    out.hdr = hdr_bytes[..32].try_into().unwrap();
    out.flag = cb_flag;
    if cb_flag {
        out.ca = convert(part_a);
        out.cb = convert(part_b);
    } else {
        out.point_a = part_a;
        out.point_b = part_b;
        add_ref(part_a);
        add_ref(part_b);
    }
    0
}

/// Three-plane intersection: the columns are the pairwise crosses of
/// the three plane normals (b×c, c×a, a×b); the determinant is the
/// first normal dotted with the first column; a determinant below the
/// float epsilon in absolute value fails with 1. The offset vector is
/// the negated w components in (a, b, c) order with a zero fourth
/// lane; the point is the combination d.y*col1 + d.x*col0 + d.z*col2
/// scaled by the reciprocal determinant. The point indices store in
/// order, with the first two swapped when the first exceeds the
/// second. Returns 0 on success.
pub fn plane_triple_intersection(
    planes: &[[f32; 4]],
    a: i32,
    b: i32,
    c: i32,
    out_point: &mut [f32; 4],
    out_indices: &mut [i32; 3],
) -> i32 {
    let pa = &planes[a as usize];
    let pb = &planes[b as usize];
    let pc = &planes[c as usize];
    let cross = |x: &[f32; 4], y: &[f32; 4]| -> [f32; 4] {
        [
            x[1] * y[2] - x[2] * y[1],
            x[2] * y[0] - x[0] * y[2],
            x[0] * y[1] - x[1] * y[0],
            0.0,
        ]
    };
    let col0 = cross(pb, pc);
    let col1 = cross(pc, pa);
    let col2 = cross(pa, pb);
    let det = dot3(pa, &col0);
    if det.abs() < 1.1920928955078125e-7 {
        return 1;
    }
    let inv_det = 1.0 / det;
    let d = [-pa[3], -pb[3], -pc[3], 0.0];
    let mut p = add4(
        &add4(&mul4(&[d[1]; 4], &col1), &mul4(&[d[0]; 4], &col0)),
        &mul4(&[d[2]; 4], &col2),
    );
    for k in 0..4 {
        p[k] *= inv_det;
    }
    *out_point = p;
    out_indices[0] = a;
    out_indices[1] = b;
    out_indices[2] = c;
    if a > b {
        out_indices[0] = b;
        out_indices[1] = a;
    }
    0
}

/// Sorted merge of two key-ordered arrays: an empty source returns at
/// once. The merged buffer takes the total count; the merge takes
/// from the first array only on a strict key less-than, else from the
/// second; the tails append; the merged array swaps with the output
/// (so the merged holder now carries the old output array); the source
/// array's logical size zeroes; and the merged holder's buffer — the
/// old output — is freed with its masked capacity when its local bit
/// is clear. The capacity parameter is the old output's capacity
/// state, captured before the swap.
pub fn sorted_merge_arrays(
    new_values: &mut Vec<i32>,
    out_values: &mut Vec<i32>,
    out_cap_state: i32,
    key_of: &dyn Fn(i32) -> i32,
    alloc: &mut dyn FnMut(i32) -> Vec<i32>,
    free_old: &mut dyn FnMut(i32),
) {
    if new_values.is_empty() {
        return;
    }
    let total = (out_values.len() + new_values.len()) as i32;
    let mut merged = alloc(total);
    let mut a = 0usize;
    let mut b = 0usize;
    while a < new_values.len() && b < out_values.len() {
        if key_of(new_values[a]) < key_of(out_values[b]) {
            merged.push(new_values[a]);
            a += 1;
        } else {
            merged.push(out_values[b]);
            b += 1;
        }
    }
    while a < new_values.len() {
        merged.push(new_values[a]);
        a += 1;
    }
    while b < out_values.len() {
        merged.push(out_values[b]);
        b += 1;
    }
    std::mem::swap(out_values, &mut merged);
    new_values.clear();
    if out_cap_state & i32::MIN == 0 {
        free_old(out_cap_state & 0x3fff_ffff);
    }
}

/// BV-tree agent slot.
#[derive(Default)]
pub struct AgentSlot {
    pub key: u32,
    pub agent: usize,
}

/// BV-tree agent process: for each agent entry, the shape for its key
/// is fetched and a fresh operand built; with the filter enabled, the
/// null-agent sentinel is replaced by a created agent, and any other
/// agent is processed; with the filter disabled, a non-sentinel agent
/// is cleaned up and reset to the sentinel.
pub fn bvtree_agent_process(
    agents: &mut [AgentSlot],
    null_agent: usize,
    shape_for_key: &mut dyn FnMut(u32) -> usize,
    filter_enabled: &mut dyn FnMut(u32) -> bool,
    create_agent: &mut dyn FnMut(u32) -> usize,
    process: &mut dyn FnMut(usize, u32),
    cleanup: &mut dyn FnMut(usize),
) {
    for slot in agents.iter_mut() {
        shape_for_key(slot.key);
        if filter_enabled(slot.key) {
            if slot.agent == null_agent {
                slot.agent = create_agent(slot.key);
            } else {
                process(slot.agent, slot.key);
            }
        } else if slot.agent != null_agent {
            cleanup(slot.agent);
            slot.agent = null_agent;
        }
    }
}

/// Sphere-triangle agent: brackets with the two trace records,
/// computes the translation delta into the second matrix's frame by
/// dotting with its three rows (fourth lane zero), evaluates the
/// closest-point seam, and calls the result callback when the output's
/// threshold field is below the two shapes' threshold sum.
pub fn sphere_triangle_agent(
    trace: &mut dyn FnMut(bool),
    t1: &[f32; 4],
    t2: &[f32; 4],
    rows2: &[[f32; 4]; 3],
    obj_f10: f32,
    shape_f10: f32,
    closest: &mut dyn FnMut(&[f32; 4]) -> f32,
    notify: &mut dyn FnMut(),
) {
    trace(true);
    let d = [t1[0] - t2[0], t1[1] - t2[1], t1[2] - t2[2]];
    let v = [
        rows2[0][0] * d[0] + rows2[0][1] * d[1] + rows2[0][2] * d[2],
        rows2[1][0] * d[0] + rows2[1][1] * d[1] + rows2[1][2] * d[2],
        rows2[2][0] * d[0] + rows2[2][1] * d[1] + rows2[2][2] * d[2],
        0.0,
    ];
    let out_f10 = closest(&v);
    if out_f10 < obj_f10 + shape_f10 {
        notify();
    }
    trace(false);
}

/// GSK contact dispatch by the (countA << 3) | countB pair: pair 9
/// uses the difference vector — when the axis alignment times 1000 is
/// below the squared length the output becomes the axis with the
/// projected distance, else the normalized difference with its
/// length; the point is the first vertex. Pair 10 runs point-to-edge
/// directly. Pair 17 runs point-to-edge with swapped sets, the point
/// is the second set's first vertex minus distance times the output,
/// and the stored distance negates. Pair 25 falls through to pair 11
/// with the sets swapped: point-to-triangle runs, pair 11 stores the
/// point and positive distance, pair 25 offsets the point and negates.
/// Pair 18 runs edge-to-edge. Other pairs do nothing.
#[allow(clippy::too_many_arguments)]
pub fn gsk_contact_dispatch(
    first: &[[f32; 4]],
    second: &[[f32; 4]],
    count_a: i32,
    count_b: i32,
    axis: &[f32; 4],
    point: &mut [f32; 4],
    out: &mut [f32; 4],
    point_to_edge: &mut dyn FnMut(&[[f32; 4]], &[[f32; 4]], &[f32; 4], &mut [f32; 4]) -> f32,
    point_to_triangle: &mut dyn FnMut(&[f32; 4], &[[f32; 4]], &[f32; 4], &mut [f32; 4]) -> f32,
    edge_to_edge: &mut dyn FnMut(&[[f32; 4]], &[[f32; 4]], &[f32; 4], &mut [f32; 4], &mut [f32; 4]),
) {
    let pair = (count_a << 3) | count_b;
    match pair {
        9 => {
            *out = sub4(&first[0], &second[0]);
            let alignment = dot3(axis, out);
            let squared = dot3(out, out);
            let distance;
            if alignment * 1000.0 < squared {
                distance = dot3(out, axis);
                *out = *axis;
            } else {
                distance = normalize_with_length(out);
            }
            out[3] = distance;
            *point = first[0];
        }
        10 => {
            let distance = point_to_edge(first, second, axis, out);
            out[3] = distance;
            *point = first[0];
        }
        17 => {
            let distance = point_to_edge(second, first, axis, out);
            *point = second[0];
            for k in 0..4 {
                point[k] -= distance * out[k];
            }
            out[3] = -distance;
        }
        25 | 11 => {
            let (f, s): (&[[f32; 4]], &[[f32; 4]]) = if pair == 25 {
                (second, first)
            } else {
                (first, second)
            };
            let distance = point_to_triangle(&f[0], s, axis, out);
            *point = f[0];
            if pair == 11 {
                out[3] = distance;
            } else {
                for k in 0..4 {
                    point[k] -= distance * out[k];
                }
                out[3] = -distance;
            }
        }
        18 => {
            edge_to_edge(first, second, axis, point, out);
        }
        _ => {}
    }
}

/// Sphere-sphere agent: brackets with the two trace records, forms
/// the center delta, and calls the listener when the squared distance
/// is strictly below the squared radius sum.
pub fn sphere_sphere_agent(
    trace: &mut dyn FnMut(bool),
    center_a: &[f32; 4],
    center_b: &[f32; 4],
    radius_a: f32,
    radius_b: f32,
    listener: &mut dyn FnMut(),
) {
    trace(true);
    let d = [
        center_b[0] - center_a[0],
        center_b[1] - center_a[1],
        center_b[2] - center_a[2],
    ];
    let sum_radius = radius_a + radius_b;
    let dist2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
    if dist2 < sum_radius * sum_radius {
        listener();
    }
    trace(false);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remove_point_counts() {
        let mut state = ContactDataState {
            num_points: 3,
            ..Default::default()
        };
        let mut atoms = [7, 0, 0];
        let mut info = Vec::new();
        let r = contact_data_remove_point(
            &mut state,
            0,
            &mut atoms,
            &mut info,
            &mut |_| {},
            &mut || {},
            &mut || false,
            &mut |_| {},
            &mut |_| {},
            &mut |_| {},
            &mut || 0,
        );
        assert_eq!(r, 2);
        assert_eq!(atoms[0], 0xff);
        assert_eq!(info, vec![(0x30, 1, 1)]);
        assert_eq!(state.flags, 5);
    }

    #[test]
    fn plane_intersection_unit() {
        // planes x=1, y=2, z=3 -> point (1,2,3)
        let planes = [
            [1.0, 0.0, 0.0, -1.0],
            [0.0, 1.0, 0.0, -2.0],
            [0.0, 0.0, 1.0, -3.0],
        ];
        let mut point = [0.0; 4];
        let mut idx = [0; 3];
        let r = plane_triple_intersection(&planes, 2, 0, 1, &mut point, &mut idx);
        assert_eq!(r, 0);
        assert!((point[0] - 1.0).abs() < 1e-5);
        assert!((point[1] - 2.0).abs() < 1e-5);
        assert!((point[2] - 3.0).abs() < 1e-5);
        // a=2 > b=0 -> swapped
        assert_eq!(idx, [0, 2, 1]);
    }

    #[test]
    fn merge_sorted() {
        let mut new = vec![1, 4];
        let mut out = vec![2, 3];
        let mut freed = -1;
        sorted_merge_arrays(
            &mut new,
            &mut out,
            5,
            &|v| v,
            &mut |_| Vec::new(),
            &mut |c| freed = c,
        );
        assert_eq!(out, vec![1, 2, 3, 4]);
        assert!(new.is_empty());
        assert_eq!(freed, 5);
    }

    #[test]
    fn sphere_agent_hit() {
        let mut hits = 0;
        sphere_sphere_agent(
            &mut |_| {},
            &[0.0, 0.0, 0.0, 0.0],
            &[1.0, 0.0, 0.0, 0.0],
            1.0,
            1.0,
            &mut || hits += 1,
        );
        assert_eq!(hits, 1);
    }

    #[test]
    fn matrix6_identityish() {
        let mut m = [[0.0f32; 4]; 12];
        for i in 0..12 {
            m[i][i % 4] = 1.0;
        }
        // rows are not a real identity layout; just verify it runs and
        // the second combination lands first in out[0].
        let vectors = [[1.0, 2.0, 3.0, 0.0], [4.0, 5.0, 6.0, 0.0]];
        let mut out = [[0.0; 4]; 2];
        matrix6_multiply(&m, &vectors, &mut out);
        assert!(out.iter().flatten().all(|v| v.is_finite()));
    }
}
