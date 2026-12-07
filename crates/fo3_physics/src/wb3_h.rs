//! WB3 physics bundle, part H: container growth, solver setup, entity
//! activation and listeners, phantom overlap management, world add and
//! listener routing, trace calls, continuous simulation, and the
//! simulation step dispatch.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants arrive
//! as parameters.

fn read_f32(bytes: &[u8], off: usize) -> f32 {
    f32::from_le_bytes(bytes[off..off + 4].try_into().unwrap())
}

/// A growable container header over an int buffer.
pub struct GrowContainer {
    pub count: i32,
    pub capacity: i32,
    pub max_capacity: i32,
    pub elem_size: i32,
    pub data: Vec<i32>,
}

/// Container append slot: when full, the new capacity is max(count, 2)
/// doubled and clamped to the maximum, the container is reallocated and
/// copied (the old storage freed — all folded into the seam) and the
/// grew flag is set. The count increments and the new element's ints are
/// zeroed. Returns the element's int index in the buffer, computed as
/// the original's byte offset (capacity * 32 + 0x30 header, then the old
/// count times the element size) divided by four.
pub fn container_append_slot(
    c: &mut GrowContainer,
    grew: &mut bool,
    reallocate: &mut dyn FnMut(&mut GrowContainer, i32),
) -> usize {
    let i_count = c.count;
    if i_count >= c.capacity {
        let mut new_capacity = if i_count > 2 { i_count } else { 2 };
        new_capacity *= 2;
        if new_capacity >= c.max_capacity {
            new_capacity = c.max_capacity;
        }
        reallocate(c, new_capacity);
        *grew = true;
    }
    c.count = i_count + 1;
    let elem_size = c.elem_size;
    let slot = ((c.capacity * 32 + 0x30) / 4 + i_count * (elem_size / 4)) as usize;
    let n = (elem_size >> 2) as usize;
    if c.data.len() < slot + n {
        c.data.resize(slot + n, 0);
    }
    for k in 0..n {
        c.data[slot + k] = 0;
    }
    slot
}

/// Actor entry resolution: for each of the two entries that is empty,
/// the other entry is recovered by XOR (entries[1] ^ entries[0] ^
/// entries[i]); its field at 0x08 gives the constraint and the
/// constraint's field at 0x24 the referenced object, which is stored and
/// referenced.
pub fn actor_entries_resolve(
    entries: &mut [usize; 2],
    deref: &mut dyn FnMut(usize, usize) -> usize,
    add_ref: &mut dyn FnMut(usize),
) {
    for i in 0..2 {
        if entries[i] == 0 {
            let other = entries[1] ^ entries[0] ^ entries[i];
            if other != 0 {
                let constraint = deref(other, 0x08);
                if constraint != 0 {
                    let referenced = deref(constraint, 0x24);
                    entries[i] = referenced;
                    add_ref(referenced);
                }
            }
        }
    }
}

/// Solver state for the reset step.
#[derive(Default)]
pub struct SolverState {
    pub current_a: i32,
    pub reset_a: i32,
    pub desired_a: i32,
    pub current_b: i32,
    pub reset_b: i32,
    pub desired_b: i32,
    pub range: Vec<f32>,
}

/// Solver setup reset: with reset == 0 the current pair is restored
/// from the reset pair; the float range is zeroed end to end (the
/// original also leaves its cursor at the end); each current value that
/// differs from its desired value fires the notification; finally both
/// currents take the desired values.
pub fn solver_setup_reset(state: &mut SolverState, reset: i32, notify: &mut dyn FnMut(i32)) {
    if reset == 0 {
        state.current_a = state.reset_a;
        state.current_b = state.reset_b;
    }
    for v in state.range.iter_mut() {
        *v = 0.0;
    }
    if state.current_a != state.desired_a {
        notify(state.current_a);
    }
    if state.current_b != state.desired_b {
        notify(state.current_b);
    }
    state.current_a = state.desired_a;
    state.current_b = state.desired_b;
}

/// Task header layout result (offsets relative to the buffer start).
pub struct TaskHeader {
    pub accumulator_off: usize,
    pub byte_array_off: usize,
    pub int_array_off: usize,
    pub buffer_size: i32,
}

