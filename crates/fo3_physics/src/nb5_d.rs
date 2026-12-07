//! NB5 physics bundle, part D: the sampled heightfield storage
//! shape construction, the continuous-simulation utilities (entry
//! offset, priority compare, matching-entry removal, TOI event
//! queueing, collision event processing, unsaturated collection,
//! pair partitioning, matching collection, init-and-dispatch, body
//! processing), the MOPP solver/VM helpers, and the transform agent
//! utilities.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants
//! and tables arrive as parameters. Rows whose canon body could not
//! be located carry a statement-level ledger trace; those drafts
//! follow the trace exactly and say so.

/// A heap-backed float array with the original's capacity encoding
/// (bit 31 = locally owned marker, bit 30 preserved on regrow, low
/// 30 bits = capacity).
#[derive(Clone)]
pub struct FloatArrayState {
    pub data: Vec<f32>,
    pub count: usize,
    pub capacity: u32,
}

impl Default for FloatArrayState {
    fn default() -> Self {
        FloatArrayState { data: Vec::new(), count: 0, capacity: 0x8000_0000 }
    }
}

/// Float array copy-from (the body given in the canon text): when
/// the current capacity (low 30 bits) is below the source count, a
/// heap-backed old buffer is released through the seam and a new one
/// is allocated through the seam (both with class tag 0x17); the
/// capacity keeps bit 30 and takes the source count. The count is
/// set and the elements copy.
pub fn float_array_copy_from(
    dst: &mut FloatArrayState,
    src: &[f32],
    release: &mut dyn FnMut(usize, u32),
    allocate: &mut dyn FnMut(usize) -> Vec<f32>,
) {
    let cap = dst.capacity & 0x3fff_ffff;
    if (cap as usize) < src.len() {
        if dst.capacity & 0x8000_0000 == 0 {
            release(dst.data.len() * 4, 0x17);
        }
        dst.data = allocate(src.len() * 4);
        dst.capacity = (dst.capacity & 0x4000_0000) | src.len() as u32;
    }
    dst.count = src.len();
    dst.data[..src.len()].copy_from_slice(src);
}

/// Storage sampled heightfield construction: the base construction
/// runs through the seam, the values array starts empty with the
/// local marker, the closed flag is false, and the values copy from
/// the source array through the sibling routine.
pub fn storage_heightfield_new(
    src: &[f32],
    base_construct: &mut dyn FnMut(),
    release: &mut dyn FnMut(usize, u32),
    allocate: &mut dyn FnMut(usize) -> Vec<f32>,
) -> (FloatArrayState, bool) {
    base_construct();
    let mut values = FloatArrayState::default();
    let closed = false;
    float_array_copy_from(&mut values, src, release, allocate);
    (values, closed)
}

/// Offset entries: every entry's command id grows by the float
/// offset.
pub fn offset_entries(entries: &mut [f32], offset: f32) {
    for e in entries.iter_mut() {
        *e = *e + offset;
    }
}

/// Less-by-field compare: the u32 word at index 0x30 of the first
/// object is below the same word of the second.
pub fn is_less_by_word30(first: &[u32], second: &[u32]) -> bool {
    first[0x30] < second[0x30]
}

/// Item priority compare (per the ledger trace): the first item's
/// current element priority below the second's returns true; equal
/// priorities fall back to the sub-object ordering; otherwise false.
pub fn compare_item_priority(
    priorities_a: &[u32],
    index_a: usize,
    id_a: usize,
    priorities_b: &[u32],
    index_b: usize,
    id_b: usize,
) -> bool {
    if priorities_a[index_a] < priorities_b[index_b] {
        return true;
    }
    if priorities_a[index_a] == priorities_b[index_b] {
        return id_a < id_b;
    }
    false
}

/// Scope entry for the matching-removal utility.
#[derive(Clone, Copy, Default)]
pub struct ScopeEntry {
    pub key: u32,
    pub payload: [u32; 24],
}

/// Remove matching entries (per the ledger trace): scanning from
/// the last entry down, an entry whose key matches the query has
/// the (new) last entry assigned over it through the copy and the
/// count drops; the scan continues to the first entry.
pub fn remove_matching_entries(entries: &mut [ScopeEntry], count: &mut usize, query_key: u32) {
    if *count == 0 {
        return;
    }
    let mut idx = *count - 1;
    loop {
        if entries[idx].key == query_key {
            *count -= 1;
            let last = entries[*count];
            entries[idx] = last;
        }
        if idx == 0 {
            break;
        }
        idx -= 1;
    }
}

