//! NB5 segment C drafts: phantom dispatch, broadphase sweep helpers,
//! agent factories and assorted collide utilities. Unported callees
//! are seam closures; byte-level canon accesses use explicit offsets
//! on slices.

/// A staged-copy record: sixteen matrix words plus tail fields,
/// copied through a volatile staging block (the float-double-float
/// round trips in the original are exact).
#[derive(Clone, Copy, Default, PartialEq)]
pub struct StagedRecord {
    pub rows: [f32; 16],
    pub blk: i32,
    pub tail4: [f32; 4],
    pub tail3: [f32; 3],
    pub bytes: [u8; 3],
}

pub fn record_copy_from(dst: &mut StagedRecord, src: &StagedRecord) {
    let mut stage = [0i32; 16];
    for i in 0..16 {
        stage[i] = src.rows[i].to_bits() as i32;
    }
    let first = f32::from_bits(stage[0] as u32) as f64;
    let tail_word = stage[15];
    dst.rows[0] = first as f32;
    let second = f32::from_bits(stage[1] as u32) as f64;
    stage[15] = tail_word;
    dst.rows[1] = second as f32;
    for i in 2..16 {
        dst.rows[i] = f32::from_bits(stage[i] as u32);
    }
    dst.blk = src.blk;
    dst.tail4 = src.tail4;
    dst.tail3 = src.tail3;
    dst.bytes = src.bytes;
}

/// Builds a local collector record (a global table token in the
/// second word, the fourth argument in the third) and forwards the
/// first two arguments swapped, with the count, to the agent call.
pub fn run_symmetric_flip_collector(
    arg1: i32,
    arg2: i32,
    arg3: i32,
    arg4: i32,
    table_token: u32,
    call: &mut dyn FnMut(i32, i32, i32, (u32, i32)),
) {
    let local = (table_token, arg4);
    call(arg2, arg1, arg3, local);
}

/// Dispatches collision agents for the phantom's detail list in
/// reverse order; a missing input falls back to the world's input
/// token.
pub fn dispatch_collision_agents(
    element_count: i32,
    details: &[(i32, i32)],
    input: Option<i32>,
    world_input: i32,
    self_collidable: i32,
    process: &mut dyn FnMut(i32, i32, i32),
) {
    let input = input.unwrap_or(world_input);
    let mut i = element_count - 1;
    while i >= 0 {
        let detail = details[i as usize];
        process(self_collidable, detail.1, input);
        i -= 1;
    }
}

/// Linear membership test over a collidable id list.
pub fn contains_collidable(ids: &[i32], collidable: i32) -> bool {
    for &id in ids {
        if id == collidable {
            return true;
        }
    }
    false
}

/// Copies the 80-byte broadphase state block, builds the query
/// record (type 1, world token) and invokes each pair's handler.
pub fn query_collision_details(
    fill_buffer: &mut dyn FnMut(&mut [i32; 20]),
    world_token: i32,
    pairs: &[i32],
    self_base: i32,
    invoke: &mut dyn FnMut(i32, i32, i32, i32),
) {
    let mut buffer = [0i32; 20];
    fill_buffer(&mut buffer);
    let _ = &buffer;
    for &pair in pairs {
        invoke(self_base, pair, 1, world_token);
    }
}

/// Reports the phantom's memory usage to a statistics collector:
/// begin, base report, array memory (element counts scaled by eight)
/// when the capacity is not locally owned, one child entry per
/// detail, end.
pub fn phantom_add_to_collector(
    capacity: u32,
    count: i32,
    agents: &[i32],
    begin: &mut dyn FnMut(),
    base_report: &mut dyn FnMut(),
    memory: &mut dyn FnMut(i32, i32),
    child: &mut dyn FnMut(i32),
    end: &mut dyn FnMut(),
) {
    begin();
    base_report();
    if capacity & 0x8000_0000 == 0 {
        let mut allocated = (capacity & 0x3fff_ffff) as i32;
        allocated += allocated;
        allocated += allocated;
        allocated += allocated;
        let mut used = count;
        used += used;
        used += used;
        used += used;
        memory(used, allocated);
    }
    for i in 0..count {
        child(agents[i as usize]);
    }
    end();
}

/// Linear membership test over an item pointer list.
pub fn contains_item(items: &[usize], item: usize) -> bool {
    for &it in items {
        if it == item {
            return true;
        }
    }
    false
}

