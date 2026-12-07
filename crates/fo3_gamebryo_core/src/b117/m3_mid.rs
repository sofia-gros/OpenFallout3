//! Small/medium canon bodies from the 007e block, batch 3.
use crate::b117::model::{Bag, Vec3};

/// Singleton accessors: the canon returns the address of a function-local
/// static instance. Modelled as a distinct stable handle per accessor.
pub fn singleton_7f9140() -> u32 { 0x7f9140 }
pub fn singleton_7f91b0() -> u32 { 0x7f91b0 }
pub fn singleton_7f92a0() -> u32 { 0x7f92a0 }
pub fn singleton_7f9530() -> u32 { 0x7f9530 }
pub fn singleton_7f9640() -> u32 { 0x7f9640 }
pub fn singleton_7f96e0() -> u32 { 0x7f96e0 }
pub fn singleton_7f9750() -> u32 { 0x7f9750 }
pub fn singleton_7f95a0() -> u32 { 0x7f95a0 }

/// VA 007e8ed0: register the value via the seam, then reset position to
/// the zero-vector seam, scalar to the global initial-double seam
/// (converted to float), and first/second to 0.
pub fn reset_mover_state_7e8ed0(
    obj: &mut Bag,
    value: u32,
    register: &mut dyn FnMut(u32),
    zero_vec: Vec3,
    initial: f64,
) {
    register(value);
    obj.set_f32(0x00, zero_vec.x);
    obj.set_f32(0x04, zero_vec.y);
    obj.set_f32(0x08, zero_vec.z);
    obj.set_f32(0x0c, initial as f32); // scalar
    obj.set_u32(0x10, 0); // first
    obj.set_u32(0x14, 0); // second
}

/// VA 007e8f40: scalar-deleting destructor: run the destructor seam, then
/// when flags & 1, free the object via the heap seam; return the object.
pub fn scalar_delete_7e8f40(
    object: u32,
    flags: u32,
    destroy: &mut dyn FnMut(u32),
    free: &mut dyn FnMut(u32),
) -> u32 {
    destroy(object);
    if flags & 1 != 0 { free(object); }
    object
}

/// VA 007e9230: out = zero-vector seam; return false.
pub fn default_point_7e9230(out: &mut Vec3, zero_vec: Vec3) -> bool {
    *out = zero_vec;
    false
}

/// VA 007f1720: if field 0xa8 != 0 and byte 0x90 == 0 return 0 else 1.
pub fn is_active_7f1720(obj: &Bag) -> i32 {
    if obj.u32_at(0xa8) != 0 && obj.u8_at(0x90) == 0 { return 0; }
    1
}

/// VA 007f3aa0: constructor delegating to the base-constructor seam.
pub fn construct_delegating_7f3aa0(base_ctor: &mut dyn FnMut()) { base_ctor(); }

/// VA 007e1230: when the actor seam reports the value cell unset, set
/// speed = actor speed seam * scale. Fields: value cell at 0x1c (seam
/// probe), speed modelled at 0x00 of this bag.
pub fn update_speed_7e1230(
    obj: &mut Bag,
    scale: f32,
    value_is_set: &mut dyn FnMut(u32) -> bool,
    actor_speed: &mut dyn FnMut() -> f32,
) {
    if !value_is_set(obj.u32_at(0x1c)) {
        let s = actor_speed() * scale;
        obj.set_f32(0x00, s);
    }
}

/// VA 007ea570: constructor (after the sub-object seam): zero 0x00,
/// -1 at 0x04, zero 0x08/0x0c, false at 0x10, zero 0x14/0x18; sub-object
/// fields 0x08/0x0c zeroed and 0x14 = -1 (sub modelled in the same bag at
/// base 0x100).
pub fn init_package_data_7ea570(obj: &mut Bag, sub_ctor: &mut dyn FnMut(&mut Bag)) {
    sub_ctor(obj);
    obj.set_u32(0x00, 0);
    obj.set_i32(0x04, -1);
    obj.set_u32(0x08, 0);
    obj.set_u32(0x0c, 0);
    obj.set_bool(0x10, false);
    obj.set_u32(0x14, 0);
    obj.set_u32(0x18, 0);
    obj.set_u32(0x108, 0);
    obj.set_u32(0x10c, 0);
    obj.set_i32(0x114, -1);
}

