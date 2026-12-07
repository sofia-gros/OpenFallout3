//! NB5 physics bundle, part B: the mesh class destructors, the
//! world operation utilities (slot reference clear, list item
//! removal, group activity, stats accumulation, island pick, block
//! processing, event dispatch, record detach, element remap, shape
//! add), the matrix transpose, the world indexed-value clear, the
//! world op dispatch, the constraint string append, the island item
//! removal, the entity entry lookup, and the GSK agent helpers.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants
//! and tables arrive as parameters. Rows whose canon body could not
//! be located carry a statement-level ledger trace; those drafts
//! follow the trace exactly and say so.

/// Empty destructor body (the first mesh class in the
/// geometry-processing file): no fields are released by the body
/// itself.
pub fn mesh_class_destructor_a() {}

/// Empty destructor body (the second mesh class in the
/// geometry-processing file): no fields are released by the body
/// itself.
pub fn mesh_class_destructor_b() {}

/// Clear slot reference: the item's slot index sits at offset 0x22
/// (a u16); when it is not the 0xffff sentinel, the owner's base
/// array entry at that index zeroes and the slot resets to the
/// sentinel.
pub fn clear_slot_reference(base: &mut [u32], item: &mut [u8]) {
    let slot = u16::from_le_bytes([item[0x22], item[0x23]]);
    if slot != 0xffff {
        base[slot as usize] = 0;
        item[0x22..0x24].copy_from_slice(&0xffffu16.to_le_bytes());
    }
}

/// List item record for the removal utility.
#[derive(Clone, Copy, Default)]
pub struct ListItemRec {
    pub flags: u32,
    pub edge_index: usize,
}

/// Remove list item: items whose low flag bits are zero live in the
/// first list, the rest in the second. The last entry moves into the
/// removed slot, its edge index is rewritten to the slot, and the
/// count drops; the slot-reference clear (the sibling utility) runs
/// afterwards through the seam.
pub fn remove_list_item(
    items: &mut [ListItemRec],
    list_a: &mut Vec<usize>,
    list_b: &mut Vec<usize>,
    item: usize,
    clear_slot: &mut dyn FnMut(),
) {
    let idx = items[item].edge_index;
    if items[item].flags & 3 == 0 {
        let last = list_a.len() - 1;
        let moved = list_a[last];
        list_a[idx] = moved;
        items[moved].edge_index = idx;
        list_a.truncate(last);
    } else {
        let last = list_b.len() - 1;
        let moved = list_b[last];
        list_b[idx] = moved;
        items[moved].edge_index = idx;
        list_b.truncate(last);
    }
    clear_slot();
}

/// Update group activity: per entry, the frame count is the larger
/// of the two frame queries (each seeded by its flag byte); a count
/// of five or below marks the entry's group active. The group size
/// grows by the larger of one and the entry's stored count.
pub fn update_group_activity(
    groups: &[i32],
    entry_count: usize,
    frames: &mut dyn FnMut(usize, i32, u8) -> i32,
    stored_count: &dyn Fn(usize) -> u16,
    flags: &[u8],
    active: &mut [i32],
    sizes: &mut [i32],
) {
    for i in 0..entry_count {
        let group = groups[i] as usize;
        let f0 = frames(i, 0, flags[0]);
        let f1 = frames(i, 1, flags[1]);
        let frames_max = if f0 > f1 { f0 } else { f1 };
        if frames_max <= 5 {
            active[group] = 1;
        }
        let stored = stored_count(i) as i32;
        let count = if stored > 1 { stored } else { 1 };
        sizes[group] += count;
    }
}

/// Stats state for the accumulation utility.
#[derive(Default)]
pub struct StatsState {
    pub max_value: i32,
    pub sum0: i32,
    pub sum1: i32,
    pub sum2: i32,
}

/// Accumulate stats: with a box present, the running maximum takes
/// the first stat, then the second stat, the sums accumulate stats
/// one through three, the box fields accumulate the same stats (the
/// third and first are staged through locals before storing), and
/// the maximum finally takes the box's updated first field.
pub fn accumulate_stats(state: &mut StatsState, box_fields: Option<&mut [i32; 3]>, stats: &[i32]) {
    if let Some(b) = box_fields {
        let t = stats[0];
        if t > state.max_value {
            state.max_value = t;
        }
        if stats[1] > state.max_value {
            state.max_value = stats[1];
        }
        state.sum0 += stats[1];
        state.sum1 += stats[2];
        state.sum2 += stats[3];
        let nc = b[2] + stats[3];
        let na = b[0] + stats[1];
        b[1] += stats[2];
        b[2] = nc;
        b[0] = na;
        let a = b[0];
        if a > state.max_value {
            state.max_value = a;
        }
    }
}