/// Dispatches overlap agents in reverse order through the
/// dispatcher's type-pair table; a missing input falls back to the
/// world's input token.
pub fn dispatch_overlaps(
    overlaps: &[i32],
    input: Option<i32>,
    world_input: i32,
    self_shape_type: i32,
    self_collidable: i32,
    agent_call: &mut dyn FnMut(i32, i32, i32, i32),
) {
    let input = input.unwrap_or(world_input);
    let mut i = overlaps.len() as i32 - 1;
    while i >= 0 {
        agent_call(self_collidable, overlaps[i as usize], input, self_shape_type);
        i -= 1;
    }
}

/// Queries penetrations over the detail list in reverse order,
/// stopping as soon as the collector reports a hit distance.
pub fn query_penetrations(
    detail_types: &[i32],
    self_shape_type: i32,
    query: &mut dyn FnMut(i32, i32) -> f32,
) {
    let mut i = detail_types.len() as i32 - 1;
    while i >= 0 {
        let hit = query(self_shape_type, detail_types[i as usize]);
        if hit != 0.0 {
            break;
        }
        i -= 1;
    }
}

/// A reference record: tag word and self-relative offset.
#[derive(Clone, Copy, Default)]
pub struct RefRecord {
    pub tag: i32,
    pub off: i32,
}

/// For each pair member whose tag is 2, resolves its dispatch target
/// (base plus the signed byte at base+0x10) and calls it with the
/// other member's object pointer.
pub fn dispatch_pair_targets(
    arena: &[u8],
    first: RefRecord,
    second: RefRecord,
    first_addr: usize,
    second_addr: usize,
    call: &mut dyn FnMut(usize, usize),
) {
    if first.tag == 2 {
        let base = (first_addr as i32 + first.off) as usize;
        let rel = arena[base + 0x10] as i8 as i32;
        let target = (base as i32 + rel) as usize;
        let arg = (second_addr as i32 + second.off) as usize;
        call(target, arg);
    }
    if second.tag == 2 {
        let base = (second_addr as i32 + second.off) as usize;
        let rel = arena[base + 0x10] as i8 as i32;
        let target = (base as i32 + rel) as usize;
        let arg = (first_addr as i32 + first.off) as usize;
        call(target, arg);
    }
}

/// Routes a save-contact-points item to its registered agent
/// function: payload offset by item type (0x20 / 0x30), rejecting
/// when the entry's agent id mismatches or the expected id is zero.
pub fn dispatch_item_to_agent(
    expected: i32,
    entries: &[(i32, i32)],
    item_type: i32,
    edge_index: i32,
    arg1: i32,
    arg2: i32,
    agent_id_of: &mut dyn FnMut(i32) -> i32,
    call: &mut dyn FnMut(i32, i32, i32, i32),
) -> i32 {
    let data_off = match item_type {
        2 => 0x20,
        4 => 0x30,
        _ => return 1,
    };
    let entry = entries[edge_index as usize];
    if agent_id_of(entry.0) != expected || expected == 0 {
        return 1;
    }
    call(entry.1, data_off, arg1, arg2);
    0
}

/// The write-back dispatch instruction handler, per the ledger
/// trace: payload offset by instruction type, agent-id check, then
/// per-kind handling — copy the 104-byte source block and stamp the
/// two source bytes for kinds 1-8; kinds 5-8 recurse into the
/// node-tree copy with a reset destination block (kind 5 allocates
/// it, and returns early when the payload flag bit 0x20 is set).
pub fn dispatch_instruction(
    source: &[u8],
    kind: i32,
    instruction: &mut [u8],
    registry: &[u8],
    agent_id_of: &mut dyn FnMut(&[u8], usize) -> i32,
    copy_block: &mut dyn FnMut(&mut [u8], usize, &[u8], usize),
    alloc_block: &mut dyn FnMut(&[u8], &[u8]) -> i32,
    copy_tree: &mut dyn FnMut(i32) -> i32,
) -> i32 {
    let payload_off = match instruction[0] {
        2 => 32usize,
        4 => 48usize,
        _ => return 1,
    };
    let entry_word = (instruction[1] as usize) * 80 + 0x16dc;
    if agent_id_of(registry, entry_word) != kind {
        return 1;
    }
    match kind {
        1 | 2 | 3 | 4 => {
            copy_block(instruction, 24, source, 140);
            instruction[2] = source[118];
            instruction[3] = source[119];
            0
        }
        5 => {
            copy_block(instruction, 24, source, 140);
            instruction[2] = source[118];
            instruction[3] = source[119];
            if instruction[payload_off + 11] & 32 != 0 {
                return 0;
            }
            let block = alloc_block(instruction, &instruction[payload_off..]);
            copy_tree(block)
        }
        6 | 7 | 8 => {
            copy_block(instruction, 24, source, 140);
            copy_tree(payload_off as i32)
        }
        _ => 1,
    }
}

