//! NB5 segment E drafts, physics side: enum value reading, agent
//! creation, script handler registration, the collision dispatcher
//! registration recursion, world initialization order, multithreaded
//! job helpers, shape-collection iteration, the nn machine tables,
//! mesh triangle keys, the byte-array replace-or-append, skeleton
//! utilities, and the transform-collapse shape processing.
//! Unported callees are seam closures; byte-level canon accesses
//! use explicit offsets on slices.

fn read_u16(bytes: &[u8], off: usize) -> u16 {
    u16::from_le_bytes(bytes[off..off + 2].try_into().unwrap())
}

fn read_i32(bytes: &[u8], off: usize) -> i32 {
    i32::from_le_bytes(bytes[off..off + 4].try_into().unwrap())
}

fn read_f32(bytes: &[u8], off: usize) -> f32 {
    f32::from_le_bytes(bytes[off..off + 4].try_into().unwrap())
}

/// Reads a signed value of the size reported by the size getter
/// (queried per comparison, in trace order): 1 byte, 2 bytes or 4
/// bytes, sign-extended; any other size yields zero.
pub fn read_signed_value_by_size(data: &[u8], size: &mut dyn FnMut() -> i32) -> i32 {
    let _ = size();
    if size() == 1 {
        data[0] as i8 as i32
    } else if size() == 2 {
        i16::from_le_bytes(data[0..2].try_into().unwrap()) as i32
    } else if size() == 4 {
        read_i32(data, 0)
    } else {
        0
    }
}

/// A freshly allocated sphere-triangle agent record.
#[derive(Clone, Copy, Default)]
pub struct CreatedAgent {
    pub index0: u16,
    pub index1: u16,
    pub index2: u16,
    pub contact_manager: i32,
    pub memory_size: i32,
    pub reference_count: i32,
    pub table: u32,
    pub cache: [f32; 4],
}

/// Allocates the 0x28-byte agent, fills the default indices and
/// counts, installs the first table, initializes the cache from
/// the first body's shape data at +0x20, then installs the second
/// table.
pub fn create_target_agent(
    manager: i32,
    shape_words: &[u8],
    table1: u32,
    table2: u32,
    init_cache: &mut dyn FnMut(&[u8]) -> [f32; 4],
) -> CreatedAgent {
    let mut agent = CreatedAgent {
        index0: 0xffff,
        index1: 0xffff,
        index2: 0xffff,
        contact_manager: manager,
        memory_size: 0x28,
        reference_count: 1,
        table: table1,
        cache: [0.0; 4],
    };
    agent.cache = init_cache(&shape_words[0x20..]);
    agent.table = table2;
    agent
}

/// Builds a collector over the data value and runs the query with
/// the first two arguments swapped.
pub fn query_collector(arg1: i32, arg2: i32, arg3: i32, data: i32, query: &mut dyn FnMut(i32, i32, i32, i32)) {
    query(arg2, arg1, arg3, data);
}

/// Forwards four arguments to the target routine, dropping the
/// fifth.
pub fn forward_to_target(call: &mut dyn FnMut(i32, i32, i32, i32), a1: i32, a2: i32, a3: i32, a4: i32) {
    call(a1, a2, a3, a4);
}

/// The script handler table: eight handler slots plus flag words.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct HandlerTable {
    pub slots: [u8; 8],
    pub unk18: i32,
    pub unk1c: i32,
    pub unk20: i32,
    pub unk24: i32,
    pub unk30: u8,
    pub unk31: u8,
    pub unk32: u8,
}

/// Fills the handler table (slot assignment order per the
/// original), registers it for (3, 1), then flips the last flag
/// and registers it again for (1, 3).
pub fn register_script_handlers(register: &mut dyn FnMut(&HandlerTable, i32, i32)) {
    let mut tab = HandlerTable::default();
    tab.slots[0] = 0;
    tab.slots[7] = 1;
    tab.slots[6] = 2;
    tab.slots[2] = 3;
    tab.slots[3] = 4;
    tab.slots[4] = 5;
    tab.slots[5] = 6;
    tab.slots[1] = 7;
    tab.unk30 = 1;
    tab.unk31 = 1;
    register(&tab, 3, 1);
    tab.unk32 = 1;
    register(&tab, 1, 3);
}

