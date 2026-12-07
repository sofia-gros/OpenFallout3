//! Ninth group of the 004a0000 block: init variants, the effect
//! equality body, the field reset, the door-lock wrapper, the point
//! add, and the name set.

/// 0x004a7480: when not initialized, the model initializes and the
/// flag seam is set with 1.
pub fn init_model_once(initialized: bool, events: &mut Vec<&'static str>) {
    if !initialized {
        events.push("init_model");
        events.push("set_flag_1");
    }
}

/// 0x004ab3d0: construction sets the type to 0x4A and initializes the
/// defaults through the defaults seam.
pub fn construct_combat_style(events: &mut Vec<&'static str>) -> u8 {
    events.push("init_defaults");
    0x4A
}

/// 0x004ad3b0: when not initialized: registers, computes the combined
/// owner pointer (this minus the primary base size, 12) and passes
/// this as the form when that address is non-zero (else null), then
/// sets the flag with 1.
pub fn init_combined(initialized: bool, this_addr: u32, events: &mut Vec<(&'static str, bool)>) {
    if !initialized {
        events.push(("register", false));
        let owner = this_addr.wrapping_sub(12);
        events.push(("attach", owner != 0));
        events.push(("set_flag", true));
    }
}

/// 0x004afe50: reads the flags word at offset 8 (volatile in the
/// original); when bit 3 is clear, the sub-object at offset 0x30
/// initializes with this object and the flag seam is set with 1.
pub fn init_sub_if_unset(flags: u32, events: &mut Vec<&'static str>) {
    let is_set = ((flags >> 3) & 1) != 0;
    if !is_set {
        events.push("init_sub_30");
        events.push("set_flag_1");
    }
}

/// 0x004ab850: shader equality: an unresolved cast, the same-check,
/// or any of the three sub-object equality seams (in offset order)
/// returns 1; otherwise the 0x134 data bytes decide: 1 when they
/// differ, 0 when identical.
pub fn shader_equals(
    cast_ok: bool,
    same: &dyn Fn() -> bool,
    eq_a: &dyn Fn() -> bool,
    eq_b: &dyn Fn() -> bool,
    eq_c: &dyn Fn() -> bool,
    data_equal: bool,
) -> u8 {
    if !cast_ok {
        return 1;
    }
    if same() {
        return 1;
    }
    if eq_a() {
        return 1;
    }
    if eq_b() {
        return 1;
    }
    if eq_c() {
        return 1;
    }
    (!data_equal) as u8
}

/// Fields reset by the reset body.
pub struct ResetFields {
    pub floats_9c: [f32; 5],
    pub field_b0: f32,
    pub field_b4: f32,
    pub field_b8: i32,
}

/// 0x004b0320: zeroes the trailing field, zeroes the 20 bytes of the
/// five floats at offset 0x9c, then sets field 0xb4 to 1.0 and field
/// 0xb0 to 90.0, in that order.
pub fn reset_fields() -> ResetFields {
    ResetFields {
        floats_9c: [0.0; 5],
        field_b0: 90.0,
        field_b4: 1.0,
        field_b8: 0,
    }
}

/// 0x004b66c0: cast-or-true shape (see g3) against the clothing seam
/// pair.
pub fn cast_or_true_g(cast_ok: bool, check: &dyn Fn() -> u8) -> bool {
    if !cast_ok {
        return true;
    }
    if check() != 0 {
        return true;
    }
    false
}

/// 0x004b7ce0: constructs the lock object from the door (its
/// destructor runs on scope exit, after the call), and returns the
/// gate seam's result for (lock, actor, door, activate, movement).
/// The gate callee is the 0x004b7c70 body drafted in this crate.
pub fn door_activation(
    gate: &dyn Fn(bool, bool) -> bool,
    activate: bool,
    movement: bool,
    events: &mut Vec<&'static str>,
) -> bool {
    events.push("lock_construct");
    let result = gate(activate, movement);
    events.push("lock_destroy");
    result
}

/// Bounds for the point-add body.
#[derive(Clone, Copy, Default)]
pub struct PointBounds {
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
    pub count: i32,
}

/// 0x004a2fc0: adds a point to the region list. A null point returns
/// false; when a first point exists and the distance seam from it is
/// below radius squared (double comparison), returns false. The point
/// is added through the add seam; when the polygon seam (mode 0)
/// reports true, the simplify seam runs and the body returns false.
/// Otherwise the count increments and the bounds grow to the point.
pub fn add_region_point(
    point: Option<(f32, f32)>,
    radius: f32,
    first_present: bool,
    distance: &dyn Fn() -> f32,
    polygon: &dyn Fn(u32) -> bool,
    bounds: &mut PointBounds,
    events: &mut Vec<&'static str>,
) -> bool {
    let (x, y) = match point {
        None => return false,
        Some(p) => p,
    };
    if first_present {
        let r = radius as f64;
        if (distance() as f64) < r * r {
            return false;
        }
    }
    events.push("add_point");
    if polygon(0) {
        events.push("simplify");
        return false;
    }
    bounds.count = bounds.count.wrapping_add(1);
    if x < bounds.min_x {
        bounds.min_x = x;
    }
    if y < bounds.min_y {
        bounds.min_y = y;
    }
    if x > bounds.max_x {
        bounds.max_x = x;
    }
    if y > bounds.max_y {
        bounds.max_y = y;
    }
    true
}

/// 0x004a41e0: sets the name: a present old name is freed through the
/// heap seam, the name clears, and a present new text is allocated
/// (length + 1 bytes) and copied through the seams.
pub fn set_name(
    name: &mut Option<String>,
    text: Option<&str>,
    events: &mut Vec<(&'static str, u32)>,
) {
    if name.is_some() {
        events.push(("heap_free_name", 0));
    }
    *name = None;
    if let Some(t) = text {
        let size = (t.len() as u32) + 1;
        events.push(("heap_alloc", size));
        *name = Some(t.to_string());
        events.push(("copy_name", size));
    }
}