/// Solver buffer layout: the accumulator region is count * 128 + 0x90
/// (the accumulator record is 128 bytes: a 16-byte header, four vectors
/// and a 3-vector matrix); blocks = (max constraint info size / 0x90 +
/// 4) * 2; the schema region is the schema byte size + 16 + (blocks <<
/// 4); the temporary region is (temporary count * 4 + 8 + blocks * 12 +
/// 15) & !15. When the buffer is present, the first accumulator is
/// initialized as fixed and accumulator[count + 1]'s type is set to 3.
/// Returns the header offsets and the total size.
pub fn solver_buffer_layout(
    entity_count: i32,
    max_constraint_info_size: i32,
    schema_byte_size: i32,
    solver_element_temporary_count: i32,
    buffer_present: bool,
    init_fixed: &mut dyn FnMut(),
    mark_type: &mut dyn FnMut(usize),
) -> TaskHeader {
    let accumulator_off = 0usize;
    let accumulator_size = entity_count * 128 + 0x90;
    let mut cursor = accumulator_size as usize;
    let blocks = (max_constraint_info_size / 0x90 + 4) * 2;
    let byte_array_off = cursor;
    let schema_size = schema_byte_size + 16 + (blocks << 4);
    cursor += schema_size as usize;
    let temporary_size = (solver_element_temporary_count * 4 + 8 + blocks * 12 + 15) & !15;
    let int_array_off = cursor;
    cursor += temporary_size as usize;
    let size = cursor as i32;
    if buffer_present {
        init_fixed();
        mark_type((entity_count + 1) as usize);
    }
    TaskHeader {
        accumulator_off,
        byte_array_off,
        int_array_off,
        buffer_size: size,
    }
}

/// A built accumulator.
#[derive(Clone, Copy, Default)]
pub struct Accumulator {
    pub linear: [f32; 4],
    pub center: [f32; 4],
    pub angular: [f32; 4],
    pub scratch: [f32; 4],
}

/// Entity accumulator setup: for each entity, the accumulator is built
/// from its data at the offset, its center copies the linear part and
/// its scratch the angular part; the entity's flag is saved, forced to
/// 255 for the process call, the entity is submitted, and the flag is
/// restored.
#[allow(clippy::too_many_arguments)]
pub fn entity_accumulator_setup(
    entities: &[usize],
    offset: i32,
    flag_of: &mut dyn FnMut(usize) -> u8,
    set_flag: &mut dyn FnMut(usize, u8),
    build_accumulator: &mut dyn FnMut(usize, i32) -> Accumulator,
    process: &mut dyn FnMut(&Accumulator, usize),
    submit: &mut dyn FnMut(usize),
) {
    for e in entities {
        let mut acc = build_accumulator(*e, offset);
        acc.center = acc.linear;
        acc.scratch = acc.angular;
        let saved = flag_of(*e);
        set_flag(*e, 255);
        process(&acc, *e);
        submit(*e);
        set_flag(*e, saved);
    }
}

/// Entity activation check: when the island is absent or inactive, the
/// motion type is not 7 and a world exists, the deactivation frame
/// counters reset, the entity joins the world list, and the flag bits
/// are set from the world's deactivation settings.
#[allow(clippy::too_many_arguments)]
pub fn entity_activate_check(
    island_active: Option<bool>,
    motion_type: i32,
    world_present: bool,
    want_deactivation: bool,
    frame_a: i32,
    frame_b: i32,
    reset_frames: &mut dyn FnMut(),
    add_entry: &mut dyn FnMut(),
    set_flags: &mut dyn FnMut(bool, i32, i32),
) {
    let active = island_active.unwrap_or(false);
    if !active && motion_type != 7 && world_present {
        reset_frames();
        add_entry();
        set_flags(want_deactivation, frame_a, frame_b);
    }
}

/// The listener set: two small arrays.
#[derive(Default)]
pub struct ListenerSet {
    pub head: Vec<usize>,
    pub second: Vec<usize>,
}

