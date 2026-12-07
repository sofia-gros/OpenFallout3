//! Small canon bodies from the 007e block, batch 2.
use crate::b117::model::Bag;

/// VA 007eaf20: return a == field at 0xb0.
pub fn equals_field_7eaf20(obj: &Bag, a: i32) -> bool { a == obj.i32_at(0xb0) }

/// VA 007eb0a0: base-copy seam(source), then the register seam(source).
pub fn copy_and_register_7eb0a0(
    source: u32,
    base_copy: &mut dyn FnMut(u32),
    register: &mut dyn FnMut(u32),
) {
    base_copy(source);
    register(source);
}

/// VA 007eb0d0: if the pointer at 0x94 is non-null, call the notify seam on it.
pub fn notify_if_present_7eb0d0(obj: &Bag, notify: &mut dyn FnMut(u32)) {
    let p = obj.u32_at(0x94);
    if p != 0 { notify(p); }
}

/// VA 007ecc90: if the ref is not an actor (seam), return; otherwise
/// remove the actor through the remove seam.
pub fn remove_actor_if_actor_7ecc90(
    p: u32,
    is_actor: &mut dyn FnMut(u32) -> bool,
    remove: &mut dyn FnMut(u32),
) {
    if !is_actor(p) { return; }
    remove(p);
}

/// VA 007ee180: if a == field at 0x08, set that field to 0.
pub fn clear_if_equal_7ee180(obj: &mut Bag, a: i32) {
    if a == obj.i32_at(0x08) { obj.set_i32(0x08, 0); }
}

/// VA 007ee2d0: if index (0x34) < count (0x24): take data[index]; when
/// non-null, resolve its extras via the seam and clear them via the seam.
pub fn clear_current_extras_7ee2d0(
    obj: &Bag,
    data: &[u32],
    extras_of: &mut dyn FnMut(u32) -> u32,
    clear_extras: &mut dyn FnMut(u32),
) {
    if obj.u32_at(0x34) < obj.u32_at(0x24) {
        let r = data[obj.u32_at(0x34) as usize];
        if r != 0 {
            let list = extras_of(r);
            if list != 0 { clear_extras(list); }
        }
    }
}

/// VA 007ef480: k = field at 0x08; if k == -1 return -1; else return the
/// global table seam at index k.
pub fn table_lookup_7ef480(obj: &Bag, table: impl Fn(i32) -> i32) -> i32 {
    let k = obj.i32_at(0x08);
    if k == -1 { return k; }
    table(k)
}

/// VA 007efe50: explicit destructor invocation (seam).
pub fn run_explicit_destructor_7efe50(destroy: &mut dyn FnMut()) { destroy(); }

/// VA 007f1400: return the float at 0x8c.
pub fn get_float_8c_7f1400(obj: &Bag) -> f32 { obj.f32_at(0x8c) }

/// VA 007f2620: call the element-destructor seam for each of n elements, in order.
pub fn destroy_elements_7f2620(base: u32, n: u32, destroy_one: &mut dyn FnMut(u32)) {
    for i in 0..n { destroy_one(base + i); }
}

/// VA 007f2650: destroy each of count elements in order; when release is
/// set, free the buffer seam, null the data pointer and zero capacity;
/// count is zeroed in all cases. Fields: data 0x08, count 0x0c, capacity 0x10.
pub fn destroy_array_7f2650(
    obj: &mut Bag,
    release: bool,
    destroy_one: &mut dyn FnMut(u32),
    free: &mut dyn FnMut(u32),
) {
    let data = obj.u32_at(0x08);
    if data != 0 {
        let count = obj.u32_at(0x0c);
        for i in 0..count { destroy_one(data + i); }
        if release {
            free(data);
            obj.set_u32(0x08, 0);
            obj.set_u32(0x10, 0);
        }
        obj.set_u32(0x0c, 0);
    }
}

/// VA 007f3270: field at 0x84 += x.
pub fn add_to_field_7f3270(obj: &mut Bag, x: i32) {
    let v = obj.i32_at(0x84);
    obj.set_i32(0x84, v + x);
}

/// VA 007f3280: size = (short-seam() + 12) truncated to u16; when the
/// global mode seam >= 0x6c return size + 16 else size + 8.
pub fn record_size_7f3280(short_value: impl Fn() -> u16, mode: u32) -> u32 {
    let size = short_value().wrapping_add(12) as u32;
    if mode >= 0x6c { size + 16 } else { size + 8 }
}

/// VA 007f9250: constructor zeroing byte at 4, words at 8, 0x0c's byte,
/// and words at 0x2c and 0x44.
pub fn init_zeroes_7f9250(obj: &mut Bag) {
    obj.set_u8(0x04, 0);
    obj.set_u32(0x08, 0);
    obj.set_u8(0x0c, 0);
    obj.set_u32(0x2c, 0);
    obj.set_u32(0x44, 0);
}