/// VA 007ed590: destructor; list cleanup seam.
pub fn destroy_list_7ed590(cleanup_list: &mut dyn FnMut()) { cleanup_list(); }

/// VA 007ee230: target = target ? resolve seam(target) : 0; when the
/// result is non-null, call the mark seam on it. Target field at 0x00.
pub fn resolve_guard_target_7ee230(
    obj: &mut Bag,
    resolve: &mut dyn FnMut(u32) -> u32,
    mark: &mut dyn FnMut(u32),
) {
    let t = obj.u32_at(0x00);
    let t = if t != 0 { resolve(t) } else { 0 };
    obj.set_u32(0x00, t);
    if t != 0 { mark(t); }
}

/// VA 007f25e0: allocate size * 0x34 bytes via the heap seam.
pub fn alloc_array_7f25e0(size: u32, alloc: &mut dyn FnMut(u32) -> u32) -> u32 {
    alloc(size * 0x34)
}

/// VA 007f31b0: constructor field inits: 0x80 float 0, 0x84/0x88/0x8c zero,
/// 0x90 = -1, 0x94 = 3.
pub fn init_fields_7f31b0(obj: &mut Bag) {
    obj.set_f32(0x80, 0.0);
    obj.set_u32(0x84, 0);
    obj.set_u32(0x88, 0);
    obj.set_u32(0x8c, 0);
    obj.set_i32(0x90, -1);
    obj.set_u32(0x94, 3);
}

/// VA 007faf40: destructor: while field 0x0c != 0, run the pop seam
/// (which must eventually zero it); then the final cleanup seam.
pub fn destroy_queue_7faf40(
    obj: &mut Bag,
    pop_one: &mut dyn FnMut(&mut Bag),
    finish: &mut dyn FnMut(),
) {
    while obj.u32_at(0x0c) != 0 { pop_one(obj); }
    finish();
}

/// VA 007faff0: set the mode field (modelled at 0) to 1.
pub fn set_mode_one_7faff0(obj: &mut Bag) { obj.set_u32(0x00, 1); }

/// VA 007e0d10: when the byte at 0x76 is set, return; otherwise run the
/// handler seam's update with elapsed and forward its result to the
/// event seam.
pub fn mover_update_7e0d10(
    obj: &Bag,
    elapsed: f32,
    handler_update: &mut dyn FnMut(u32, f32) -> i32,
    on_event: &mut dyn FnMut(i32),
) {
    if obj.u8_at(0x76) != 0 { return; }
    let handler = obj.u32_at(0x24);
    let result = handler_update(handler, elapsed);
    on_event(result);
}

/// VA 007e1180: difference = (double)limit - value seam; clamp to 0 when
/// not positive; return as float.
pub fn remaining_7e1180(limit: f32, value: &mut dyn FnMut() -> f32) -> f32 {
    let mut difference = (limit as f64 - value() as f64) as f32;
    if !(difference > 0.0) { difference = 0.0; }
    difference
}

/// VA 007e8d90: set ? flags |= mask : flags &= !mask. Flags modelled at 0.
pub fn apply_mask_7e8d90(obj: &mut Bag, mask: u32, set: bool) {
    let flags = obj.u32_at(0x00);
    obj.set_u32(0x00, if set { flags | mask } else { flags & !mask });
}

/// VA 007ea690: when the list does not contain k (seams), append it and
/// increment the count field (modelled at 0).
pub fn add_unique_7ea690(
    obj: &mut Bag,
    k: u32,
    contains: &mut dyn FnMut(u32) -> bool,
    append: &mut dyn FnMut(u32),
) {
    if contains(k) { return; }
    append(k);
    let c = obj.u32_at(0x00);
    obj.set_u32(0x00, c + 1);
}

