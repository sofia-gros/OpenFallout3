//! Band B drafts: owner teardown, preference registration, dispatch,
//! tab button layout, message loop, Hermite segment length.

// canon 0x00611190: owner teardown (destructor body).
#[allow(clippy::too_many_arguments)]
pub fn owner_teardown(
    first: Option<u32>,
    second: Option<u32>,
    fourth: Option<u32>,
    self_id: u32,
    global_flag: bool,
    registry_remove: &mut dyn FnMut(u32),
    counter_dec: &mut dyn FnMut(),
    detach: &mut dyn FnMut(Option<u32>),
    queue_remove: &mut dyn FnMut(u32, i32),
    cleanup: &mut dyn FnMut(Option<u32>),
    global_cleanup: &mut dyn FnMut(),
) -> [Option<u32>; 4] {
    if first.is_some() {
        registry_remove(self_id);
    }
    if second.is_some() || first.is_some() {
        counter_dec();
        detach(second);
        detach(first);
    }
    if let Some(f) = fourth {
        queue_remove(f, 0);
    }
    cleanup(second);
    if global_flag {
        global_cleanup();
    }
    // Assignment order in canon: fourth, first, third, second all cleared.
    [None, None, None, None]
}

// canon 0x0061d5f0: preference setting registration (constructor body).
pub fn preference_setting_new(
    name: &str,
    value: bool,
    collection: &mut Option<u32>,
    create_collection: &mut dyn FnMut() -> u32,
    collection_add: &mut dyn FnMut(u32, &str, bool),
) {
    if collection.is_none() {
        *collection = Some(create_collection());
    }
    let c = collection.unwrap();
    collection_add(c, name, value);
}

// canon 0x00607e70: dispatch a load request directly or via a message.
pub fn dispatch_request(
    direct_global: bool,
    direct: bool,
    source: u32,
    handler: u32,
    helper: &mut dyn FnMut(u32, u32) -> bool,
    make_object: &mut dyn FnMut() -> u32,
    query: &mut dyn FnMut(u32, u32) -> bool,
    handle: &mut dyn FnMut(u32, i32, u32),
) -> bool {
    if direct_global && direct {
        return helper(source, handler);
    }
    let object = make_object();
    if query(source, object) {
        handle(handler, 0, object);
    } else {
        handle(handler, 1, object);
    }
    true
}

// canon 0x0061d340: lay out tab buttons on a parent tile.
// Labels arrive as the first label plus the remaining variadic labels;
// a zero-length label terminates each pass.
#[allow(clippy::too_many_arguments)]
pub fn tab_buttons(
    parent: u32,
    first_id: i32,
    labels: &[&str],
    create_tab: &mut dyn FnMut(u32, &str, i32) -> u32,
    resolve_tab: &mut dyn FnMut(u32) -> u32,
    find_tab: &mut dyn FnMut(u32, &str) -> u32,
    tab_text: &mut dyn FnMut(u32, i32, &str, bool),
    tab_name: &mut dyn FnMut(u32, &str),
    tab_int: &mut dyn FnMut(u32, i32, i32),
    parent_int: &mut dyn FnMut(u32, i32, i32),
    tab_float: &mut dyn FnMut(u32, i32) -> f32,
    parent_float: &mut dyn FnMut(u32, i32) -> f32,
    global_call: &mut dyn FnMut(bool),
    trait_id: &mut dyn FnMut(&str) -> i32,
) {
    let mut count: i32 = 0;
    let mut total_width: i32 = 0;
    let mut idx = 0usize;
    while idx < labels.len() && !labels[idx].is_empty() {
        let label = labels[idx];
        let tab_ref = create_tab(parent, "TabButtonTemplate", 0);
        let tab = resolve_tab(tab_ref);
        tab_text(tab, 0xfc4, label, true);
        tab_name(tab, label);
        tab_int(tab, 0xfac, count);
        tab_int(tab, 0xfaa, first_id + count);
        global_call(false);
        total_width += tab_float(tab, 0xfb1) as i32;
        count += 1;
        idx += 1;
    }
    let position = ((parent_float(parent, 0xfb1) - total_width as f32) / (count + 1) as f32) as i32;
    let mut spacing = position;
    parent_int(parent, trait_id("_LeftLineLength"), position);
    parent_int(parent, trait_id("_ButtonCount"), count);
    let mut idx = 0usize;
    while idx < labels.len() && !labels[idx].is_empty() {
        let label = labels[idx];
        let tab = find_tab(parent, label);
        tab_int(tab, trait_id("_x"), spacing);
        spacing = tab_float(tab, 0xfb1) as i32 + position + spacing;
        idx += 1;
    }
}