/// Removes the first entry whose owner offset equals the id.
pub fn remove_entry_by_id(offsets: &[i16], id: i16, remove: &mut dyn FnMut(usize)) {
    for (i, &off) in offsets.iter().enumerate() {
        if off == id {
            remove(i);
            return;
        }
    }
}

/// Stores the id in the first free (0xffff) slot.
pub fn insert_slot_id(slots: &mut [u16], id: u16) {
    for slot in slots.iter_mut() {
        if *slot == 0xffff {
            *slot = id;
            return;
        }
    }
}

/// Dispatches an input record: type 4 takes the first handler, all
/// others the second; then the status byte clears, the result flag
/// byte masks, the count byte zeroes, and the aligned record size
/// ((size*2 + 0x1f) & !0xf, with size = byte0d + 4*byte0e + byte0c)
/// is returned as the advance offset.
pub fn dispatch_input_record(
    record_type: i32,
    status: &mut [u8],
    result: &mut [u8],
    handle_a: &mut dyn FnMut(),
    handle_b: &mut dyn FnMut(),
) -> usize {
    if record_type == 4 {
        handle_a();
    } else {
        handle_b();
    }
    status[2] = 0;
    result[0x0b] &= 0xef;
    result[0x0c] = 0;
    let size = result[0x0d] as usize + 4 * result[0x0e] as usize + result[0x0c] as usize;
    (size * 2 + 0x1f) & 0xffff_fff0
}

/// One dispatcher agent entry.
#[derive(Clone, Copy, Default)]
pub struct AgentEntry {
    pub type_a: i8,
    pub type_b: i8,
    pub priority: i8,
}

/// The dispatcher state for agent registration.
pub struct DispatcherState {
    pub inheritance: Vec<(i32, i32)>,
    pub debug_warnings: bool,
    pub deprecated_enabled: bool,
}

/// Registers an agent type: enables the deprecated feature,
/// recurses into every inheritance parent of both types, then
/// fills the (possibly wildcard-expanded) type range — writing the
/// agent type, warning when a lower-priority entry would be
/// overridden, and stamping the original types and priority.
#[allow(clippy::too_many_arguments)]
pub fn register_agent_type(
    state: &mut DispatcherState,
    table: &mut [[i8; 32]; 32],
    entries: Option<&mut [[AgentEntry; 32]; 32]>,
    agent_type: i8,
    type_a: i32,
    type_b: i32,
    orig_a: i8,
    orig_b: i8,
    depth: i32,
    warn: &mut dyn FnMut(i8, i8, i32, i32),
) {
    state.deprecated_enabled = true;
    let mut entries = entries;
    for i in 0..state.inheritance.len() {
        let si = state.inheritance[i];
        if si.1 == type_a {
            register_agent_type(&mut *state, &mut *table, entries.as_deref_mut(), agent_type, si.0, type_b, orig_a, orig_b, depth + 1, &mut *warn);
        }
        if si.1 == type_b {
            register_agent_type(&mut *state, &mut *table, entries.as_deref_mut(), agent_type, type_a, si.0, orig_a, orig_b, depth + 1, &mut *warn);
        }
    }
    let mut begin_a = type_a;
    let mut begin_b = type_b;
    let mut end_a = type_a + 1;
    let mut end_b = type_b + 1;
    let mut priority = depth;
    if type_a == -1 {
        begin_a = 1;
        end_a = 32;
        priority += 1;
    }
    if type_b == -1 {
        begin_b = 1;
        end_b = 32;
        priority += 1;
    }
    for a in begin_a..end_a {
        for b in begin_b..end_b {
            table[a as usize][b as usize] = agent_type;
            if let Some(e_table) = entries.as_deref_mut() {
                let e = &mut e_table[a as usize][b as usize];
                if state.debug_warnings && priority > e.priority as i32 {
                    warn(e.type_a, e.type_b, type_a, type_b);
                }
                e.type_a = orig_a;
                e.priority = priority as i8;
                e.type_b = orig_b;
            }
        }
    }
}

/// World initialization: the fixed sequence of subsystem setups
/// (step codes 1-10 in call order) with the broadphase flag set
/// false (100) and true (101) between the groups.
pub fn initialize_world(step: &mut dyn FnMut(u8)) {
    for code in [1u8, 2, 3, 4, 100, 5, 101, 6, 100, 7, 101, 8, 9, 10] {
        step(code);
    }
}