/// VA 007eaad0: remove the item via the list seam; decrement count (at 0).
pub fn remove_and_count_7eaad0(obj: &mut Bag, item: u32, remove: &mut dyn FnMut(u32)) {
    remove(item);
    let c = obj.u32_at(0x00);
    obj.set_u32(0x00, c.wrapping_sub(1));
}

/// VA 007ee380: if count (modelled word 1) != 0 return items[index]
/// (words 0 = index base in this model: items passed separately).
pub fn current_item_7ee380(count: u32, index: u32, items: &[u32]) -> u32 {
    if count != 0 { return items[index as usize]; }
    0
}

/// VA 007f9310: constructor: vtable = table seam constant (parameter),
/// field 0x04 = 0; return this (handle).
pub fn init_with_table_7f9310(obj: &mut Bag, table: u32) {
    obj.set_u32(0x00, table);
    obj.set_u32(0x04, 0);
}

/// VA 007f9930: constructor: vtable = table seam constant, field 0x04 = 16.
pub fn init_with_table16_7f9930(obj: &mut Bag, table: u32) {
    obj.set_u32(0x00, table);
    obj.set_u32(0x04, 16);
}

/// VA 007fada0: set the vtable to the seam constant, then run the init seam.
pub fn init_vtable_7fada0(obj: &mut Bag, table: u32, init: &mut dyn FnMut()) {
    obj.set_u32(0x00, table);
    init();
}

/// VA 007fb0d0: when not enabled return 0; else (centre seam - count *
/// value) / 2. The final divide is evaluated in double precision (the
/// source literal is a double), then narrowed to float on return.
pub fn centering_offset_7fb0d0(value: f32, count: u32, enabled: bool, centre: &mut dyn FnMut() -> f32) -> f32 {
    if !enabled { return 0.0; }
    ((centre() - count as f32 * value) as f64 / 2.0) as f32
}

/// VA 007fb5a0: constructor zeroing fields 0x04..0x24 (all listed words).
pub fn init_zeroes_7fb5a0(obj: &mut Bag) {
    for off in [0x04u32, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x19, 0x1c, 0x20, 0x21, 0x22, 0x24] {
        obj.set_u32(off, 0);
    }
}

/// VA 007e6b90: index = reserve seam; construct an entry there (seam);
/// store value into it (seam); return index.
pub fn append_entry_7e6b90(
    reserve: &mut dyn FnMut() -> i32,
    construct_at: &mut dyn FnMut(i32),
    store_at: &mut dyn FnMut(i32),
) -> i32 {
    let index = reserve();
    construct_at(index);
    store_at(index);
    index
}

/// VA 007e8d40: when field 0x9c > 0: subtract delta; when the probe seam
/// reports not-ready, OR field 0x98 into field 0x94.
pub fn tick_countdown_7e8d40(obj: &mut Bag, delta: f32, ready: &mut dyn FnMut(u32) -> bool) {
    if obj.f32_at(0x9c) > 0.0 {
        let v = obj.f32_at(0x9c) - delta;
        obj.set_f32(0x9c, v);
        if !ready(obj.u32_at(0x28)) {
            let m = obj.u32_at(0x98);
            let f = obj.u32_at(0x94);
            obj.set_u32(0x94, f | m);
        }
    }
}

/// VA 007e9140: read three 4-byte fields in order: index (0x00), value16
/// (0x04), value2 (0x08) — read seam fills each in turn.
pub fn load_path_fields_7e9140(obj: &mut Bag, read4: &mut dyn FnMut() -> u32) {
    let a = read4(); obj.set_u32(0x00, a);
    let b = read4(); obj.set_u32(0x04, b);
    let c = read4(); obj.set_u32(0x08, c);
}

