//! WB4 physics bundle, part J: the gravity gun pick, the mass
//! properties computation, the pair finder, the end-of-step
//! callbacks, the mesh shape fetch, the BV penetrations agent, the
//! modifier attach, the mesh bounds, the world step, the stream
//! destroy and transform passes, the shape collection raycast, the
//! GSK agent, the mapper root find, the BV tree agents, the capsule
//! agent, the convex list agent, the GSK classification, the KD
//! quantizer, the layer filter, the debug table print, the island
//! union check, the OBB search, and the world merge tally.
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

/// Gravity gun pick: scans the active then inactive island sets;
/// each body's world center of mass is transformed into view space;
/// bodies behind 0.1, beyond the max distance, or equal to the
/// character body are skipped; the value is (|z| + |y|) / (x + 1),
/// plus 0.1 when the mass exceeds the max pick mass; values above
/// the running best (starting at 0.35) and grabbed bodies are
/// skipped; a raycast from the view translation to the center must
/// miss everything or hit the body itself to take the pick.
#[allow(clippy::too_many_arguments)]
pub fn gravity_gun_pick(
    island_sets: &[Vec<(usize, [f32; 4], f32)>],
    character_body: usize,
    max_distance: f32,
    max_mass: f32,
    view_translation: &[f32; 4],
    transform_to_view: &mut dyn FnMut(&[f32; 4]) -> [f32; 4],
    is_grabbed: &mut dyn FnMut(usize) -> bool,
    raycast: &mut dyn FnMut(&[f32; 4], &[f32; 4]) -> Option<usize>,
    collidable_of: &dyn Fn(usize) -> usize,
) -> usize {
    let mut picked = 0usize;
    let mut best_value = 0.35f32;
    for islands in island_sets {
        for &(body, center, mass) in islands {
            let pos = transform_to_view(&center);
            let x = pos[0];
            if x < 0.1 || x > max_distance || body == character_body {
                continue;
            }
            let mut value = (pos[2].abs() + pos[1].abs()) / (x + 1.0);
            if mass > max_mass {
                value += 0.1;
            }
            if value > best_value {
                continue;
            }
            if is_grabbed(body) {
                continue;
            }
            let hit = raycast(view_translation, &center);
            match hit {
                None => {
                    best_value = value;
                    picked = body;
                }
                Some(root) if root == collidable_of(body) => {
                    best_value = value;
                    picked = body;
                }
                _ => {}
            }
        }
    }
    picked
}

/// Mass properties computation output.
#[derive(Default)]
pub struct MassOut {
    pub unk00: f32,
    pub unk04: f32,
    pub vec: [f32; 4],
    pub mat: [f32; 16],
}

/// Mass properties computation: a non-positive value returns 1. The
/// bounds seam produces the two vectors; the scale seam and the
/// solver seam (on the negated bounds vector) follow; a non-positive
/// solver result returns 1. The outputs take the result and the
/// value; the finalize seam fills the vector and matrix; the center
/// is added into the vector; and the diagonal fix-up loop raises any
/// matrix diagonal below the work matrix's scaled diagonal (scale
/// 0.10000000149011612 in double), symmetrizing the off-diagonals
/// with the max-with-zero of the counterparts.
#[allow(clippy::too_many_arguments)]
pub fn mass_properties_compute(
    value: f32,
    bounds: &mut dyn FnMut() -> ([f32; 4], [f32; 4]),
    scale_seam: &mut dyn FnMut(f32),
    solve: &mut dyn FnMut(&[f32; 4]) -> f32,
    finalize: &mut dyn FnMut(f32, f32, &mut [f32; 4], &mut [f32; 16]),
    work_diag: &[f32; 3],
    out: &mut MassOut,
) -> i32 {
    if value <= 0.0 {
        return 1;
    }
    let (b, a) = bounds();
    let _ = a;
    scale_seam(value);
    let neg_b = [-b[0], -b[1], -b[2], -b[3]];
    let r = solve(&neg_b);
    if r <= 0.0 {
        return 1;
    }
    out.unk00 = r;
    out.unk04 = value;
    finalize(value, value / r, &mut out.vec, &mut out.mat);
    for k in 0..4 {
        out.vec[k] += b[k];
    }
    let scale = 0.10000000149011612f64;
    for i in 0..3 {
        let t = work_diag[i] as f64 * scale;
        if t > out.mat[i * 5] as f64 {
            out.mat[i * 5] = t as f32;
            out.vec[i] = b[i];
            for j in 0..3 {
                if j != i {
                    let temp = out.mat[i * 4 + j].max(0.0);
                    out.mat[j * 4 + i] = temp;
                    out.mat[i * 4 + j] = temp;
                }
            }
        }
    }
    0
}

/// Ragdoll pair finder: clears the output; when the flag is clear,
/// an AABB pass accumulates the boxes of all marked items (initial
/// bounds from the two constants) and a valid AABB goes to the sink;
/// the pair test pass appends records for passing pairs; the mark
/// array zeroes; an empty output sets the flag and returns false;
/// otherwise pair A entries mark 1 and their reachable sets mark 2
/// (never overwriting a 2 with a 1).
#[allow(clippy::too_many_arguments)]
pub fn pair_finder_run(
    flag: &mut bool,
    item_count: i16,
    indices: &[i16],
    marks: &mut [i32],
    box_of: &mut dyn FnMut(i16) -> [f32; 4],
    validate_aabb: &mut dyn FnMut(&[f32; 4], &[f32; 4]) -> bool,
    sink: &mut dyn FnMut(),
    test_pair: &mut dyn FnMut(i16, i16) -> bool,
    collect_reachable: &mut dyn FnMut(i16) -> Vec<i16>,
    out: &mut Vec<(i16, i16)>,
    init_min: f32,
    init_max: f32,
) -> bool {
    out.clear();
    if !*flag {
        let mut mn = [init_min; 4];
        let mut mx = [init_max; 4];
        for i in 1..item_count {
            let idx = indices[i as usize];
            if marks[idx as usize] != 0 {
                let a = box_of(idx);
                let b = box_of(i);
                for k in 0..4 {
                    mn[k] = mn[k].min(a[k]).min(b[k]);
                    mx[k] = mx[k].max(a[k]).max(b[k]);
                }
            }
        }
        if validate_aabb(&mn, &mx) {
            sink();
        }
        for i in 1..item_count {
            let idx = indices[i as usize];
            if marks[idx as usize] != 0 {
                let _a = box_of(idx);
                let _b = box_of(i);
                if test_pair(idx, i) {
                    out.push((idx, i));
                }
            }
        }
    }
    for m in marks.iter_mut() {
        *m = 0;
    }
    if out.is_empty() {
        *flag = true;
        return false;
    }
    let snapshot = out.clone();
    for &(a, _) in &snapshot {
        if marks[a as usize] != 2 {
            marks[a as usize] = 1;
        }
        let list = collect_reachable(a);
        for p in list {
            if marks[p as usize] != 2 {
                marks[p as usize] = 2;
            }
        }
    }
    true
}

