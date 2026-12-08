//! Part 01: rows 006e0840 .. 006f6850 in address order.

// 0x006e0840: read four words at the reader position, advance 16 bytes,
// log when the next byte is not the separator, advance one more byte in
// either case, then hand the record to the writer seam.
pub fn read_tagged_record(
    buffer: &[u8],
    position: &mut u32,
    log_invalid_spacer: &mut dyn FnMut(),
    write_record: &mut dyn FnMut([u32; 4]),
) {
    let base = *position as usize;
    let word = |i: usize| {
        u32::from_le_bytes([
            buffer[base + i * 4],
            buffer[base + i * 4 + 1],
            buffer[base + i * 4 + 2],
            buffer[base + i * 4 + 3],
        ])
    };
    let mut record = [word(0), word(1), word(2), 0];
    let last = word(3);
    *position += 16;
    if buffer[*position as usize] != b'|' {
        record[3] = last;
        log_invalid_spacer();
    } else {
        record[3] = last;
    }
    *position += 1;
    write_record(record);
}

// 0x006e4030: return the value produced by the global time-source call.
pub fn call_time_source(call: &mut dyn FnMut() -> u32) -> u32 {
    call()
}

// 0x006f5b60: when the data block and its node both exist, store the
// value into the node and set the 0x1000 node flag.
pub struct ValueNode {
    pub value: f32,
    pub flags: u32,
}
pub struct ValueData {
    pub node: Option<usize>,
}
pub fn set_node_value(nodes: &mut [ValueNode], data: Option<&ValueData>, v: f32) {
    if let Some(d) = data {
        if let Some(n) = d.node {
            nodes[n].value = v;
            nodes[n].flags |= 0x1000;
        }
    }
}

// 0x006f5bc0: radius from the larger of the bound width and height,
// scaled, floored at 32, halved; the half is stored with flag 1 when
// the linked data block exists. Bound max is fetched before bound min.
pub struct BoundData {
    pub value: f32,
    pub flags: u32,
}
pub fn bound_radius(
    bound_max: &mut dyn FnMut() -> [f32; 3],
    bound_min: &mut dyn FnMut() -> [f32; 3],
    scale: &mut dyn FnMut() -> f32,
    data: Option<&mut BoundData>,
) -> f32 {
    let max = bound_max();
    let min = bound_min();
    let dx = max[0] - min[0];
    let dy = max[1] - min[1];
    let mut r = if dx > dy { dx } else { dy };
    r = scale() * r;
    r = if r > 32.0 { r } else { 32.0 };
    let half = r * 0.5;
    if let Some(d) = data {
        d.value = half;
        d.flags |= 1;
    }
    half
}

// 0x006f5c80: bound slot 119 is fetched before slot 118; the result is
// the scale times the x difference, stored with flag 2 when the linked
// destination exists.
pub fn bound_width_scaled(
    bound_high: &mut dyn FnMut() -> [f32; 3],
    bound_low: &mut dyn FnMut() -> [f32; 3],
    scale: &mut dyn FnMut() -> f32,
    dest: Option<&mut BoundData>,
) -> f32 {
    let a = bound_high();
    let b = bound_low();
    let d = a[0] - b[0];
    let result = scale() * d;
    if let Some(p) = dest {
        p.value = result;
        p.flags |= 2;
    }
    result
}

// 0x006f5de0: cached height. The uncached calculation widens both bound
// z values to double, subtracts in double, multiplies by the scale in
// double and narrows to float. The cache is used only in mode 0; a
// cached zero is recomputed and stored back.
pub struct HeightCache {
    pub mode: u32,
    pub value: f32,
}
fn calculate_height(
    bound_high: &mut dyn FnMut() -> [f32; 3],
    bound_low: &mut dyn FnMut() -> [f32; 3],
    scale: &mut dyn FnMut() -> f32,
) -> f32 {
    let high_vec = bound_high();
    let high = high_vec[2] as f64;
    let low_vec = bound_low();
    let difference = high - low_vec[2] as f64;
    (scale() as f64 * difference) as f32
}
pub fn cached_height(
    cache: Option<&mut HeightCache>,
    bound_high: &mut dyn FnMut() -> [f32; 3],
    bound_low: &mut dyn FnMut() -> [f32; 3],
    scale: &mut dyn FnMut() -> f32,
) -> f32 {
    if let Some(current) = cache {
        if current.mode == 0 {
            let mut value = current.value;
            if value == 0.0 {
                value = calculate_height(bound_high, bound_low, scale);
                current.value = value;
            }
            return value;
        }
    }
    calculate_height(bound_high, bound_low, scale)
}