/// Listeners ensure-and-remove: when the listener set is absent it is
/// allocated (thread-local free list or heap, initialized with both
/// arrays empty and capacity state 0x8000; failure leaves it absent —
/// folded into the seam). The listener's slot in the second array is
/// zeroed when present.
pub fn listeners_ensure_and_remove(
    listeners: &mut Option<ListenerSet>,
    listener: usize,
    alloc: &mut dyn FnMut() -> Option<ListenerSet>,
) {
    if listeners.is_none() {
        *listeners = alloc();
    }
    if let Some(set) = listeners.as_mut() {
        if let Some(pos) = set.second.iter().position(|x| *x == listener) {
            set.second[pos] = 0;
        }
    }
}

/// Entity removal callbacks: the container's listeners run in reverse
/// order, skipping empty slots, each bracketed by the timer records;
/// then each of the three arrays is drained from the front — the
/// callback on element 0 (which removes it) repeats, timer-bracketed,
/// until the array is empty.
#[allow(clippy::too_many_arguments)]
pub fn entity_remove_callbacks(
    listeners1: &[usize],
    has_container: bool,
    arr_a: &mut Vec<usize>,
    arr_b: &mut Vec<usize>,
    arr_c: &mut Vec<usize>,
    timer: &mut dyn FnMut(&str),
    call1: &mut dyn FnMut(usize),
    drain_a: &mut dyn FnMut(&mut Vec<usize>),
    drain_b: &mut dyn FnMut(&mut Vec<usize>),
    drain_c: &mut dyn FnMut(&mut Vec<usize>),
) {
    if has_container {
        for i in (0..listeners1.len()).rev() {
            if listeners1[i] != 0 {
                timer("TtentRemCb");
                call1(listeners1[i]);
                timer("Et");
            }
        }
    }
    while !arr_a.is_empty() {
        timer("TtentRemCb");
        drain_a(arr_a);
        timer("Et");
    }
    while !arr_b.is_empty() {
        timer("TtentRemCb");
        drain_b(arr_b);
        timer("Et");
    }
    while !arr_c.is_empty() {
        timer("TtentRemCb");
        drain_c(arr_c);
        timer("Et");
    }
}

/// AABB phantom remove: the collidable is searched linearly; listeners
/// are notified of presence BEFORE any removal; a found entry is
/// swap-removed (the last element refills its slot as the count drops).
pub fn aabb_phantom_remove(
    list: &mut Vec<usize>,
    collidable: usize,
    notify: &mut dyn FnMut(usize, bool),
) {
    let mut index = -1i32;
    for (i, e) in list.iter().enumerate() {
        if *e == collidable {
            index = i as i32;
            break;
        }
    }
    notify(collidable, index >= 0);
    if index >= 0 {
        let last = list.len() - 1;
        list[index as usize] = list[last];
        list.truncate(last);
    }
}

/// One world entry: an owned object and its listener.
#[derive(Clone, Copy)]
pub struct WorldEntry {
    pub object: usize,
    pub listener: usize,
}

/// World owned remove: an unflagged owned object returns at once. The
/// entries are scanned from the last; on a match the listeners are
/// notified (present), the entry's listener is visited (with a fresh
/// reference-counted visitor, folded into the seam), the entry is
/// swap-removed and the function returns. No match notifies absent.
pub fn world_owned_remove(
    entries: &mut Vec<WorldEntry>,
    owned: usize,
    owned_flag: bool,
    notify: &mut dyn FnMut(usize, bool),
    visit: &mut dyn FnMut(usize),
) {
    if !owned_flag {
        return;
    }
    for i in (0..entries.len()).rev() {
        if entries[i].object == owned {
            notify(owned, true);
            let listener = entries[i].listener;
            if listener != 0 {
                visit(listener);
            }
            let last = entries.len() - 1;
            entries[i] = entries[last];
            entries.truncate(last);
            return;
        }
    }
    notify(owned, false);
}

/// Phantom broadphase pair: when point A's type is 2, A's collidable's
/// phantom gains B's collidable as overlapping; symmetrically for B.
pub fn phantom_broadphase_pair(
    type_a: i32,
    type_b: i32,
    owner_a: usize,
    owner_b: usize,
    phantom_of: &mut dyn FnMut(usize) -> usize,
    add_overlapping: &mut dyn FnMut(usize, usize),
) {
    if type_a == 2 {
        let phantom = phantom_of(owner_a);
        add_overlapping(phantom, owner_b);
    }
    if type_b == 2 {
        let phantom = phantom_of(owner_b);
        add_overlapping(phantom, owner_a);
    }
}

