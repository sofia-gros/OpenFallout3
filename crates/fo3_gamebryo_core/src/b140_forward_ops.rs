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
