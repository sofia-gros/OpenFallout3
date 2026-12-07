//! WB3 physics bundle, part E: GJK base agent construction, sphere
//! triangle and multisphere agents, bv agents, transform dispatch, key
//! insertion, container sync, TOI checks, machine pair setup, the sector
//! log walk, nn-machine helpers, the cylinder mask, sweep pair handling,
//! and collision dispatcher registration.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants arrive
//! as parameters.

/// One GSK node: base link, key, link field, and the value at 0x48.
#[derive(Clone, Copy, Default)]
pub struct GskNode {
    pub base: i32,
    pub key: i32,
    pub link: usize,
    pub value48: f32,
}

/// GSK base agent fields.
#[derive(Default)]
pub struct GskBaseAgent {
    pub m06: u8,
    pub m08: i32,
    pub vtbl: usize,
    pub m1c: f32,
    pub m18: f32,
    pub m20: f32,
    pub m24: f32,
    pub m28: f32,
    pub m2c: f32,
}

/// GSK base agent construction: the tmp is set up from both node keys,
/// the init variant is chosen by the B base node's link field read as an
/// integer (4 selects the first form, as written in the original), the
/// distance fields are zeroed and then m_2c and m_18 are set to -1 (both
/// writes kept, in order), and m_1c becomes the smaller of the two leaf
/// values found by walking each node's link chain to its end.
#[allow(clippy::too_many_arguments)]
pub fn gsk_base_agent_construct(
    agent: &mut GskBaseAgent,
    nodes: &[GskNode],
    node_a: usize,
    node_b: usize,
    a3: i32,
    vtbl: usize,
    setup_tmp: &mut dyn FnMut(i32, i32),
    init: &mut dyn FnMut(i32, i32),
    init2: &mut dyn FnMut(i32, i32),
) {
    agent.m06 = 1;
    agent.m08 = a3;
    agent.vtbl = vtbl;
    let ebx = nodes[node_b].base;
    let a2k = nodes[node_b].key;
    let a1k = nodes[node_a].key;
    let a1base = nodes[node_a].base;
    setup_tmp(a1k, a2k);
    if nodes[ebx as usize].link == 4 {
        init(a1base, ebx);
    } else {
        init2(a1base, ebx);
    }
    agent.m2c = 0.0;
    agent.m28 = 0.0;
    agent.m24 = 0.0;
    agent.m20 = 0.0;
    agent.m2c = -1.0;
    agent.m18 = -1.0;
    let mut p = node_a;
    while nodes[p].link != 0 {
        p = nodes[p].link;
    }
    let fa = nodes[p].value48;
    let mut r = node_b;
    while nodes[r].link != 0 {
        r = nodes[r].link;
    }
    let fb = nodes[r].value48;
    agent.m1c = if fa < fb { fa } else { fb };
}

/// Sphere triangle agent: between the two profiler records, the hit test
/// runs and a hit is delivered to the sink.
pub fn sphere_triangle_agent(
    a: usize,
    b: usize,
    input: usize,
    name_a: &str,
    name_b: &str,
    prof_begin: &mut dyn FnMut(&str),
    prof_end: &mut dyn FnMut(&str),
    get_hit: &mut dyn FnMut(usize, usize, usize) -> bool,
    sink: &mut dyn FnMut(usize, usize, usize),
) {
    prof_begin(name_a);
    if get_hit(a, b, input) {
        sink(a, b, input);
    }
    prof_end(name_b);
}

/// Multisphere input matrix: four rows of four floats.
#[derive(Clone, Copy, Default)]
pub struct MsInput {
    pub m: [[f32; 4]; 4],
}

/// One multisphere entry.
#[derive(Clone, Copy, Default)]
pub struct MsEntry {
    pub off: i32,
    pub child: i32,
}