/// Shape phantom set shape: with a queue that already has pending
/// operations, the set is enqueued as an operation (type 5) and 0
/// returns. Otherwise the queue is locked (pending count incremented),
/// the new shape is referenced, the old shape's reference is released
/// and replaced, the queue is notified, this object is notified, the
/// queue post runs and unlocks; 1 returns.
#[allow(clippy::too_many_arguments)]
pub fn shape_phantom_set_shape(
    queue: usize,
    pending_count: &mut i32,
    current_shape: &mut usize,
    new_shape: usize,
    self_id: usize,
    enqueue: &mut dyn FnMut(usize, i32, usize, usize),
    lock_notify: &mut dyn FnMut(usize, usize),
    add_ref: &mut dyn FnMut(usize),
    remove_ref: &mut dyn FnMut(usize),
    notify: &mut dyn FnMut(),
    post_a: &mut dyn FnMut(usize, usize),
    post_b: &mut dyn FnMut(usize, usize),
    unlock: &mut dyn FnMut(usize),
) -> u32 {
    if queue != 0 && *pending_count != 0 {
        enqueue(queue, 5, self_id, new_shape);
        return 0;
    }
    if queue != 0 {
        *pending_count += 1;
        lock_notify(queue, self_id);
    }
    add_ref(new_shape);
    if *current_shape != 0 {
        remove_ref(*current_shape);
    }
    *current_shape = new_shape;
    if queue != 0 {
        post_a(queue, self_id);
    }
    notify();
    if queue != 0 {
        post_b(queue, self_id);
        unlock(queue);
    }
    1
}

/// Simple phantom remove: only with a shape present — the list is
/// scanned from the last; a match notifies present, swap-removes and
/// returns; no match notifies absent.
pub fn simple_phantom_remove(
    list: &mut Vec<usize>,
    shape_present: bool,
    collidable: usize,
    notify: &mut dyn FnMut(usize, bool),
) {
    if shape_present {
        for i in (0..list.len()).rev() {
            if list[i] == collidable {
                notify(collidable, true);
                let last = list.len() - 1;
                list[i] = list[last];
                list.truncate(last);
                return;
            }
        }
        notify(collidable, false);
    }
}

/// World add state.
#[derive(Default)]
pub struct WorldAddState {
    pub batch_depth: u32,
    pub num_pending: usize,
}

/// World add entity: with a world and entity present, a missing physics
/// entity or flags intersecting 0x30 returns true at once. In batch mode
/// the 0x20 flag is set, a pending count of 3000 flushes the queue
/// (process, release, clear, flush — one seam), the entity is prepared
/// and queued. Otherwise the entity is processed directly and its
/// boolean result returns.
#[allow(clippy::too_many_arguments)]
pub fn world_add_entity(
    world_present: bool,
    entity_present: bool,
    hk_entity_flags: Option<u32>,
    state: &mut WorldAddState,
    pending: &mut Vec<usize>,
    entity: usize,
    flush: &mut dyn FnMut(),
    prepare: &mut dyn FnMut(usize),
    process: &mut dyn FnMut(usize) -> bool,
    set_flag: &mut dyn FnMut(u32),
) -> bool {
    let mut result = false;
    if world_present && entity_present {
        match hk_entity_flags {
            None => return true,
            Some(f) if f & 0x30 != 0 => return true,
            _ => {}
        }
        if state.batch_depth > 0 {
            set_flag(0x20);
            if state.num_pending >= 3000 {
                flush();
            }
            prepare(entity);
            pending.push(entity);
            state.num_pending += 1;
            result = true;
        } else {
            result = process(entity);
        }
    }
    result
}