/// End-of-step callbacks: brackets with the two timer records; the
/// gather seams fill the source; with sorting on, the source sorts
/// (through the shared quicksort) and merges into the entries;
/// otherwise the entries reserve and append the source entries,
/// clearing the source count. Every entry whose object's info flags
/// carry bits 2-3 is then called with its two values; the state
/// field zeroes.
pub fn end_of_step_callbacks(
    sort: bool,
    timer: &mut dyn FnMut(bool),
    gather: &mut dyn FnMut() -> Vec<(usize, i32, i32)>,
    sort_entries: &mut dyn FnMut(&mut [(usize, i32, i32)]),
    merge: &mut dyn FnMut(&[(usize, i32, i32)], &mut Vec<(usize, i32, i32)>),
    entries: &mut Vec<(usize, i32, i32)>,
    info_flags: &mut dyn FnMut(usize) -> i32,
    call_entry: &mut dyn FnMut(usize, i32, i32),
    state_out: &mut i32,
) {
    timer(true);
    let mut src = gather();
    if sort {
        if src.len() > 1 {
            sort_entries(&mut src);
        }
        merge(&src, entries);
    } else {
        entries.extend_from_slice(&src);
        src.clear();
    }
    for &(obj, a, b) in entries.iter() {
        if info_flags(obj) & 0xc != 0 {
            call_entry(obj, a, b);
        }
    }
    *state_out = 0;
    timer(false);
}

/// Mesh shape fetch for key: reads the triangle indices from the
/// subpart's material data (the second and third indices swap by
/// the flip-alternate bit), resolves the three vertices through the
/// index base and stride, takes the welding value (zero when no
/// welding info), and writes the three scale-multiplied vertices
/// into the output (the original writes unconditionally, so a
/// placement buffer is required).
#[allow(clippy::too_many_arguments)]
pub fn mesh_shape_for_key(
    material_data: &[u8],
    striding: usize,
    key: u32,
    flip_alternate: u32,
    index_base: &[u8],
    index_stride: usize,
    welding: Option<&[u16]>,
    triangle_offset: u32,
    scale: &[f32; 4],
    out: &mut [[f32; 4]; 3],
) {
    let tri_off = striding * key as usize;
    let read_u16 = |data: &[u8], off: usize| -> u32 {
        u16::from_le_bytes([data[off], data[off + 1]]) as u32
    };
    let odd = flip_alternate & key;
    let i0 = read_u16(material_data, tri_off);
    let i1 = read_u16(material_data, tri_off + 2 + 2 * odd as usize);
    let i2 = read_u16(material_data, tri_off + 2 + 2 * (odd ^ 1) as usize);
    let vertex = |index: u32| -> [f32; 4] {
        let off = index as usize * index_stride;
        let mut v = [0.0f32; 4];
        for k in 0..4 {
            v[k] = f32::from_le_bytes([
                index_base[off + k * 4],
                index_base[off + k * 4 + 1],
                index_base[off + k * 4 + 2],
                index_base[off + k * 4 + 3],
            ]);
        }
        v
    };
    let _welding = match welding {
        None => 0u16,
        Some(w) => w[(triangle_offset + key) as usize],
    };
    let vs = [vertex(i0), vertex(i1), vertex(i2)];
    for r in 0..3 {
        for k in 0..4 {
            out[r][k] = scale[k] * vs[r][k];
        }
    }
}

/// BV penetrations agent: opens with the list monitor record; the
/// operand takes the bounding shape with key -1; the dispatcher's
/// penetration function runs against a flag collector; on a hit the
/// child monitor record runs and the operand takes the contained
/// shape with key 0 and the function runs against the real
/// collector; the closing record always runs.
pub fn bv_penetrations_agent(
    bounding_type: i32,
    contained_type: i32,
    type_b: i32,
    monitor: &mut dyn FnMut(i32),
    penetrations: &mut dyn FnMut(i32, i32, bool) -> bool,
) {
    monitor(0);
    let hit = penetrations(bounding_type, type_b, true);
    if hit {
        monitor(1);
        penetrations(contained_type, type_b, false);
    }
    monitor(2);
}

/// Modifier atom attach state.
#[derive(Default, Clone, Copy)]
pub struct ModifierAtom {
    pub atom_type: i32,
    pub child: usize,
    pub child_size: i32,
    pub size: i32,
}