// canon 0x006197c0: modal message loop.
// The loop condition reads a shared flag byte through the `flag` seam cell.
#[allow(clippy::too_many_arguments)]
pub fn message_loop(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    state: Option<&mut LoopState>,
    set_flag_byte: &mut dyn FnMut(u8),
    read_flag_byte: &mut dyn FnMut() -> u8,
    fades: &mut dyn FnMut(i32, bool),
    open: &mut dyn FnMut(i32, i32, i32, i32, i32, i32, i32) -> bool,
    peek: &mut dyn FnMut() -> bool,
    translate: &mut dyn FnMut(),
    dispatch: &mut dyn FnMut(),
    device_poll: &mut dyn FnMut(),
    step1: &mut dyn FnMut(),
    step2: &mut dyn FnMut(),
    step3: &mut dyn FnMut(),
    record: &mut dyn FnMut(i32, i32),
    input_a: &mut dyn FnMut(i32, i32),
    input_b: &mut dyn FnMut(i32, i32),
    gate: &mut dyn FnMut() -> bool,
) -> u8 {
    set_flag_byte(0xFF);
    fades(1, true);
    let state = match state {
        Some(s) if s.enabled => s,
        _ => return 0,
    };
    if !open(a1, 0, 0, a2, a3, a4, 0) {
        return 0;
    }
    while read_flag_byte() == 0xFF {
        while peek() {
            translate();
            dispatch();
        }
        device_poll();
        if state.enabled {
            step1();
        }
        if state.enabled {
            step2();
        }
        if state.enabled {
            step3();
        }
        // Step 4: gated record or fallback input pair; flag cleared after.
        if state.enabled && !gate() {
            record(0, 0);
        } else {
            input_a(0, 0x17);
            input_b(1, 0x17);
        }
        state.flag = 0;
        if state.enabled {
            gate();
        }
    }
    read_flag_byte()
}

#[derive(Default)]
pub struct LoopState {
    pub enabled: bool,
    pub flag: u8,
}

// canon 0x00606bc0: approximate Hermite segment length by sampling.
// Tangents are flat: their z contributes with weight 0.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct HermitePoint {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Clone, Copy, Default)]
pub struct HermiteEndpoint {
    pub point: HermitePoint,
    pub tangent: HermitePoint,
}

fn hermite_weights(t: f32) -> (f32, f32, f32, f32) {
    let t2 = t * t;
    let t3 = t2 * t;
    let end_point = -2.0f32 * t3 + 3.0f32 * t2;
    let start_point = 1.0f32 - end_point;
    let end_tangent = t3 - t2;
    let start_tangent = end_tangent - t2 + t;
    (start_point, start_tangent, end_point, end_tangent)
}

fn hermite_point(
    w: (f32, f32, f32, f32),
    start: &HermiteEndpoint,
    end: &HermiteEndpoint,
) -> HermitePoint {
    let (sp, st, ep, et) = w;
    let x = sp * start.point.x + st * start.tangent.x + ep * end.point.x + et * end.tangent.x;
    let mut y = sp as f64;
    y *= start.point.y as f64;
    y += st as f64 * start.tangent.y as f64;
    let mut epy = ep as f64;
    epy *= end.point.y as f64;
    y += epy;
    let mut ety = et as f64;
    ety *= end.tangent.y as f64;
    y += ety;
    let z = sp * start.point.z + 0.0 * st + end.point.z * ep + 0.0 * et;
    HermitePoint {
        x,
        y: y as f32,
        z,
    }
}

pub fn hermite_segment_length(
    start: &HermiteEndpoint,
    end: &HermiteEndpoint,
    first: f32,
    last: f32,
    samples: u32,
    set_parameter: &mut dyn FnMut(f32),
    evaluate: &mut dyn FnMut(&HermiteEndpoint, &HermiteEndpoint) -> HermitePoint,
) -> f32 {
    set_parameter(first);
    let mut previous = evaluate(start, end);
    let mut length = 0.0f32;
    let mut sample = 0u32;
    if sample < samples {
        let delta = last as f64 - first as f64;
        let count = samples as f32;
        loop {
            // Canon: float((float)(sample+1) * delta / count + first), the
            // arithmetic in double, the result cast to float.
            let t_raw = (((sample + 1) as f32) as f64 * delta / count as f64 + first as f64) as f32;
            let mut t = t_raw;
            if t > 1.0 {
                t = 1.0;
            } else if t < 0.0 {
                t = 0.0;
            }
            let current = hermite_point(hermite_weights(t), start, end);
            let dx = current.x - previous.x;
            let dy = current.y - previous.y;
            let dz = current.z - previous.z;
            length += (dx * dx + dy * dy + dz * dz).sqrt();
            previous = current;
            sample += 1;
            if sample >= samples {
                break;
            }
        }
    }
    length
}