/// World listener add: the entity is appended to the world's entry
/// array (growing at capacity, where the capacity is the state masked
/// with 0x3fff as an unsigned short, as written). An island with storage
/// index 0xffff and a world byte other than 7 moves the entity from its
/// island to the target island and returns. An entity already on the
/// target island, or a world byte of 7, returns; otherwise the island
/// reassignment runs.
#[allow(clippy::too_many_arguments)]
pub fn world_listener_add(
    entries: &mut Vec<usize>,
    capacity_state: i32,
    entity: usize,
    island_storage_index: u16,
    world_byte: u8,
    island_is_target: bool,
    grow: &mut dyn FnMut(),
    remove_entry: &mut dyn FnMut(usize),
    add_item: &mut dyn FnMut(usize),
    reassign: &mut dyn FnMut(usize),
) {
    let capacity = (capacity_state & 0x3fff) as u16;
    if entries.len() == capacity as usize {
        grow();
    }
    entries.push(entity);
    if island_storage_index == 0xffff {
        if world_byte != 7 {
            remove_entry(entity);
            add_item(entity);
            return;
        }
    }
    if island_is_target {
        return;
    }
    if world_byte == 7 {
        return;
    }
    reassign(entity);
}

/// Trace conditional call: the first trace record is written; when the
/// second value reaches the threshold field the call runs; the second
/// trace record follows. The record writes (with their timestamps) are
/// the two seams.
pub fn trace_conditional_call(
    first: &mut f32,
    second: &f32,
    threshold: f32,
    trace_a: &mut dyn FnMut(),
    trace_b: &mut dyn FnMut(),
    call: &mut dyn FnMut(&mut f32, &f32),
) {
    trace_a();
    if *second >= threshold {
        call(first, second);
    }
    trace_b();
}

/// Advance simulation: a stored failure result retries the step and a
/// non-null result returns (the section ordering flag folds into the
/// seam). Otherwise the clamped time is taken; with TOI enabled its step
/// may produce the new failure result; the state is cleared, the delta
/// stored, and null returns.
pub fn advance_simulation(
    has_failure_result: bool,
    toi_enabled: bool,
    clamped_time: &mut dyn FnMut() -> f32,
    retry: &mut dyn FnMut() -> usize,
    toi_step: &mut dyn FnMut(f32) -> usize,
    failure_out: &mut usize,
    delta_out: &mut f32,
) -> usize {
    if has_failure_result {
        let q = retry();
        if q != 0 {
            return q;
        }
    }
    let delta = clamped_time();
    if toi_enabled {
        let p = toi_step(delta);
        if p != 0 {
            *failure_out = p;
            return p;
        }
    }
    *failure_out = 0;
    *delta_out = delta;
    0
}

/// Maximum scaled value index: the initial best is the table float at
/// the row (table base plus the row shift times 64) offset 0x1c50,
/// times the row factor. Four-at-a-time unrolled comparisons (absolute
/// value times scale, strictly greater) run while the count allows, then
/// the tail runs one at a time. Returns the winning index or -1.
pub fn max_scaled_value_index(
    scale: f32,
    row_shift: i32,
    row_factor: f32,
    table: &[u8],
    values: &[f32],
) -> i32 {
    let row = (row_shift as usize) << 6;
    let mut best = read_f32(table, row + 0x1c50) * row_factor;
    let mut idx = -1i32;
    let mut i = 0i32;
    let count = values.len() as i32;
    if count >= 4 {
        let limit = count - 3;
        loop {
            for k in 0..4 {
                let v = values[(i + k) as usize].abs() * scale;
                if v > best {
                    best = v;
                    idx = i + k;
                }
            }
            i += 4;
            if i >= limit {
                break;
            }
        }
    }
    while i < count {
        let v = values[i as usize].abs() * scale;
        if v > best {
            best = v;
            idx = i;
        }
        i += 1;
    }
    idx
}

/// One sector record.
#[derive(Clone, Copy)]
pub struct SectorRecord {
    pub kind: i8,
    pub a: i32,
    pub b: i32,
    pub object: usize,
}

