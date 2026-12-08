//! Part 02: rows 006f6890 .. 006f7b80 in address order.

// 0x006f6890: compute the speed. The setting is fetched through the
// source (a failed fetch leaves it null, as in the canon guard), then
// converted, or the base value is used; the scale multiplies next, and
// the mode-4 factor 2.0 applies only when enabled and the global mode
// is 4. The result goes to the apply seam.
pub fn apply_speed(
    setting_value: Option<f32>,
    convert: &mut dyn FnMut(f32) -> f32,
    base: &mut dyn FnMut() -> f32,
    scale: &mut dyn FnMut() -> f32,
    enabled: &mut dyn FnMut() -> bool,
    global_mode: i32,
    apply: &mut dyn FnMut(f32),
) {
    let mut speed = match setting_value {
        Some(v) => convert(v),
        None => base(),
    };
    speed = scale() * speed;
    if enabled() && global_mode == 4 {
        speed = 2.0 * speed;
    }
    apply(speed);
}

// 0x006f6a20: the special virtual call short-circuits to the global
// handler; otherwise the source kind selects mode 1, 2 or 4 for the
// source table apply call.
pub fn dispatch_source(
    special: &mut dyn FnMut() -> i32,
    global_handler: &mut dyn FnMut() -> i32,
    source_kind: i32,
    apply: &mut dyn FnMut(i32) -> i32,
) -> i32 {
    if special() != 0 {
        return global_handler();
    }
    let mode = if source_kind == 1 {
        1
    } else if source_kind == 2 {
        2
    } else {
        4
    };
    apply(mode)
}

// 0x006f6a80: repair negative temporary values at indices 0x10 and
// 0x16 (each re-read before its check), then set indices 0x1f, 0x1d,
// 0x1e, 0x1b, 0x1c, 0x1a, 0x19 to the measured global 1000.0 in that
// order. The repair amount is -damage + 1 in float.
pub fn reset_damage_values(
    temporary: &mut dyn FnMut(i32) -> f32,
    apply_delta: &mut dyn FnMut(i32, f32),
) {
    let damage = temporary(0x10);
    if damage < 0.0 {
        apply_delta(0x10, -damage + 1.0);
    }
    let damage = temporary(0x16);
    if damage < 0.0 {
        apply_delta(0x16, -damage + 1.0);
    }
    apply_delta(0x1f, 1000.0);
    apply_delta(0x1d, 1000.0);
    apply_delta(0x1e, 1000.0);
    apply_delta(0x1b, 1000.0);
    apply_delta(0x1c, 1000.0);
    apply_delta(0x1a, 1000.0);
    apply_delta(0x19, 1000.0);
}

// 0x006f6ba0: the containing object (owner shifted by -0x9c, or null)
// receives the call unconditionally; the seam receives whether an
// owner was present.
pub fn dispatch_owner_b430(owner_present: bool, call: &mut dyn FnMut(bool)) {
    call(owner_present)
}

// 0x006f6c50: the helper call runs on the shifted argument when one is
// given, and on a null object otherwise; both paths call.
pub fn dispatch_owner_helper(arg_present: bool, call: &mut dyn FnMut(bool)) {
    call(arg_present)
}

// 0x006f6c90: the weapon form. The weapon getter is evaluated in the
// condition and again for the result, as in canon.
pub fn weapon_form(
    process: Option<usize>,
    get_weapon: &mut dyn FnMut(usize) -> Option<usize>,
    weapon_form: &mut dyn FnMut(usize) -> usize,
) -> usize {
    if let Some(p) = process {
        if get_weapon(p).is_some() {
            let weapon = get_weapon(p).expect("checked above");
            return weapon_form(weapon);
        }
    }
    0
}

// 0x006f6d20: apply the stage for the fetched object. The global check
// queues the owner and returns. A not-ready object with a non-zero
// mode logs first. Mode 1 runs the two object calls; modes 2 and 4
// clear through the owner call, set object flag 1 and refresh.
pub fn apply_stage(
    object: Option<usize>,
    object_flags: &mut [u32],
    object_index: usize,
    global_check: &mut dyn FnMut() -> bool,
    queue_owner: &mut dyn FnMut(),
    ready: &mut dyn FnMut(i32) -> bool,
    mode: i32,
    log_stage: &mut dyn FnMut(i32),
    object_call_a: &mut dyn FnMut(usize, i32),
    object_call_b: &mut dyn FnMut(usize, f32),
    owner_clear: &mut dyn FnMut(i32),
    refresh: &mut dyn FnMut(),
) {
    let object = match object {
        Some(o) => o,
        None => return,
    };
    if global_check() {
        queue_owner();
        return;
    }
    if !ready(0) && mode != 0 {
        log_stage(mode);
    }
    match mode {
        1 => {
            object_call_a(object, 8);
            object_call_b(object, 0.0);
        }
        2 | 4 => {
            owner_clear(0);
            object_flags[object_index] |= 1;
            refresh();
        }
        _ => {}
    }
}