/// Multisphere agent loop: entries are visited with the index counting
/// down while the entry pointer walks forward. Each entry's point (at
/// base + off + 2) is rotated by the input copy's upper rows, the copy's
/// translation is rebuilt from the source translation plus the rotated
/// point (w gains the global double, passed in), the collision weight
/// takes the point's w, and the child is called with the context.
#[allow(clippy::too_many_arguments)]
pub fn multisphere_agent_loop(
    base: &[[f32; 4]],
    entries: &[MsEntry],
    count: i32,
    src: &MsInput,
    w_add: f64,
    a: i32,
    b: i32,
    d: i32,
    init_collision: &mut dyn FnMut(f32),
    call_child: &mut dyn FnMut(i32, i32, &MsInput, f32, i32, i32, i32),
) {
    let mut copy = *src;
    init_collision(0.0);
    let mut i = count - 1;
    if i >= 0 {
        let mut e = 0usize;
        loop {
            let entry = entries[e];
            let p = base[(entry.off + 2) as usize];
            let (x, y, z) = (p[0], p[1], p[2]);
            let n = [
                x * copy.m[0][0] + y * copy.m[1][0] + z * copy.m[2][0],
                x * copy.m[0][1] + y * copy.m[1][1] + z * copy.m[2][1],
                x * copy.m[0][2] + y * copy.m[1][2] + z * copy.m[2][2],
            ];
            copy.m[3][0] = src.m[3][0] + n[0];
            copy.m[3][1] = src.m[3][1] + n[1];
            copy.m[3][2] = src.m[3][2] + n[2];
            copy.m[3][3] = (src.m[3][3] as f64 + w_add) as f32;
            call_child(entry.child, i, &copy, p[3], a, b, d);
            e += 1;
            i -= 1;
            if i < 0 {
                break;
            }
        }
    }
}

/// BV agent owner state.
#[derive(Default)]
pub struct BvAgentState {
    pub agent: Option<usize>,
}

/// BV agent process: the filter check runs against a temporary body
/// carrying the bounding shape; on a hit the contained shape takes over,
/// the collision agent is created lazily, and it processes; on a miss an
/// existing agent is cleaned up and dropped. Timer marks bracket the work.
#[allow(clippy::too_many_arguments)]
pub fn bv_agent_process(
    state: &mut BvAgentState,
    bounding_shape: usize,
    contained_shape: usize,
    mark_tag_a: usize,
    mark_tag_b: usize,
    constraint_owner: usize,
    timer_begin: &mut dyn FnMut(),
    timer_mark: &mut dyn FnMut(usize),
    filter_check: &mut dyn FnMut(usize) -> bool,
    get_new_agent: &mut dyn FnMut(usize) -> usize,
    process_agent: &mut dyn FnMut(usize, usize),
    cleanup: &mut dyn FnMut(usize, usize),
) {
    timer_begin();
    let hit = filter_check(bounding_shape);
    if hit {
        timer_mark(mark_tag_a);
        if state.agent.is_none() {
            state.agent = Some(get_new_agent(contained_shape));
        }
        let agent = state.agent.unwrap();
        process_agent(agent, contained_shape);
    } else if let Some(agent) = state.agent {
        cleanup(agent, constraint_owner);
        state.agent = None;
    }
    timer_mark(mark_tag_b);
}

/// BV agent collide: the collide function for the bounding shape runs
/// into a local collector; on a hit the function is re-resolved for the
/// contained shape and called with the real outputs.
#[allow(clippy::too_many_arguments)]
pub fn bv_agent_collide(
    bounding_shape: usize,
    contained_shape: usize,
    type_b: u32,
    mark_tag_a: usize,
    mark_tag_b: usize,
    timer_begin: &mut dyn FnMut(),
    timer_mark: &mut dyn FnMut(usize),
    get_fn: &mut dyn FnMut(usize, u32) -> usize,
    call_collide: &mut dyn FnMut(usize, usize) -> bool,
    call_final: &mut dyn FnMut(usize, usize),
) {
    timer_begin();
    let f = get_fn(bounding_shape, type_b);
    let hit = call_collide(f, bounding_shape);
    if hit {
        timer_mark(mark_tag_a);
        let f2 = get_fn(contained_shape, type_b);
        call_final(f2, contained_shape);
    }
    timer_mark(mark_tag_b);
}