/// Sector record processing: after the opening clock write, each record
/// of each sector is processed (the per-record table entry setup folds
/// into the seam); the global state's query failing, or the state being
/// 1, sets the state to 1, writes the closing clock and aborts; a record
/// with free output calls its object, and one with a time of impact
/// takes the TOI step. The closing clock write ends a full pass.
/// Returns whether the pass completed.
#[allow(clippy::too_many_arguments)]
pub fn sector_records_process(
    sectors: &[&[SectorRecord]],
    process_record: &mut dyn FnMut(&SectorRecord) -> (bool, bool),
    query_ok: &mut dyn FnMut() -> bool,
    state_value: &mut dyn FnMut() -> i32,
    set_state: &mut dyn FnMut(i32),
    object_call: &mut dyn FnMut(&SectorRecord),
    toi_call: &mut dyn FnMut(&SectorRecord),
    clock: &mut dyn FnMut(i32),
) -> bool {
    clock(0);
    for sector in sectors {
        for x in *sector {
            let (has_free, has_toi) = process_record(x);
            if !query_ok() {
                set_state(1);
                clock(1);
                return false;
            }
            if state_value() == 1 {
                set_state(1);
                clock(1);
                return false;
            }
            if has_free {
                object_call(x);
            }
            if has_toi {
                toi_call(x);
            }
        }
    }
    clock(1);
    true
}

/// TOI context for the narrow phase.
#[derive(Clone, Copy)]
pub struct ToiContext {
    pub coeff_a: f32,
    pub b: f32,
    pub value: i32,
    pub f_value: f32,
    pub flags: i32,
    pub used_external: bool,
}

/// Narrow phase TOI: between the timer records, each item gets a fresh
/// context (coefficients zero, value from the caller's pointer-sized
/// argument, float from the global constant passed in, flags zero,
/// storage internal); the per-kind table entries are set up (folded
/// into the seam), the item is processed, and when the context spilled
/// to external storage the object's call runs with its two indices.
#[allow(clippy::too_many_arguments)]
pub fn narrow_phase_toi(
    items: &[usize],
    kinds: &[i8],
    a_values: &[i32],
    b_values: &[i32],
    global_float: f32,
    p_value: i32,
    timer: &mut dyn FnMut(&str),
    entries_setup: &mut dyn FnMut(i32),
    process: &mut dyn FnMut(usize, &mut ToiContext),
    object_call: &mut dyn FnMut(i32, i32, &mut ToiContext),
) {
    timer("TtNarrowPhaseTOI");
    for (n, x) in items.iter().enumerate() {
        let mut ctx = ToiContext {
            coeff_a: 0.0,
            b: 0.0,
            value: p_value,
            f_value: global_float,
            flags: 0,
            used_external: false,
        };
        entries_setup(kinds[n] as i32);
        process(*x, &mut ctx);
        if ctx.used_external {
            object_call(a_values[n], b_values[n], &mut ctx);
        }
    }
    timer("Et");
}

/// Simulation state.
#[derive(Default)]
pub struct SimState {
    pub sim_type: u32,
    pub elapsed: f32,
    pub sim_time: f32,
    pub step_delta: f32,
    pub has_stepped: u8,
}

/// Simulation step dispatch: the world pre-step runs; the step info is
/// (elapsed, simulation time) for type 3 and (simulation time,
/// simulation time + delta) otherwise; after the step, a global state
/// of 1 stamps the end record and returns the type unchanged. Type 2
/// advances the time, runs the post-collide under its world flag between
/// stamps, and marks the step; the type then clears and 0 returns.
#[allow(clippy::too_many_arguments)]
pub fn simulation_step_dispatch(
    state: &mut SimState,
    world_flag: i32,
    global_state: i32,
    pre_step: &mut dyn FnMut(),
    step: &mut dyn FnMut(f32, f32),
    post_collide: &mut dyn FnMut(f32, f32),
    stamp: &mut dyn FnMut(i32),
) -> u32 {
    pre_step();
    let (start, end) = if state.sim_type == 3 {
        (state.elapsed, state.sim_time)
    } else {
        (state.sim_time, state.sim_time + state.step_delta)
    };
    step(start, end);
    if global_state == 1 {
        stamp(0);
        return state.sim_type;
    }
    if state.sim_type == 2 {
        state.sim_time += state.step_delta;
        if world_flag != 0 {
            stamp(1);
            post_collide(start, end);
            stamp(0);
        }
        state.has_stepped = 1;
    }
    state.sim_type = 0;
    0
}