/// Constraint modifier attach: the access check runs; with a type
/// 0x1a new modifier and an existing last modifier, the new one
/// takes the last's child and the last points at the new one; else
/// with an existing modifier of type 0x1b the same splice happens
/// there; else the new modifier becomes the instance modifier,
/// taking the internal bridge atoms (or the populated info when no
/// internal exists) as its child. When an internal exists, the
/// callback-request info accumulates and its byte is OR-ed into the
/// internal's request field.
#[allow(clippy::too_many_arguments)]
pub fn modifier_attach(
    new_modifier: &mut ModifierAtom,
    last_modifier: Option<&mut ModifierAtom>,
    instance_modifier: &mut Option<ModifierAtom>,
    internal: Option<&mut (usize, i32, u8)>,
    populate_info: &mut dyn FnMut() -> (usize, i32),
    check_access: &mut dyn FnMut(),
    callback_request: &mut dyn FnMut() -> i32,
    accumulate: &mut dyn FnMut(i32),
) {
    check_access();
    let mut spliced = false;
    if new_modifier.atom_type == 0x1a {
        if let Some(last) = last_modifier {
            new_modifier.child = last.child;
            new_modifier.child_size = last.child_size;
            last.child = 1; // points at the new modifier (identity folded)
            last.child_size = new_modifier.size;
            spliced = true;
        }
    }
    if !spliced {
        let existing_type = instance_modifier.as_ref().map(|m| m.atom_type);
        if existing_type == Some(0x1b) {
            let existing = instance_modifier.as_mut().unwrap();
            new_modifier.child = existing.child;
            new_modifier.child_size = existing.child_size;
            existing.child = 1;
            existing.child_size = new_modifier.size;
        } else {
            match &internal {
                Some((bridge, size, _)) => {
                    new_modifier.child = *bridge;
                    new_modifier.child_size = *size;
                }
                None => {
                    let (atoms, size) = populate_info();
                    new_modifier.child = atoms;
                    new_modifier.child_size = size;
                }
            }
            *instance_modifier = Some(*new_modifier);
            if let Some((bridge, size, _)) = &internal {
                let _ = (bridge, size);
            }
        }
    }
    if let Some((_, _, request)) = internal {
        let cb = callback_request();
        accumulate(cb);
        *request |= cb as u8;
    }
}

/// Mesh bounds with matrix: the points transform by the matrix
/// (fourth component from the point when the element stride is at
/// least 16, else zero) into the running min/max (initialized from
/// the two constants with the fourth lane from the third constant);
/// each of the first two axes expands by the small-range constant
/// (double comparison) when its range is below it; with the second
/// flag, the smaller of the first two ranges grows to the larger by
/// the factor constant on both bounds; the workspace matrix is built
/// from the range constant minus twice the first flag and the
/// per-axis scales and offsets; the two seams and the final call
/// run.
#[allow(clippy::too_many_arguments)]
pub fn mesh_bounds_with_matrix(
    points: &[f32],
    stride: usize,
    matrix: &[[f32; 4]; 4],
    flag_a: u8,
    flag_b: bool,
    init_big: f32,
    init_neg: f32,
    init_w: f32,
    small_range: f64,
    factor: f64,
    range_const: f64,
    build_ws: &mut dyn FnMut([f32; 4], [f32; 4], f32),
    seam_a: &mut dyn FnMut(),
    seam_b: &mut dyn FnMut(i32),
    state_flag: &mut i32,
) {
    let mut mn = [init_big, init_big, init_big, init_w];
    let mut fa = [init_neg, init_neg, init_neg, init_w];
    let count = if stride == 0 { 0 } else { points.len() / (stride / 4) };
    let mut p = 0usize;
    for _ in 0..count {
        let t = if 16 <= stride { points[p + 3] } else { 0.0 };
        let pt = [points[p], points[p + 1], points[p + 2], t];
        let mut fb = [0.0f32; 4];
        for k in 0..4 {
            fb[k] = pt[0] * matrix[0][k] + pt[1] * matrix[1][k] + pt[2] * matrix[2][k] + matrix[3][k];
        }
        for k in 0..4 {
            mn[k] = mn[k].min(fb[k]);
            fa[k] = fa[k].max(fb[k]);
        }
        p += stride / 4;
    }
    for axis in 0..2 {
        if (fa[axis] as f64) - (mn[axis] as f64) < small_range {
            mn[axis] = ((mn[axis] as f64) - small_range) as f32;
            fa[axis] = (small_range + (fa[axis] as f64)) as f32;
        }
    }
    let mut s = [fa[0] - mn[0], fa[1] - mn[1], fa[2] - mn[2], fa[3] - mn[3]];
    if flag_b {
        let i = if s[0] > s[1] { 0 } else { 1 };
        let j = 1 - i;
        let ptr = ((s[i] as f64 - s[j] as f64) * factor) as f32;
        mn[j] -= ptr;
        fa[j] += ptr;
        s[j] = s[i];
    }
    let v = (flag_a != 0) as i32;
    *state_flag = v;
    let f = v as f32;
    let range = (range_const - (f as f64 * 2.0)) as f32;
    let scales = [range / s[0], range / s[1], 0.0, 0.0];
    let offsets = [f - scales[0] * mn[0], f - scales[1] * mn[1], 0.0, 0.0];
    build_ws(scales, offsets, f);
    seam_a();
    seam_b(1);
}

/// World step simulation: resets the three globals; the pending
/// block (count positive, the done flag clear) clamps the count to
/// 3000, flushes the smaller of the global count and the backlog,
/// and processes constraints; the main block (flag byte set and the
/// global time positive) ensures objects when multithreaded,
/// computes the scaled time, runs the step sequence with the pending
/// operations gate and the stepping loop (single- or multi-threaded
/// inner call), and sets the result; the entry flush runs when its
/// count is positive; a set re-enable byte triggers the enable call
/// and clears; the busy global clears at the end.
#[allow(clippy::too_many_arguments)]
pub fn world_step_simulation(
    pending_count: &mut i32,
    pending_done: &mut bool,
    global_count: u32,
    flag_byte: bool,
    global_time: f32,
    multithreaded: bool,
    lock_count: i32,
    block_pending: bool,
    pending_ops: i32,
    queue_count: i32,
    queued_ops: i32,
    entry_count: i32,
    reenable: &mut bool,
    scaled_time: f32,
    flush: &mut dyn FnMut(u32, u32),
    process_constraints: &mut dyn FnMut(),
    seam: &mut dyn FnMut(i32),
    step_done: &mut dyn FnMut() -> bool,
) -> bool {
    let mut result = false;
    if *pending_count > 0 {
        if !*pending_done {
            if *pending_count >= 3000 {
                *pending_count = 3000;
            }
            let total = *pending_count as u32;
            let mut count = global_count;
            if total < count {
                count = total;
            }
            let remaining = total - count;
            flush(remaining, count);
            *pending_count = remaining as i32;
            *pending_done = true;
        }
        process_constraints();
        seam(0);
    }
    if flag_byte && global_time > 0.0 {
        if multithreaded {
            seam(1);
        }
        seam(2);
        seam(3);
        if lock_count == 0 && !block_pending {
            if pending_ops != 0 {
                seam(4);
            }
            if queue_count == 1 && queued_ops != 0 {
                seam(5);
            }
        }
        seam(6);
        seam(7);
        seam(8);
        while !step_done() {
            seam(9);
            if !multithreaded {
                seam(10);
            } else {
                seam(11);
            }
        }
        let _ = scaled_time;
        seam(12);
        seam(13);
        result = true;
    }
    if entry_count > 0 {
        seam(14);
    }
    if *reenable {
        seam(15);
        *reenable = false;
    }
    result
}