/// Transform agent dispatch: the frame transform is combined, the agent
/// index is read from the dispatcher table at ((child type + 13) << 5) +
/// other type, and the indexed function is called with the frame.
pub fn transform_agent_dispatch(
    child_type: u32,
    body_b_type: u32,
    table: &[u8],
    functions: &[usize],
    combine_transforms: &mut dyn FnMut(),
    call: &mut dyn FnMut(usize),
) {
    combine_transforms();
    let index = ((child_type + 13) << 5) + body_b_type;
    let agent = table[index as usize];
    let function = functions[agent as usize];
    call(function);
}

/// One insertable key.
#[derive(Clone, Copy, Default)]
pub struct InsertKey {
    pub time: f32,
    pub position: [f32; 3],
}

/// Insert a key at its sorted position: the position is sampled from the
/// old array before the insertion, the count grows, and the old array is
/// deallocated (from its header offset, folded into the seam). Returns
/// false when the time is not insertable.
pub fn key_insert(
    keys: &mut Vec<InsertKey>,
    count: &mut u32,
    time: f32,
    find_index: &mut dyn FnMut(f32, &[InsertKey], u32) -> Option<u32>,
    get_pos: &mut dyn FnMut(f32, &[InsertKey], u32) -> [f32; 3],
    deallocate_old: &mut dyn FnMut(),
) -> bool {
    match find_index(time, keys, *count) {
        Some(index) => {
            let pos = get_pos(time, keys, *count);
            keys.insert(
                index as usize,
                InsertKey {
                    time,
                    position: pos,
                },
            );
            *count += 1;
            deallocate_old();
            true
        }
        None => false,
    }
}

/// Container value sync: when the source and destination times differ,
/// the change callback fires with the source value word and tail, and the
/// value block is copied across (offsets 0x3010 to 0x1010); the source tag
/// word is always written; a present output receives 0x1008 bytes from
/// destination + 4.
pub fn container_value_sync(
    source: &mut [u8],
    dest: &[u8],
    dest_block: &mut [u8],
    tag: u32,
    output: Option<&mut [u8]>,
    on_value_change: &mut dyn FnMut(u32, &[u8]),
    copy_block: &mut dyn FnMut(&[u8], &mut [u8]),
) {
    let source_time = f32::from_le_bytes(source[0x3030..0x3034].try_into().unwrap());
    let dest_time = f32::from_le_bytes(dest[0x1030..0x1034].try_into().unwrap());
    if source_time != dest_time {
        let value = u32::from_le_bytes(source[4..8].try_into().unwrap());
        on_value_change(value, &source[0x3050..]);
        copy_block(&source[0x3010..], dest_block);
    }
    source[0..4].copy_from_slice(&tag.to_le_bytes());
    if let Some(out) = output {
        out[..0x1008].copy_from_slice(&dest[4..4 + 0x1008]);
    }
}

/// TOI body check: builds the separation projections, rejects on the
/// gap and on the two global-constant conditions, and otherwise reports
/// whether body A's w speed exceeds body B's minus the speed-scaled
/// displacement (the displacement factor is a global double, passed in).
#[allow(clippy::too_many_arguments)]
pub fn toi_body_check(
    b_pos: &[f32; 4],
    b_dir: &[f32; 4],
    a_pos: &[f32; 4],
    a_dir: &[f32; 4],
    tolerance: f32,
    speed: f32,
    bias: f32,
    b_unk20: u32,
    const_a: f32,
    const_b: f32,
    const_c: f32,
    factor: f64,
) -> i32 {
    let d = [
        b_pos[0] - a_pos[0],
        b_pos[1] - a_pos[1],
        b_pos[2] - a_pos[2],
    ];
    let wx = d[0] * a_dir[0] + d[1] * a_dir[1] + d[2] * a_dir[2];
    let wy = d[0] * b_dir[0] + d[1] * b_dir[1] + d[2] * b_dir[2];
    let dot = b_dir[0] * a_dir[0] + b_dir[1] * a_dir[1] + b_dir[2] * a_dir[2];
    let nv = -wy;
    let x = nv + (dot - 1.0) * tolerance;
    let y = (dot - 1.0) * tolerance + wx;
    let g = tolerance + bias;
    if x > g {
        return 0;
    }
    if dot > const_a && b_unk20 == 0xffff {
        return 0;
    }
    if b_unk20 == 0xffff {
        if dot < const_b {
            if x + y < const_c {
                if b_dir[3] + a_dir[3] < 2.0 * -g {
                    return 2;
                }
            }
        }
    }
    let mut displacement = 0.0f32;
    if b_unk20 != 0xffff {
        displacement = (speed as f64 * factor) as f32;
    }
    if !(a_dir[3] <= b_dir[3] - displacement) {
        1
    } else {
        0
    }
}

