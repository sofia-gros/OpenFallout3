//! Optional-forward and dispatch operations drafted from canon bodies (bundle B140).
//! Receivers that may be null are modelled as Option; unidentified callees are seams.

/// VA 006f58b0 / 006f6f50 pattern: if receiver present return its seam result, else 0.
pub fn forward_or_default<T>(receiver: Option<T>, call: &dyn Fn(T) -> i32) -> i32 {
    match receiver { Some(r) => call(r), None => 0 }
}

/// VA 006f7370: if process present return its seam result, else -1.
pub fn forward_or_neg_one<T>(receiver: Option<T>, call: &dyn Fn(T) -> i32) -> i32 {
    match receiver { Some(r) => call(r), None => -1 }
}

/// VA 006f6c70 / 006f95f0 / 006f9610 / 006f6fb0 / 006f9660 pattern:
/// if receiver present return its seam result, else false.
pub fn forward_bool_or_false<T>(receiver: Option<T>, call: &dyn Fn(T) -> bool) -> bool {
    match receiver { Some(r) => call(r), None => false }
}

/// VA 006f7fd0: if process present return its table-get seam result, else None.
pub fn table_get_or_none<T, R>(receiver: Option<T>, call: &dyn Fn(T) -> Option<R>) -> Option<R> {
    match receiver { Some(r) => call(r), None => None }
}

/// VA 006f8a50 / 006f6830 / 006f6f90 / 006f55d0 / 006f9ea0 pattern:
/// if receiver present, forward the argument to its seam.
pub fn forward_arg_if_some<T>(receiver: Option<T>, arg: i32, call: &dyn Fn(T, i32)) {
    if let Some(r) = receiver { call(r, arg); }
}

/// VA 006f6100 / 006f6820 / 006f8cc0 / 006f60f0 pattern:
/// if receiver present, invoke its no-argument seam.
pub fn call_if_some<T>(receiver: Option<T>, call: &dyn Fn(T)) {
    if let Some(r) = receiver { call(r); }
}

/// VA 006f9cd0 / 006f9cf0: if the predicate seam returns false, invoke the call seam.
pub fn guarded_call(predicate: bool, call: &dyn Fn()) { if !predicate { call(); } }

/// VA 006e3dc0: drain loop — repeatedly take messages via the seam until it reports none.
/// Returns the number of messages taken (canon loop discards them).
pub fn drain_queue(take: &mut dyn FnMut() -> bool) -> u32 {
    let mut count = 0;
    while take() { count += 1; }
    count
}

/// VA 006f6570: return method slot 3 invoked with argument 0x16.
pub fn method_slot3(method: &dyn Fn(u32, u32) -> f32) -> f32 { method(3, 0x16) }

/// VA 006f4cb0: return (float) virtual seam result for code 0x15.
pub fn virt_as_float(call: &dyn Fn(u32) -> i32) -> f32 { call(0x15) as f32 }

/// VA 006ecb50: singleton — if state empty, create via seam; return stored value.
pub fn singleton_get(state: &mut Option<u32>, create: &dyn Fn() -> u32) -> u32 {
    if state.is_none() { *state = Some(create()); }
    state.unwrap()
}

/// VA 006e2690: return global state (seam-supplied) == 1.
pub fn global_state_is_one(state: i32) -> bool { state == 1 }

/// VA 006f76c0: if self id differs from the global instance id (seam-supplied), invoke seam.
pub fn call_if_not_global(self_id: u32, global_id: u32, call: &dyn Fn()) {
    if self_id != global_id { call(); }
}

/// VA 006f6a00: data seam yields an optional value field; absent data yields 0.
pub fn data_value_or_zero(data: Option<i32>) -> i32 { data.unwrap_or(0) }

/// VA 006f79e0: look up the row via seam; if found, assign its value field.
pub fn set_via_table(row: Option<&mut i32>, value: i32) { if let Some(r) = row { *r = value; } }

/// VA 006f89e0: child field = create seam(self id).
pub fn create_child(child: &mut Option<u32>, self_id: u32, create: &dyn Fn(u32) -> u32) {
    *child = Some(create(self_id));
}

/// VA 006f6bc0 / 006f5d00 / 006f5d80: empty virtual body — no operation.
pub fn empty_body() {}


/// Shared point shape for VA 006f5d00 / 006f5d80: three floats; the second
/// component is the one the bodies read.
#[derive(Clone, Copy, Default)]
pub struct DiffPoint { pub first: f32, pub second: f32, pub third: f32 }


/// Shared write target for VA 006f5d00 / 006f5d80: the record reached through
/// the data block; `value_a` is written by 006f5d00, `value_b` by 006f5d80,
/// and `flags` gains the body's bit in each case.
#[derive(Clone, Copy, Default)]
pub struct DiffTarget { pub value_a: f32, pub value_b: f32, pub flags: u32 }


/// VA 006f5d00: fetch two points through the two virtual getters (slot order:
/// first getter, then second getter), take second-component difference
/// (first - second), multiply by the scale seam result, then, when the data
/// block and its record are present, store into value_a and set flag bit 4.
/// Returns the computed value. (Binary: stack frame 0x1c, two vtable calls,
/// float subtract, scale call, conditional store + `orl $4`.)
pub fn scaled_point_diff(
    get_first: &dyn Fn() -> DiffPoint,
    get_second: &dyn Fn() -> DiffPoint,
    scale: &dyn Fn() -> f32,
    target: Option<&mut DiffTarget>,
) -> f32 {
    let first = get_first();
    let second = get_second();
    let value = scale() * (first.second - second.second);
    if let Some(t) = target {
        t.value_a = value;
        t.flags |= 4;
    }
    value
}


/// VA 006f5d80: fetch one point through the virtual getter, multiply its
/// second component by the scale seam result, then, when the data block and
/// its record are present, store into value_b and set flag bit 0x8000.
/// Returns the computed value.
pub fn scaled_point_value(
    get_point: &dyn Fn() -> DiffPoint,
    scale: &dyn Fn() -> f32,
    target: Option<&mut DiffTarget>,
) -> f32 {
    let point = get_point();
    let value = scale() * point.second;
    if let Some(t) = target {
        t.value_b = value;
        t.flags |= 0x8000;
    }
    value
}


/// VA 006f6bc0: value = embedded getter(0x0D); the adjust seam is then called
/// with (0x16, &mut value) and may rewrite value in place; return value.
pub fn adjusted_embedded_value(
    get_value: &dyn Fn(i32) -> f32,
    adjust: &dyn Fn(i32, &mut f32),
) -> f32 {
    let mut value = get_value(0x0D);
    adjust(0x16, &mut value);
    value
}