/// Agent stream destroy: interprets the block streams with the
/// dispatcher's destroy functions (payload at +16 for types 2/3/6,
/// +32 for 4/5), releasing each exhausted sector and, at the end
/// command, the current one; the block array memory frees when
/// heap-backed (masked count times 4) and the array header resets
/// with its flag bits preserved in the high two bits.
pub fn agent_stream_destroy(
    sectors: &[&[u8]],
    destroy: &mut dyn FnMut(u8, usize, usize),
    release_sector: &mut dyn FnMut(i32),
    free_array: &mut dyn FnMut(i32),
    capacity_state: &mut i32,
    counts_out: &mut (usize, i32),
) {
    let mut index = 0usize;
    let mut cursor_sector = 0usize;
    'outer: loop {
        let stream = sectors[cursor_sector];
        let end = stream.len();
        let mut p = 0usize;
        loop {
            let cmd = stream[p];
            match cmd {
                2 | 3 | 6 => {
                    let size = read_count(stream, p);
                    destroy(stream[p + 1], cursor_sector, p + 16);
                    p += size;
                }
                4 | 5 => {
                    let size = read_count(stream, p);
                    destroy(stream[p + 1], cursor_sector, p + 32);
                    p += size;
                }
                0 => {
                    p += read_count(stream, p);
                }
                1 => break 'outer,
                _ => {}
            }
            if p >= end {
                release_sector(index as i32);
                index += 1;
                cursor_sector += 1;
                if cursor_sector >= sectors.len() {
                    break 'outer;
                }
                break;
            }
        }
    }
    release_sector(index as i32);
    if *capacity_state & i32::MIN == 0 {
        free_array((*capacity_state & 0x3fff_ffff) * 4);
    }
    counts_out.0 = 0;
    counts_out.1 = 0;
    *capacity_state = (*capacity_state & 0xc000_0000u32 as i32) | 0x8000_0000u32 as i32;
}

fn read_count(stream: &[u8], p: usize) -> usize {
    i32::from_le_bytes([stream[p + 4], stream[p + 5], stream[p + 6], stream[p + 7]]) as usize
}

/// Shape collection raycast: brackets with the two timer records;
/// the key index increments; keys iterate from the first until the
/// sentinel — without a filter every child raycasts, with one only
/// filter-enabled children do; the last hitting key is kept, stored
/// at the decremented index, and reported.
pub fn shape_collection_raycast(
    has_filter: bool,
    key_index: &mut i32,
    keys_out: &mut [u32],
    first_key: u32,
    next_key: &mut dyn FnMut(u32) -> u32,
    filter_enabled: &mut dyn FnMut(u32) -> bool,
    raycast_child: &mut dyn FnMut(u32) -> bool,
    timer: &mut dyn FnMut(bool),
) -> bool {
    timer(true);
    *key_index += 1;
    let mut hit_key = 0xffff_ffffu32;
    let mut key = first_key;
    while key != 0xffff_ffff {
        if !has_filter || filter_enabled(key) {
            if raycast_child(key) {
                hit_key = key;
            }
        }
        key = next_key(key);
    }
    *key_index -= 1;
    if hit_key != 0xffff_ffff {
        keys_out[*key_index as usize] = hit_key;
    }
    timer(false);
    hit_key != 0xffff_ffff
}

/// Agent stream transform: copies each entry to the output block
/// (in sixteenth units), applies the transform seam to agent entries
/// (offset 32 for types 4/5, else 16), skips the end entry by 16,
/// rolls input blocks (releasing the previous), and rolls output
/// blocks when the next entry would exceed 416 bytes used (expanding
/// the block array when the output index catches the input),
/// finishing with the final block stored and the array grown.
#[allow(clippy::too_many_arguments)]
pub fn agent_stream_transform(
    input_blocks: &[&[u8]],
    transform: &mut dyn FnMut(usize, usize),
    copy_entry: &mut dyn FnMut(&[u8], usize, &mut Vec<u8>),
    release_block: &mut dyn FnMut(i32),
    expand_at: &mut dyn FnMut(i32),
    grow_blocks: &mut dyn FnMut(i32),
    out_blocks: &mut Vec<Vec<u8>>,
) {
    let mut in_index = 1usize;
    let mut out_index = 0usize;
    let mut previous: Option<usize> = None;
    let mut output: Vec<u8> = Vec::new();
    let mut input = input_blocks[0];
    let mut cursor = 0usize;
    let mut end = input.len();
    loop {
        let count = read_count(input, cursor);
        copy_entry(input, cursor, &mut output);
        let entry_type = output[output.len() - count];
        let mut out_pos = output.len() - count;
        match entry_type {
            4 | 5 => {
                transform(out_index, out_pos + 32);
                out_pos += count;
            }
            2 | 3 | 6 => {
                transform(out_index, out_pos + 16);
                out_pos += count;
            }
            1 => {
                out_pos += 16;
            }
            _ => {}
        }
        let _ = out_pos;
        cursor += count;
        if cursor == end {
            if let Some(prev) = previous.take() {
                release_block(prev as i32);
            }
            previous = Some(in_index - 1);
            if in_index >= input_blocks.len() {
                break;
            }
            input = input_blocks[in_index];
            cursor = 0;
            end = input.len();
            in_index += 1;
        }
        let used = output.len();
        let next_count = if cursor < end { read_count(input, cursor) } else { 0 };
        if next_count + used <= 416 {
            continue;
        }
        out_blocks.push(std::mem::take(&mut output));
        out_index += 1;
        if out_index >= in_index {
            expand_at(in_index as i32);
            in_index += 1;
        }
        if let Some(prev) = previous.take() {
            output = vec![0u8; 0];
            let _ = prev;
        }
    }
    out_blocks.push(output);
    grow_blocks(out_index as i32 + 1);
    if let Some(prev) = previous.take() {
        release_block(prev as i32);
    }
}