/// Destination pair record for the machine pair setup.
#[derive(Clone, Copy, Default)]
pub struct PairDest {
    pub pair_a: usize,
    pub pair_b: usize,
    pub unk08: usize,
    pub unk0c: usize,
}

/// Result record for the machine pair setup.
#[derive(Clone, Copy, Default)]
pub struct PairResult {
    pub unk00: usize,
    pub unk04: usize,
    pub unk08: usize,
    pub unk0c: usize,
}

/// Machine pair setup: both source transforms are converted into the
/// destination at +0x20 and +0x60 with the shared value, the result
/// record is wired (destination, node at +0x10, source fields), the
/// destination adopts the first source's pair and pointers, the node (when
/// present) receives the second source and the +0x60 pointer, and the
/// relative transform of the two converted transforms finishes the setup.
#[allow(clippy::too_many_arguments)]
pub fn machine_pair_setup(
    dest_id: usize,
    dest: &mut PairDest,
    result: &mut PairResult,
    src00_pair: (usize, usize),
    src00: usize,
    src04: usize,
    src08: usize,
    src0c: usize,
    value: f32,
    transform_addr_a: usize,
    transform_addr_b: usize,
    node_present: bool,
    node_unk08_out: &mut usize,
    node_unk0c_out: &mut usize,
    transform_pair: &mut dyn FnMut(usize, f32, usize),
    relative: &mut dyn FnMut(usize, usize),
) {
    let first = dest_id + 0x20;
    transform_pair(transform_addr_a, value, first);
    let p = dest_id + 0x60;
    transform_pair(transform_addr_b, value, p);
    let node = dest_id + 0x10;
    result.unk00 = dest_id;
    result.unk04 = node;
    result.unk0c = src0c;
    result.unk08 = src08;
    dest.pair_a = src00_pair.0;
    dest.pair_b = src00_pair.1;
    dest.unk0c = src00;
    dest.unk08 = first;
    if node_present {
        *node_unk0c_out = src04;
        *node_unk08_out = p;
    }
    relative(first, p);
}