/// One world buffer slot.
#[derive(Clone, Copy, Default)]
pub struct BufferSlot {
    pub obj: i32,
    pub buf: i32,
    pub u08: u16,
    pub u0a: u16,
    pub f0c: f32,
    pub i28: i32,
    pub f20: f32,
    pub f24: f32,
}

/// Frees the 200 world buffer slots: each live object is destroyed
/// through its interface, released when its reference check passes,
/// the previous slot's tail fields are zeroed (the predecessor
/// record for slot zero), and each buffer is freed and replaced by
/// the reset constant. Guarded by the global lock check on both
/// ends.
#[allow(clippy::too_many_arguments)]
pub fn free_buffers(
    slots: &mut [BufferSlot; 200],
    predecessor: &mut BufferSlot,
    reset_value: f64,
    guard_check: &mut dyn FnMut() -> bool,
    lock: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
    iface_destroy: &mut dyn FnMut(i32),
    ref_check: &mut dyn FnMut(i32) -> bool,
    destroy: &mut dyn FnMut(i32),
    free_buf: &mut dyn FnMut(i32),
) {
    if guard_check() {
        lock();
    }
    for i in 0..200 {
        if slots[i].obj != 0 {
            let obj = slots[i].obj;
            iface_destroy(obj);
            if obj != 0 {
                if ref_check(obj) {
                    destroy(obj);
                }
                slots[i].obj = 0;
            }
            let prev = if i > 0 { &mut slots[i - 1] } else { &mut *predecessor };
            prev.i28 = 0;
            prev.f20 = 0.0;
            prev.f24 = 0.0;
            if slots[i].buf != 0 {
                free_buf(slots[i].buf);
            }
            slots[i].buf = 0;
            slots[i].u0a = 0;
            slots[i].u08 = 0;
            slots[i].f0c = reset_value as f32;
        }
    }
    if guard_check() {
        unlock();
    }
}

/// Sets island flags: through the argument's linked byte when it
/// exists, otherwise on the island's own flag word.
pub fn island_set_flags(linked: Option<&mut u8>, own: &mut u32, flags: u32) {
    match linked {
        Some(byte) => *byte |= flags as u8,
        None => *own |= flags,
    }
}

/// One constraint callback record.
#[derive(Clone, Copy, Default)]
pub struct CallbackConstraint {
    pub tls_index: usize,
    pub user_data: i32,
    pub body_a_off: i32,
    pub body_b_off: i32,
    pub flags: u8,
    pub node: usize,
}

/// The callback input record being filled.
#[derive(Clone, Copy, Default)]
pub struct CallbackInput {
    pub unk48: i32,
    pub unk4c: i32,
    pub offset_a: i32,
    pub offset_b: i32,
    pub first_query: i32,
    pub second_query: i32,
}

/// Runs the constraint callbacks: per constraint, the input record
/// takes the thread index, user data, solver-offset body positions
/// and query motion ids; flag bit 0 walks the node chain to the
/// first node below type 0x17 and fires the data call, flag bit 2
/// fires the virtual call. The callback array is then deallocated
/// and cleared, and the job reply is always sent.
#[allow(clippy::too_many_arguments)]
pub fn execute_constraint_callbacks(
    constraints: &[CallbackConstraint],
    tls: &[(i32, i32, i32)],
    nodes: &[(i32, usize)],
    solver_offset: i32,
    input: &mut CallbackInput,
    timer_begin: &mut dyn FnMut(),
    flag1_call: &mut dyn FnMut(i32, usize),
    flag4_call: &mut dyn FnMut(i32),
    deallocate: &mut dyn FnMut(i32),
    timer_end: &mut dyn FnMut(),
    reply: &mut dyn FnMut(),
) -> bool {
    let num = constraints.len() as i32;
    if num > 0 {
        timer_begin();
        for c in constraints {
            let record = tls[c.tls_index];
            input.unk48 = c.tls_index as i32;
            input.unk4c = c.user_data;
            input.offset_a = c.body_a_off + solver_offset;
            input.offset_b = c.body_b_off + solver_offset;
            input.first_query = record.0;
            input.second_query = record.1;
            if c.flags & 1 != 0 {
                let mut node = c.node;
                while nodes[node].0 >= 0x17 {
                    node = nodes[node].1;
                }
                flag1_call(record.2, node);
            }
            if c.flags & 4 != 0 {
                flag4_call(record.2);
            }
        }
        deallocate(num * 4);
        timer_end();
    }
    reply();
    num > 0
}