/// Queue a TOI event (per the ledger trace): a full queue reports
/// through the error seam and returns. Otherwise the count
/// increments and the new event slot (stride 0x70) is filled from
/// the result and entry byte buffers: the leading float and the
/// offset-0x0c float from the result's tail fields, the eight-float
/// block, both actor pointers adjusted by the signed byte at
/// actor+0x10 (read through the seam), the five-int block, the entry
/// pointer field, and the seven-int block.
#[allow(clippy::too_many_arguments)]
pub fn queue_toi_event(
    queue: &mut [u8],
    count: &mut usize,
    capacity_state: u32,
    result: &[u8],
    entry: &[u8],
    read_i8_at: &dyn Fn(usize) -> i32,
    error: &mut dyn FnMut(),
) {
    if *count == (capacity_state & 0x3fff_ffff) as usize {
        error();
        return;
    }
    let old_count = *count;
    *count = old_count + 1;
    let base = old_count * 0x70;
    let dst = &mut queue[base..base + 0x70];
    let copy4 = |dst: &mut [u8], doff: usize, src: &[u8], soff: usize| {
        dst[doff..doff + 4].copy_from_slice(&src[soff..soff + 4]);
    };
    copy4(dst, 0, result, 0x3030);
    copy4(dst, 0x0c, result, 0x3034);
    for i in 0..8 {
        copy4(dst, 0x20 + i * 4, result, 0x3010 + i * 4);
    }
    for (doff, eoff) in [(4usize, 0x10usize), (8usize, 0x14usize)] {
        let actor = u32::from_le_bytes([entry[eoff], entry[eoff + 1], entry[eoff + 2], entry[eoff + 3]]);
        let adjusted = actor.wrapping_add(read_i8_at(actor as usize + 0x10) as u32);
        dst[doff..doff + 4].copy_from_slice(&adjusted.to_le_bytes());
    }
    for i in 0..5 {
        copy4(dst, 0x40 + i * 4, result, 0x3050 + i * 4);
    }
    copy4(dst, 0x10, entry, 8);
    for i in 0..7 {
        copy4(dst, 0x54 + i * 4, result, 0x3064 + i * 4);
    }
}

/// Collision event parameters assembled by the processing utility.
pub struct CollisionParams {
    pub separating_velocity: f32,
    pub extra_velocity: f32,
    pub delta_time: f32,
    pub friction: f32,
    pub restitution: f32,
    pub maximum_impulse: f32,
}

/// Process a collision event (per the ledger trace): the parameters
/// assemble from the event (friction and maximum impulse through
/// the table, the impulse falling back to the default constant for
/// index zero, restitution scaled by 1/128) and the solver seam
/// runs. A breached limit fires the callback seam and returns. The
/// velocity signs then decide which bodies queue: both negative
/// queues each body whose motion type is neither 7 nor 6; only the
/// first negative queues the first body when its type allows, else
/// the second; only the second negative queues by the body check
/// seam; otherwise the first body queues when its type allows and
/// (the second type is 7 or 6 or its velocity is not below the
/// first's), else the second body queues.
#[allow(clippy::too_many_arguments)]
pub fn process_collision_event(
    separating_velocity: f32,
    friction_index: usize,
    restitution_raw: f32,
    maximum_impulse_index: usize,
    type_a: i32,
    type_b: i32,
    body_a: usize,
    body_b: usize,
    delta_time: f32,
    table: &[f32],
    default_impulse: f32,
    solve: &mut dyn FnMut(&CollisionParams) -> (f32, f32, bool),
    callback: &mut dyn FnMut(),
    body_b_check: &mut dyn FnMut() -> bool,
    queue_add: &mut dyn FnMut(usize),
) {
    let params = CollisionParams {
        separating_velocity,
        extra_velocity: 0.1,
        delta_time,
        friction: table[friction_index],
        restitution: restitution_raw * (1.0 / 128.0),
        maximum_impulse: if maximum_impulse_index == 0 {
            default_impulse
        } else {
            table[maximum_impulse_index]
        },
    };
    let (velocity_a, velocity_b, breached) = solve(&params);
    if breached {
        callback();
        return;
    }
    let a_ok = type_a != 7 && type_a != 6;
    if velocity_a < 0.0 && velocity_b < 0.0 {
        if a_ok {
            queue_add(body_a);
        }
        if type_b != 7 && type_b != 6 {
            queue_add(body_b);
        }
    } else if velocity_a < 0.0 && velocity_b >= 0.0 {
        if a_ok {
            queue_add(body_a);
        } else {
            queue_add(body_b);
        }
    } else if velocity_a >= 0.0 && velocity_b < 0.0 {
        if body_b_check() {
            queue_add(body_a);
        } else {
            queue_add(body_b);
        }
    } else {
        if a_ok {
            if type_b == 7 || type_b == 6 || !(velocity_b < velocity_a) {
                queue_add(body_a);
                return;
            }
        }
        queue_add(body_b);
    }
}