/// Sector log walk over the machine byte-code: the pointer table is
/// logged unless the header's top flag is set; then sectors are processed
/// in order — each sector is logged, and its entries dispatch through the
/// function table (index from entry byte 1) with entry sizes 0x10 (opcodes
/// 2, 3, 6) or 0x20 (opcodes 4, 5, which fall through), opcode 0 advancing
/// by entry byte 3, opcode 1 returning, and opcodes above 6 skipping to
/// the end check, exactly as written. The original walks off the sector
/// array when no terminator appears; the port stops at the slice end.
pub fn machine_util_sector_log(
    flags: u32,
    count: u32,
    sectors: &[Vec<u8>],
    log: &mut dyn FnMut(&str, u32, u32),
    entry_fn: &mut dyn FnMut(u8) -> Option<usize>,
    call_entry: &mut dyn FnMut(usize, usize, usize),
) {
    if flags & 0x8000_0000 == 0 {
        log("SectorPtrs", count * 4, (flags & 0x3fff_ffff) * 4);
    }
    let mut sector_idx = 0usize;
    'refill: loop {
        if sector_idx >= sectors.len() {
            return;
        }
        let sector = &sectors[sector_idx];
        sector_idx += 1;
        let size_word = u32::from_le_bytes(sector[0..4].try_into().unwrap());
        let mut p = 0x10usize;
        let end = (size_word + 0x10) as usize;
        log("Sector", size_word + 0x10, 0x200);
        loop {
            let mut off = 0x10usize;
            let opcode = sector[p] as u32;
            if opcode <= 6 {
                match opcode {
                    1 => return,
                    4 | 5 => {
                        off = 0x20;
                        if let Some(f) = entry_fn(sector[p + 1]) {
                            call_entry(f, p, p + off);
                        }
                        p += sector[p + 3] as usize;
                    }
                    2 | 3 | 6 => {
                        if let Some(f) = entry_fn(sector[p + 1]) {
                            call_entry(f, p, p + off);
                        }
                        p += sector[p + 3] as usize;
                    }
                    _ => {
                        p += sector[p + 3] as usize;
                    }
                }
            }
            if !(p < end) {
                break;
            }
        }
        continue 'refill;
    }
}

/// NN machine record walk: each record's byte chain is walked by its
/// byte-3 strides; the last record's limit is base + position, every other
/// record's limit is position + 0x200. Addresses are offsets into the
/// stream buffer.
pub fn nn_machine_record_walk(base: usize, records: &[usize], count: i32, stream: &[u8]) {
    let mut i = 0i32;
    if count > 0 {
        let mut rec_idx = 0usize;
        loop {
            let pos = records[rec_idx];
            rec_idx += 1;
            i += 1;
            let limit = if i == count {
                base + pos
            } else {
                pos + 0x200
            };
            let mut p = pos;
            while p < limit {
                p += stream[p + 3] as usize;
            }
            if i >= count {
                break;
            }
        }
    }
}

/// NN machine pair setup: both swept transforms are copied into the temp
/// transforms with the step start, the output adopts the temp bodies and
/// the input's manager and context, both temp bodies receive their
/// shapes and keys and are constructed in place, and the relative
/// transform of the temp transforms is computed last.
#[allow(clippy::too_many_arguments)]
pub fn nn_machine_pair_setup(
    manager: usize,
    context: usize,
    step_start: usize,
    temp_ta: usize,
    temp_tb: usize,
    temp_a: usize,
    temp_b: usize,
    swept_transform: &mut dyn FnMut(bool) -> usize,
    copy_transform: &mut dyn FnMut(usize, usize, usize),
    get_shape: &mut dyn FnMut(bool) -> (usize, u32),
    set_shape_key: &mut dyn FnMut(bool, usize, u32),
    construct_body: &mut dyn FnMut(bool),
    relative: &mut dyn FnMut(usize, usize),
    out: &mut (usize, usize, usize, usize),
) {
    copy_transform(swept_transform(true), step_start, temp_ta);
    copy_transform(swept_transform(false), step_start, temp_tb);
    out.0 = temp_a;
    out.1 = temp_b;
    out.2 = manager;
    out.3 = context;
    let (shape_a, key_a) = get_shape(true);
    set_shape_key(true, shape_a, key_a);
    let (shape_b, key_b) = get_shape(false);
    set_shape_key(false, shape_b, key_b);
    construct_body(true);
    construct_body(false);
    relative(temp_ta, temp_tb);
}

/// NN pool state.
#[derive(Default)]
pub struct NnPool {
    pub blocks: Vec<usize>,
    pub used: i32,
    pub cap: u32,
    pub size: u32,
}

/// One NN pool entry (0x80 bytes of payload plus fixup fields).
#[derive(Clone, Copy, Default)]
pub struct NnEntry {
    pub idx_a: u16,
    pub idx_b: u16,
    pub owner_a: usize,
    pub owner_b: usize,
    pub data: [u32; 28],
}