/// One accumulated shape record.
#[derive(Clone, Copy, Default)]
pub struct AccumShape {
    pub w00: i32,
    pub w04: i32,
    pub w08: i32,
    pub w0c: i32,
    pub elem_count: i32,
}

/// The shape accumulator.
#[derive(Clone, Copy, Default)]
pub struct Accumulator {
    pub m8: i32,
    pub third: i32,
    pub m10: i32,
    pub m14: i32,
}

/// Accumulates shape statistics under the worker lock: the running
/// maximum, the three sums (the third sum adds each shape's own w08
/// after the maximum update, the fourth its w0c), flushing each
/// shape's element list when nonempty; then clears the list,
/// releases the lock, and either forwards to the continuation
/// (returning its result) or returns 3.
pub fn accumulate_shapes(
    shapes: &[AccumShape],
    acc: &mut Accumulator,
    has_target: bool,
    enter_lock: &mut dyn FnMut(),
    flush: &mut dyn FnMut(i32),
    clear_list: &mut dyn FnMut(),
    exit: &mut dyn FnMut(),
    continuation: &mut dyn FnMut() -> i32,
    profile: &mut dyn FnMut(u8),
) -> i32 {
    profile(0);
    enter_lock();
    for shape in shapes {
        let mut v = shape.w00;
        if acc.m8 > v {
            v = acc.m8;
        }
        acc.m8 = v;
        acc.third += shape.w04;
        acc.m10 += shape.w08;
        acc.m14 += shape.w0c;
        if shape.elem_count != 0 {
            profile(1);
            flush(shape.elem_count);
        }
    }
    clear_list();
    exit();
    profile(2);
    if has_target {
        return continuation();
    }
    3
}

/// Clears the island's low two flag bits, marks it dirty and
/// collects its entities.
pub fn clear_flags_and_mark_dirty(
    flags: &mut u32,
    mark_dirty: &mut dyn FnMut(),
    collect: &mut dyn FnMut(),
) {
    *flags &= !3;
    mark_dirty();
    collect();
}

/// Iterates a shape collection's keys: enabled pairs fetch the
/// child shape, build the local body and dispatch through the
/// agent table; the key advances until the terminator.
#[allow(clippy::too_many_arguments)]
pub fn get_closest_points_collection(
    type_b: i32,
    first_key: &mut dyn FnMut() -> u32,
    next_key: &mut dyn FnMut(u32) -> u32,
    get_shape: &mut dyn FnMut(u32) -> i32,
    shape_type: &mut dyn FnMut(i32) -> i32,
    enabled: &mut dyn FnMut(u32) -> bool,
    dispatch: &mut dyn FnMut(i32, i32, u32),
    profile: &mut dyn FnMut(bool),
) {
    profile(true);
    let mut key = first_key();
    while key != u32::MAX {
        if enabled(key) {
            let child = get_shape(key);
            let type_a = shape_type(child);
            dispatch(type_a, type_b, key);
        }
        key = next_key(key);
    }
    profile(false);
}

/// Processes the collision entries in order, stopping early when
/// the collector reports a hit distance.
pub fn process_collision_entries(
    entries: &[(u32, i32)],
    process: &mut dyn FnMut(u32, i32) -> f32,
    profile: &mut dyn FnMut(bool),
) {
    profile(true);
    for &(key, agent) in entries {
        let hit = process(key, agent);
        if hit != 0.0 {
            break;
        }
    }
    profile(false);
}

/// An nn-machine dispatch object.
#[derive(Clone, Copy, Default)]
pub struct SlotObject {
    pub type_: i32,
    pub slot: usize,
    pub unk18: f32,
    pub unk20: i32,
    pub unk30: i32,
}