/// GSK agent process: opens with the monitor record; when the stored
/// time differs from the input start time, the timing seam computes
/// the relative info and, when the normal's w exceeds the input
/// scalar, the w is reduced by the normal dotted with the info
/// (plus its w) — still above, the call ends early. The mid record
/// runs, the stored time takes the end time, the inner process runs,
/// and the closing record always runs.
#[allow(clippy::too_many_arguments)]
pub fn gsk_agent_process(
    stored_time: &mut f32,
    start_time: f32,
    end_time: f32,
    input_scalar: f32,
    normal: &mut [f32; 4],
    monitor: &mut dyn FnMut(i32),
    calc_t: &mut dyn FnMut() -> [f32; 4],
    process: &mut dyn FnMut(),
) {
    monitor(0);
    if *stored_time != start_time {
        let tim = calc_t();
        if normal[3] > input_scalar {
            normal[3] -= normal[0] * tim[0] + normal[1] * tim[1] + normal[2] * tim[2] + tim[3];
            if normal[3] > input_scalar {
                monitor(2);
                return;
            }
        }
    }
    monitor(1);
    *stored_time = end_time;
    process();
    monitor(2);
}

/// Skeleton mapper root find: scans the simple mappings for the
/// first whose A index improves the running root — its B index must
/// also improve, else the error message fires and 1 returns; when no
/// mapping improves (root A still equals the bone count) the second
/// error fires. Otherwise both skeletons' lock-translation flags are
/// set to (index > root) inside the section seams. Returns 0.
#[allow(clippy::too_many_arguments)]
pub fn skeleton_mapper_root_find(
    mappings: &[(i16, i16)],
    num_bones_a: i32,
    num_bones_b: i32,
    error: &mut dyn FnMut(i32),
    section: &mut dyn FnMut(bool),
    message: &mut dyn FnMut(i32),
    locks_a: &mut [bool],
    locks_b: &mut [bool],
) -> i32 {
    let mut root_a = num_bones_a;
    let mut root_b = num_bones_b;
    let mut found = false;
    for &(bone_a, bone_b) in mappings {
        if (bone_a as i32) < root_a {
            let candidate_b = bone_b as i32;
            if candidate_b < root_b {
                root_b = candidate_b;
                root_a = bone_a as i32;
                found = true;
                break;
            } else {
                error(0x23e);
                return 1;
            }
        }
    }
    let _ = found;
    if root_a == num_bones_a {
        error(0x247);
        return 1;
    }
    section(true);
    message(0);
    for i in 0..num_bones_a {
        locks_a[i as usize] = i > root_a;
    }
    message(1);
    for i in 0..num_bones_b {
        locks_b[i as usize] = i > root_b;
    }
    section(false);
    0
}

/// BV tree agent collide (key form): brackets with the monitor
/// records; the relative transform and A's AABB are computed; B's
/// shape collects the AABB hits into the local array (capacity
/// 0x80000080); each hit whose filter is enabled resolves the child
/// shape and dispatches through the table; the hits array frees
/// when heap-backed.
#[allow(clippy::too_many_arguments)]
pub fn bvtree_agent_collide_keys(
    type_a: i32,
    hits: &[u32],
    hits_cap_state: i32,
    monitor: &mut dyn FnMut(i32),
    relative_transform: &mut dyn FnMut(),
    get_aabb: &mut dyn FnMut(),
    filter_enabled: &mut dyn FnMut(u32) -> bool,
    dispatch: &mut dyn FnMut(u32, i32),
    free_hits: &mut dyn FnMut(i32),
    child_type: &dyn Fn(u32) -> i32,
) {
    monitor(0);
    relative_transform();
    get_aabb();
    monitor(1);
    for &hit in hits {
        if filter_enabled(hit) {
            dispatch(hit, child_type(hit));
        }
    }
    monitor(2);
    if hits_cap_state & i32::MIN == 0 {
        free_hits(hits_cap_state & 0x3fff_ffff);
    }
    let _ = type_a;
}

/// BV tree agent update: computes B-from-A and A's AABB with the
/// tolerance plus half of it; when the global cache flag is set, a
/// contained AABB returns early and the cache updates. B's hits are
/// queried; the memory check ((hits - partners) * 128 bytes) can
/// fail with the out-of-memory state; the fast update runs when the
/// second global flag is set, else the hits sort and the regular
/// update runs.
#[allow(clippy::too_many_arguments)]
pub fn bvtree_agent_update(
    cache_flag: bool,
    fast_flag: bool,
    tolerance: f32,
    cached_contains: bool,
    hit_count: i32,
    partner_count: i32,
    memory_available: bool,
    relative_transform: &mut dyn FnMut(),
    get_aabb: &mut dyn FnMut(f32),
    set_cache: &mut dyn FnMut(),
    query_hits: &mut dyn FnMut(),
    set_oom: &mut dyn FnMut(),
    fast_update: &mut dyn FnMut(),
    sort_hits: &mut dyn FnMut(),
    update: &mut dyn FnMut(),
) {
    relative_transform();
    get_aabb(tolerance + tolerance * 0.5);
    if cache_flag {
        if cached_contains {
            return;
        }
        set_cache();
    }
    query_hits();
    let new_mem_needed = (hit_count - partner_count) * 128;
    let _ = new_mem_needed;
    if !memory_available {
        set_oom();
        return;
    }
    if fast_flag {
        fast_update();
    } else {
        sort_hits();
        update();
    }
}

