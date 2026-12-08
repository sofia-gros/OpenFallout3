//! Longer sequences and the remaining one-off bodies.

/// An ordered event recorder seam (shared shape with the other modules).
pub trait Events {
    fn record(&mut self, event: &'static str);
    fn record_value(&mut self, event: &'static str, value: i64);
}

pub fn create_buffer(
    source: &mut Option<&[u8]>,
    form_id: u32,
    encoded_len: &mut dyn FnMut(&[u8]) -> (u32, u32),
    init: &mut dyn FnMut(&[u8], u32, u32),
) -> CreatedBuffer {
    let data = source.expect("source present");
    let initial = data[0];
    let (start0, size) = encoded_len(&data[1..]);
    let start = start0 + 1;
    let total = size + start;
    let out = CreatedBuffer { form_id, kind: initial, total, start };
    init(data, total, start);
    *source = None;
    out
}

/// Header-plus-payload write: build the 9-byte header (id via the header
/// seam, size in the length field, the two source bytes), write it, skip
/// the decoded prefix, forward the decoded value and mode, and write the
/// decoded payload when nonzero. Returns the mode.
pub fn write_header_and_payload(
    source: &[u8],
    size: u32,
    id: i32,
    write: &mut dyn FnMut(&[u8]),
    decode_prefix: &mut dyn FnMut(&[u8]) -> (u32, u32),
    forward: &mut dyn FnMut(u32, u32),
) -> u32 {
    let mut header = [0u8; 9];
    header[0..3].copy_from_slice(&id.to_le_bytes()[0..3]);
    header[3..7].copy_from_slice(&size.to_le_bytes());
    header[7] = source[0];
    header[8] = source[1];
    write(&header);
    let mode = (source[0] >> 6) as u32;
    let (consumed, decoded) = decode_prefix(&source[2..]);
    forward(decoded, mode);
    if decoded != 0 {
        let start = 2 + consumed as usize;
        write(&source[start..start + decoded as usize]);
    }
    mode
}

/// Locked array append: enter the lock; when the enabled byte is set, bump
/// the item's reference count, read the item, take the array's next index
/// and store the item there; unlock (the unlock decrements the depth and
/// releases only at zero — modelled inside the seam).
pub fn locked_array_append(
    enabled: bool,
    item_refs: &mut i32,
    next_index: &mut dyn FnMut() -> usize,
    store: &mut dyn FnMut(usize),
    events: &mut dyn Events,
) {
    events.record("lock");
    if enabled {
        *item_refs = item_refs.wrapping_add(1);
        let index = next_index();
        store(index);
    }
    events.record("unlock");
}

/// Locked global clear: only when the array count is nonzero — lock, clear
/// the array, reset it with 0, unlock.
pub fn locked_global_clear(count: u16, events: &mut dyn Events) {
    if count != 0 {
        events.record("lock");
        events.record("clear");
        events.record_value("reset", 0);
        events.record("unlock");
    }
}

/// Window/input gate: false unless the active window matches, the pause
/// query passes and the state flag bit 3 is set; then either the direct
/// move (when the key query succeeds) or the scaled move.
#[allow(clippy::too_many_arguments)]
pub fn window_input_gate(
    active_window_matches: bool,
    window: u32,
    state_flags: u8,
    x: i32,
    y: i32,
    scale_x: i32,
    scale_y: i32,
    pause_query: &mut dyn FnMut() -> bool,
    key_query: &mut dyn FnMut(u32) -> bool,
    scaled_move: &mut dyn FnMut(f32, f32),
    direct_move: &mut dyn FnMut(i32, i32),
) -> bool {
    let _ = window;
    if !active_window_matches || !pause_query() || (state_flags & 8) == 0 {
        return false;
    }
    if !key_query(0x41e) {
        scaled_move(x as f32 / scale_x as f32, y as f32 / scale_y as f32);
    } else {
        direct_move(x, y);
    }
    true
}

/// List-file loading: build dir+name, open it; per line, skip comments and
/// lines of length <= 1, strip a trailing newline, resolve the entry and
/// mark it (setting found). Returns whether anything was marked.
pub fn load_list_file(
    lines: Option<Vec<String>>,
    resolve: &mut dyn FnMut(&str) -> Option<u32>,
    mark: &mut dyn FnMut(u32),
) -> bool {
    let mut found = false;
    if let Some(lines) = lines {
        for line in lines {
            let len = line.len();
            if !line.starts_with('#') && len > 1 {
                let trimmed = line.strip_suffix('\n').unwrap_or(&line);
                if let Some(entry) = resolve(trimmed) {
                    mark(entry);
                    found = true;
                }
            }
        }
    }
    found
}

/// Frame update sequence (the gated variant): the whole body runs only
/// when the queue gate fails; the final scalar is the product or zero
/// depending on the trailing flag.
#[allow(clippy::too_many_arguments)]
pub fn frame_update_sequence(
    queue_busy: bool,
    flag_a: u8,
    flag_b: bool,
    scalar_a: f32,
    scalar_b: f32,
    mode_is_4: bool,
    events: &mut dyn Events,
    out_scalar: &mut f32,
) {
    if !queue_busy {
        events.record("copy_byte");
        if !flag_b {
            events.record("reset");
        }
        events.record("timer");
        events.record("copy_float");
        events.record_value("dispatch", mode_is_4 as i64);
        events.record("sample");
    }
    if flag_b {
        *out_scalar = 0.0;
    } else {
        *out_scalar = scalar_a * scalar_b;
    }
    let _ = flag_a;
}

/// Scene update sequence: the first scene step runs only when the queue
/// gate fails; the scaled step always runs; the last step needs the own
/// flag clear, the player check clear, the mode-or-query condition, and
/// the other object's flag bit clear.
pub fn scene_update_sequence(
    queue_busy: bool,
    own_flag: bool,
    player_check: bool,
    mode_is_4: bool,
    query: bool,
    other_flag: Option<u8>,
    key_query: &mut dyn FnMut(u32, u32) -> bool,
    events: &mut dyn Events,
) {
    if !queue_busy {
        events.record("scene_first");
    }
    events.record("scene_scaled");
    if !own_flag
        && !player_check
        && (mode_is_4 || query)
        && !key_query(0x3e9, 0)
        && (other_flag.is_none() || (other_flag.unwrap() & 1) == 0)
    {
        events.record("scene_last");
    }
}

/// Stream object replacement: delete the old object when one exists,
/// allocate the fixed-size storage, construct the new object from the path
/// when allocation succeeded, and publish it. The allocation guard releases
/// the storage only when construction did not take ownership (modelled by
/// the boolean result).
pub fn replace_stream_object(
    has_old: bool,
    allocate: &mut dyn FnMut(u32) -> bool,
    construct: &mut dyn FnMut(&str) -> u32,
    path: &str,
    global_slot: &mut u32,
    events: &mut dyn Events,
) -> u32 {
    if has_old {
        events.record("delete_old");
    }
    let allocated = allocate(0x1c04);
    let mut result = 0;
    if allocated {
        result = construct(path);
    }
    *global_slot = result;
    result
}

/// Clear the three global smart pointers, in order.
pub fn clear_global_pointers(events: &mut dyn Events) {
    events.record("clear_first");
    events.record("clear_second");
    events.record("clear_third");
}

/// Update-with-lock sequence: gate steps, the saved/restored counter
/// around the middle steps, the conditional final call, and the closing
/// steps — in canon order.
pub fn update_with_lock_sequence(
    player_active: bool,
    has_state: bool,
    state_enabled: bool,
    blocked_query: bool,
    saved: &mut i32,
    counter: &mut i32,
    events: &mut dyn Events,
) {
    events.record("gate_open");
    events.record("gate_step");
    events.record("enter_lock");
    *saved = *counter;
    *counter = 0x7fff_ffff;
    events.record("step_a");
    events.record("step_b");
    events.record("service");
    events.record("extra_a");
    events.record("extra_b");
    events.record("extra_c");
    events.record_value("one", 1);
    events.record_value("two", 0);
    if player_active && has_state && state_enabled && !blocked_query {
        events.record("state_step");
    }
    events.record("step_c");
    *counter = *saved;
    events.record("leave_lock");
    events.record("step_d");
    events.record("gate_close");
}

/// Mode-driven action dispatch: mode > 1 uses the first control function,
/// otherwise the second; mode 1 with the pause flag clear uses the first
/// action, otherwise the second; then the params submission differs by
/// mode (first struct for mode > 1, second otherwise).
pub fn mode_action_dispatch(
    mode: i32,
    paused: bool,
    own_flag: bool,
    gate: bool,
    value: f32,
    events: &mut dyn Events,
) {
    if !gate || !own_flag {
        return;
    }
    if mode > 1 {
        events.record("control_a");
    } else {
        events.record("control_b");
    }
    if mode == 1 && !paused {
        events.record("action_a");
    } else {
        events.record("action_b");
    }
    if mode > 1 {
        events.record_value("params_a", value.to_bits() as i32 as i64);
    } else {
        events.record_value("params_b", value.to_bits() as i32 as i64);
    }
}

/// Ensure-object sequence: when the state flag is set, return the object;
/// when the cached object is missing, load it; then, when all three inner
/// conditions hold, run the two submissions and report true.
pub fn ensure_object_sequence(
    state_flag: bool,
    has_cached: &mut bool,
    inner_a: bool,
    inner_b: bool,
    inner_c: bool,
    events: &mut dyn Events,
) -> bool {
    let mut result = false;
    if state_flag {
        if !*has_cached {
            events.record("load");
            *has_cached = true;
        }
        if inner_a && *has_cached && inner_b && inner_c {
            events.record_value("submit_a", 0);
            events.record_value("submit_b", 1);
            result = true;
        }
    }
    result
}

/// Detach-with-flag sequence: run the two free functions and the two
/// submissions against the target, decrement the counter, in canon order,
/// all gated on the manager being active.
pub fn detach_sequence(active: bool, counter: &mut i32, events: &mut dyn Events) {
    if active {
        events.record("free_a");
        events.record_value("post_a", 1);
        events.record_value("submit_a", 0);
        *counter -= 1;
        events.record_value("post_b", 0);
        events.record_value("submit_b", 1);
    }
}

/// Option-field copy under a branch: four float fields are copied from
/// the first source set when the branch flag is set, from the second set
/// otherwise; then the shared float is read and passed to the target's
/// set call.
pub fn copy_option_fields(
    branch: bool,
    sources_a: [f32; 4],
    sources_b: [f32; 4],
    out: &mut [f32; 4],
    final_value: f32,
    set: &mut dyn FnMut(f32),
) {
    if branch {
        *out = sources_a;
    } else {
        *out = sources_b;
    }
    set(final_value);
}

/// State machine step: compute the mode (count indexes the modes table
/// when nonzero), resolve the value by mode (1 reads the environment flag,
/// 2 is false, default true), decrement the count when nonzero, then the
/// value branch: true may enable and fire the pending callback step; false
/// clears state, fires and clears the callback, and zeroes the count.
#[allow(clippy::too_many_arguments)]
pub fn state_machine_step(
    count: &mut i32,
    modes: &[i32; 6],
    env_flag: bool,
    enabled: &mut bool,
    state_word: &mut i32,
    has_callback: bool,
    callback_pending: &mut bool,
    query: &mut dyn FnMut() -> bool,
    events: &mut dyn Events,
) {
    let mut mode = *count;
    if mode != 0 {
        mode = modes[mode as usize];
    }
    let value = match mode {
        1 => env_flag,
        2 => false,
        _ => true,
    };
    if *count > 0 {
        *count -= 1;
    }
    if value {
        if *count == 0 {
            *enabled = true;
            if query() {
                events.record_value("pending_step", 0);
            }
        }
    } else {
        *state_word = 0;
        if has_callback {
            *callback_pending = false;
            events.record("callback");
        }
        *count = 0;
    }
}

/// Scoped-attempt step (VA 006f3bc0): the whole body runs under a scope that
/// first saves the thread-local context value and writes 13 into it, and
/// restores the saved value when the body ends (both paths). Inside: set
/// the result to -1, run the attempt; on a zero result mark pending; on
/// success clear the state, take the stored callback out (clearing the
/// slot) and fire it when present, and clear the trailing field.
#[allow(clippy::too_many_arguments)]
pub fn scoped_attempt_step(
    context: &mut i32,
    result: &mut i32,
    pending: &mut bool,
    state: &mut i32,
    callback: &mut bool,
    trailing: &mut i32,
    attempt: &mut dyn FnMut() -> i32,
    events: &mut dyn Events,
) {
    let previous = *context;
    *context = 13;
    *result = -1;
    if attempt() == 0 {
        *pending = true;
    } else {
        let action = *callback;
        *state = 0;
        if action {
            *callback = false;
            events.record("callback");
        }
        *trailing = 0;
    }
    *context = previous;
}

/// Process fallback call: when the process and its bound object exist,
/// call the process with the sub-object; otherwise run the fallback.
pub fn process_fallback_call(
    has_process: bool,
    has_bound: bool,
    call: &mut dyn FnMut(),
    fallback: &mut dyn FnMut(),
) {
    if has_process && has_bound {
        call();
    } else {
        fallback();
    }
}

/// Thing dispatch: resolve the thing (through the sub-object when it and
/// its thing exist — note the canon dereferences the owner in the second
/// branch even when the first test failed, modelled here by the presence
/// flags), then call it with the sub-object and the value.
pub fn thing_dispatch(
    thing: Option<u32>,
    sub: u32,
    value: u8,
    call: &mut dyn FnMut(u32, u32, u8),
) {
    if let Some(t) = thing {
        call(t, sub, value);
    }
}

/// Gate predicate with two virtual tests: false when the global is set,
/// the first test passes, or the pending flag is set; otherwise the
/// negation of (second test AND third test).
pub fn gate_predicate(
    global: bool,
    first_test: bool,
    pending: bool,
    second_test: bool,
    third_test: bool,
) -> bool {
    if global || first_test || pending {
        return false;
    }
    !(second_test && third_test)
}

/// Query with fallback chain: start from the fallback; when the first
/// query returns an object use the second query's result; then the bit-1
/// result or false. (See the value module for the simpler variant.)
pub fn service_object_query(
    has_service: bool,
    get: &mut dyn FnMut() -> Option<u32>,
    object_predicate: &mut dyn FnMut(u32) -> bool,
    fallback_query: &mut dyn FnMut() -> u32,
) -> u32 {
    let mut result = 0;
    if has_service {
        result = get().unwrap_or(0);
        if result == 0 || object_predicate(result) {
            result = fallback_query();
        }
    }
    result
}

/// Actor-value change, owner-table variant: same guard order as the
/// methods variant, with mark 0x100000.
#[allow(clippy::too_many_arguments)]
pub fn change_actor_value_owner(
    id: u32,
    delta: f32,
    can_decrease: &mut dyn FnMut() -> bool,
    info_skip: bool,
    queryable: bool,
    get_value: &mut dyn FnMut(u32) -> f32,
    has_actor: bool,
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
    if has_actor {
        events("notify", id, delta);
    }
    if id == 16 && delta < 0.0 {
        events("decrease", id, delta);
    }
    events("mark", 0x10_0000, 0.0);
    // Final apply carries the source's values block (null when no source).
    apply(id, previous, delta, source_values);
}

/// Reference-count release: decrement; when it reaches zero, free the
/// object through the heap seam.
pub fn release_reference(refs: &mut i32, free: &mut dyn FnMut()) {
    *refs = refs.wrapping_sub(1);
    if *refs == 0 {
        free();
    }
}

/// Item chain load: for each of the count items, read the two flag bytes
/// and the seen-words block; allocate the next item only between items.
pub fn load_item_chain(
    read_count: &mut dyn FnMut() -> u32,
    read_bytes: &mut dyn FnMut(&mut [u8]),
    allocate_next: &mut dyn FnMut(),
) {
    let count = read_count();
    let mut i = 0;
    if i < count {
        loop {
            let mut one = [0u8; 1];
            read_bytes(&mut one);
            read_bytes(&mut one);
            let mut block = [0u8; 32];
            read_bytes(&mut block);
            if i < count - 1 {
                allocate_next();
            }
            i += 1;
            if i >= count {
                break;
            }
        }
    }
}

/// Construction with a global table: run the three-argument init, point
/// the table field at the global table (modelled by the flag), return self.
pub fn construct_with_global_table(
    init: &mut dyn FnMut(i32, i32, i32),
    first: i32,
    second: i32,
    third: i32,
    table_is_global: &mut bool,
    self_id: u32,
) -> u32 {
    init(first, second, third);
    *table_is_global = true;
    self_id
}

/// Parameter update sequence: first step, store the parameter's third
/// field into the counter, leave the critical section only when the
/// parameter's byte flag is set, then the two closing steps in order.
pub fn param_update_sequence(
    param_flag: bool,
    param_value: i32,
    counter: &mut i32,
    events: &mut dyn Events,
) {
    events.record("step_first");
    *counter = param_value;
    if param_flag {
        events.record("leave_section");
    }
    events.record("step_second");
    events.record("object_step");
}

/// Scoped value attempt: save the state word, set it to 13, set the result
/// field to -1, mark active when the attempt returns false, and restore
/// the state word.
pub fn scoped_value_attempt(
    state_word: &mut i32,
    result_field: &mut i32,
    active: &mut bool,
    attempt: &mut dyn FnMut(i32) -> bool,
) {
    let previous = *state_word;
    *state_word = 13;
    *result_field = -1;
    if !attempt(0) {
        *active = true;
    }
    *state_word = previous;
}


/// Buffer creation from a byte source: allocate the buffer object, attach
/// the form, take the first byte as the kind byte, compute the payload
/// start (encoded length + 1), initialise from (source, total, start),
/// clear the source pointer, and return the buffer description.
pub struct CreatedBuffer {
    pub form_id: u32,
    pub kind: u8,
    pub total: u32,
    pub start: u32,
}