/// Collect unsaturated objects (per the ledger trace): items whose
/// object value is below the level skip; owners of type other than
/// 7 whose flag byte is at least 8 skip; other non-7 owners with a
/// zero flag byte get the flag set to one and the motion init seam;
/// every surviving item's object appends to the output (growing
/// through the seam at capacity).
#[allow(clippy::too_many_arguments)]
pub fn collect_unsaturated_objects(
    items: &[(i32, usize, usize)],
    owners: &[(i32, usize)],
    level: i32,
    flags: &mut [u8],
    out: &mut Vec<usize>,
    out_capacity: &mut u32,
    grow: &mut dyn FnMut(&mut u32),
    init_motion: &mut dyn FnMut(usize),
) {
    for &(value, object, owner_idx) in items {
        if level > value {
            continue;
        }
        let (ty, edge) = owners[owner_idx];
        if ty != 7 && flags[edge] >= 8 {
            continue;
        }
        if ty != 7 {
            if flags[edge] == 0 {
                flags[edge] = 1;
                init_motion(owner_idx);
            }
        }
        if out.len() == (*out_capacity & 0x3fff_ffff) as usize {
            grow(out_capacity);
        }
        out.push(object);
    }
}

/// Partition motion pairs (per the ledger trace): scanning from
/// count-minus-index to the end, an entry whose pair has either body
/// of motion type 7 or 6 swaps into the fixed slot and the fixed
/// count grows.
pub fn partition_motion_pairs(
    entries: &mut [usize],
    pair_types: &[(i32, i32)],
    fixed_count: &mut usize,
    index: usize,
) {
    let count = entries.len();
    let mut i = count - index;
    while i < count {
        let (ta, tb) = pair_types[i];
        if ta == 7 || ta == 6 || tb == 7 || tb == 6 {
            let slot = *fixed_count;
            *fixed_count = slot + 1;
            entries.swap(slot, i);
        }
        i += 1;
    }
}

/// Output entry for the matching collection.
#[derive(Clone, Copy, Default)]
pub struct MatchOut {
    pub head: i32,
    pub field04: i32,
    pub field08: i32,
}

/// Collect matching entries (per the ledger trace): per source
/// entry whose head tag is 4, the collect seam fills the buffer and
/// reports a count, and the filter seam decides; a negative result
/// skips the entry. A nonnegative result with no destination writes
/// zero to the result byte and returns at once. Otherwise the result
/// byte clears and a new entry appends (growing through the seam at
/// capacity): its head copies; when the child kind seam reports
/// 0xb, its fields compute from the info block (base + 0x30 + result
/// shifted by 5, and base + 0x30 + the stored shift + the signed
/// result times the stored stride), else both fields zero. The
/// result byte (initially one) is stored at the end.
#[allow(clippy::too_many_arguments)]
pub fn collect_matching_entries(
    heads: &[usize],
    head_tag: &dyn Fn(usize) -> i32,
    child_kind: &dyn Fn(usize) -> i32,
    child_info: &dyn Fn(usize) -> (usize, i32, i32),
    src_field_a: usize,
    src_field_b: usize,
    src_head_value: i32,
    a4: i32,
    dst: Option<(&mut Vec<MatchOut>, &mut u32)>,
    collect: &mut dyn FnMut(usize, i32, usize, &mut [u32; 256]) -> i32,
    filter: &mut dyn FnMut(i32, usize, &[u32; 256], i32, i32) -> i32,
    grow: &mut dyn FnMut(&mut u32),
    result_out: &mut u8,
) {
    let mut result: u8 = 1;
    let mut dst = dst;
    for &head in heads {
        if head_tag(head) == 4 {
            let mut buffer = [0u32; 256];
            let r = collect(src_field_a, 0, src_field_b, &mut buffer);
            let ret = filter(src_head_value, head, &buffer, r, a4);
            if ret >= 0 {
                let Some((out, cap)) = dst.as_mut() else {
                    *result_out = 0;
                    return;
                };
                result = 0;
                if out.len() == (**cap & 0x3fff_ffff) as usize {
                    grow(cap);
                }
                let mut entry = MatchOut { head: head as i32, field04: 0, field08: 0 };
                if child_kind(head) == 0xb {
                    let (base, shift, stride) = child_info(head);
                    entry.field04 = (base + 0x30 + ((ret << 5) as usize)) as i32;
                    entry.field08 =
                        (base + 0x30 + ((shift << 5) as usize) + ((ret as i16 as i32 * stride) as usize)) as i32;
                }
                out.push(entry);
            }
        }
    }
    *result_out = result;
}