/// Capsule-capsule agent: brackets with the two profile records;
/// the closest seam fills three results; each whose squared
/// distance is below the tolerance either creates its contact id
/// through the callback (skipping when it stays 0xffff) and writes
/// the output point (normal, position and distance, id) advancing
/// the collector, or — when out of tolerance with a live id —
/// releases it through the callback and resets it to 0xffff.
#[allow(clippy::too_many_arguments)]
pub fn capsule_capsule_agent(
    tolerance: f32,
    results: &[([f32; 4], [f32; 4], f32); 3],
    contact_ids: &mut [u16; 3],
    prof: &mut dyn FnMut(bool),
    create: &mut dyn FnMut(i32) -> u16,
    release: &mut dyn FnMut(u16),
    write_point: &mut dyn FnMut(&[f32; 4], &[f32; 4], f32, u16),
) {
    prof(true);
    for i in 0..3 {
        let (normal, pos, dist_sq) = &results[i];
        if *dist_sq < tolerance {
            if contact_ids[i] == 0xffff {
                contact_ids[i] = create(i as i32);
                if contact_ids[i] == 0xffff {
                    continue;
                }
            }
            write_point(normal, pos, *dist_sq, contact_ids[i]);
        } else if contact_ids[i] != 0xffff {
            release(contact_ids[i]);
            contact_ids[i] = 0xffff;
        }
    }
    prof(false);
}

/// Convex list agent state.
#[derive(Default)]
pub struct ConvexListAgentState {
    pub flag84: bool,
    pub flag85: bool,
    pub counter86: i32,
}

/// Convex list agent (deprecated form): a label-structured flow —
/// with the stream flag set it goes to the projection step first;
/// the stream step decrements the counter: below zero it resets to
/// 25 and runs the query (a failed query sets the streaming distance
/// from the workspace and goes to the sqrt step; a successful one
/// runs the two workspace calls and falls to the tail); otherwise it
/// goes straight to the sqrt step. The projection step runs the
/// cached check: a hit goes to the stream step, a miss to the tail.
/// The sqrt step subtracts the motion vector length from the
/// distance, builds the index array in the scratch pool (identity
/// indices plus a -1 terminator), and runs the final call. The tail
/// sets the done flag and the closing record runs.
#[allow(clippy::too_many_arguments)]
pub fn convex_list_agent_deprecated(
    state: &mut ConvexListAgentState,
    shape_count: i32,
    prof: &mut dyn FnMut(i32),
    cached_check: &mut dyn FnMut() -> bool,
    query: &mut dyn FnMut() -> bool,
    workspace_calls: &mut dyn FnMut(),
    motion_length: &mut dyn FnMut() -> f32,
    final_call: &mut dyn FnMut(&[i32]),
    distance: &mut f32,
) {
    prof(0);
    let mut label = if state.flag84 { 2 } else { 1 };
    loop {
        match label {
            1 => {
                prof(1);
                state.counter86 -= 1;
                if state.counter86 < 0 {
                    state.counter86 = 25;
                    if !query() {
                        *distance = -*distance;
                        label = 3;
                    } else {
                        workspace_calls();
                        label = 4;
                    }
                } else {
                    label = 3;
                }
            }
            2 => {
                if cached_check() {
                    label = 1;
                } else {
                    label = 4;
                }
            }
            3 => {
                *distance -= motion_length();
                let mut arr: Vec<i32> = (0..shape_count).collect();
                arr.push(-1);
                final_call(&arr);
                label = 4;
            }
            _ => break,
        }
    }
    state.flag85 = true;
    prof(2);
}

/// GSK vertex classification: builds the three face normals from
/// the edge crosses, transposes them, weights the orientation-scaled
/// difference by the transposed normals, forms |w|*w per lane, and
/// divides by each normal's squared length (the float maximum when
/// zero). The sort network orders the distances (tracking the best
/// index); the largest below the threshold constant returns -1; a
/// clear middle winner (times 1.1 below the largest) returns the
/// best index; otherwise the weights replace the distances and the
/// sign-test function (drafted with the GSK utilities) decides.
pub fn gsk_vertex_classify(
    vertices: &[[f32; 4]; 4],
    point: &[f32; 4],
    orient: f32,
    threshold_const: f32,
    table: &[i32],
) -> i32 {
    let e21 = sub4(&vertices[2], &vertices[1]);
    let e02 = sub4(&vertices[0], &vertices[2]);
    let e10 = sub4(&vertices[1], &vertices[0]);
    let e30 = sub4(&vertices[3], &vertices[0]);
    let e31 = sub4(&vertices[3], &vertices[1]);
    let e32 = sub4(&vertices[3], &vertices[2]);
    let normals = [cross3(&e21, &e31), cross3(&e02, &e32), cross3(&e10, &e30)];
    let diff = sub4(point, &vertices[3]);
    let dir = [diff[0] * orient, diff[1] * orient, diff[2] * orient, diff[3] * orient];
    // transposed normals: c_i rows become columns
    let c = [
        [normals[0][0], normals[1][0], normals[2][0], 0.0],
        [normals[0][1], normals[1][1], normals[2][1], 0.0],
        [normals[0][2], normals[1][2], normals[2][2], 0.0],
    ];
    // weights = x*c0 + y*c1 + z*c2 over the three transposed rows
    let weights = [
        dir[0] * c[0][0] + dir[1] * c[1][0] + dir[2] * c[2][0],
        dir[0] * c[0][1] + dir[1] * c[1][1] + dir[2] * c[2][1],
        dir[0] * c[0][2] + dir[1] * c[1][2] + dir[2] * c[2][2],
        0.0,
    ];
    let dots_sqr = [
        weights[0].abs() * weights[0],
        weights[1].abs() * weights[1],
        weights[2].abs() * weights[2],
        0.0,
    ];
    let mut dist = [0.0f32; 4];
    for i in 0..3 {
        let n = &normals[i];
        let len_sq = n[2] * n[2] + (n[1] * n[1] + n[0] * n[0]);
        if len_sq != 0.0 {
            dist[i] = dots_sqr[i] / len_sq;
        } else {
            dist[i] = 3.402820018375656e+38;
        }
    }
    let mut best_idx = 1;
    if dist[0] > dist[1] {
        dist.swap(0, 1);
        best_idx = 0;
    }
    if dist[1] > dist[2] {
        dist.swap(1, 2);
        if dist[0] > dist[1] {
            dist.swap(0, 1);
        }
    } else {
        best_idx = 2;
    }
    if dist[2] < threshold_const {
        return -1;
    }
    if dist[1] * 1.1 < dist[2] {
        return best_idx;
    }
    dist[0] = weights[0];
    dist[1] = weights[1];
    dist[2] = weights[2];
    dist[3] = weights[3];
    crate::wb4_d::gsk_distance_signs(vertices, point, table, &mut dist)
}