// 0x006f6ee0: when the manager reports not-loading and a process
// exists, its result call wins when non-zero; otherwise, when the form
// query succeeds and this owner is not the global player, the sub
// update and the global text call run in order.
pub fn process_result_or_update(
    loading: &mut dyn FnMut() -> bool,
    process: Option<usize>,
    process_result: &mut dyn FnMut(usize) -> i32,
    form_query: &mut dyn FnMut() -> i32,
    is_global_player: bool,
    sub: Option<usize>,
    sub_update: &mut dyn FnMut(usize),
    text_call: &mut dyn FnMut(),
) -> i32 {
    if !loading() {
        if let Some(receiver) = process {
            let result = process_result(receiver);
            if result != 0 {
                return result;
            }
            if form_query() != 0 && !is_global_player {
                if let Some(current_sub) = sub {
                    sub_update(current_sub);
                    text_call();
                }
            }
        }
    }
    0
}

// 0x006f6fd0: true when the form exists and its type byte is 24.
pub fn form_type_is_24(form_type: Option<u8>) -> bool {
    match form_type {
        Some(t) => t == 24,
        None => false,
    }
}

// 0x006f6ff0: true when the target record fetched through virtual
// slot 138 exists and its type byte is 0x15.
pub fn target_record_type_is_21(
    has_target: bool,
    fetch_record: &mut dyn FnMut() -> Option<u8>,
) -> bool {
    if has_target {
        if let Some(t) = fetch_record() {
            return t == 0x15;
        }
    }
    false
}

// 0x006f7020: true when the data exists, its index is not -1, and
// either its flag bit 0 is set or the global table entry for the model
// type equals 13. The flag check short-circuits the table lookup.
pub fn model_type_matches(
    data: Option<(i32, u8)>,
    model_type: &mut dyn FnMut() -> usize,
    table_entry: &mut dyn FnMut(i32, usize) -> i32,
) -> bool {
    if let Some((index, flags)) = data {
        if index != -1 {
            if flags & 1 != 0 || table_entry(index, model_type()) == 13 {
                return true;
            }
        }
    }
    false
}

// 0x006f71b0: run the work action. Guards first: a process must exist,
// the work test and the global flag bit 1 must both be clear. The
// fetched object, a destination and a clear object predicate are all
// required. The first branch pair calls the manager with the matching
// callback id (0 for the first predicate, 1 for the second), each time
// evaluating the value query twice. Then the action call, gated by the
// process test, may call the manager again; only the first inner
// branch sets the process state to 1 afterwards.
pub fn run_work_action(
    has_process: bool,
    work_test: &mut dyn FnMut(i32) -> bool,
    global_flags: u32,
    get_object: &mut dyn FnMut() -> Option<usize>,
    has_destination: bool,
    object_blocked: &mut dyn FnMut(usize) -> bool,
    object_is_a: &mut dyn FnMut(usize) -> bool,
    object_is_b: &mut dyn FnMut(usize) -> bool,
    work_value: &mut dyn FnMut(f32) -> i32,
    manager_call: &mut dyn FnMut(i32, i32, i32),
    object_action: &mut dyn FnMut(usize) -> bool,
    process_test: &mut dyn FnMut() -> bool,
    object_is_c: &mut dyn FnMut(usize) -> bool,
    object_is_d: &mut dyn FnMut(usize) -> bool,
    process_set: &mut dyn FnMut(i32),
) {
    if !has_process || work_test(0) || (global_flags >> 1) & 1 != 0 {
        return;
    }
    let object = match get_object() {
        Some(o) => o,
        None => return,
    };
    if !has_destination || object_blocked(object) {
        return;
    }
    if object_is_a(object) {
        manager_call(work_value(5000.0), work_value(5000.0), 0);
    } else if object_is_b(object) {
        manager_call(work_value(5000.0), work_value(5000.0), 1);
    }
    if object_action(object) && !process_test() {
        if object_is_c(object) {
            manager_call(work_value(5000.0), work_value(5000.0), 0);
            process_set(1);
        } else if object_is_d(object) {
            manager_call(work_value(5000.0), work_value(5000.0), 1);
        }
    }
}

// 0x006f7490: true when the process form fetched through virtual slot
// 158 exists and its type byte is 0x1d.
pub fn form_type_is_29(
    process: Option<usize>,
    get_form: &mut dyn FnMut(usize) -> Option<u8>,
) -> bool {
    let mut result = false;
    if let Some(p) = process {
        if let Some(t) = get_form(p) {
            if t == 0x1d {
                result = true;
            }
        }
    }
    result
}

// 0x006f7510: remove the value through the extras list first, then
// refresh the object from virtual slot 0x107 when one is returned.
pub fn remove_and_refresh(
    remove: &mut dyn FnMut(usize),
    value: usize,
    fetch_object: &mut dyn FnMut() -> Option<usize>,
    refresh_object: &mut dyn FnMut(usize),
) {
    remove(value);
    if let Some(object) = fetch_object() {
        refresh_object(object);
    }
}