/// Dispatches a slot callback: types 2 and 6 call through the
/// table with the unk20 payload; type 4 first updates unk18 (the
/// new y when it equalled x, otherwise -1.0) and calls with the
/// unk30 payload. Missing table entries skip the call.
pub fn dispatch_slot_callback(
    obj: &mut SlotObject,
    x: f32,
    y: f32,
    lookup: &mut dyn FnMut(usize) -> Option<i32>,
    call: &mut dyn FnMut(i32, i32, f32, f32),
) {
    match obj.type_ {
        2 | 6 => {
            if let Some(f) = lookup(obj.slot) {
                let payload = obj.unk20;
                call(f, payload, x, y);
            }
        }
        4 => {
            let prev = obj.unk18;
            if prev == x {
                obj.unk18 = y;
            } else {
                obj.unk18 = -1.0;
            }
            if let Some(f) = lookup(obj.slot) {
                let payload = obj.unk30;
                call(f, payload, x, y);
            }
        }
        _ => {}
    }
}

/// A link node: an entries-pointer address value and its entry
/// list of (key node index, value) pairs.
pub struct LinkNode {
    pub entries_addr: i32,
    pub entries: Vec<(usize, i32)>,
}

/// Finds the value paired with the other node in the smaller
/// node's entry list (smaller by entries-pointer address).
pub fn find_entry_value(nodes: &[LinkNode], first: usize, second: usize) -> i32 {
    let (smaller, other) = if nodes[first].entries_addr <= nodes[second].entries_addr {
        (first, second)
    } else {
        (second, first)
    };
    for &(key, value) in &nodes[smaller].entries {
        if key == other {
            return value;
        }
    }
    0
}

/// Resolves a node pair's table value: the byte at the pair index
/// in the active half of the table decides; a value whose record
/// type is 2 is accepted, value 1 defers to a secondary byte test,
/// and an accepted pair re-reads the value at the swapped index.
pub fn get_node_pair_value(base: &[u8], index_a: i32, index_b: i32, alt_table: bool) -> (i32, i32) {
    let index = index_a * 32 + index_b;
    let value = if alt_table {
        base[0x12b0 + index as usize] as i32
    } else {
        base[0xeb0 + index as usize] as i32
    };
    let mut ok = read_i32(base, 0x16f0 + (value * 80) as usize) == 2;
    if value == 1 {
        let nq = base[((index_a + 13) * 32 + index_b) as usize] as i32;
        let nr = (nq + 0x7c) * 5;
        ok = base[(nr * 4) as usize] != 0;
    }
    let mut result = value;
    if ok {
        let swapped = index_b * 32 + index_a;
        result = if alt_table {
            base[0x12b0 + swapped as usize] as i32
        } else {
            base[0xeb0 + swapped as usize] as i32
        };
    }
    (result, ok as i32)
}

/// Advances to the next non-degenerate triangle key: subpart and
/// triangle indices unpack from the key by the subpart bit count;
/// exhausting the last subpart yields the all-ones key.
pub fn get_next_nondegenerate_triangle_key(
    key: u32,
    num_bits: i32,
    subpart_counts: &[i32],
    get_shape: &mut dyn FnMut(u32) -> ([f32; 3], [f32; 3], [f32; 3]),
    is_degenerate: &mut dyn FnMut(&[f32; 3], &[f32; 3], &[f32; 3]) -> bool,
) -> u32 {
    let mut subpart = key.wrapping_shr((32 - num_bits) as u32);
    let mut tri_index = (key & u32::MAX.wrapping_shr(num_bits as u32)) as i32;
    loop {
        tri_index += 1;
        if tri_index >= subpart_counts[subpart as usize] {
            subpart += 1;
            if subpart >= subpart_counts.len() as u32 {
                return u32::MAX;
            }
            tri_index = 0;
        }
        let new_key = (subpart.wrapping_shl((32 - num_bits) as u32)) | tri_index as u32;
        let (a, b, c) = get_shape(new_key);
        if !is_degenerate(&a, &b, &c) {
            return new_key;
        }
    }
}

/// One mesh subpart's data windows.
pub struct Subpart<'a> {
    pub flip_alternate: u32,
    pub striding_type: u8,
    pub data_base: &'a [u8],
    pub material_striding: usize,
    pub index_base: &'a [u8],
    pub index_stride: usize,
    pub welding_offset: usize,
}