/// NN machine pool pop: the last entry of the last block is copied to the
/// destination (when different) and both owners' slots are re-pointed at
/// it; the used count drops by 0x80, an emptied block is freed (0x200,
/// 0x27) and the used count resets to 0x200; the block array's reserve
/// rule runs afterwards (next power of two over size + 3, applied only
/// when it is positive and below the current masked capacity).
#[allow(clippy::too_many_arguments)]
pub fn nn_machine_pool_pop(
    pool: &mut NnPool,
    dest: &mut NnEntry,
    dest_id: usize,
    read_entry: &mut dyn FnMut(usize) -> NnEntry,
    set_slot: &mut dyn FnMut(usize, u16, usize),
    free_block: &mut dyn FnMut(usize, u32, u32),
    resize_blocks: &mut dyn FnMut(i32, bool),
) {
    let block = *pool.blocks.last().unwrap_or(&0);
    let src_addr = (block as i32 + pool.used - 0x80) as usize;
    if dest_id != src_addr {
        let src = read_entry(src_addr);
        *dest = src;
        let a = dest.idx_a;
        let b = dest.idx_b;
        set_slot(dest.owner_a, a, dest_id);
        set_slot(dest.owner_b, b, dest_id);
    }
    pool.used -= 0x80;
    if pool.used == 0 {
        let block = pool.blocks.pop().unwrap_or(0);
        free_block(block, 0x200, 0x27);
        pool.used = 0x200;
    }
    if pool.cap & 0x8000_0000 == 0 {
        let mut n = pool.size + 3;
        n |= n >> 16;
        n |= n >> 8;
        n |= n >> 4;
        n |= n >> 2;
        n |= n >> 1;
        let new_cap = (n + 1) as i32;
        if new_cap < 1 {
            resize_blocks(1, true);
        } else if new_cap < (pool.cap & 0x3fff_ffff) as i32 {
            resize_blocks(new_cap, false);
        }
    }
}

/// Pred-GSK cylinder mask state.
#[derive(Clone, Copy, Default)]
pub struct PredGskState {
    pub slot_ids: [u16; 4],
    pub edge_index: u8,
    pub item_count: u32,
}

/// Pred-GSK cylinder mask update: with a head node, slot zero toggles
/// between 0 and 0x10 by its bit 7; an edge index above 1 forces the
/// 0x10/0 pair and index 3 folds slot 3 into slot 2 with the index
/// becoming 2. With a nonzero second integer, the same toggle/force pair
/// applies at the current edge index, driven by the item count.
pub fn predgsk_cylinder_mask(state: &mut PredGskState, head_present: bool, second_integer: i32) {
    if head_present {
        state.slot_ids[0] = ((1 - ((state.slot_ids[0] >> 7) & 1)) << 4) as u16;
        let idx = state.edge_index;
        if idx > 1 {
            state.slot_ids[0] = 0x10;
            state.slot_ids[1] = 0;
            if idx == 3 {
                state.edge_index = 2;
                state.slot_ids[2] = state.slot_ids[3];
            }
        }
    }
    if second_integer != 0 {
        let idx = state.edge_index as usize;
        state.slot_ids[idx] = ((1 - ((state.slot_ids[idx] >> 7) & 1)) << 4) as u16;
        if state.item_count > 1 {
            state.slot_ids[idx] = 0x10;
            state.slot_ids[idx + 1] = 0;
            if state.item_count == 3 {
                state.item_count = 2;
            }
        }
    }
}

/// Sweep array state (pairs or plain values).
#[derive(Default)]
pub struct SweepArray {
    pub count: u32,
    pub cap: u32,
    pub pairs: Vec<(u32, u32)>,
    pub values: Vec<u16>,
}