// 0x006f7580: set the extra value. Gated by the virtual predicate; the
// extra of type 0x5f is fetched, created when missing (followed by a
// second fetch and the 0x20000 virtual call, in that order), and the
// value byte is stored when an extra exists at the end.
pub struct ExtraByte {
    pub value: i8,
}
pub fn set_extra_value(
    value: i8,
    predicate: &mut dyn FnMut(i32) -> bool,
    get_extra: &mut dyn FnMut(i32) -> Option<usize>,
    create_extra: &mut dyn FnMut(),
    flag_call: &mut dyn FnMut(u32),
    extras: &mut [ExtraByte],
) {
    if predicate(0) {
        let mut x = get_extra(0x5f);
        if x.is_none() {
            create_extra();
            x = get_extra(0x5f);
            flag_call(0x20000);
            if x.is_none() {
                return;
            }
        }
        let index = x.expect("checked above");
        extras[index].value = value;
    }
}

// 0x006f7610: the item payload: the process item fetched with
// (argument, 0) yields its payload field, else null.
pub fn item_payload(
    process: Option<usize>,
    fetch_item: &mut dyn FnMut(usize, usize, i32) -> Option<usize>,
    item_payload: &mut dyn FnMut(usize) -> usize,
    arg: usize,
) -> usize {
    let mut result = 0;
    if let Some(p) = process {
        if let Some(item) = fetch_item(p, arg, 0) {
            result = item_payload(item);
        }
    }
    result
}

// 0x006f7790: numerator over denominator. The value object is fetched
// first, then the wrapper; the denominator is the wrapper byte widened
// to float and the numerator the value call widened to float. Any
// missing piece, or a zero denominator, yields 1.
pub fn value_fraction(
    get_value: &mut dyn FnMut() -> Option<usize>,
    get_wrapper: &mut dyn FnMut() -> Option<u8>,
    value_call: &mut dyn FnMut(usize) -> i32,
) -> f32 {
    if let Some(v) = get_value() {
        if let Some(byte) = get_wrapper() {
            let denominator = byte as f32;
            let numerator = value_call(v) as f32;
            if denominator == 0.0 {
                return 1.0;
            }
            return numerator / denominator;
        }
    }
    1.0
}

// 0x006f7940: forward the data to the base handler, then, when flag
// bit 28 of the word at data offset 0x17 is set and the virtual query
// returns zero, clear that bit.
pub fn update_data_flags(
    base_call: &mut dyn FnMut(&mut [u8; 0x1b]),
    data: &mut [u8; 0x1b],
    query: &mut dyn FnMut() -> i32,
) {
    base_call(data);
    let mut flags = u32::from_le_bytes([data[0x17], data[0x18], data[0x19], data[0x1a]]);
    if (flags >> 28) as u8 & 1 != 0 {
        if query() == 0 {
            flags &= !0x1000_0000;
            data[0x17..0x1b].copy_from_slice(&flags.to_le_bytes());
        }
    }
}

// 0x006f7980: fetch the item through the process table; when it exists
// and its predicate holds, replace it with the sub-object item. The
// result is whether the final item exists with flag bit 0 set.
pub fn item_flag_set(
    get_item: &mut dyn FnMut() -> Option<usize>,
    item_blocked: &mut dyn FnMut(usize) -> bool,
    sub_item: &mut dyn FnMut() -> Option<usize>,
    item_flags: &mut dyn FnMut(usize) -> u32,
) -> bool {
    let mut item = get_item();
    if let Some(i) = item {
        if item_blocked(i) {
            item = sub_item();
        }
    }
    if let Some(i) = item {
        if item_flags(i) & 1 != 0 {
            return true;
        }
    }
    false
}

// 0x006f7a00: cached height variant. When the player check (virtual
// slot 227) is clear, the value is the double bound-z difference times
// 0.75, narrowed to float; otherwise it is the scale times the global
// player height. The owning object form, when present, stores the
// value and sets flag 0x200.
pub struct FormHeight {
    pub height: f32,
    pub flags: u32,
}
pub fn cached_height_quarter(
    use_player: &mut dyn FnMut() -> u32,
    bound_high: &mut dyn FnMut() -> [f32; 3],
    bound_low: &mut dyn FnMut() -> [f32; 3],
    player_height: f32,
    scale: &mut dyn FnMut() -> f32,
    form: Option<&mut FormHeight>,
) -> f32 {
    let value: f32;
    if use_player() == 0 {
        let high_vec = bound_high();
        let high = high_vec[2] as f64;
        let low_vec = bound_low();
        value = ((high - low_vec[2] as f64) * 0.75) as f32;
    } else {
        value = scale() * player_height;
    }
    if let Some(f) = form {
        f.height = value;
        f.flags |= 0x200;
    }
    value
}

// 0x006f7b80: when the holder and its node both exist (the node is
// re-read before the clear), clear node flag 8.
pub fn clear_node_flag8(holder_node: Option<&mut u32>) {
    if let Some(flags) = holder_node {
        *flags &= !8u32;
    }
}