/// A built triangle: radius, welding info, welding type and the
/// three scaled vertices with zero w.
#[derive(Clone, Copy, Default)]
pub struct BuiltTriangle {
    pub radius: f32,
    pub welding: u16,
    pub welding_type: i32,
    pub a: [f32; 4],
    pub b: [f32; 4],
    pub c: [f32; 4],
}

/// Creates a triangle for a key: indices come from the subpart's
/// data window (16- or 32-bit by striding type, the second and
/// third swapped when the flip bit for this triangle is set),
/// vertices scale component-wise, and the welding info comes from
/// the table when present. Without a construction buffer the
/// original writes through a null pointer; the port yields None.
#[allow(clippy::too_many_arguments)]
pub fn create_triangle(
    key: u32,
    num_bits: i32,
    subparts: &[Subpart],
    scaling: &[f32; 3],
    welding: &[u16],
    radius: f32,
    welding_type: i32,
    has_buffer: bool,
) -> Option<BuiltTriangle> {
    let triangle_index = key & u32::MAX.wrapping_shr(num_bits as u32);
    let subpart = &subparts[key.wrapping_shr((32 - num_bits) as u32) as usize];
    let flip = (subpart.flip_alternate & triangle_index) as usize;
    let read_vertex = |index: usize| -> [f32; 3] {
        let base = index * subpart.index_stride;
        [
            read_f32(subpart.index_base, base),
            read_f32(subpart.index_base, base + 4),
            read_f32(subpart.index_base, base + 8),
        ]
    };
    let (i0, i1, i2);
    if subpart.striding_type == 1 {
        let at = |k: usize| read_u16(subpart.data_base, subpart.material_striding * triangle_index as usize + k * 2) as usize;
        i0 = at(0);
        i1 = at(1 + flip);
        i2 = at(1 + (flip ^ 1));
    } else {
        let at = |k: usize| read_i32(subpart.data_base, subpart.material_striding * triangle_index as usize + k * 4) as usize;
        i0 = at(0);
        i1 = at(1 + flip);
        i2 = at(1 + (flip ^ 1));
    }
    let v0 = read_vertex(i0);
    let v1 = read_vertex(i1);
    let v2 = read_vertex(i2);
    let welding_info = if welding.is_empty() {
        0
    } else {
        welding[subpart.welding_offset + triangle_index as usize]
    };
    if !has_buffer {
        return None;
    }
    Some(BuiltTriangle {
        radius,
        welding: welding_info,
        welding_type,
        a: [v0[0] * scaling[0], v0[1] * scaling[1], v0[2] * scaling[2], 0.0],
        b: [v1[0] * scaling[0], v1[1] * scaling[1], v1[2] * scaling[2], 0.0],
        c: [v2[0] * scaling[0], v2[1] * scaling[1], v2[2] * scaling[2], 0.0],
    })
}

/// A byte array with capacity flags.
pub struct ByteArray {
    pub data: Vec<u8>,
    pub cap_flags: u32,
}

/// Replaces the last 0xff slot scanning backwards, or appends
/// (growing when full); returns the slot index.
pub fn replace_or_append_byte(arr: &mut ByteArray, value: u8, grow: &mut dyn FnMut(&mut ByteArray)) -> u32 {
    let mut i = arr.data.len() as i32 - 1;
    while i >= 0 {
        if arr.data[i as usize] == 0xff {
            arr.data[i as usize] = value;
            return i as u32;
        }
        i -= 1;
    }
    if arr.data.len() as u32 == (arr.cap_flags & 0x3fff_ffff) {
        grow(arr);
    }
    arr.data.push(value);
    (arr.data.len() - 1) as u32
}

/// Finds an entry index by key, comparing through the supplied
/// function or the default case-insensitive string compare.
pub fn find_index_by_key(
    entries: &[i32],
    key: i32,
    compare: Option<&mut dyn FnMut(i32, i32) -> i32>,
    default_compare: &mut dyn FnMut(i32, i32) -> i32,
) -> i16 {
    let mut compare = compare;
    for i in 0..entries.len() {
        let result = match compare.as_mut() {
            Some(c) => c(key, entries[i]),
            None => default_compare(key, entries[i]),
        };
        if result == 0 {
            return i as i16;
        }
    }
    -1
}