/// Runs a callable with a freshly built local context record whose
/// first word is the context table token.
pub fn run_with_local_context(
    first: i32,
    second: i32,
    third: i32,
    table_token: u32,
    call: &mut dyn FnMut(i32, i32, i32, u32),
) {
    call(first, second, third, table_token);
}

/// Agent factory: with a contact manager, the filter verdict picks
/// the agent kind (0 symmetric, 1 alternate, 2 predictive); without
/// one the alternate kind is built directly. Returns a kind token,
/// or -1 when the verdict has no agent.
pub fn create_convex_list_agent(
    has_manager: bool,
    should_collide: &mut dyn FnMut() -> i32,
    make: &mut dyn FnMut(i32, bool) -> i32,
) -> i32 {
    if has_manager {
        match should_collide() {
            0 => return make(0, true),
            1 => return make(1, true),
            2 => return make(2, true),
            _ => return -1,
        }
    }
    make(1, false)
}

/// Adds a point's parallel-axis contribution to a 4x4 inertia
/// tensor stored as sixteen floats.
pub fn add_inertia_tensor(p: &[f32; 3], scale: f32, m: &mut [f32; 16]) {
    m[0] = m[0] + scale * (p[1] * p[1] + p[2] * p[2]);
    m[5] = (p[0] * p[0] + p[2] * p[2]) * scale + m[5];
    m[10] = (p[0] * p[0] + p[1] * p[1]) * scale + m[10];
    let mut off = m[1] - p[0] * scale * p[1];
    m[1] = off;
    m[4] = off;
    off = m[6] - p[1] * scale * p[2];
    m[6] = off;
    m[9] = off;
    off = m[8] - p[0] * (p[2] * scale);
    m[8] = off;
    m[2] = off;
}

/// Scales a filter value and stores it back through the setter.
pub fn scale_value(value: u32, scale: f32, set: &mut dyn FnMut(f32)) {
    set(value as f32 * scale);
}

/// Zeroes a 3x4 matrix and sets its diagonal to the largest of the
/// three diagonal entries (each maximum taken through the shared
/// max helper).
pub fn set_diagonal(m: &mut [f32; 12], max_into: &mut dyn FnMut(f32, f32) -> f32) {
    let mut selected = max_into(m[0], m[5]);
    selected = max_into(selected, m[10]);
    for v in m.iter_mut() {
        *v = 0.0;
    }
    m[0] = selected;
    m[5] = selected;
    m[10] = selected;
}

/// Processes both children of a bv shape through the collectors:
/// child A (key -1) always, child B (key 0) when the second
/// collector exists.
pub fn process_shape_children(
    child_a: i32,
    child_b: i32,
    has_b: bool,
    process: &mut dyn FnMut(i32, i32, bool),
) {
    process(child_a, -1, true);
    if has_b {
        process(child_b, 0, false);
    }
}

fn read_i32(bytes: &[u8], off: usize) -> i32 {
    i32::from_le_bytes(bytes[off..off + 4].try_into().unwrap())
}

/// The bv construct helper: fills the argument record from the
/// three sources (assignment order per the original), resolves a
/// handler through the two-level table (the table base depends on a
/// flag word in the third argument), calls it and stores the
/// result. All pointers are offsets into one arena.
#[derive(Clone, Copy, Default)]
pub struct ConstructArgs {
    pub m00: i32,
    pub m04: i32,
    pub m08: i32,
    pub m0c: i32,
}