/// Sweep pair add: an even other-word appends the (node, other) pair to
/// the pair array (growing by 8 when full); an odd other-word resolves a
/// per-node array at base + (other & ~1) + 4 and appends the value there
/// (growing by 2 when full).
#[allow(clippy::too_many_arguments)]
pub fn sweep_pair_add(
    node_word: u32,
    other_word: u32,
    value: u16,
    pair_arr_id: usize,
    pair_arr: &mut SweepArray,
    base: usize,
    get_arr: &mut dyn FnMut(usize) -> usize,
    arrays: &mut [SweepArray],
    grow: &mut dyn FnMut(usize, i32),
) {
    if other_word & 1 == 0 {
        if pair_arr.count as i32 == (pair_arr.cap & 0x3fff_ffff) as i32 {
            grow(pair_arr_id, 8);
        }
        let idx = pair_arr.count;
        pair_arr.pairs.push((node_word, other_word));
        pair_arr.count = idx + 1;
    } else {
        let arr_id = get_arr(base + (other_word & 0xffff_fffe) as usize + 4);
        let arr = &mut arrays[arr_id];
        if arr.count as i32 == (arr.cap & 0x3fff_ffff) as i32 {
            grow(arr_id, 2);
        }
        let idx = arr.count;
        arr.values.push(value);
        arr.count = idx + 1;
    }
}

/// One sweep box.
#[derive(Clone, Copy, Default)]
pub struct SweepBox {
    pub lo: [i32; 3],
    pub hi: [u32; 3],
}

/// Sweep target update: per handle, the bounds pair is quantized — lows
/// are (lo >> 15) with the low bit cleared afterwards, highs are
/// (hi >> 15) incremented unless 0xffff and then forced odd — in the
/// original's three separate passes, and the three axis updates run in
/// order.
pub fn sweep_target_update(
    handles: &[u32],
    boxes: &[SweepBox],
    update_axis: &mut dyn FnMut(i32, u32, u16, u16),
) {
    for (i, handle) in handles.iter().enumerate() {
        let bx = &boxes[i];
        let mut low = [0u16; 3];
        let mut high = [0u16; 3];
        for k in 0..3 {
            low[k] = (bx.lo[k] >> 15) as u16;
        }
        for k in 0..3 {
            let mut v = bx.hi[k] >> 15;
            if v != 0xffff {
                v += 1;
            }
            high[k] = (v | 1) as u16;
        }
        for k in 0..3 {
            low[k] &= 0xfffe;
        }
        for axis in 0..3 {
            update_axis(axis, *handle, low[axis as usize], high[axis as usize]);
        }
    }
}

/// Dispatcher record storage and tail counters.
#[derive(Default)]
pub struct DispatcherRecords {
    pub count: i32,
    pub records: Vec<[u32; 5]>,
    pub flag_1e38: i32,
    pub flag_1e30: i32,
    pub flag_1e3c: i32,
    pub flag_1e34: i32,
}

/// Dispatcher add record: the record is stored at the current count; the
/// primary table registers with index 1 and the secondary with the count;
/// a nonzero record flag byte adds the two extra registrations; the count
/// increments last. Register arguments are (table, index, a2, a3, a2, a3,
/// flag) with a trailing zero in the original.
pub fn dispatcher_add_record(
    d: &mut DispatcherRecords,
    record: &[u32; 5],
    record_flag: u8,
    a2: i32,
    a3: i32,
    register: &mut dyn FnMut(i32, i32, i32, i32, i32, i32, i32),
) {
    let idx = d.count;
    d.records.push(*record);
    register(0xeb0, 1, a2, a3, a2, a3, d.flag_1e38);
    register(0x1a0, idx, a2, a3, a2, a3, d.flag_1e30);
    if record_flag != 0 {
        register(0x12b0, 1, a2, a3, a2, a3, d.flag_1e3c);
        register(0x5a0, idx, a2, a3, a2, a3, d.flag_1e34);
    }
    d.count += 1;
}

/// Dispatcher add spawn entry: the record is stored, the 0x1a0 table
/// registers with the current count, and the request's extra flag adds
/// the 0x5a0 registration; the count increments last.
pub fn dispatcher_add_spawn_entry(
    d: &mut DispatcherRecords,
    record: &[u32; 5],
    record_flag: u8,
    a: i32,
    b: i32,
    register: &mut dyn FnMut(i32, i32, i32, i32, i32, i32, i32),
) {
    let idx = d.count;
    d.records.push(*record);
    register(0x1a0, idx, a, b, a, b, d.flag_1e30);
    if record_flag != 0 {
        register(0x5a0, idx, a, b, a, b, d.flag_1e34);
    }
    d.count += 1;
}