/// Maps animation tracks to bones by name key: validates the
/// binding (reporting and returning 1 on each failure class), then
/// matches every track against the bone names through the compare
/// function, writing the bone index per track.
#[allow(clippy::too_many_arguments)]
pub fn map_tracks_to_bones(
    bone_keys: &[u32],
    track_keys: &[u32],
    dst_out: &mut [i16],
    dst_ready: bool,
    src_complete: bool,
    compare: &mut dyn FnMut(u32, u32) -> i32,
    report: &mut dyn FnMut(&str, i32, i32),
) -> i32 {
    if !dst_ready {
        report("Binding is not initiialized", 0, 0x16e);
        return 1;
    }
    if !src_complete {
        report("No track names present in animation", 0, 0x175);
        return 1;
    }
    for (i, &key) in bone_keys.iter().enumerate() {
        if key == 0 {
            report("No bone name for bone ", i as i32, 0x17f);
            return 1;
        }
    }
    for t in 0..track_keys.len() {
        let key = track_keys[t];
        let mut found = false;
        for j in 0..bone_keys.len() {
            if compare(bone_keys[j], key) == 0 {
                found = true;
                dst_out[t] = j as i16;
            }
        }
        if !found {
            report("No match for track ", key as i32, 0x195);
            return 1;
        }
    }
    0
}

/// Calls the target routine with the shared global token inserted
/// as the third argument.
pub fn call_with_global(a1: i32, a2: i32, a3: i32, a4: i32, token: i32, call: &mut dyn FnMut(i32, i32, i32, i32, i32)) {
    call(a1, a2, token, a3, a4);
}

/// Walks a chain: while the current index (starting from start)
/// has not hit the limit, the step call runs and the index follows
/// the table; a final step call consumes the limit. Returns
/// whether the final index is non-negative.
pub fn walk_chain_until_limit(
    table: &[i16],
    limit: i16,
    start: i16,
    step: &mut dyn FnMut(&mut i32),
) -> bool {
    let mut s = start as u16 as i32;
    let mut current = s;
    if start > 0 {
        loop {
            if s as i16 == limit {
                break;
            }
            step(&mut current);
            s = table[s as i16 as usize] as i32;
            current = s;
            if s as i16 <= 0 {
                break;
            }
        }
    }
    let mut limit_arg = limit as i32;
    step(&mut limit_arg);
    s as i16 >= 0
}

/// Sets a modifier constraint on the world's entity: the vector is
/// negated when the entity owner matches; an existing atom of the
/// kind is overwritten, otherwise a new atom (type 0x1a, size
/// 0x30) is created and added.
pub fn set_modifier_constraint(
    entity: Option<(i32, i32)>,
    owner: i32,
    vec: [f32; 4],
    find_atom: &mut dyn FnMut(i32) -> Option<usize>,
    atoms: &mut Vec<(i32, i32, [f32; 4])>,
    add_atom: &mut dyn FnMut(i32),
    begin: &mut dyn FnMut(),
    timer: &mut dyn FnMut(bool),
) {
    if let Some((entity_id, entity_owner)) = entity {
        begin();
        timer(true);
        let mut t = vec;
        if entity_owner == owner {
            t = [-t[0], -t[1], -t[2], -t[3]];
        }
        if let Some(index) = find_atom(entity_id) {
            atoms[index].2 = t;
        } else {
            atoms.push((0x1a, 0x30, t));
            add_atom(entity_id);
        }
        timer(false);
    }
}