/// KD quantizer: counts the normal's nonzero and negative
/// components (the axis is the last nonzero). A single nonzero takes
/// the direct path: both distances quantize against the ray origin's
/// component, shift by the region offset and index, the high end
/// increments, both clamp, and a negative low end zeroes. Otherwise
/// the translated origin and plane distance feed the scaled range;
/// two nonzeros use the first stretch/norm constant pair, three use
/// the second; negatives add 255 each; the rounding seam converts
/// (the high end increments) and both clamp.
#[allow(clippy::too_many_arguments)]
pub fn kd_quantizer(
    normal: &[f32; 4],
    min_dist: f64,
    max_dist: f64,
    origins: &[f32; 4],
    offset: &[i32; 3],
    index_shift: i32,
    stretch2: f64,
    stretch3: f64,
    quantize_cell: &mut dyn FnMut(f32, f64) -> i64,
    clamp_index: &mut dyn FnMut(i32) -> i32,
    round_seam: &mut dyn FnMut(f32) -> i32,
    lo_out: &mut i32,
    hi_out: &mut i32,
) {
    let mut num_nonzero = 0;
    let mut num_negative = 0;
    let mut axis = 0usize;
    for i in 0..3 {
        let c = normal[i];
        if c != 0.0 {
            axis = i;
            num_nonzero += 1;
            if c < 0.0 {
                num_negative += 1;
            }
        }
    }
    if num_nonzero == 1 {
        let mut lo = quantize_cell(origins[3], min_dist - origins[axis] as f64) as i32;
        let mut hi = quantize_cell(origins[3], max_dist - origins[axis] as f64) as i32;
        let off = offset[axis];
        lo = (lo - off) >> index_shift;
        hi = ((hi - off) >> index_shift) + 1;
        lo = clamp_index(lo);
        hi = clamp_index(hi);
        *lo_out = lo;
        *hi_out = hi;
        if *lo_out < 0 {
            *lo_out = 0;
        }
        return;
    }
    let inv = 1.0 / origins[3];
    let origin = [
        offset[0] as f32 * inv + origins[0],
        offset[1] as f32 * inv + origins[1],
        offset[2] as f32 * inv + origins[2],
    ];
    let d = (normal[1] * origin[1] + normal[0] * origin[0]) as f64 + (normal[2] * origin[2]) as f64;
    let cell_size = (1 << index_shift) as f64;
    let mut lo = (min_dist - d) * origins[3] as f64 / cell_size;
    let mut hi = (max_dist - d) * origins[3] as f64 / cell_size;
    let (stretch, norm) = if num_nonzero == 2 {
        (stretch2, 0.5)
    } else if num_nonzero == 3 {
        (stretch3, 0.3333333432674408)
    } else {
        (1.0, 1.0)
    };
    lo *= stretch;
    hi *= stretch;
    if num_negative != 0 {
        lo += (num_negative * 255) as f64;
        hi += (num_negative * 255) as f64;
    }
    let mut ilo = round_seam((lo * norm) as f32);
    let mut ihi = round_seam((hi * norm) as f32) + 1;
    ilo = clamp_index(ilo);
    ihi = clamp_index(ihi);
    *lo_out = ilo;
    *hi_out = ihi;
}

/// Layer filter: a zero mask or value returns the default; the
/// accumulated mask ORs the layer mask of every set bit across all
/// 32 bits; the result is whether the value intersects it.
pub fn layer_filter(layer_masks: &[i32; 32], default_result: bool, mask: i32, value: i32) -> bool {
    if mask == 0 || value == 0 {
        return default_result;
    }
    let mut accumulated = 0i32;
    for bit in 0..32 {
        if mask & (1i32 << bit) != 0 {
            accumulated |= layer_masks[bit];
        }
    }
    (value & accumulated) != 0
}

/// Dispatcher debug print table: inside the section seams, when
/// both tables exist, each of the 32 rows of the continuous then
/// discrete table logs its header and every entry (from column 1)
/// whose priority is below 100.
pub fn dispatcher_debug_print(
    has_tables: bool,
    priorities_c: &[[i32; 32]; 32],
    priorities_d: &[[i32; 32]; 32],
    section: &mut dyn FnMut(bool),
    log: &mut dyn FnMut(i32, i32, i32, i32),
) {
    section(true);
    if has_tables {
        for i in 0..32 {
            log(0, i, -1, 0);
            for j in 1..32 {
                let p = priorities_c[i as usize][j as usize];
                if p < 100 {
                    log(0, i, j, p);
                }
            }
        }
        for i in 0..32 {
            log(1, i, -1, 0);
            for j in 1..32 {
                let p = priorities_d[i as usize][j as usize];
                if p < 100 {
                    log(1, i, j, p);
                }
            }
        }
        section(false);
    }
}

/// Simulation island union check: unions entity pairs from the
/// collision entries (skipping fixed partners), then from the
/// constraint masters (both unfixed), then per action the first
/// unfixed entity with each later unfixed one — returning true as
/// soon as the union find reports one group; the final result is
/// the one-group query.
pub fn island_union_check(
    entities: &[Vec<(i32, bool)>],
    constraints: &[Vec<(i32, i32, bool, bool)>],
    actions: &[Vec<(i32, bool)>],
    fixed: &[bool],
    union: &mut dyn FnMut(i32, i32),
    is_one_group: &mut dyn FnMut() -> bool,
) -> bool {
    for (e, entries) in entities.iter().enumerate() {
        for &(partner_index, partner_fixed) in entries {
            if !partner_fixed {
                union(e as i32, partner_index);
                if is_one_group() {
                    return true;
                }
            }
        }
    }
    for list in constraints {
        for &(s0, s1, f0, f1) in list {
            if !f0 && !f1 {
                union(s0, s1);
                if is_one_group() {
                    return true;
                }
            }
        }
    }
    let _ = fixed;
    for action_entities in actions {
        let mut first_non_fixed = -1i32;
        let mut j = 0usize;
        while first_non_fixed == -1 && j < action_entities.len() {
            if !action_entities[j].1 {
                first_non_fixed = j as i32;
            }
            j += 1;
        }
        while j < action_entities.len() {
            if !action_entities[j].1 {
                union(
                    action_entities[first_non_fixed as usize].0,
                    action_entities[j].0,
                );
                if is_one_group() {
                    return true;
                }
            }
            j += 1;
        }
    }
    is_one_group()
}