/// VA 007f96a0: for each of the 8 value slots: when non-null, free it via
/// the seam and zero the slot.
pub fn free_string_values_7f96a0(values: &mut [u32; 8], mut free: impl FnMut(u32)) {
    for i in 0..8 {
        if values[i] != 0 {
            let ptr = values[i];
            free(ptr);
            values[i] = 0;
        }
    }
}

/// VA 007f9ce0: when enabled, install the sound system via the seam.
pub fn enable_movie_sound_7f9ce0(enabled: bool, install: &mut dyn FnMut()) {
    if enabled { install(); }
}

/// VA 007f9d50: when the handle at 0x08 is non-null: pending (0x20) =
/// true, wait seam(handle), handle = 0, pending = false.
pub fn wait_and_clear_7f9d50(obj: &mut Bag, mut wait: impl FnMut(u32)) {
    let handle = obj.u32_at(0x08);
    if handle != 0 {
        obj.set_bool(0x20, true);
        wait(handle);
        obj.set_u32(0x08, 0);
        obj.set_bool(0x20, false);
    }
}

/// VA 007f2600: array-free seam called with (p, n * 0x34).
pub fn free_array_7f2600(p: u32, n: i32, free_array: &mut dyn FnMut(u32, i32)) {
    free_array(p, n * 0x34);
}

/// VA 007f8824: return the global int seam value.
pub fn global_int_7f8824(global_value: i32) -> i32 { global_value }

/// VA 007f9d00: forward value to the manager seam; return 0.
pub fn forward_to_manager_7f9d00(value: u32, forward: &mut dyn FnMut(u32)) -> i32 {
    forward(value);
    0
}

/// VA 007ecb00 / 007ed610: when the value is not found in the list
/// (seam), append it (seam).
pub fn append_if_absent_7ecb00(value: u32, find: &mut dyn FnMut(u32) -> bool, append: &mut dyn FnMut(u32)) {
    if !find(value) { append(value); }
}
pub fn append_if_absent_7ed610(value: u32, find: &mut dyn FnMut(u32) -> bool, append: &mut dyn FnMut(u32)) {
    if !find(value) { append(value); }
}

/// VA 007ef740 / 007f1740: placement-construct count elements in order
/// (the construct seam runs once per element, in index order).
pub fn construct_elements_7ef740(count: u32, construct_one: &mut dyn FnMut(u32)) {
    for i in 0..count { construct_one(i); }
}
pub fn construct_elements_7f1740(count: u32, construct_one: &mut dyn FnMut(u32)) {
    for i in 0..count { construct_one(i); }
}

/// VA 007f3410: base seam; then each of the form fields at 0x88 and 0x8c,
/// when non-null, is replaced by the resolve seam's result.
pub fn refresh_forms_7f3410(obj: &mut Bag, base: &mut dyn FnMut(), resolve: &mut dyn FnMut(u32) -> u32) {
    base();
    for off in [0x88u32, 0x8c] {
        let f = obj.u32_at(off);
        if f != 0 {
            let r = resolve(f);
            obj.set_u32(off, r);
        }
    }
}

/// VA 007ef170: split both floats into whole/fraction parts using the
/// scale seam constant. NOTE the canon quirk, preserved: fractionSecond
/// is computed against wholeFirst, and wholeSecond is computed after it.
/// Casts truncate toward zero into signed chars.
pub fn fraction_diff_7ef170(first: f32, second: f32, scale: f32) -> f32 {
    // Canon casts float -> signed char directly; on the canon target that
    // conversion wraps modulo 256, so route through i32 (Rust's direct
    // float->i8 cast would saturate instead and change the trace).
    let whole_first = (first as i32) as i8;
    let fraction_first = (((first - whole_first as f32) * scale) as i32) as i8;
    let fraction_second = (((second - whole_first as f32) * scale) as i32) as i8;
    let whole_second = (second as i32) as i8;
    let mut result = (whole_second as i32 - whole_first as i32).abs() as f32;
    if fraction_second > fraction_first {
        result += (fraction_second - fraction_first) as f32;
    } else {
        result -= (fraction_first - fraction_second) as f32;
    }
    result
}

/// VA 007ee2a0: resolve a reference: prefer the package location's found
/// reference (seams); fall back to the actor's linked reference (seam).
pub fn resolve_reference_7ee2a0(
    actor: u32,
    package_location: u32,
    found_at_location: &mut dyn FnMut(u32) -> u32,
    linked_of_actor: &mut dyn FnMut(u32) -> u32,
) -> u32 {
    let mut result = 0;
    if package_location != 0 {
        let found = found_at_location(package_location);
        if found != 0 { result = found; }
    }
    if result == 0 {
        let linked = linked_of_actor(actor);
        if linked != 0 { result = linked; }
    }
    result
}