/// VA 007ea6c0: when the list field (modelled at 0) is null, create it
/// via the seam; then append the item via the seam.
pub fn append_creating_list_7ea6c0(
    obj: &mut Bag,
    item: u32,
    create_list: &mut dyn FnMut() -> u32,
    append: &mut dyn FnMut(u32, u32),
) {
    if obj.u32_at(0x00) == 0 {
        let l = create_list();
        obj.set_u32(0x00, l);
    }
    append(obj.u32_at(0x00), item);
}

/// VA 007eac90: remove the item via the list seam; when the list becomes
/// empty (seam), notify the target seam with 0.
pub fn remove_and_notify_7eac90(
    item: u32,
    target: u32,
    remove: &mut dyn FnMut(u32),
    is_empty: &mut dyn FnMut() -> bool,
    notify: &mut dyn FnMut(u32, u32),
) {
    remove(item);
    if is_empty() { notify(target, 0); }
}

/// VA 007ee280: store the argument into field 0x08.
pub fn store_arg_7ee280(obj: &mut Bag, arg: u32, register: &mut dyn FnMut(u32, bool)) {
    obj.set_u32(0x08, arg);
    register(arg, true);
}

/// VA 007eca10: write the object via the stream seam, save the stream
/// position (seam), write each non-null list item in list order counting
/// them, then patch the count at the saved position (seam).
pub fn write_list_7eca10(
    object: u32,
    items: &[u32],
    write: &mut dyn FnMut(u32),
    position: &mut dyn FnMut() -> u32,
    patch_count: &mut dyn FnMut(u32, u32),
) {
    write(object);
    let mut count: u32 = 0;
    let pos = position();
    for &item in items {
        if item != 0 {
            write(item);
            count += 1;
        }
    }
    patch_count(count, pos);
}

/// VA 007ee1f0: stream load: read 4 bytes into first (0x04), then third
/// (0x10), then second (0x0c) — in that order — then read the flag byte
/// (0x08) via the flag-read seam.
pub fn load_owner338_7ee1f0(obj: &mut Bag, read4: &mut dyn FnMut() -> u32, resolve_ref: &mut dyn FnMut() -> u32) {
    let a = read4(); obj.set_u32(0x04, a);
    let b = read4(); obj.set_u32(0x10, b);
    let c = read4(); obj.set_u32(0x0c, c);
    // The last field is read through the form-reference resolving reader,
    // not a plain byte read: store the resolved reference.
    let f = resolve_ref(); obj.set_u32(0x08, f);
}

/// VA 007ecc00: filter-and-count over a mutable item list. Repeatedly
/// scan: for each item, when it is non-null and (is-flag seam OR NOT
/// filter-match seam), remove it and restart the scan from the head
/// (when the list is still non-empty). Then count items whose
/// other-match seam is true. Returns the count.
pub fn filter_and_count_7ecc00(
    items: &mut Vec<u32>,
    filter: u32,
    other: u32,
    is_flag: &mut dyn FnMut(u32) -> bool,
    matches_filter: &mut dyn FnMut(u32, u32) -> bool,
    matches_other: &mut dyn FnMut(u32, u32) -> bool,
) -> i32 {
    let mut i = 0;
    while i < items.len() {
        let item = items[i];
        if item != 0 && (is_flag(item) || !matches_filter(item, filter)) {
            items.remove(i);
            if !items.is_empty() { i = 0; continue; }
        }
        i += 1;
    }
    let mut count = 0;
    for &item in items.iter() {
        if item != 0 && matches_other(item, other) { count += 1; }
    }
    count
}