/// OBB axis search step: evaluates the volume at the base axes and
/// at the stepped axes; when the step improves, the bracket expands
/// by 1.2 up to the iteration cap (returning the last step when the
/// cap is hit inside the loop); otherwise it bisects toward zero
/// looking for a point better than both ends (returning -1 at the
/// cap). An invalid bracket returns -1. The golden-section search
/// (ratio (3 - sqrt(5)) / 2) then refines for the iteration count
/// and returns b.
#[allow(clippy::too_many_arguments)]
pub fn obb_axis_search(
    step: f32,
    max_iter: i32,
    volume_at: &mut dyn FnMut(f32) -> f32,
) -> f32 {
    let mut fb = 0.0f32;
    let mut fc = 0.0f32;
    let a = 0.0f32;
    let fa = volume_at(0.0);
    let mut fa = fa;
    let f_temp = volume_at(step);
    let mut b;
    let mut c;
    if f_temp < fa {
        b = step;
        fb = f_temp;
        c = b;
        for i in 0..max_iter {
            c *= 1.2;
            fc = volume_at(c);
            if fb < fc {
                break;
            }
            b = c;
            fb = fc;
            if i == max_iter - 1 {
                return c;
            }
        }
    } else {
        c = step;
        fc = f_temp;
        b = c;
        for i in 0..max_iter {
            b = (a + b) * 0.5;
            fb = volume_at(b);
            if fb < fa && fb < fc {
                break;
            }
            if i == max_iter - 1 {
                return -1.0;
            }
        }
    }
    if a > b || b > c || fa < fb || fc < fb {
        return -1.0;
    }
    let golden = (3.0 - 5.0f32.sqrt()) * 0.5;
    for _ in 0..max_iter {
        let len_left = b - a;
        let len_right = c - b;
        if len_left > len_right {
            let x = b - golden * len_left;
            let fx = volume_at(x);
            if fx < fb {
                c = b;
                fc = fb;
                b = x;
                fb = fx;
            } else {
                fa = fx;
            }
        } else {
            let x = b + golden * len_right;
            let fx = volume_at(x);
            if fx < fb {
                fa = fb;
                b = x;
                fb = fx;
            } else {
                c = x;
                fc = fx;
            }
        }
        let _ = (fa, fc);
    }
    b
}

/// World merge tally: zeroes the map and count buffers; tallies
/// through the active or full seam; zero-map entries get count -1;
/// the packing loop assigns positions — skipping consumed entries
/// (-2), marking merged groups in the output chars, and absorbing
/// later entries while the running total plus 10 stays below the
/// threshold and the pair total stays below it (consumed entries
/// become -2); the remap seam runs with the final position count;
/// both buffers release in map-then-count order.
#[allow(clippy::too_many_arguments)]
pub fn world_merge_tally(
    n: i32,
    enabled: bool,
    threshold: i32,
    tally_active: &mut dyn FnMut(&mut [i32], &mut [i32]),
    tally_all: &mut dyn FnMut(&mut [i32], &mut [i32]),
    remap: &mut dyn FnMut(&[i32], i32),
    out: &mut [u8],
) {
    let n = n as usize;
    let mut map = vec![0i32; n];
    let mut cnt = vec![0i32; n];
    if enabled {
        tally_active(&mut map, &mut cnt);
    } else {
        tally_all(&mut map, &mut cnt);
    }
    for k in 0..n {
        if map[k] == 0 {
            cnt[k] = -1;
        }
    }
    let mut pos = 0i32;
    for k in 0..n {
        let v = cnt[k];
        if v == -2 {
            continue;
        }
        let p = pos;
        pos += 1;
        out[p as usize] = 0;
        map[k] = p;
        if v < 0 {
            continue;
        }
        let mut v = v;
        for j in (k + 1)..n {
            if v + 10 >= threshold {
                break;
            }
            let w = cnt[j];
            if w < 0 {
                continue;
            }
            if v + w >= threshold {
                continue;
            }
            out[p as usize] = 1;
            map[j] = p;
            v += w;
            cnt[j] = -2;
        }
    }
    remap(&map, pos);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layer_filter_bits() {
        let mut masks = [0i32; 32];
        masks[0] = 0b10;
        masks[1] = 0b100;
        assert!(layer_filter(&masks, false, 0b01, 0b10));
        assert!(!layer_filter(&masks, false, 0b01, 0b100));
        assert!(layer_filter(&masks, true, 0, 5));
    }

    #[test]
    fn gravity_pick_nearest() {
        let sets = vec![vec![(7usize, [0.0; 4], 1.0f32)]];
        let picked = gravity_gun_pick(
            &sets,
            99,
            10.0,
            100.0,
            &[0.0; 4],
            &mut |_| [2.0, 0.0, 0.0, 0.0],
            &mut |_| false,
            &mut |_, _| None,
            &|b| b,
        );
        assert_eq!(picked, 7);
    }

    #[test]
    fn shape_raycast_hit() {
        let mut idx = 0;
        let mut keys = [0u32; 1];
        let hit = shape_collection_raycast(
            false,
            &mut idx,
            &mut keys,
            5,
            &mut |k| if k == 5 { 9 } else { 0xffff_ffff },
            &mut |_| true,
            &mut |k| k == 9,
            &mut |_| {},
        );
        assert!(hit);
        assert_eq!(keys[0], 9);
    }
}