/// Pick island by value: the island with the smaller (or equal)
/// count is searched for a range [v, v + 0x200) containing the
/// value; the result is the other island exactly when "found"
/// differs from "searched the first island". Returns true when the
/// second island is picked.
pub fn pick_island_by_value(val: u32, a: &[i32], b: &[i32]) -> bool {
    let less = a.len() <= b.len();
    let p = if less { a } else { b };
    let mut found = false;
    for &v in p {
        let vu = v as u32;
        if vu <= val && val < vu.wrapping_add(0x200) {
            found = true;
            break;
        }
    }
    found ^ less
}

/// Process blocks: for each block pointer, records are walked until
/// the block end — the stored size for the last block, 0x200 for the
/// others — invoking the slot callback per record and advancing by
/// the record's own size field (the first u32 of the record).
pub fn process_blocks(
    memory: &[u8],
    block_starts: &[usize],
    last_block_size: usize,
    a2: f32,
    a3: f32,
    a4: i32,
    callback: &mut dyn FnMut(usize, f32, f32, i32),
) {
    let count = block_starts.len();
    if count > 0 {
        let mut i = 0;
        loop {
            let mut p = block_starts[i];
            i += 1;
            let end = if i == count { p + last_block_size } else { p + 0x200 };
            while p < end {
                callback(p, a2, a3, a4);
                let size = u32::from_le_bytes([memory[p], memory[p + 1], memory[p + 2], memory[p + 3]]) as usize;
                p += size;
            }
            if i >= count {
                break;
            }
        }
    }
}

/// Event record for the dispatch utility.
#[derive(Clone, Copy, Default)]
pub struct EventRec {
    pub address: usize,
    pub dispatch_id: usize,
    pub source: usize,
    pub target: usize,
    pub kind: i32,
    pub value: i32,
}

/// Dispatch events (per the ledger trace): per event, the handler
/// is looked up by dispatch id through the seam; a present handler
/// is invoked with the event, its data address (offset 0x30 for
/// kind 4, else 0x20), the source and target objects, the event
/// value, and the selected argument — the target-side field when the
/// source field's type byte at +0xd8 is 7, else the source-side
/// field at +0xb8, both reached through the signed offset byte at
/// +0x10.
#[allow(clippy::too_many_arguments)]
pub fn dispatch_events(
    events: &[EventRec],
    handler_of: &mut dyn FnMut(usize) -> Option<usize>,
    read_i8: &dyn Fn(usize) -> i32,
    read_u8: &dyn Fn(usize) -> u32,
    read_ptr: &dyn Fn(usize) -> usize,
    invoke: &mut dyn FnMut(usize, usize, usize, usize, i32, usize),
) {
    for ev in events {
        if let Some(handler) = handler_of(ev.dispatch_id) {
            let source_offset = read_i8(ev.source + 0x10);
            let source_field = (ev.source as i64 + source_offset as i64) as usize;
            let argument = if read_u8(source_field + 0xd8) == 7 {
                let target_offset = read_i8(ev.target + 0x10);
                read_ptr((ev.target as i64 + target_offset as i64) as usize + 0xb8)
            } else {
                read_ptr(source_field + 0xb8)
            };
            let event_data = ev.address + if ev.kind == 4 { 0x30 } else { 0x20 };
            invoke(handler, event_data, ev.source, ev.target, ev.value, argument);
        }
    }
}

/// Detach-record node.
#[derive(Clone, Copy, Default)]
pub struct DetachNode {
    pub flags: u32,
    pub cnt: i32,
    pub rec: usize,
}

/// Detach-record record.
#[derive(Clone, Copy, Default)]
pub struct DetachRec {
    pub position: [f32; 3],
    pub idx: usize,
    pub slot: usize,
    pub cnt: i32,
    pub sz: usize,
    pub link: [usize; 3],
}

/// Detach-record container (an array of node ids, a list of record
/// ids, and a byte buffer size).
#[derive(Default)]
pub struct DetachContainer {
    pub array: Vec<usize>,
    pub list: Vec<usize>,
    pub buffer_size: usize,
}