/// VA 007e5400: handler constructor: base seam(a, b, p, d); the three
/// Vec3 fields at 0x1c/0x34/0x4c take the zero-vector seam; then the long
/// field-init sequence in canon order; c8 (0xc8) = 5 when p is null and
/// d == 0 else 0.
pub fn init_path_handler_7e5400(
    obj: &mut Bag,
    a: i32,
    b: i32,
    p: u32,
    d: i32,
    base: &mut dyn FnMut(&mut Bag, i32, i32, u32, i32),
    zero_vec: Vec3,
) {
    base(obj, a, b, p, d);
    for base_off in [0x1cu32, 0x34, 0x4c] {
        obj.set_f32(base_off, zero_vec.x);
        obj.set_f32(base_off + 4, zero_vec.y);
        obj.set_f32(base_off + 8, zero_vec.z);
    }
    obj.set_f32(0x8c, 1.0);
    obj.set_u32(0x60, 0);
    obj.set_f32(0x94, -1.0);
    obj.set_u32(0xdf, 0); // byte fields modelled in their word slots
    obj.set_u32(0xe0, 0);
    obj.set_u32(0x78, 0);
    obj.set_u32(0xe2, 0);
    obj.set_u32(0xb8, 0);
    obj.set_u32(0xe1, 0);
    obj.set_u32(0xc8, if p == 0 && d == 0 { 5 } else { 0 });
    obj.set_u32(0x90, 0);
    obj.set_u32(0xac, 0);
    obj.set_u32(0xcc, 0);
    obj.set_u32(0xb4, 0);
    obj.set_u32(0xd0, 0);
    obj.set_u32(0x6c, 0);
    obj.set_u32(0x64, 0);
    obj.set_u32(0x70, 0);
    obj.set_u32(0xd8, 0);
    obj.set_u32(0xc0, 0);
    obj.set_f32(0x114, 10.0);
    obj.set_u32(0xc1, 0);
    obj.set_f32(0x118, 20.0);
    obj.set_u32(0xc4, 0);
    obj.set_u32(0xbc, 0);
}

/// VA 007e8f70: flag/time update: changed = bit10 of input XOR current
/// bit10; mask = input & 0x30; when mask != 0: masked field = mask and
/// time = the global reset-time seam (as float, via double); flags =
/// input; when changed and the code-check seam passes: mode = manager
/// seam ? 20 : 17; refresh seam(0, mode); refresh seam(1, mode).
pub fn update_flags_7e8f70(
    obj: &mut Bag,
    input: u32,
    reset_time: f64,
    code_ok: &mut dyn FnMut() -> bool,
    alt_mode: &mut dyn FnMut() -> bool,
    refresh: &mut dyn FnMut(i32, i32),
) {
    let cur_bit = (obj.u32_at(0x00) >> 10) as u8;
    let changed = (((input >> 10) as u8) ^ cur_bit) & 1;
    let mask = input & 0x30;
    if mask != 0 {
        obj.set_u32(0x04, mask); // masked
        obj.set_f32(0x08, reset_time as f32); // time
    }
    obj.set_u32(0x00, input); // flags
    if changed != 0 && code_ok() {
        let mode = if alt_mode() { 20 } else { 17 };
        refresh(0, mode);
        refresh(1, mode);
    }
}

/// VA 007ee150: constructor (body recovered from the canon chunk, where
/// it is spelled as a member-initialiser definition): vtable = table seam
/// constant; data = 0; count = 0; capacity = 0; value float = 0.
/// Field order in the canon struct: vtable, data, count, capacity, value.
pub fn init_owner296_7ee150(obj: &mut Bag, table: u32) {
    obj.set_u32(0x00, table);
    obj.set_u32(0x04, 0); // data
    obj.set_u32(0x08, 0); // count
    obj.set_u32(0x0c, 0); // capacity
    obj.set_f32(0x10, 0.0); // value
}

/// VA 007f3200: destructor (body recovered from the canon chunk):
/// vtable = table seam constant; when the manager seam is non-null, call
/// the unregister seam on this object through the manager's registry.
pub fn destroy_owner_7f3200(
    obj: &mut Bag,
    table: u32,
    manager: u32,
    unregister: &mut dyn FnMut(u32),
) {
    obj.set_u32(0x00, table);
    if manager != 0 { unregister(manager); }
}
