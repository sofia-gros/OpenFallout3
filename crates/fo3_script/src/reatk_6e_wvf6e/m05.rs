//! Remaining small bodies: timers, grids, pumps and one-off state steps.

/// Timer accumulation: only when both total and started are nonzero, add
/// the elapsed ticks, and clear started.
pub fn accumulate_timer(total: &mut u32, started: &mut u32, now: u32) {
    if *total > 0 && *started > 0 {
        let delta = now.wrapping_sub(*started);
        *started = 0;
        *total = total.wrapping_add(delta);
    }
}

/// Flag-21 query over an optional manager.
pub fn manager_flag_query(manager: Option<bool>) -> i32 {
    if manager == Some(true) {
        return 1;
    }
    0
}

/// Ready predicate: the global enable must be set, the handle must be -1,
/// and at least one of the three flags must be set.
pub fn ready_predicate(global_enable: bool, handle: i32, flags: [bool; 3]) -> bool {
    if !global_enable {
        return false;
    }
    if handle != -1 {
        return false;
    }
    flags[0] || flags[2] || flags[1]
}

/// Set the two flag fields (the fifth first in field order of the canon's
/// assignments: fifth, then second), then run the two steps with 0.
pub fn set_flags_and_run(
    flags: &mut (bool, bool),
    events: &mut dyn FnMut(&'static str, i32),
) {
    flags.1 = true;
    flags.0 = true;
    events("step_a", 0);
    events("step_b", 0);
}

/// Grid point for an index: inside the count, x is the low nibble and y
/// the high nibble, each scaled; outside, all three components are the
/// sentinel value.
pub fn grid_point(index: u32, count: u32, scale: f32, sentinel: f32) -> [f32; 3] {
    if index < count {
        [
            (index & 0xf) as f32 * scale,
            (index >> 4) as f32 * scale,
            0.0,
        ]
    } else {
        [sentinel, sentinel, sentinel]
    }
}

/// Snap a point to the grid: the cell is the float bits shifted by 12;
/// the in-cell offset is divided by the scale and truncated; z becomes 0.
pub fn snap_point(point: &mut [f32; 3], scale: f32) {
    let cell_x = (point[0] as i32) >> 12;
    let cell_y = (point[1] as i32) >> 12;
    let base_x = (cell_x << 12) as f32;
    let ix = ((point[0] - base_x) as i32 as f32 / scale) as i32;
    let base_y = (cell_y << 12) as f32;
    let iy = ((point[1] - base_y) as i32 as f32 / scale) as i32;
    point[0] = ix as f32 * scale + base_x;
    point[1] = iy as f32 * scale + base_y;
    point[2] = 0.0;
}

/// Seen-data construction: zero the 8 seen words, store the two flag bytes
/// in their order (first at its field, the table, then the second), and
/// clear the owned pointer (modelled by the returned tuple).
pub fn construct_seen_data(first: u8, second: u8) -> ([u32; 8], u8, u8, bool, u32) {
    let seen = [0u32; 8];
    (seen, first, second, true, 0)
}

/// Node point forwarding: build the point from the node's signed byte
/// coordinates (times 4096 plus 2048) and the source's z, forward it, then
/// forward the original source through the next node when one exists.
pub fn forward_node_point(
    node_xy: (i8, i8),
    source: [f32; 3],
    has_next: bool,
    forward: &mut dyn FnMut([f32; 3]),
    forward_next: &mut dyn FnMut([f32; 3]),
) {
    let point = [
        (node_xy.0 as i32 * 4096 + 2048) as f32,
        (node_xy.1 as i32 * 4096 + 2048) as f32,
        source[2],
    ];
    forward(point);
    if has_next {
        forward_next(source);
    }
}

/// Length query with an inline fallback: the target's virtual result when
/// present, else the constant 0x20 adjusted by the flag (+0 when set,
/// +2 when clear — the canon adds 2 in both cases after choosing 0x20 or
/// 0x22), plus the optional child's contribution.
pub fn length_query(flag: bool, child_result: Option<i16>) -> i16 {
    let mut result: i16 = 0x20;
    if !flag {
        result = 0x22;
    }
    result += 2;
    if let Some(c) = child_result {
        result += c;
    }
    result
}

/// Message pump: mark active, then loop while a message was popped or the
/// count is still positive, invoking the callback for each popped message;
/// mark inactive and return false.
pub fn pump_messages(
    active: &mut bool,
    count: &mut dyn FnMut() -> i32,
    pop: &mut dyn FnMut() -> Option<u32>,
    callback: &mut dyn FnMut(u32),
) -> bool {
    *active = true;
    let mut got = true;
    while got || count() > 0 {
        let message = pop();
        got = message.is_some();
        if got {
            callback(message.unwrap());
        }
    }
    *active = false;
    false
}

/// One-shot flag test-and-clear: read bit 7 of the flags, clear it when it
/// was set, and return the read value.
pub fn test_and_clear_bit7(flags: &mut u32) -> bool {
    let result = ((*flags >> 7) & 1) != 0;
    if result {
        *flags &= !0x80;
    }
    result
}

/// Thread-affinity wrapper: record the current thread, run the receiver,
/// clear the thread slot, and save the value.
pub fn run_on_owner_thread(
    saved: &mut i32,
    value: i32,
    thread_slot: &mut u32,
    current_thread: u32,
    run: &mut dyn FnMut(),
) {
    *thread_slot = current_thread;
    run();
    *thread_slot = 0;
    *saved = value;
}

/// Counter state construction: first, second, current = first, count = 0;
/// the state is also stored into the global slot (modelled by the return).
pub fn construct_counter_state(first: i32, second: i32) -> (i32, i32, i32, i32) {
    (first, second, first, 0)
}

/// Process-entry gate: actor present, its state present and enabled, the
/// object's bit-20 clear, and the actor query false — then run the step
/// with the object and code 2.
pub fn process_entry_gate(
    actor: Option<(bool, bool)>,
    object_flags: u32,
    actor_query: bool,
    step: &mut dyn FnMut(u32),
) {
    if let Some((has_state, enabled)) = actor {
        if has_state
            && enabled
            && ((object_flags >> 20) & 1) == 0
            && !actor_query
        {
            step(2);
        }
    }
}

/// Queue pair append: only when the enable flag is set, append at the
/// array's next index and store both values.
pub fn append_queue_pair<T: Copy>(
    enabled: bool,
    items: &mut Vec<(T, T)>,
    first: T,
    second: T,
    next_index: &mut dyn FnMut() -> usize,
) {
    if enabled {
        let index = next_index();
        if index == items.len() {
            items.push((first, second));
        } else if index < items.len() {
            items[index] = (first, second);
        }
    }
}

/// Reference submission gate: only when the enable flag is set, wrap the
/// object (bumping its count in the wrapper model) and submit it.
pub fn submit_reference_gate(enabled: bool, submit: &mut dyn FnMut()) {
    if enabled {
        submit();
    }
}

/// Streamed node write: read the mark first; for each node in the chain
/// write its two bytes and its 32-byte payload, counting; finally write
/// the count and the mark.
pub fn write_node_chain(
    nodes: &[(u8, u8, [u8; 32])],
    read_mark: &mut dyn FnMut() -> u32,
    write: &mut dyn FnMut(&[u8]),
    write_count: &mut dyn FnMut(u32, u32),
) {
    let mut count: u32 = 0;
    let mark = read_mark();
    for node in nodes {
        write(&[node.0]);
        write(&[node.1]);
        write(&node.2);
        count += 1;
    }
    write_count(count, mark);
}

/// Node chain save: write the name (0x20 bytes); when this is not a child,
/// count the chain including self and write the count as 2 bytes; write
/// the two flag bytes; then save the next node as a child.
pub fn save_node_chain(
    name: &[u8; 0x20],
    child: bool,
    chain_len: usize,
    flags: [u8; 2],
    write: &mut dyn FnMut(&[u8]),
    save_next: &mut dyn FnMut(),
    has_next: bool,
) {
    write(name);
    if !child {
        let count = chain_len as u16;
        write(&count.to_le_bytes());
    }
    write(&[flags[0]]);
    write(&[flags[1]]);
    if has_next {
        save_next();
    }
}

/// List membership: walk the owner's list from its first node; true when
/// the node is found. The owner itself is returned only when present and
/// containing the node.
pub fn list_contains(first: Option<usize>, nodes: &[(usize, usize)], target: usize) -> bool {
    let mut current = first;
    while let Some(id) = current {
        if id == target {
            return true;
        }
        current = nodes.iter().find(|(n, _)| *n == id).map(|(_, next)| *next);
        if current == Some(0) {
            break;
        }
    }
    false
}

/// Transform inversion: invert the rotation through the seam, set the
/// scale to its reciprocal, and compute the translation as
/// scale * (inverted rotation * -translation).
pub fn invert_transform(
    rotation: [f32; 9],
    translation: [f32; 3],
    scale: f32,
    invert_rotation: &mut dyn FnMut([f32; 9]) -> [f32; 9],
) -> ([f32; 9], [f32; 3], f32) {
    let out_rotation = invert_rotation(rotation);
    let out_scale = 1.0 / scale;
    let neg = [-translation[0], -translation[1], -translation[2]];
    let rotated = [
        neg[0] * out_rotation[0] + neg[1] * out_rotation[1] + neg[2] * out_rotation[2],
        neg[0] * out_rotation[3] + neg[1] * out_rotation[4] + neg[2] * out_rotation[5],
        neg[0] * out_rotation[6] + neg[1] * out_rotation[7] + neg[2] * out_rotation[8],
    ];
    let out_translation = [
        out_scale * rotated[0],
        out_scale * rotated[1],
        out_scale * rotated[2],
    ];
    (out_rotation, out_translation, out_scale)
}

/// Fallback chain for a field read: this-and-first gives the first's field,
/// else the second's field, else 0. (The canon's `this &&` guard is
/// modelled by the first presence flag.)
pub fn fallback_field(
    first: Option<u32>,
    second: Option<u32>,
) -> u32 {
    if let Some(v) = first {
        return v;
    }
    if let Some(v) = second {
        return v;
    }
    0
}

/// Output copy through an optional self: the destination is the output
/// when self exists, else null — modelled as returning whether a copy
/// happened, copying the four values when it did.
pub fn copy_output_values(
    has_self: bool,
    output: &mut Option<[f32; 4]>,
    values: [f32; 4],
) -> bool {
    if has_self {
        if let Some(out) = output {
            out[0] = values[0];
            out[1] = values[1];
            out[2] = values[2];
            out[3] = values[3];
            return true;
        }
    }
    false
}

/// Actor-value change sequence: guards first (id 22 decrease needs the
/// can-decrease check; a flagged info entry returns), the previous value
/// (queried only when the id is queryable), the notify, the id-16 special
/// decrease, the mark, and the final apply — in canon order.
#[allow(clippy::too_many_arguments)]
pub fn change_actor_value(
    id: u32,
    delta: f32,
    can_decrease: &mut dyn FnMut() -> bool,
    info_skip: bool,
    queryable: bool,
    get_value: &mut dyn FnMut(u32) -> f32,
    has_object: bool,
    source_values: Option<u32>,
    events: &mut dyn FnMut(&'static str, u32, f32),
    apply: &mut dyn FnMut(u32, f32, f32, Option<u32>),
) {
    if id == 22 && delta < 0.0 && !can_decrease() {
        return;
    }
    if info_skip {
        return;
    }
    let previous = if queryable { get_value(id) } else { 0.0 };
    if has_object {
        events("notify", id, delta);
    }
    if id == 16 && delta < 0.0 {
        events("decrease", id, delta);
    }
    events("mark", 0x20_0000, 0.0);
    // Final apply carries the source's values block (null when no source).
    apply(id, previous, delta, source_values);
}

/// Forward-if-present: when the target object exists, call its slot with
/// (target, self) — modelled by the closure receiving the self id.
pub fn forward_if_present(target: Option<u32>, self_id: u32, call: &mut dyn FnMut(u32)) {
    if let Some(_t) = target {
        call(self_id);
    }
}

/// Grid indices for a point: with centering, the base subtracts 0x800
/// before masking and the offsets also subtract 0x800; without, the base
/// is the masked value. Both indices divide by the scale as an integer.
pub fn grid_indices(point: [f32; 3], centered: bool, scale: f32) -> (i32, i32) {
    let (out_x, out_y);
    if centered {
        let base_x = ((point[0] as i32) - 0x800) & -4096;
        let base_y = ((point[1] as i32) - 0x800) & -4096;
        let mut x = (point[0] as i32) - base_x - 0x800;
        x /= scale as i32;
        let mut y = (point[1] as i32) - base_y - 0x800;
        y /= scale as i32;
        out_x = x;
        out_y = y;
    } else {
        let base_x = (point[0] as i32) & -4096;
        let base_y = (point[1] as i32) & -4096;
        let mut x = (point[0] as i32) - base_x;
        x /= scale as i32;
        let mut y = (point[1] as i32) - base_y;
        y /= scale as i32;
        out_x = x;
        out_y = y;
    }
    (out_x, out_y)
}