/// Detach record (per the ledger trace): the owner's flags gain bit
/// 0 and lose bit 1. With a record present, the owner's vector
/// accumulator subtracts the record position through the seam, the
/// record position itself is decremented by the same values, the
/// owner count drops, and the owner link clears. The record is
/// swapped out of the first container's array (the moved node's
/// record slot is rewritten), the second container's buffer is
/// compacted through the shift seam when the record has content, the
/// record list shifts down with counts adjusted by the size delta,
/// and a flagged owner whose counter reaches zero is destroyed
/// through the seam.
#[allow(clippy::too_many_arguments)]
pub fn detach_record(
    rec_id: usize,
    owner: usize,
    flagged: bool,
    counter: &mut u16,
    nodes: &mut [DetachNode],
    recs: &mut [DetachRec],
    containers: &mut [DetachContainer],
    vec_sub: &mut dyn FnMut(usize, [f32; 3]),
    buffer_shift: &mut dyn FnMut(i32, usize, usize),
    destroy: &mut dyn FnMut(),
    owner_out: &mut usize,
    has_record: &mut bool,
) {
    let rec = recs[rec_id];
    let pos = rec.position;
    nodes[owner].flags = (nodes[owner].flags & !2) | 1;
    if *has_record {
        vec_sub(owner, pos);
        recs[rec_id].position[1] -= pos[1];
        recs[rec_id].position[2] -= pos[2];
        recs[rec_id].position[0] -= pos[0];
        nodes[owner].cnt -= 1;
        *owner_out = 0;
    }
    let c_index = rec.link[2 - rec.idx];
    let slot = rec.slot;
    let last_node = *containers[c_index].array.last().unwrap();
    containers[c_index].array[slot] = last_node;
    containers[c_index].array.pop();
    let moved_rec = nodes[last_node].rec;
    recs[moved_rec].slot = slot;
    let d_index = rec.link[rec.idx + 1];
    let mut delta: i32 = 0;
    if recs[rec_id].cnt != 0 {
        delta = -(recs[rec_id].sz as i32);
    }
    let total = recs[rec_id].sz + recs[rec_id].cnt as usize;
    let dest = containers[d_index].buffer_size - total;
    buffer_shift(recs[rec_id].cnt, total, dest);
    containers[d_index].buffer_size -= recs[rec_id].sz;
    recs[rec_id].cnt = 0;
    *has_record = false;
    // shift the record list down from the record's position
    let list = &mut containers[d_index].list;
    if let Some(mut i) = list.iter().position(|&x| x == rec_id) {
        let end = list.len() - 1;
        while i < end {
            list[i] = list[i + 1];
            let moved = list[i];
            let link0 = recs[moved].link[0];
            nodes[link0].rec = moved;
            if recs[moved].cnt != 0 {
                recs[moved].cnt += delta;
            }
            i += 1;
        }
        list.pop();
    }
    if flagged {
        *counter -= 1;
        if *counter == 0 {
            destroy();
        }
    }
}

/// Remap elements (per the ledger trace): the used flags start
/// zeroed. Per remap entry, both packed fields decode — when the
/// owner's high tag matches the field's top bits, the value is the
/// shifted middle bits, else the low seven bits — and when the
/// larger decoded value is at most five, the remapped index is
/// marked used. The output's first byte starts at one; the per-index
/// remap seam advances the counter; a counter above the element
/// count zeroes the first byte, else the accumulate seam runs.
#[allow(clippy::too_many_arguments)]
pub fn remap_elements(
    entries: &[(u32, u32, usize)],
    owner_tag_a: u32,
    owner_tag_b: u32,
    element_count: usize,
    used: &mut [u8],
    out: &mut [u8],
    remap_one: &mut dyn FnMut(&[u8], &mut [u8], usize, usize) -> usize,
    remap_accumulate: &mut dyn FnMut(&[u8], usize),
) {
    for u in used.iter_mut() {
        *u = 0;
    }
    for &(dc, da, target) in entries {
        let mut a = dc;
        if owner_tag_a == (a >> 14) {
            a = (a >> 7) & 0x7f;
        } else {
            a &= 0x7f;
        }
        let mut b = da;
        if owner_tag_b == (b >> 14) {
            b = (b >> 7) & 0x7f;
        } else {
            b &= 0x7f;
        }
        let larger = if (b & 0x7f) > (a & 0x7f) { b & 0x7f } else { a & 0x7f };
        if larger <= 5 {
            used[target] = 1;
        }
    }
    out[0] = 1;
    let mut k = 1usize;
    for i in 0..element_count {
        k = remap_one(used, out, i, k);
    }
    if k > element_count {
        out[0] = 0;
    } else {
        remap_accumulate(used, k);
    }
}