// 0x006f5ec0: ratio of the headroom above the given value to the full
// height, clamped above at 1. The maximum comes from the other source
// when it exists and differs from the own source, else from the own
// getter. At or below the value the result stays 0.
pub fn height_ratio(
    value: f32,
    other: Option<usize>,
    own_source: Option<usize>,
    other_maximum: &mut dyn FnMut(usize) -> f32,
    own_maximum: &mut dyn FnMut() -> f32,
    height: &mut dyn FnMut() -> f32,
) -> f32 {
    let mut result = 0.0f32;
    let maximum = match other {
        Some(o) if Some(o) != own_source => other_maximum(o),
        _ => own_maximum(),
    };
    if maximum > value {
        result = (maximum - value) / height();
        if result > 1.0 {
            result = 1.0;
        } else {
            return result;
        }
    }
    result
}

// 0x006f60b0: fetch the list through virtual slot 121 and, when it
// exists, register this object with it.
pub fn register_with_list(
    get_list: &mut dyn FnMut() -> Option<usize>,
    register: &mut dyn FnMut(usize),
) {
    if let Some(list) = get_list() {
        register(list);
    }
}

// 0x006f60d0: forward the value to the process table setter.
pub fn forward_process_value(set: &mut dyn FnMut(f32), value: f32) {
    set(value)
}

// 0x006f6120: apply a value delta. A positive amount over a negative
// current value is set directly. Otherwise the per-kind flag word,
// shifted right 9, gates a negative amount.
pub fn apply_value_delta(
    kind: i32,
    amount: f32,
    current: &mut dyn FnMut(i32) -> f32,
    kind_flags: &mut dyn FnMut(i32) -> u32,
    set: &mut dyn FnMut(i32, f32, i32),
) {
    if amount > 0.0 && current(kind) < 0.0 {
        set(kind, amount, 0);
        return;
    }
    let bits = (kind_flags(kind) >> 9) as u8;
    if bits & 1 != 0 && amount < 0.0 {
        set(kind, amount, 0);
    }
}

// 0x006f6200: transform the global 0.5 value through the shared
// conversion and return it.
pub fn scaled_global_value(convert: &mut dyn FnMut(f32) -> f32) -> f32 {
    convert(0.5)
}

// 0x006f62e0: submit a request. A null object returns true at once.
// With a manager: when the load state is idle, two 8-byte copies run
// (owner with the third argument, then the object with the handle),
// then the manager call fills the result. Afterwards the related
// object is looked up through the runtime cast and flagged with 1.
pub fn submit_request(
    object: Option<usize>,
    manager: Option<usize>,
    load_idle: &mut dyn FnMut() -> bool,
    copy_owner: &mut dyn FnMut(),
    copy_object: &mut dyn FnMut(),
    manager_call: &mut dyn FnMut(usize, &mut bool) -> bool,
    related_of: &mut dyn FnMut(usize) -> Option<usize>,
    flag_related: &mut dyn FnMut(usize, i32),
) -> bool {
    let object = match object {
        Some(o) => o,
        None => return true,
    };
    let mut result = false;
    let mut enabled = true;
    if let Some(m) = manager {
        if !load_idle() {
            copy_owner();
            copy_object();
        }
        result = manager_call(m, &mut enabled);
    }
    if let Some(related) = related_of(object) {
        flag_related(related, 1);
    }
    result
}

// 0x006f63a0: forward the argument to the resolved target with mode 1;
// without a target the result stays 0.
pub fn forward_request(
    resolve: &mut dyn FnMut() -> Option<usize>,
    call: &mut dyn FnMut(usize, i32) -> i32,
    arg_is_null: bool,
) -> i32 {
    let _ = arg_is_null;
    let mut result = 0;
    if let Some(target) = resolve() {
        result = call(target, 1);
    }
    result
}