/// Dispatcher entry storage for the full add-entry form.
#[derive(Default)]
pub struct DispatcherEntries {
    pub count: i32,
    pub entries: Vec<([u32; 16], u32)>,
    pub flag_1e38: i32,
    pub flag_1e3c: i32,
    pub flag_byte: u8,
}

/// Dispatcher add entry (full form): the dirty byte is set; when the two
/// types differ and the source's b31 is clear, a mirrored entry (u40 = 2)
/// is stored and registered with swapped types (plus the extra table when
/// b30 is set) before u40 becomes 1; the main entry is stored only when
/// b32 is clear (otherwise the index is count - 1); the main registration
/// follows. Returns the main index.
#[allow(clippy::too_many_arguments)]
pub fn dispatcher_add_entry_full(
    d: &mut DispatcherEntries,
    src: [u32; 16],
    src_b30: u8,
    src_b31: u8,
    src_b32: u8,
    a2: i32,
    a3: i32,
    register: &mut dyn FnMut(i32, i32, i32, i32, i32, i32, i32),
) -> i32 {
    d.flag_byte = 1;
    let mut u40 = 0u32;
    if a2 != a3 && src_b31 == 0 {
        u40 = 2;
        d.entries.push((src, u40));
        register(0xeb0, d.count, a3, a2, a3, a2, d.flag_1e38);
        if src_b30 != 0 {
            register(0x12b0, d.count, a3, a2, a3, a2, d.flag_1e3c);
        }
        d.count += 1;
        u40 = 1;
    }
    let idx;
    if src_b32 == 0 {
        idx = d.count;
        d.count = idx + 1;
        d.entries.push((src, u40));
    } else {
        idx = d.count - 1;
    }
    register(0xeb0, idx, a2, a3, a2, a3, d.flag_1e38);
    if src_b30 != 0 {
        register(0x12b0, idx, a2, a3, a2, a3, d.flag_1e3c);
    }
    idx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cylinder_mask_toggle() {
        let mut s = PredGskState {
            slot_ids: [0x80, 0, 0, 5],
            edge_index: 3,
            item_count: 0,
        };
        predgsk_cylinder_mask(&mut s, true, 0);
        assert_eq!(s.slot_ids[0], 0x10);
        assert_eq!(s.slot_ids[1], 0);
        assert_eq!(s.edge_index, 2);
        assert_eq!(s.slot_ids[2], 5);
    }

    #[test]
    fn sweep_bounds_quantize() {
        let handles = [7u32];
        let boxes = [SweepBox {
            lo: [0x8000, -1, 0],
            hi: [0x7fff, 0xffff_0000, 3],
        }];
        let mut seen: Vec<(i32, u32, u16, u16)> = Vec::new();
        sweep_target_update(&handles, &boxes, &mut |axis, idx, lo, hi| {
            seen.push((axis, idx, lo, hi));
        });
        assert_eq!(seen.len(), 3);
        assert_eq!(seen[0], (0, 7, 0, 1));
        assert_eq!(seen[1].2, 0xfffe);
        assert_eq!(seen[1].3, 0xffff);
    }

    #[test]
    fn dispatcher_full_mirror() {
        let mut d = DispatcherEntries::default();
        let mut regs = 0;
        let idx = dispatcher_add_entry_full(
            &mut d,
            [0; 16],
            0,
            0,
            0,
            3,
            5,
            &mut |_, _, _, _, _, _, _| regs += 1,
        );
        assert_eq!(idx, 1);
        assert_eq!(d.count, 2);
        assert_eq!(d.entries.len(), 2);
        assert_eq!(d.entries[0].1, 2);
        assert_eq!(d.entries[1].1, 1);
        assert_eq!(regs, 2);
    }
}