/// Simulation simulate: under the simulate timer, a nonzero type defers
/// to the step dispatch and returns its result. Otherwise the step runs
/// over (simulation time, + delta); a global state of 1 sets type 2 and
/// returns 2; the time advances; the post-collide callback runs under
/// its world flag between the post-collide and end timer records; the
/// step is marked, the type clears, and 0 returns.
#[allow(clippy::too_many_arguments)]
pub fn simulation_simulate(
    state: &mut SimState,
    world_flag: i32,
    global_state: i32,
    step_dispatch: &mut dyn FnMut() -> i32,
    step: &mut dyn FnMut(f32, f32),
    post_collide: &mut dyn FnMut(f32, f32),
    timer: &mut dyn FnMut(&str),
) -> i32 {
    timer("TtSimulate");
    if state.sim_type != 0 {
        let r = step_dispatch();
        timer("Et");
        return r;
    }
    let start_time = state.sim_time;
    let end_time = state.sim_time + state.step_delta;
    step(start_time, end_time);
    if global_state == 1 {
        state.sim_type = 2;
        timer("Et");
        return 2;
    }
    state.sim_time += state.step_delta;
    if world_flag != 0 {
        timer("TtPostCollideCB");
        post_collide(start_time, end_time);
        timer("Et");
    }
    state.has_stepped = 1;
    state.sim_type = 0;
    timer("Et");
    0
}

/// Broadphase world state.
#[derive(Default)]
pub struct BroadphaseWorld {
    pub counter: i32,
    pub items: Vec<usize>,
    pub islands: Vec<usize>,
    pub flag16c: i32,
}

/// Simulation broadphase: the opening stamp, the header copy and step
/// setup (folded seams), and the counter increment precede the item
/// loop, whose global-state check exits through the done call and the
/// end stamp. The islands loop stamps around each island's processing,
/// repeats the global check, and under the world flag runs the extra
/// island step between its stamps. Stamp codes: 0 opening, 1 island,
/// 2 separator, 3 extra, 9 end.
#[allow(clippy::too_many_arguments)]
pub fn simulation_broadphase(
    world: &mut BroadphaseWorld,
    p: &[f32; 4],
    global_state: i32,
    stamp: &mut dyn FnMut(i32),
    set_step: &mut dyn FnMut(&[f32; 4]),
    process_item: &mut dyn FnMut(usize),
    done: &mut dyn FnMut(),
    process_island: &mut dyn FnMut(usize, &[f32; 4], bool),
) {
    stamp(0);
    set_step(p);
    world.counter += 1;
    for i in 0..world.items.len() {
        let e = world.items[i];
        process_item(e);
        if global_state == 1 {
            done();
            stamp(9);
            return;
        }
    }
    done();
    world.counter += 1;
    for j in 0..world.islands.len() {
        let entry = world.islands[j];
        stamp(1);
        process_island(entry, p, false);
        stamp(2);
        if global_state == 1 {
            done();
            stamp(9);
            return;
        }
        if world.flag16c != 0 {
            stamp(3);
            process_island(entry, p, true);
            stamp(2);
        }
    }
    done();
    stamp(9);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xor_resolve() {
        let mut entries = [0usize, 0x500];
        actor_entries_resolve(
            &mut entries,
            &mut |ptr, off| if off == 0x08 { 0x900 } else { ptr + 0x24 },
            &mut |_| {},
        );
        assert_eq!(entries[0], 0x924);
    }

    #[test]
    fn layout_sizes() {
        let h = solver_buffer_layout(2, 0x90, 32, 3, false, &mut || {}, &mut |_| {});
        assert_eq!(h.byte_array_off, 2 * 128 + 0x90);
        assert_eq!(h.buffer_size, 400 + (32 + 16 + (10 << 4)) + ((12 + 8 + 120 + 15) & !15));
    }

    #[test]
    fn phantom_swap_remove() {
        let mut list = vec![1usize, 2, 3];
        let mut notes = Vec::new();
        aabb_phantom_remove(&mut list, 2, &mut |c, present| notes.push((c, present)));
        assert_eq!(list, vec![1, 3]);
        assert_eq!(notes, vec![(2, true)]);
    }

    #[test]
    fn max_index_scan() {
        let mut table = vec![0u8; 0x2000];
        table[0x1c50..0x1c54].copy_from_slice(&1.0f32.to_le_bytes());
        let values = [0.5f32, -3.0, 0.25, 0.1, 2.0];
        assert_eq!(max_scaled_value_index(1.0, 0, 1.0, &table, &values), 1);
    }
}