// 0x006f63d0: current stage value. The global byte short-circuits to
// 5. In the active branch the state value is truncated to int when a
// state exists. Otherwise the service is resolved (the query runs
// twice in canon: once discarded, once used), a temporary is fetched
// with (2, 1), its payload converted, then the temporary is cleared
// and freed in that order.
pub fn current_stage_value(
    global_flag: u8,
    is_active: &mut dyn FnMut() -> bool,
    state_value: Option<f32>,
    query_service: &mut dyn FnMut() -> Option<usize>,
    fetch_temp: &mut dyn FnMut(usize, i32, i32) -> Option<usize>,
    temp_payload: &mut dyn FnMut(usize) -> usize,
    convert: &mut dyn FnMut(usize) -> f32,
    clear_temp: &mut dyn FnMut(usize),
    free_temp: &mut dyn FnMut(usize),
) -> i32 {
    let mut result = 0;
    if global_flag != 0 {
        return 5;
    }
    if is_active() {
        if let Some(v) = state_value {
            result = v as i32;
        }
    } else {
        query_service();
        if let Some(service) = query_service() {
            if let Some(temp) = fetch_temp(service, 2, 1) {
                result = convert(temp_payload(temp)) as i32;
                clear_temp(temp);
                free_temp(temp);
            }
        }
    }
    result
}

// 0x006f6460: the extra entry value, or 0 without an entry.
pub fn extra_value(
    resolve: &mut dyn FnMut() -> Option<usize>,
    get: &mut dyn FnMut(usize) -> i32,
) -> i32 {
    let mut result = 0;
    if let Some(entry) = resolve() {
        result = get(entry);
    }
    result
}

// 0x006f6480: like the previous row, through the sub-object at offset
// 0x40 of the owner (modelled here as the resolver seam).
pub fn linked_value(
    resolve: &mut dyn FnMut() -> Option<usize>,
    get: &mut dyn FnMut(usize) -> i32,
) -> i32 {
    let mut result = 0;
    if let Some(ptr) = resolve() {
        result = get(ptr);
    }
    result
}

// 0x006f64a0: forward five arguments to the service, with the fourth
// and fifth swapped and the owner appended; false without a service.
pub fn forward_service_request(
    resolve: &mut dyn FnMut() -> Option<usize>,
    call: &mut dyn FnMut(usize, i32, i32, i32, i32, i32) -> bool,
    args: [i32; 5],
) -> bool {
    if let Some(service) = resolve() {
        return call(service, args[0], args[1], args[2], args[4], args[3]);
    }
    false
}

// 0x006f65e0: current over maximum for value index 16 through virtual
// slots 0 and 3; a zero maximum yields 1.
pub fn value_ratio(
    maximum: &mut dyn FnMut(u32) -> i32,
    current: &mut dyn FnMut(u32) -> f32,
) -> f32 {
    let max = maximum(16);
    if max != 0 {
        current(16) / max as f32
    } else {
        1.0
    }
}

// 0x006f67a0: notify the listener first, build an event of kind 36 and
// initialise it with 0, then dispatch with (1, 1) when the count query
// is at most 1, else set event flag 4 and dispatch with (0, 0).
pub struct DispatchEvent {
    pub flags: u32,
}
pub fn dispatch_event(
    listener: Option<usize>,
    notify: &mut dyn FnMut(usize),
    make_event: &mut dyn FnMut(i32) -> DispatchEvent,
    init_event: &mut dyn FnMut(&mut DispatchEvent, i32),
    count_query: &mut dyn FnMut() -> i32,
    dispatch: &mut dyn FnMut(&DispatchEvent, i32, i32),
) {
    if let Some(l) = listener {
        notify(l);
    }
    let mut event = make_event(36);
    init_event(&mut event, 0);
    if count_query() <= 1 {
        dispatch(&event, 1, 1);
    } else {
        event.flags |= 4;
        dispatch(&event, 0, 0);
    }
}

// 0x006f6810: call virtual slot 6 of the inner component.
pub fn forward_component_call(call_slot6: &mut dyn FnMut()) {
    call_slot6()
}

// 0x006f6850: when the global message flag is set, print the block
// message; the fraction is widened to double and scaled by 100 in
// double before formatting (the seam receives the computed percent).
pub fn report_block(
    message_enabled: bool,
    fraction: f32,
    attacker_name: &mut dyn FnMut() -> String,
    own_name: &mut dyn FnMut() -> String,
    print: &mut dyn FnMut(&str, f64, &str),
) {
    if message_enabled {
        let attacker = attacker_name();
        let percent = fraction as f64 * 100.0;
        let own = own_name();
        print(&attacker, percent, &own);
    }
}