/// Returns (flag word at offset 6, table token, stored value,
/// handler result, trailing zero word).
pub fn bv_construct(
    arena: &[u8],
    a1_c: i32,
    a1_a: usize,
    a1_addr: i32,
    arg2: usize,
    arg3: usize,
    value: i32,
    table_token: u32,
    call: &mut dyn FnMut(i32, &ConstructArgs) -> i32,
) -> (u16, u32, i32, i32, i32) {
    let mut args = ConstructArgs::default();
    args.m08 = a1_c;
    let ebp0 = read_i32(arena, arg2) as usize;
    let cond = read_i32(arena, arg3 + 0x10);
    args.m0c = a1_addr;
    let y = read_i32(arena, a1_a + 0x10) as usize;
    let vt3 = read_i32(arena, arg3);
    args.m00 = y as i32;
    args.m04 = -1;
    let base = read_i32(arena, ebp0 + 0xc) as usize;
    let z = read_i32(arena, y + 0xc) as u32;
    let tab = if cond != 0 { vt3 + 0x5a0 } else { vt3 + 0x1a0 };
    let idx = arena[base + ((z << 5) as i32 + tab) as usize];
    let handler = read_i32(arena, (vt3 + 0x9a0) as usize + idx as usize * 20);
    let result = call(handler, &args);
    (1, table_token, value, result, 0)
}

/// Flips one bit in a word array.
pub fn toggle_bit(bit_index: i32, bits: &mut [i32]) {
    let idx = bit_index >> 5;
    let mask = 1i32 << (bit_index & 0x1f);
    bits[idx as usize] ^= mask;
}

/// A broadphase endpoint entry: sort key and value.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Endpoint {
    pub key: u16,
    pub value: i32,
    pub handle: u32,
}

/// Binary-then-linear lower bound over endpoint entries (8-byte
/// entries; the halving step uses the byte distance shifted by 3).
pub fn lower_bound_entry(entries: &[Endpoint], first: usize, last: usize, key: u16) -> usize {
    let mut first = first;
    let mut last = last;
    while (((last - first) * 4) & !3usize) > 0x40 {
        let middle = first + (((last - first) * 4) >> 3);
        if entries[middle].key < key {
            first = middle;
        } else {
            last = middle;
        }
    }
    while entries[first].key < key {
        first += 1;
    }
    first
}

/// Merges the sorted endpoint run with the appended run, writing
/// each placed endpoint's index into the cell table through the
/// per-axis offset table.
pub fn merge_endpoints(
    endpoints: &mut [Endpoint],
    scratch: &mut [Endpoint],
    cells: &mut [u8],
    count: i32,
    extra_count: i32,
    axis: u32,
    offset_table: &[u32],
) {
    for i in 0..count {
        scratch[i as usize] = endpoints[i as usize];
    }
    let mut last = 1i32;
    let mut b = count;
    let mut w = 1i32;
    let a = count - 1;
    let total = count + extra_count;
    let right_end = total;
    while scratch[last as usize].value < endpoints[b as usize].value {
        last += 1;
        w += 1;
    }
    if last < a && b < right_end {
        loop {
            if scratch[last as usize].value < endpoints[b as usize].value {
                endpoints[w as usize] = scratch[last as usize];
                let e = endpoints[w as usize];
                let slot = ((e.handle << 4) + offset_table[((e.value & 1) + 2 * axis as i32) as usize]) as usize;
                cells[slot..slot + 2].copy_from_slice(&(w as u16).to_le_bytes());
                last += 1;
                w += 1;
                if last >= a {
                    break;
                }
            } else {
                endpoints[w as usize] = endpoints[b as usize];
                let e = endpoints[w as usize];
                let slot = ((e.handle << 4) + offset_table[((e.value & 1) + 2 * axis as i32) as usize]) as usize;
                cells[slot..slot + 2].copy_from_slice(&(w as u16).to_le_bytes());
                b += 1;
                w += 1;
                if b >= right_end {
                    break;
                }
            }
        }
    }
    while b < right_end {
        endpoints[w as usize] = endpoints[b as usize];
        let e = endpoints[w as usize];
        let slot = ((e.handle << 4) + offset_table[((e.value & 1) + 2 * axis as i32) as usize]) as usize;
        cells[slot..slot + 2].copy_from_slice(&(w as u16).to_le_bytes());
        b += 1;
        w += 1;
    }
    while last <= a {
        endpoints[w as usize] = scratch[last as usize];
        let e = endpoints[w as usize];
        let slot = ((e.handle << 4) + offset_table[((e.value & 1) + 2 * axis as i32) as usize]) as usize;
        cells[slot..slot + 2].copy_from_slice(&(w as u16).to_le_bytes());
        last += 1;
        w += 1;
    }
}

