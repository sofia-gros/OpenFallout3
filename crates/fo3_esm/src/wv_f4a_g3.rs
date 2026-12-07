//! Second group of the 004a0000 block: cast-and-check bodies, the grass
//! save body, and small seam-driven behaviours.

/// Shared shape of 0x004af600 / 0x004afa00 / 0x004b9d50: resolve the
/// source through the cast seam; an unresolved source returns true at
/// once, otherwise the check seam's byte decides.
pub fn cast_or_true(cast_ok: bool, check: &dyn Fn() -> u8) -> bool {
    if !cast_ok {
        return true;
    }
    check() != 0
}

/// 0x004af600: cast-or-true against the first derived-type seam.
pub fn cast_or_true_a(cast_ok: bool, check: &dyn Fn() -> u8) -> bool {
    cast_or_true(cast_ok, check)
}

/// 0x004afa00: cast-or-true against the second derived-type seam.
pub fn cast_or_true_b(cast_ok: bool, check: &dyn Fn() -> u8) -> bool {
    cast_or_true(cast_ok, check)
}

/// 0x004b9d50: cast-or-true against the third derived-type seam.
pub fn cast_or_true_c(cast_ok: bool, check: &dyn Fn() -> u8) -> bool {
    cast_or_true(cast_ok, check)
}

/// 0x004af110: when the value resolves through the cast seam, it is
/// registered through the register seam.
pub fn cast_and_register_value(cast_ok: bool, events: &mut Vec<&'static str>) {
    if cast_ok {
        events.push("register_value");
    }
}

/// 0x004af9d0: same cast-and-register shape as 0x004af110, against its
/// own derived-type seam.
pub fn cast_and_register_other(cast_ok: bool, events: &mut Vec<&'static str>) {
    if cast_ok {
        events.push("register_other");
    }
}

/// The grass data record saved by the grass body (0x20 bytes).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct GrassData {
    pub unk00: u32,
    pub units_from_surface: u16,
    pub unk06: u8,
    pub unk07: u8,
    pub water_state: u32,
    pub position_range_bits: u32,
    pub height_range_bits: u32,
    pub wave_period_bits: u32,
    pub wave_phase_bits: u32,
    pub flags_1c: u32,
}

impl GrassData {
    /// The canon swap: the u16 field and the five u32 fields from
    /// water_state through wave_phase_bits change byte order; unk00 and
    /// flags_1c are not swapped.
    pub fn swap(&mut self) {
        self.units_from_surface = self.units_from_surface.swap_bytes();
        self.water_state = self.water_state.swap_bytes();
        self.position_range_bits = self.position_range_bits.swap_bytes();
        self.height_range_bits = self.height_range_bits.swap_bytes();
        self.wave_period_bits = self.wave_period_bits.swap_bytes();
        self.wave_phase_bits = self.wave_phase_bits.swap_bytes();
    }
}

/// Event log for the grass save body.
#[derive(Default)]
pub struct GrassEvents {
    pub order: Vec<&'static str>,
    pub written: Vec<GrassData>,
}

/// 0x004ae790: resets, opens the model with the two chunk tags, swaps
/// the data when the big-endian global seam is set, writes the data,
/// swaps back under the same condition, and finishes.
pub fn save_grass(data: &mut GrassData, big_endian: bool, events: &mut GrassEvents) {
    events.order.push("reset");
    events.order.push("model_begin");
    if big_endian {
        data.swap();
    }
    events.written.push(*data);
    if big_endian {
        data.swap();
    }
    events.order.push("finish");
}

/// The two chunk tags the grass body opens its model with.
pub const GRASS_TAG_A: u32 = 0x4c44_4f4d;
pub const GRASS_TAG_B: u32 = 0x5444_4f4d;

/// 0x004a0f90: prepares the component, then the writer emits the
/// record tag 0x54574452.
pub fn write_record_tag(events: &mut Vec<(&'static str, u32)>) {
    events.push(("prepare", 0));
    events.push(("write_tag", 0x5457_4452));
}

/// A 3-component vector for the angle body.
#[derive(Clone, Copy)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// 0x004a2160: copies the input, takes the copy's length through the
/// length seam, stores copy.z / length into the input's x, and returns
/// the arccosine of that stored value. The canon stores the quotient
/// as f32, then applies the double-precision acos and narrows the
/// result back to f32, so the acos runs in f64 here.
pub fn angle_from_z(input: &mut Vec3, length: &dyn Fn(Vec3) -> f32) -> f32 {
    let value = *input;
    let len = length(value);
    input.x = value.z / len;
    (input.x as f64).acos() as f32
}

/// An entry for the list-add body.
pub struct ListEntry<'a> {
    pub enabled: u8,
    pub text: Option<&'a str>,
}

/// 0x004a4770: when the entry exists, is enabled, and has non-empty
/// text, it is added to the list with the fixup callback (event) and
/// the body returns true.
pub fn add_entry_if_enabled(entry: Option<&ListEntry>, events: &mut Vec<&'static str>) -> bool {
    if let Some(e) = entry {
        if e.enabled != 0 {
            if let Some(t) = e.text {
                if !t.is_empty() {
                    events.push("list_add_with_fixup");
                    return true;
                }
            }
        }
    }
    false
}

/// 0x004a9e80: releases the optional allocation through the heap seam
/// when it is present.
pub fn release_if_present(present: bool, events: &mut Vec<&'static str>) {
    if present {
        events.push("heap_release");
    }
}

/// 0x004b3a40: sets or clears bit 30 of the flags word, then notifies
/// through the notify seam with reason 1.
pub fn set_flag_bit30_notify(flags: &mut u32, enabled: bool, events: &mut Vec<i32>) {
    if enabled {
        *flags |= 0x4000_0000;
    } else {
        *flags &= !0x4000_0000;
    }
    events.push(1);
}

/// 0x004b26a0: builds the display name and percentage text. The name is
/// the reference's own name seam when it yields one, else the first
/// fallback seam, else the second fallback seam. The percentage is the
/// reference's factor seam times 100.0, converted through the
/// float-to-int seam, formatted as "%s%i". (The canon body dereferences
/// the reference for the factor even on the null-reference name path;
/// that path is undefined behaviour in the original and is not
/// reproduced — the reference is a required input here.)
pub fn format_name_percent(
    own_name: Option<&str>,
    fallback_a: &dyn Fn() -> Option<&'static str>,
    fallback_b: &dyn Fn() -> &'static str,
    factor: f32,
    float_to_int: &dyn Fn(f32) -> i32,
) -> String {
    let name = match own_name {
        Some(n) => n.to_string(),
        None => match fallback_a() {
            Some(n) => n.to_string(),
            None => fallback_b().to_string(),
        },
    };
    let f = factor * 100.0;
    let i = float_to_int(f);
    format!("{}{}", name, i)
}