/// Add collision shape state.
#[derive(Default)]
pub struct AddShapeState {
    pub depth: i32,
    pub blocked: i32,
    pub pending: bool,
}

/// Add collision shape (per the ledger trace): a nonzero depth
/// defers the request through the queue seam and returns. Otherwise
/// the depth is set; with a shape present, an inverted first-axis
/// bound runs the broadphase seam, the expanded AABB is built (min
/// minus expansion-min shifted, max plus expansion-max shifted), the
/// source query fills both pair arrays, and when either is nonempty
/// the merge and both sink seams run (the second sink receives the
/// optional extra pointer). Leaving depth zero with nothing blocked
/// and a pending request drains through the seam.
#[allow(clippy::too_many_arguments)]
pub fn add_collision_shape(
    state: &mut AddShapeState,
    has_shape: bool,
    bounds_min: [i32; 3],
    bounds_max: [i32; 3],
    expansion_min: [u32; 3],
    expansion_max: [u32; 3],
    expansion_shift: u32,
    extra: usize,
    defer: &mut dyn FnMut(),
    broadphase: &mut dyn FnMut(),
    source_query: &mut dyn FnMut([i32; 3], [i32; 3], &mut Vec<usize>, &mut Vec<usize>),
    merge: &mut dyn FnMut(&mut Vec<usize>, &mut Vec<usize>),
    sink_a: &mut dyn FnMut(&[usize]),
    sink_b: &mut dyn FnMut(&[usize], usize),
    drain: &mut dyn FnMut(),
) {
    if state.depth != 0 {
        defer();
        return;
    }
    state.depth = 1;
    if has_shape {
        if bounds_min[0] > bounds_max[0] {
            broadphase();
        }
        let mut lo = [0i32; 3];
        let mut hi = [0i32; 3];
        for k in 0..3 {
            lo[k] = bounds_min[k] - ((expansion_min[k] << expansion_shift) as i32);
            hi[k] = bounds_max[k] + ((expansion_max[k] << expansion_shift) as i32);
        }
        let mut arr1: Vec<usize> = Vec::new();
        let mut arr2: Vec<usize> = Vec::new();
        source_query(lo, hi, &mut arr1, &mut arr2);
        if !arr1.is_empty() || !arr2.is_empty() {
            merge(&mut arr1, &mut arr2);
            sink_a(&arr2);
            sink_b(&arr1, extra);
        }
        state.depth -= 1;
        if state.depth == 0 && state.blocked == 0 && state.pending {
            drain();
        }
    }
}

/// Matrix transpose: the diagonal copies, the fourth row/column
/// lanes zero, and the off-diagonals cross in the original's order.
pub fn matrix_transpose(source: &[[f32; 4]; 3], out: &mut [[f32; 4]; 3]) {
    out[0][0] = source[0][0];
    out[1][1] = source[1][1];
    out[2][2] = source[2][2];
    out[2][3] = 0.0;
    out[1][3] = 0.0;
    out[0][3] = 0.0;
    out[0][1] = source[1][0];
    out[1][0] = source[0][1];
    out[0][2] = source[2][0];
    out[2][0] = source[0][2];
    out[1][2] = source[2][1];
    out[2][1] = source[1][2];
}

/// Indexed-value element for the world clear utility.
#[derive(Clone, Copy, Default)]
pub struct IndexedElem {
    pub id: usize,
    pub sub_flags: Option<u32>,
}

/// Clear indexed values: with a positive count (capped at 200) and
/// an existing world, the world receives the array; per element, a
/// present sub-object's flags lose bit 0x10, otherwise the world
/// releases the element as a phantom; a looked-up handler object is
/// notified with a zeroed transform through the seam; each element's
/// reference is removed. The array then zeroes and the count resets.
#[allow(clippy::too_many_arguments)]
pub fn clear_indexed_values(
    values: &mut [usize],
    count: &mut usize,
    elems: &mut [IndexedElem],
    world_exists: bool,
    world_clear: &mut dyn FnMut(&[usize], usize),
    release_phantom: &mut dyn FnMut(usize),
    lookup_object: &mut dyn FnMut(usize) -> usize,
    notify: &mut dyn FnMut(usize),
    remove_reference: &mut dyn FnMut(usize),
) {
    if *count > 0 {
        if *count >= 200 {
            *count = 200;
        }
        if world_exists {
            let n = *count;
            world_clear(values, n);
            for i in 0..n {
                let e = values[i];
                if e != 0 {
                    match elems[i].sub_flags {
                        Some(flags) => elems[i].sub_flags = Some(flags & 0xef),
                        None => release_phantom(e),
                    }
                } else {
                    release_phantom(e);
                }
                let e2 = values[i];
                if e2 != 0 {
                    let obj = lookup_object(e2);
                    if obj != 0 {
                        notify(obj);
                    }
                }
                remove_reference(values[i]);
            }
            for v in values[..n].iter_mut() {
                *v = 0;
            }
            *count = 0;
        }
    }
}