/// Appends a pair of object ids (the words at offset 0xc of each
/// object) to a growable pair buffer.
pub fn append_pair_to_buffer(
    first: &[u8],
    second: &[u8],
    data: &mut Vec<[i32; 2]>,
    cap_flags: &mut u32,
    grow: &mut dyn FnMut(&mut Vec<[i32; 2]>, &mut u32),
) {
    if data.len() as u32 == (*cap_flags & 0x3fff_ffff) {
        grow(data, cap_flags);
    }
    let e = [read_i32(first, 0xc), read_i32(second, 0xc)];
    data.push(e);
}

/// Inserts a key pair into the sorted endpoint array, shifting
/// entries up; reports the two insertion indices.
pub fn insert_pair(
    entries: &mut Vec<Endpoint>,
    cap_flags: &mut u32,
    value: u32,
    key2: u16,
    key1: u16,
    grow: &mut dyn FnMut(&mut Vec<Endpoint>, &mut u32, i32),
) -> (u16, u16) {
    let n = entries.len() as i32 + 2;
    let cap = (*cap_flags & 0x3fff_ffff) as i32;
    if cap < n {
        let mut new_cap = cap + cap;
        if n >= new_cap {
            new_cap = n;
        }
        grow(entries, cap_flags, new_cap);
    }
    entries.resize(n as usize, Endpoint::default());
    let mut p = (n - 3) as usize;
    while key1 <= entries[p].key {
        let v = entries[p];
        entries[p + 2] = v;
        p -= 1;
    }
    entries[p + 2].key = key1;
    entries[p + 2].value = value as u16 as i32;
    let index1 = (p + 2) as u16;
    let mut q = p;
    while key2 < entries[q].key {
        let v = entries[q];
        entries[q + 1] = v;
        q -= 1;
    }
    entries[q + 1].value = value as u16 as i32;
    entries[q + 1].key = key2;
    let index2 = (q + 1) as u16;
    (index2, index1)
}

/// Quicksort comparing only the low 16 bits of each word.
pub fn quicksort_by_low_word(array: &mut [u32], lo: i32, hi: i32) {
    let mut lo = lo;
    let mut hi = hi;
    loop {
        let mut j = hi;
        let mut i = lo;
        let pivot = array[((i + j) >> 1) as usize];
        loop {
            while (array[i as usize] as u16) < (pivot as u16) {
                i += 1;
            }
            while (pivot as u16) < (array[j as usize] as u16) {
                j -= 1;
            }
            if j < i {
                break;
            }
            if j != i {
                let left = array[i as usize];
                let right = array[j as usize];
                array[j as usize] = left;
                array[i as usize] = right;
            }
            j -= 1;
            i += 1;
            if i > j {
                break;
            }
        }
        if lo < j {
            quicksort_by_low_word(array, lo, j);
        }
        if i >= hi {
            return;
        }
        lo = i;
    }
}

/// Collects the nonzero slot values of one range's references into
/// the output array.
pub fn collect_slot_values(
    ranges: &[(i32, i32)],
    refs: &[(usize, usize)],
    owners: &[Vec<Vec<i32>>],
    range: i32,
    slot: i32,
    out: &mut Vec<i32>,
    out_cap_flags: &mut u32,
    grow: &mut dyn FnMut(&mut Vec<i32>, &mut u32),
) {
    let r = ranges[range as usize];
    for i in 0..r.1 {
        let rf = refs[(r.0 + i) as usize];
        let v = owners[rf.0][rf.1][slot as usize];
        if v != 0 {
            if out.len() as u32 == (*out_cap_flags & 0x3fff_ffff) {
                grow(out, out_cap_flags);
            }
            out.push(v);
        }
    }
}

/// Checks the three sub-queries of a welding interface, toggling
/// the global flag off during the checks when it was set, and back
/// on afterwards. Writes the verdict through the result pointer.
pub fn check_sub_queries(
    key: i32,
    sub: i32,
    read_flag: &mut dyn FnMut() -> bool,
    write_flag: &mut dyn FnMut(bool),
    sub_query: &mut dyn FnMut(i32, i32, i32, &mut i32) -> bool,
) -> bool {
    let mut n = 0i32;
    let flag = read_flag();
    if flag {
        write_flag(false);
    }
    for i in 0..3 {
        if !sub_query(sub, key, i, &mut n) {
            return false;
        }
    }
    if flag {
        write_flag(true);
    }
    true
}

