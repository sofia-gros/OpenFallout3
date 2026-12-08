// Small predicate / value helpers. Evidence: bodies 006f6220, 006f4a70,
// 006f6c00, 006fcad0, 006fb510 in the parent lane scratch.

/// 0x006f6220: delta = target - own position (x, y, z in order); heading of
/// the delta via seam; difference = |wrap(own heading (slot arg 0), heading,
/// &mut out)|; true iff difference < threshold * 0.5.
pub fn facing_check(
    own_pos: [f32; 3],
    target: [f32; 3],
    threshold: f32,
    own_heading: f32,
    heading_of: impl Fn([f32; 3]) -> f32,
    wrap: impl Fn(f32, f32, &mut f32) -> f32,
) -> bool {
    let delta = [
        target[0] - own_pos[0],
        target[1] - own_pos[1],
        target[2] - own_pos[2],
    ];
    let heading = heading_of(delta);
    let mut out = 0.0f32;
    let diff = wrap(own_heading, heading, &mut out).abs();
    if diff < threshold * 0.5 {
        return true;
    }
    false
}

/// 0x006f4a70: if the table test fails, return true. Otherwise look up the
/// extra entry with key 0x4E; if present return its flag byte; else return
/// bit 13 of the base flags: ((flags >> 13) as u8) & 1.
pub fn flag_query(table_test_ok: bool, extra_flag: Option<bool>, base_flags: u32) -> bool {
    if !table_test_ok {
        return true;
    }
    if let Some(flag) = extra_flag {
        return flag;
    }
    let value = (base_flags >> 13) as u8;
    (value & 1) != 0
}

/// 0x006f6c00: read the value through the getter seam; only when it equals
/// -1.0, compute via the inventory seam and store the result through the
/// setter seam. Either way the returned value comes from a fresh getter
/// call at the end — the getter runs twice on the sentinel path and also
/// twice on the normal path (once for the test, once for the return)
/// (VV-143).
pub fn cached_value(
    get: &mut dyn FnMut() -> f32,
    compute: &mut dyn FnMut() -> f32,
    set: &mut dyn FnMut(f32),
) -> f32 {
    let x = get();
    if x == -1.0 {
        let computed = compute();
        set(computed);
    }
    get()
}

/// 0x006fcad0: with a process, read its state slot; below 2 -> false,
/// 2..=6 -> true; no process or above 6 -> false.
pub fn process_in_range(process_state: Option<i32>) -> bool {
    if let Some(t) = process_state {
        if t < 2 {
            return false;
        }
        if t <= 6 {
            return true;
        }
    }
    false
}

/// 0x006fb510: if the guard test passes, return 0.0. Otherwise take the
/// cached value (0x006f6c00 above) and pass it, with a pointer to the field
/// at +0x9C when self is non-null (modelled as a boolean), to the scaling
/// seam; return its result.
pub fn scaled_value(
    blocked: bool,
    cached: f32,
    has_self: bool,
    scale: impl Fn(bool, f32) -> f32,
) -> f32 {
    if blocked {
        return 0.0;
    }
    let value = cached;
    scale(has_self, value)
}