/// Init-and-dispatch state.
#[derive(Default)]
pub struct InitDispatchState {
    pub block_value: f32,
    pub block_flags: i32,
    pub node_self_is_sub: bool,
}

/// Init and dispatch (per the ledger trace): the block value takes
/// the large constant, the block flags zero, and the first node's
/// self pointer takes its sub address (modeled as the flag). The
/// entries value reads from the table at 0x1c20 plus the signed kind
/// byte shifted by 6 and lands in the output slot; the init seam
/// runs. The global object's query seam reports a byte; a zero byte
/// sets the global flag to one. When the global flag is not one, a
/// node whose self pointer no longer equals its sub address
/// dispatches through the v18 seam, and a block value different
/// from the sentinel constant queues through the final seam.
#[allow(clippy::too_many_arguments)]
pub fn init_and_dispatch(
    state: &mut InitDispatchState,
    kind: u8,
    table: &[u8],
    entries_value_out: &mut i32,
    big_const: f32,
    sentinel_const: f32,
    global_flag: &mut i32,
    init: &mut dyn FnMut(&mut InitDispatchState),
    query_global: &mut dyn FnMut() -> u8,
    dispatch_v18: &mut dyn FnMut(),
    queue_op: &mut dyn FnMut(),
) {
    state.block_value = big_const;
    state.block_flags = 0;
    state.node_self_is_sub = true;
    let offset = 0x1c20 + ((kind as i8 as i32) << 6);
    *entries_value_out = i32::from_le_bytes([
        table[offset as usize],
        table[offset as usize + 1],
        table[offset as usize + 2],
        table[offset as usize + 3],
    ]);
    init(state);
    let byte = query_global();
    if byte == 0 {
        *global_flag = 1;
    }
    if *global_flag != 1 {
        if !state.node_self_is_sub {
            dispatch_v18();
        }
        if state.block_value != sentinel_const {
            queue_op();
        }
    }
}

/// Process bodies (per the ledger trace): the context depth grows;
/// the world time is saved and replaced by the step built from the
/// begin/end fields (delta = finish − begin, inverse = zero for a
/// zero delta, else its reciprocal). With flag bit 0, each body is
/// pre-stepped through the seam, the step seam runs over all bodies
/// with stride 0xd0, and the broadphase seam runs. The process seam
/// always runs; flag bit 1 adds the post seam.
#[allow(clippy::too_many_arguments)]
pub fn process_bodies(
    bodies: &[usize],
    flags: i32,
    begin: f32,
    finish: f32,
    depth: &mut i32,
    get_time: &mut dyn FnMut() -> [f32; 4],
    set_time: &mut dyn FnMut([f32; 4]),
    pre_step: &mut dyn FnMut(usize),
    step_all: &mut dyn FnMut(&[f32; 4], &[usize], i32),
    broadphase: &mut dyn FnMut(&[usize]),
    process: &mut dyn FnMut(&[usize]),
    post: &mut dyn FnMut(&[usize], i32),
) {
    *depth += 1;
    let _saved = get_time();
    let delta = finish - begin;
    let step = [
        begin,
        finish,
        delta,
        if delta == 0.0 { 0.0 } else { 1.0 / delta },
    ];
    set_time(step);
    if flags & 1 != 0 {
        for &b in bodies {
            pre_step(b);
        }
        step_all(&step, bodies, 0xd0);
        broadphase(bodies);
    }
    process(bodies);
    if flags & 2 != 0 {
        post(bodies, 0);
    }
}

/// Solve with solver: a fresh solver runs over the three operands
/// through the seam.
pub fn solve_with_solver(a: usize, b: usize, c: usize, solve: &mut dyn FnMut(usize, usize, usize)) {
    solve(a, b, c);
}