/// The 1-n machine entry-pair step: when the filter enables the
/// pair and an update function exists, fetch the child shape, build
/// the second body and call the update (argument order swapped for
/// agent types 3 and 5); the entry advances by its element count.
/// Otherwise the destroy function runs and the entry stays.
pub struct MachineEntry {
    pub key_a: u32,
    pub key_b: u32,
    pub element_count: i32,
    pub track_type: usize,
    pub agent_type: u8,
}

pub fn process_entry_pair(
    entry: &MachineEntry,
    filter_enabled: &mut dyn FnMut(u32) -> bool,
    has_update: bool,
    get_shape: &mut dyn FnMut(u32) -> i32,
    update: &mut dyn FnMut(i32, bool),
    destroy: &mut dyn FnMut(),
) -> i32 {
    if filter_enabled(entry.key_b) {
        if has_update {
            let child = get_shape(entry.key_b);
            let swapped = entry.agent_type == 3 || entry.agent_type == 5;
            update(child, swapped);
        }
        return entry.element_count;
    }
    destroy();
    0
}

/// The 1-n machine collision-entry step: like the entry-pair step
/// but fetching both child shapes (B first, then A) and building
/// both bodies before the update call.
pub fn process_collision_entry(
    entry: &MachineEntry,
    filter_enabled: &mut dyn FnMut(u32, u32) -> bool,
    has_update: bool,
    get_shape: &mut dyn FnMut(u32) -> i32,
    update: &mut dyn FnMut(i32, i32, bool),
    destroy: &mut dyn FnMut(),
) -> i32 {
    if filter_enabled(entry.key_a, entry.key_b) {
        if has_update {
            let shape_b = get_shape(entry.key_b);
            let shape_a = get_shape(entry.key_a);
            let swapped = entry.agent_type == 3 || entry.agent_type == 5;
            update(shape_b, shape_a, swapped);
        }
        return entry.element_count;
    }
    destroy();
    0
}

/// Forwards to the stream dispatch with a call-data record holding
/// the fourth argument, a global bound token and a descriptor
/// token.
pub fn dispatch_with_bound_data(
    first: i32,
    second: i32,
    third: u32,
    fourth: u32,
    bound_token: u32,
    descriptor_token: u32,
    call: &mut dyn FnMut(i32, i32, u32, (u32, u32, u32)),
) {
    call(second, first, third, (fourth, bound_token, descriptor_token));
}

/// Calls the object's target handler with the first two arguments
/// swapped.
pub fn call_target(
    arg0: u32,
    arg1: u32,
    arg2: u32,
    arg3: u32,
    call: &mut dyn FnMut(i32, i32, i32, i32) -> u32,
) -> i32 {
    call(arg1 as i32, arg0 as i32, arg2 as i32, arg3 as i32) as i32
}

/// Calls the child-processing routine unless the object's flag byte
/// at offset 0xb has bit 0x20 set.
pub fn call_if_not_flagged(obj: &[u8], c: i32, call: &mut dyn FnMut(i32, i32)) {
    if obj[0xb] & 0x20 == 0 {
        call(0x10, c);
    }
}

/// Dispatches the input record, then sets bit 0x20 and clears bit
/// 0x40 of the flag byte at offset 0xb.
pub fn set_flag_and_call(arg1: i32, arg2: i32, obj: &mut [u8], dispatch: &mut dyn FnMut(i32, i32)) {
    dispatch(arg1, arg2);
    obj[0xb] = (obj[0xb] & 0xbf) | 0x20;
}

/// Registers the agent3 entries: builds the function table, then
/// adds entries for type pairs (1, 0x15) and (0x15, 0x15).
pub fn register_agent3_entries(
    build: &mut dyn FnMut() -> i32,
    add_entry: &mut dyn FnMut(i32, i32, i32),
) {
    let funcs = build();
    add_entry(funcs, 1, 0x15);
    add_entry(funcs, 0x15, 0x15);
}

/// A collision body view for the convex-list processor.
#[derive(Clone, Copy, Default)]
pub struct ListBody {
    pub shape_type: u8,
    pub shape: i32,
    pub motion: i32,
    pub key: i32,
}