/// World op dispatch (per the ledger trace): when the queue flag at
/// offset 0x84 is set, an op record (type 0x16, the first argument,
/// the second truncated to a short, the third to a byte) is queued
/// through the seam and the function returns; otherwise the
/// simulation invoke seam runs with the arguments reordered.
pub fn world_dispatch_op(
    queue_flag: i32,
    arg0: i32,
    arg1: i32,
    arg2: i32,
    enqueue: &mut dyn FnMut(u8, i32, i16, u8),
    invoke: &mut dyn FnMut(i32, i32, i32),
) {
    if queue_flag != 0 {
        enqueue(0x16, arg0, arg1 as i16, arg2 as u8);
        return;
    }
    invoke(arg0, arg1, arg2);
}

/// Append constraint strings (per the ledger trace): the base append
/// runs first; with a constraint present, the five stored points
/// (kept here in offset order 0x30, 0x40, 0x50, 0x60, 0x90) are
/// copied and appended in the trace's order — the 0x50 point as
/// PivotInA, the 0x90 point as PivotInB, the 0x60 point as AxleInB,
/// the 0x30 point as Perp2AxleInA1, the 0x40 point as Perp2AxleInA2
/// — followed by the angle limits and friction (degrees via the
/// 57.2957763671875 factor), the motor state string, and the motor
/// angle.
#[allow(clippy::too_many_arguments)]
pub fn append_constraint_strings(
    has_constraint: bool,
    points: &[[f32; 4]; 5],
    min_angle: f32,
    max_angle: f32,
    max_friction: f32,
    motor_active: bool,
    motor_angle: f32,
    base_append: &mut dyn FnMut(),
    append_point: &mut dyn FnMut([f32; 4], &str),
    append_float: &mut dyn FnMut(&str, f32),
    append_text: &mut dyn FnMut(&str, &str),
) {
    base_append();
    if has_constraint {
        append_point(points[2], "PivotInA");
        append_point(points[4], "PivotInB");
        append_point(points[3], "AxleInB");
        append_point(points[0], "Perp2AxleInA1");
        append_point(points[1], "Perp2AxleInA2");
        append_float("MinAngle", min_angle * 57.2957763671875);
        append_float("MaxAngle", max_angle * 57.2957763671875);
        append_float("MaxFrictionTrq", max_friction);
        append_text("Motor", if motor_active { "Active" } else { "Inactive" });
        append_float("MotorAngle", motor_angle * 57.2957763671875);
    }
}

/// Island item removal (per the ledger trace): the last item moves
/// into the removed item's index slot, its index is rewritten, the
/// count drops, the removed item's back-pointer clears and its index
/// becomes 0xffff, and the island flags gain bit 0 and lose bit 1.
pub fn island_remove_item(
    items: &mut Vec<usize>,
    item_index: &mut [u16],
    removed: usize,
    back_pointer: &mut usize,
    flags: &mut u8,
) {
    let idx = item_index[removed] as usize;
    let last = items.len() - 1;
    let moved = items[last];
    items[idx] = moved;
    item_index[moved] = idx as u16;
    items.truncate(last);
    *back_pointer = 0;
    item_index[removed] = 0xffff;
    *flags = (*flags & !2) | 1;
}

/// Entity entry lookup: below the stored key count (u16 at offset
/// 0x9c of the key block), the entry comes from the primary table at
/// stride 12 ints; at or above it, from the secondary table offset
/// by the count.
pub fn entity_get_entry(
    key_block: &[u8],
    primary: &[i32],
    secondary: &[i32],
    index: i32,
) -> i32 {
    let count = u16::from_le_bytes([key_block[0x9c], key_block[0x9d]]) as i32;
    if index < count {
        primary[(index * 12) as usize]
    } else {
        secondary[(index - count) as usize]
    }
}