/// Recursive transform-collapse shape processing: a cached
/// replacement wins (reference added); list shapes rebuild when
/// any child changes (unchanged children release the temporaries
/// and keep the original); transform-like shapes rebuild around a
/// changed child and pass through the collapse step; all other
/// shapes pass through with a reference added. Shape kinds are
/// seam codes: 1 list, 2 transform, 3 convex transform,
/// 4 convex translate, anything else plain.
#[allow(clippy::too_many_arguments)]
pub fn process_shape_collapse(
    shape: i32,
    find_replacement: &mut dyn FnMut(i32) -> i32,
    shape_kind: &mut dyn FnMut(i32) -> i32,
    list_children: &mut dyn FnMut(i32) -> Vec<i32>,
    child_of: &mut dyn FnMut(i32) -> i32,
    make_list: &mut dyn FnMut(&[i32]) -> i32,
    make_transform: &mut dyn FnMut(i32, i32, i32) -> i32,
    add_ref: &mut dyn FnMut(i32),
    remove_ref: &mut dyn FnMut(i32),
    register_pair: &mut dyn FnMut(i32, i32),
    collapse: &mut dyn FnMut(i32) -> i32,
) -> i32 {
    let replacement = find_replacement(shape);
    if replacement != 0 {
        add_ref(replacement);
        return replacement;
    }
    let kind = shape_kind(shape);
    match kind {
        1 => {
            let children = list_children(shape);
            let mut new_children: Vec<i32> = Vec::new();
            let mut unchanged = true;
            for &child in &children {
                let new_child = process_shape_collapse(child, &mut *find_replacement, &mut *shape_kind, &mut *list_children, &mut *child_of, &mut *make_list, &mut *make_transform, &mut *add_ref, &mut *remove_ref, &mut *register_pair, &mut *collapse);
                new_children.push(new_child);
                if new_child != child {
                    unchanged = false;
                }
            }
            if unchanged {
                for &nc in &new_children {
                    remove_ref(nc);
                }
                add_ref(shape);
                return shape;
            }
            let new_list = make_list(&new_children);
            for &nc in &new_children {
                remove_ref(nc);
            }
            register_pair(shape, new_list);
            new_list
        }
        2 | 3 | 4 => {
            let child = child_of(shape);
            let new_child = process_shape_collapse(child, &mut *find_replacement, &mut *shape_kind, &mut *list_children, &mut *child_of, &mut *make_list, &mut *make_transform, &mut *add_ref, &mut *remove_ref, &mut *register_pair, &mut *collapse);
            if child == new_child {
                remove_ref(new_child);
                add_ref(shape);
                shape
            } else {
                let new_shape = make_transform(kind, new_child, shape);
                remove_ref(new_child);
                register_pair(shape, new_shape);
                let result = collapse(new_shape);
                remove_ref(new_shape);
                result
            }
        }
        _ => {
            add_ref(shape);
            shape
        }
    }
}

/// Remaps collision shapes through the collapse processing: each
/// entry's old shape is processed, released when its reference
/// count reaches zero, and replaced by the result.
pub fn remap_collision_shapes(
    entries: &mut [(i32, i32, i32)],
    init_out: &mut dyn FnMut(),
    build_map: &mut dyn FnMut(),
    process: &mut dyn FnMut(i32) -> i32,
    release: &mut dyn FnMut(i32),
    clear_map: &mut dyn FnMut(),
) -> i32 {
    init_out();
    build_map();
    for entry in entries.iter_mut() {
        let old = entry.1;
        let new_shape = process(old);
        release(old);
        entry.1 = new_shape;
    }
    clear_map();
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_replace_append() {
        let mut arr = ByteArray { data: vec![1, 0xff, 3], cap_flags: 0x8000_0003 };
        let mut grow = |a: &mut ByteArray| {
            let cap = a.cap_flags & 0x3fff_ffff;
            a.cap_flags = (a.cap_flags & 0xc000_0000) | (cap * 2);
        };
        assert_eq!(replace_or_append_byte(&mut arr, 9, &mut grow), 1);
        assert_eq!(arr.data, vec![1, 9, 3]);
        assert_eq!(replace_or_append_byte(&mut arr, 7, &mut grow), 3);
        assert_eq!(arr.data, vec![1, 9, 3, 7]);
    }

    #[test]
    fn handler_table_registers() {
        let mut calls = Vec::new();
        register_script_handlers(&mut |tab, a, b| calls.push((tab.unk32, a, b)));
        assert_eq!(calls, vec![(0, 3, 1), (1, 1, 3)]);
    }

    #[test]
    fn slot_dispatch_type4() {
        let mut obj = SlotObject { type_: 4, slot: 0, unk18: 2.0, unk20: 0, unk30: 7 };
        let mut got = Vec::new();
        dispatch_slot_callback(&mut obj, 2.0, 5.0, &mut |_| Some(3), &mut |f, p, x, y| got.push((f, p, x, y)));
        assert_eq!(obj.unk18, 5.0);
        assert_eq!(got, vec![(3, 7, 2.0, 5.0)]);
    }
}