/// Unwraps convex-list bodies (shape type 0x15): all cache vertices
/// of a side must share one shape key, otherwise the cache is
/// invalid and the call returns -1. Non-list bodies pass through.
/// Returns (result, invalid_cache_set).
pub fn process_convex_list_children(
    body_a: &ListBody,
    body_b: &ListBody,
    vertices: &[i32],
    dim_a: i32,
    dim_b: i32,
    get_shape: &mut dyn FnMut(i32, i32) -> i32,
    process: &mut dyn FnMut(&ListBody, &ListBody) -> u16,
) -> (u16, bool) {
    let mut wrap_a = *body_a;
    let mut wrap_b = *body_b;
    let mut use_a = body_a;
    let mut use_b = body_b;
    if body_a.shape_type == 0x15 {
        let key_a = vertices[0] >> 8;
        for i in 1..dim_a {
            if (vertices[i as usize] >> 8) != key_a {
                return (-1i16 as u16, true);
            }
        }
        let shape = get_shape(body_a.shape, key_a);
        wrap_a.key = key_a;
        wrap_a.motion = body_a.motion;
        wrap_a.shape = shape;
        use_a = &wrap_a;
    }
    if body_b.shape_type == 0x15 {
        let key_b = vertices[dim_a as usize] >> 8;
        for i in (dim_a + 1)..(dim_b + dim_a) {
            if (vertices[i as usize] >> 8) != key_b {
                return (-1i16 as u16, true);
            }
        }
        let shape = get_shape(body_b.shape, key_b);
        wrap_b.motion = body_b.motion;
        wrap_b.shape = shape;
        wrap_b.key = key_b;
        use_b = &wrap_b;
    }
    (process(use_a, use_b), false)
}

/// The bv-agent penetration query, per the ledger trace: profiled
/// sections around a child-shape pass — the contained shape is only
/// queried when the bounding-volume pass reports a hit, creating
/// the contained agent on first use.
pub fn bv_get_penetrations(
    has_agent: bool,
    bv_hit: &mut dyn FnMut() -> bool,
    create_agent: &mut dyn FnMut(),
    agent_query: &mut dyn FnMut(),
    profile: &mut dyn FnMut(&str),
) -> bool {
    profile("begin");
    let hit = bv_hit();
    let mut created = has_agent;
    if hit {
        profile("child");
        if !created {
            create_agent();
            created = true;
        }
        agent_query();
    }
    profile("end");
    created
}

/// The bv-agent shape check, per the ledger trace: builds the child
/// record from the shape, processes it, and on success resolves the
/// contained handler through the two-level table when not yet
/// cached, then processes with the caller's arguments.
pub fn bv_check_shape(
    parent: i32,
    shape_word: i32,
    shape_extra: i32,
    cached: Option<i32>,
    process_first: &mut dyn FnMut(i32, i32) -> bool,
    lookup: &mut dyn FnMut(i32) -> i32,
    process_second: &mut dyn FnMut(i32),
    profile: &mut dyn FnMut(&str),
) -> Option<i32> {
    profile("begin");
    let ok = process_first(parent, shape_word);
    let mut handler = cached;
    if ok {
        profile("child");
        if handler.is_none() {
            handler = Some(lookup(shape_extra));
        }
        process_second(handler.unwrap());
    }
    profile("end");
    handler
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inertia_diag() {
        let mut m = [0.0f32; 16];
        add_inertia_tensor(&[1.0, 2.0, 3.0], 2.0, &mut m);
        assert_eq!(m[0], 26.0);
        assert_eq!(m[5], 20.0);
        assert_eq!(m[10], 10.0);
        assert_eq!(m[1], -4.0);
        assert_eq!(m[6], -12.0);
        assert_eq!(m[8], -6.0);
    }

    #[test]
    fn bit_flip() {
        let mut bits = [0i32; 2];
        toggle_bit(33, &mut bits);
        assert_eq!(bits[1], 2);
        toggle_bit(33, &mut bits);
        assert_eq!(bits[1], 0);
    }

    #[test]
    fn low_word_sort() {
        let mut a = [0x0003_0002u32, 0x0001_0005, 0x0002_0001];
        quicksort_by_low_word(&mut a, 0, 2);
        assert_eq!(a, [0x0002_0001, 0x0003_0002, 0x0001_0005]);
    }
}