/// VM state reset: the six fields take their defaults (the capacity
/// state takes the local marker 0x80000000, the index field −1).
pub fn vm_state_reset(state: &mut [i32; 7]) {
    state[0] = 0;
    state[1] = 0;
    state[2] = 0x8000_0000u32 as i32;
    state[3] = 0;
    state[4] = -1;
    state[5] = 0;
    state[6] = 0;
}

/// Setup and process shape (per the ledger trace): the one-time
/// allocation seam must succeed (a zero result returns false); the
/// input is stored (modeled by the caller), the setup seam builds
/// the local data, its field at 0x44 zeroes, the hit flag clears,
/// the process seam runs against the shape, and the hit flag
/// returns.
pub fn setup_and_process_shape(
    initialized: &mut bool,
    allocate: &mut dyn FnMut(u32) -> usize,
    setup: &mut dyn FnMut(&mut [u32; 18]),
    process: &mut dyn FnMut(&[u32; 18]) -> bool,
) -> bool {
    if !*initialized {
        if allocate(4) == 0 {
            return false;
        }
        *initialized = true;
    }
    let mut local = [0u32; 18];
    setup(&mut local);
    local[17] = 0;
    process(&local)
}

/// Run collector: a collector is constructed from the data argument
/// through the seam and the collision process runs with the
/// arguments reordered (second, first, third).
pub fn run_collector(
    arg_a: i32,
    arg_b: i32,
    arg_c: i32,
    data: i32,
    make_collector: &mut dyn FnMut(i32),
    process: &mut dyn FnMut(i32, i32, i32),
) {
    make_collector(data);
    process(arg_b, arg_a, arg_c);
}

/// Forward to target: the target's slot-0x10 handler receives the
/// three arguments unchanged.
pub fn forward_to_target(a: f32, b: f32, c: i32, target: &mut dyn FnMut(f32, f32, i32) -> i32) -> i32 {
    target(a, b, c)
}

/// Build header and dispatch handler (per the ledger trace): a
/// 0x10-byte header is allocated with class 0x1f; its user value,
/// byte count (16), format (1), and tag (the string address
/// constant) are set. The motion state initializes and transforms
/// through the seams; the kind byte selects from one of two tables
/// (offset 0x5a0 when the state flag is set, else 0x1a0) at
/// (sequence << 5) + sub-index; the handler for that kind runs with
/// the assembled callback arguments and its result lands in the
/// header, which returns.
#[allow(clippy::too_many_arguments)]
pub fn build_header_and_dispatch(
    value: i32,
    tag_const: usize,
    sequence: i32,
    sub_index: i32,
    state_flag: bool,
    state_bytes: &[u8],
    allocate: &mut dyn FnMut(u32, u32) -> usize,
    motion_init: &mut dyn FnMut(),
    motion_apply: &mut dyn FnMut(),
    handler_of: &mut dyn FnMut(u8) -> usize,
    run_handler: &mut dyn FnMut(usize, i32) -> i32,
    header_out: &mut [i32; 4],
) -> usize {
    let header = allocate(0x10, 0x1f);
    *header_out = [value, 16, 1, 0];
    let _ = tag_const;
    motion_init();
    motion_apply();
    let table_base = if state_flag { 0x5a0 } else { 0x1a0 };
    let kind = state_bytes[table_base + ((sequence << 5) + sub_index) as usize];
    let handler = handler_of(kind);
    let result = run_handler(handler, value);
    header_out[3] = result;
    header
}

/// Process source: the input assembles from the source (its body's
/// field at 0x14, a zero field, the source itself) and the collision
/// process seam runs with the four arguments.
pub fn process_source(
    body_field: i32,
    source: usize,
    args: [i32; 4],
    process: &mut dyn FnMut(i32, i32, usize, [i32; 4]) -> i32,
) -> i32 {
    process(body_field, 0, source, args)
}

/// Dispatch closest points: the composed transform and child body
/// (parent, composed motion, contained shape, key zero) assemble;
/// the agent index comes from the dispatcher's type map for the
/// child's shape type against the second body's shape type, and its
/// closest-points function runs through the seam.
pub fn dispatch_closest_points(
    child_type: i32,
    other_type: i32,
    compose: &mut dyn FnMut(),
    agent_of: &mut dyn FnMut(i32, i32) -> usize,
    run: &mut dyn FnMut(usize),
) {
    compose();
    let agent = agent_of(child_type, other_type);
    run(agent);
}