/// Set value if expected (per the ledger trace): when the stored
/// value equals the expected one it becomes the new value; otherwise
/// it becomes the defaults constant and the four components zero.
pub fn set_value_if_expected(stored: &mut f32, components: &mut [f32; 4], expected: f32, value: f32, defaults_const: f32) {
    if *stored == expected {
        *stored = value;
    } else {
        *stored = defaults_const;
        for c in components.iter_mut() {
            *c = 0.0;
        }
    }
}

/// Test GSK (per the ledger trace): the monitor timer opens; the
/// cache builds through the type-4 variant seam or the general seam
/// depending on the second shape's type; the status fields copy from
/// the cache (dimensions, split nibbles, cached count one); both
/// shapes fetch their vertices; the solve seam runs; the timer
/// closes. A zero result adds the body pair only when the
/// distance (solve w minus both radii) is negative; a nonzero
/// result always adds the pair.
#[allow(clippy::too_many_arguments)]
pub fn test_gsk(
    shape_b_type: i32,
    radius_a: f32,
    radius_b: f32,
    timer: &mut dyn FnMut(&str),
    build_cache_typed: &mut dyn FnMut() -> (i32, i32, u32),
    build_cache_general: &mut dyn FnMut() -> (i32, i32, u32),
    get_vertices: &mut dyn FnMut(bool, i32),
    solve: &mut dyn FnMut(i32, i32) -> (i32, f32),
    add_pair: &mut dyn FnMut(),
) {
    timer("TtGsk");
    let (dim_a, dim_b, dims) = if shape_b_type == 4 {
        build_cache_typed()
    } else {
        build_cache_general()
    };
    let _max_a = dims & 0xf;
    let _max_b = dims >> 4;
    get_vertices(true, dim_a);
    get_vertices(false, dim_b);
    let (result, out_w) = solve(dim_a, dim_b);
    timer("Et");
    if result == 0 {
        let d = out_w - radius_a - radius_b;
        if d < 0.0 {
            add_pair();
        }
    } else {
        add_pair();
    }
}

/// Process GSK contact (per the ledger trace): the profiler timer
/// opens; the query runs through the seam; on a zero result the
/// contact point (position and separating normal from the output) is
/// added to the collector; the timer closes.
pub fn process_gsk_contact(
    timer: &mut dyn FnMut(&str),
    query: &mut dyn FnMut() -> Option<([f32; 4], [f32; 4])>,
    add_point: &mut dyn FnMut([f32; 4], [f32; 4]),
) {
    timer("TtGsk");
    if let Some((normal, position)) = query() {
        add_point(position, normal);
    }
    timer("Et");
}

/// Slot record for the clear-by-id utility.
#[derive(Clone, Copy, Default)]
pub struct SlotRec {
    pub owner_offset: i16,
    pub byte0: u8,
    pub byte1: u8,
}

/// Clear slot by id: the first slot whose owner offset equals the id
/// has its two leading bytes zeroed and the scan stops.
pub fn clear_slot_by_id(slots: &mut [SlotRec], id: i16) {
    for slot in slots.iter_mut() {
        if slot.owner_offset == id {
            slot.byte0 = 0;
            slot.byte1 = 0;
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_reference_clear() {
        let mut base = [7u32; 4];
        let mut item = [0u8; 0x24];
        item[0x22] = 2;
        clear_slot_reference(&mut base, &mut item);
        assert_eq!(base[2], 0);
        assert_eq!(item[0x22], 0xff);
        assert_eq!(item[0x23], 0xff);
    }

    #[test]
    fn island_pick_xor() {
        // a smaller: searched; value inside a's range -> found == less -> pick a (false)
        assert!(!pick_island_by_value(0x150, &[0x100], &[0x500, 0x600]));
        // value outside a's range -> pick b (true)
        assert!(pick_island_by_value(0x550, &[0x100], &[0x500, 0x600]));
    }

    #[test]
    fn transpose_crosses() {
        let s = [
            [1.0, 2.0, 3.0, 9.0],
            [4.0, 5.0, 6.0, 9.0],
            [7.0, 8.0, 9.0, 9.0],
        ];
        let mut out = [[0.0; 4]; 3];
        matrix_transpose(&s, &mut out);
        assert_eq!(out[0], [1.0, 4.0, 7.0, 0.0]);
        assert_eq!(out[1], [2.0, 5.0, 8.0, 0.0]);
        assert_eq!(out[2], [3.0, 6.0, 9.0, 0.0]);
    }
}