/// Process transform shape collision: the composed transform and
/// child body assemble the same way, and the dispatcher's function
/// for the child's shape type against the second shape's type runs
/// through the seam.
pub fn process_transform_shape_collision(
    child_type: i32,
    other_type: i32,
    compose: &mut dyn FnMut(),
    function_of: &mut dyn FnMut(i32, i32) -> usize,
    run: &mut dyn FnMut(usize),
) {
    compose();
    let function = function_of(child_type, other_type);
    run(function);
}

/// Create transform agent: a symmetric agent is constructed from the
/// two bodies, the input, and the contact manager through the seam.
pub fn create_transform_agent(construct: &mut dyn FnMut() -> usize) -> usize {
    construct()
}

/// Query state for the KDOP geometry virtual machine.
#[derive(Clone, Copy, Default)]
pub struct KdopQueryState {
    pub origin: [i32; 3],
    pub shift: i32,
    pub upper: [i32; 3],
    pub lower: [i32; 3],
    pub properties: [i32; 12],
    pub primitive_offset: u32,
}

/// KDOP geometry virtual machine (per the ledger trace): the
/// one-time allocation seam must succeed before the first run. The
/// interpreter walks the code with a working copy of the query state
/// (the original activates a local copy on the first state-changing
/// opcode; all reads see the same values). Diagonal opcodes
/// 0x13-0x1c compute their left/right/high/low from the opcode's
/// axis combination and share the diagonal tail: advance four; when
/// the low end is within the right bound, a high end below the left
/// bound skips the block, otherwise the run returns; else the block
/// length (the fourth code byte) either skips the block (high end
/// at or above the left bound) or recurses into it and then skips.
/// Axial opcodes 0x10-0x12 and 0x20-0x25 follow their own guard and
/// skip/recurse shapes; 0x26-0x28 and 0x29-0x2b are range guards
/// that return on failure. Opcode 5 skips a block, 6 and 7 jump by
/// a 16/24-bit distance, 12 relocates to a 512-byte code page.
/// Opcodes 1-4 subdivide: the origin shifts and scales, the bounds
/// rescale by the inverse shift (lower bounds gain one). Opcodes
/// 9-11 adjust the primitive offset (11 sets it absolutely).
/// Property opcodes 0x60-0x6b store a 1/2/4-byte value into the
/// property lanes. Emit opcodes (0x50-0x53 wide, 0x30-0x4f narrow)
/// append the masked hit value and return. Unknown opcodes report
/// through the error seam and continue.
#[allow(clippy::too_many_arguments)]
pub fn kdop_geometry_vm_execute(
    code: &[u8],
    state: &KdopQueryState,
    pc_start: usize,
    code_offset_start: i32,
    primitive_mask: u32,
    hits: &mut Vec<u32>,
    hits_capacity: &mut u32,
    initialized: &mut bool,
    allocate: &mut dyn FnMut(u32) -> usize,
    grow_hits: &mut dyn FnMut(&mut u32),
    report_error: &mut dyn FnMut(),
) {
    if !*initialized {
        if allocate(4) == 0 {
            return;
        }
        *initialized = true;
    }
    let mut cur = *state;
    let mut pc = pc_start;
    let mut code_offset = code_offset_start;
    loop {
        let op = code[pc] as i32;
        match op {
            0x13..=0x1c => {
                let b1 = code[pc + 1] as i32;
                let b2 = code[pc + 2] as i32;
                let (left, right, high, low) = match op {
                    0x13 => (b1 * 2, b2 * 2, cur.upper[1] + cur.upper[2], cur.lower[1] + cur.lower[2]),
                    0x14 => (b1 * 2 - 255, b2 * 2 - 255, cur.upper[1] - cur.lower[2], cur.lower[1] - cur.upper[2]),
                    0x15 => (b1 * 2, b2 * 2, cur.upper[0] + cur.upper[2], cur.lower[0] + cur.lower[2]),
                    0x16 => (b1 * 2 - 255, b2 * 2 - 255, cur.upper[0] - cur.lower[2], cur.lower[0] - cur.upper[2]),
                    0x17 => (b1 * 2, b2 * 2, cur.upper[0] + cur.upper[1], cur.lower[0] + cur.lower[1]),
                    0x18 => (b1 * 2 - 255, b2 * 2 - 255, cur.upper[0] - cur.lower[1], cur.lower[0] - cur.upper[1]),
                    0x19 => (b1 * 3, b2 * 3, cur.upper[2] + cur.upper[1] + cur.upper[0], cur.lower[2] + cur.lower[1] + cur.lower[0]),
                    0x1a => ((b1 - 85) * 3, (b2 - 85) * 3, cur.upper[1] - cur.lower[2] + cur.upper[0], cur.lower[1] - cur.upper[2] + cur.lower[0]),
                    0x1b => ((b1 - 85) * 3, (b2 - 85) * 3, cur.upper[2] - cur.lower[1] + cur.upper[0], cur.lower[2] - cur.upper[1] + cur.lower[0]),
                    _ => ((b1 - 170) * 3, (b2 - 170) * 3, cur.upper[0] - cur.lower[2] - cur.lower[1], cur.lower[0] - cur.upper[2] - cur.upper[1]),
                };
                pc += 4;
                if low <= right {
                    if high < left {
                        continue;
                    }
                    return;
                }
                let length = code[pc - 1] as usize;
                if high >= left {
                    pc += length;
                    continue;
                }
                kdop_geometry_vm_execute(code, &cur, pc, code_offset, primitive_mask, hits, hits_capacity, initialized, allocate, grow_hits, report_error);
                pc += length;
            }
            0x10..=0x12 => {
                let axis = (op - 0x10) as usize;
                let left = code[pc + 1] as i32;
                let right = code[pc + 2] as i32;
                let high = cur.upper[axis];
                pc += 4;
                if cur.lower[axis] <= right {
                    if high < left {
                        continue;
                    }
                    return;
                }
                let length = code[pc - 1] as usize;
                pc += length;
                if high < left {
                    kdop_geometry_vm_execute(code, &cur, pc - length, code_offset, primitive_mask, hits, hits_capacity, initialized, allocate, grow_hits, report_error);
                }
            }
            0x20..=0x22 => {
                let axis = (op - 0x20) as usize;
                let right = code[pc + 1] as i32;
                pc += 3;
                if cur.lower[axis] <= right {
                    continue;
                }
                let length = code[pc - 1] as usize;
                pc += length;
                if cur.upper[axis] > right {
                    continue;
                }
                kdop_geometry_vm_execute(code, &cur, pc - length, code_offset, primitive_mask, hits, hits_capacity, initialized, allocate, grow_hits, report_error);
            }
            0x23..=0x25 => {
                let axis = (op - 0x23) as usize;
                let left = code[pc + 1] as i32;
                let right = code[pc + 2] as i32;
                let high = cur.upper[axis];
                let length = (((code[pc + 3] as i32) << 8) + code[pc + 4] as i32) as usize;
                pc += 7;
                if cur.lower[axis] <= right {
                    if high >= left {
                        return;
                    }
                    pc += length;
                    continue;
                }
                let other = (((code[pc - 2] as i32) << 8) + code[pc - 1] as i32) as usize;
                pc += other;
                if high < left {
                    kdop_geometry_vm_execute(code, &cur, pc + length - other, code_offset, primitive_mask, hits, hits_capacity, initialized, allocate, grow_hits, report_error);
                }
            }
            0x26..=0x28 => {
                let axis = (op - 0x26) as usize;
                if cur.lower[axis] < code[pc + 1] as i32 {
                    return;
                }
                if cur.upper[axis] >= code[pc + 2] as i32 {
                    return;
                }
                pc += 3;
            }
            0x29..=0x2b => {
                let axis = (op - 0x29) as usize;
                let a = code[pc + 1] as i32;
                let mut b = code[pc + 2] as i32;
                b += a << 8;
                let c = code[pc + 3] as i32;
                b = (b << 8) + c;
                if cur.lower[axis] < b {
                    return;
                }
                let right = (((code[pc + 4] as i32) << 8) + code[pc + 5] as i32) << 8;
                let right = right + code[pc + 6] as i32;
                if cur.upper[axis] > right {
                    return;
                }
                pc += 7;
            }
            5 => {
                pc += 2;
                let length = code[pc - 1] as usize;
                pc += length;
            }
            6 => {
                let a = code[pc + 1] as i32;
                let b = code[pc + 2] as i32;
                pc += 3;
                pc += ((a << 8) + b) as usize;
            }
            7 => {
                let a = code[pc + 1] as i32;
                let b = code[pc + 2] as i32;
                let c = code[pc + 3] as i32;
                pc += 4;
                let jump = ((a << 8) + b) << 8;
                pc += (jump + c) as usize;
            }
            12 => {
                code_offset = ((code[pc + 1] as i32) << 8) | code[pc + 2] as i32;
                pc = (code_offset << 9) as usize;
            }
            1..=4 => {
                let ox = (code[pc + 1] as i32 + cur.origin[0]) << op;
                let oy = (code[pc + 2] as i32 + cur.origin[1]) << op;
                let oz = (code[pc + 3] as i32 + cur.origin[2]) << op;
                let combined_shift = cur.shift + op;
                let inverse_shift = 16 - combined_shift;
                let mut q = cur;
                q.origin = [ox, oy, oz];
                q.shift = combined_shift;
                q.upper[0] = (cur.upper[0] >> inverse_shift) - ox;
                q.upper[1] = (cur.upper[1] >> inverse_shift) - oy;
                q.upper[2] = (cur.upper[2] >> inverse_shift) - oz;
                q.lower[0] = (cur.lower[0] >> inverse_shift) - ox + 1;
                q.lower[1] = (cur.lower[1] >> inverse_shift) - oy + 1;
                q.lower[2] = (cur.lower[2] >> inverse_shift) - oz + 1;
                q.properties[0] = cur.properties[0];
                q.primitive_offset = cur.primitive_offset;
                cur = q;
                pc += 4;
            }
            9 => {
                let length = code[pc + 1] as u32;
                cur.primitive_offset = cur.primitive_offset.wrapping_add(length);
                pc += 2;
            }
            10 => {
                let length = ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32;
                cur.primitive_offset = cur.primitive_offset.wrapping_add(length);
                pc += 3;
            }
            11 => {
                let length = ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32;
                let length = (length << 8) + code[pc + 3] as u32;
                let length = (length << 8) + code[pc + 4] as u32;
                cur.primitive_offset = length;
                pc += 5;
            }
            13 => {
                pc += 5;
            }
            0x60..=0x6b => {
                let idx = (op - 0x60) as usize;
                let (value, advance) = match op {
                    0x60..=0x63 => (code[pc + 1] as i32, 2usize),
                    0x64..=0x67 => (((code[pc + 1] as i32) << 8) + code[pc + 2] as i32, 3usize),
                    _ => {
                        let v = (((code[pc + 1] as i32) << 8) + code[pc + 2] as i32) << 8;
                        let v = (v + code[pc + 3] as i32) << 8;
                        (v + code[pc + 4] as i32, 5usize)
                    }
                };
                cur.properties[idx] = value;
                pc += advance;
            }
            0x50..=0x53 | 0x30..=0x4f => {
                let term: u32 = match op {
                    0x50 => code[pc + 1] as u32,
                    0x51 => ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32,
                    0x52 => {
                        let v = ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32;
                        (v << 8) + code[pc + 3] as u32
                    }
                    0x53 => {
                        let v = ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32;
                        let v = (v << 8) + code[pc + 3] as u32;
                        (v << 8) + code[pc + 4] as u32
                    }
                    _ => (op - 0x30) as u32,
                };
                let key = cur.primitive_offset.wrapping_add(term);
                let value = (((code_offset << 8) as u32) & primitive_mask) | key;
                if hits.len() == (*hits_capacity & 0x3fff_ffff) as usize {
                    grow_hits(hits_capacity);
                }
                hits.push(value);
                return;
            }
            _ => {
                report_error();
                pc += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_defaults() {
        let mut s = [9i32; 7];
        vm_state_reset(&mut s);
        assert_eq!(s[2], 0x8000_0000u32 as i32);
        assert_eq!(s[4], -1);
    }

    #[test]
    fn priority_compare_paths() {
        assert!(compare_item_priority(&[5], 0, 10, &[7], 0, 20));
        assert!(compare_item_priority(&[7], 0, 10, &[7], 0, 20));
        assert!(!compare_item_priority(&[9], 0, 10, &[7], 0, 20));
    }

    #[test]
    fn kdop_emit_terminal() {
        // opcode 0x30 (emit term 0) at pc 0, then padding
        let code = [0x30u8, 0, 0, 0];
        let state = KdopQueryState::default();
        let mut hits = Vec::new();
        let mut cap = 4u32;
        let mut init = true;
        kdop_geometry_vm_execute(
            &code,
            &state,
            0,
            0,
            0xffff_ff00,
            &mut hits,
            &mut cap,
            &mut init,
            &mut |_| 1,
            &mut |_| {},
            &mut || {},
        );
        assert_eq!(hits, vec![0]);
    }
}
