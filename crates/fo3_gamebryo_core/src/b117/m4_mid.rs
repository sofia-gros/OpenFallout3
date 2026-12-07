//! Small/medium canon bodies from the 007e block, batch 4.
use crate::b117::model::{Bag, Vec3};

/// VA 007f1510: constructor inits: words 0x00/0x04/0x08/0x0c = 0, float
/// 0x10 = 0, Vec3 at 0x14 and 0x20 = zero-vector seam, bytes 0x2c/0x2d =
/// false, word 0x30 = 0 (assigned twice in canon; same value).
pub fn init_mover_cfg_7f1510(obj: &mut Bag, zero_vec: Vec3) {
    for off in [0x00u32, 0x04, 0x08, 0x0c] { obj.set_u32(off, 0); }
    obj.set_f32(0x10, 0.0);
    obj.set_f32(0x14, zero_vec.x); obj.set_f32(0x18, zero_vec.y); obj.set_f32(0x1c, zero_vec.z);
    obj.set_f32(0x20, zero_vec.x); obj.set_f32(0x24, zero_vec.y); obj.set_f32(0x28, zero_vec.z);
    obj.set_bool(0x2c, false);
    obj.set_bool(0x2d, false);
    obj.set_u32(0x30, 0);
}

/// VA 007f25a0: base seam(arg); then for each of count elements in order,
/// call the element seam with arg.
pub fn broadcast_arg_7f25a0(
    count: u32,
    arg: u32,
    base: &mut dyn FnMut(u32),
    elem: &mut dyn FnMut(u32, u32),
) {
    base(arg);
    for i in 0..count { elem(i, arg); }
}

/// VA 007f3560: base seam(arg); then fields 0x88 and 0x8c are each
/// replaced by resolve seam(value) when non-null, else 0.
pub fn resolve_fields_7f3560(obj: &mut Bag, arg: i32, base: &mut dyn FnMut(i32), resolve: &mut dyn FnMut(u32) -> u32) {
    base(arg);
    for off in [0x88u32, 0x8c] {
        let v = obj.u32_at(off);
        obj.set_u32(off, if v != 0 { resolve(v) } else { 0 });
    }
}

/// VA 007f9d20: with no handle (0x08) return false; else return whether
/// the exit-code seam reports 0x103 (still active).
pub fn thread_active_7f9d20(obj: &Bag, exit_code: &mut dyn FnMut(u32) -> u32) -> bool {
    let handle = obj.u32_at(0x08);
    if handle == 0 { return false; }
    exit_code(handle) == 0x103
}

/// VA 007fb000: useFirst ? first seam / divisorA : second seam / divisorB
/// (float division after converting the seam result to float).
pub fn ratio_7fb000(
    divisor_a: u32,
    divisor_b: u32,
    use_first: bool,
    first: &mut dyn FnMut() -> i32,
    second: &mut dyn FnMut() -> i32,
) -> f32 {
    if use_first { first() as f32 / divisor_a as f32 } else { second() as f32 / divisor_b as f32 }
}

/// VA 007fb080: when flag return 0; else ((value seam) - b * a) * 0.5.
/// The final multiply is evaluated in double precision (the source
/// literal is a double), then narrowed to float on return.
pub fn centred_7fb080(a: f32, b: u32, flag: bool, value: &mut dyn FnMut() -> f32) -> f32 {
    if flag { return 0.0; }
    ((value() - b as f32 * a) as f64 * 0.5) as f32
}

/// VA 007e0fe0: constructor storing a, b, c, d at 0x04, 0x08, 0x0c, 0x10.
pub fn init_handler_base_7e0fe0(obj: &mut Bag, a: i32, b: i32, c: u32, d: u32, zero_vec: Vec3) {
    obj.set_i32(0x04, a);
    obj.set_i32(0x08, b);
    obj.set_u32(0x0c, c);
    obj.set_u32(0x10, d);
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
    obj.set_u32(0xc8, if c == 0 && d == 0 { 5 } else { 0 });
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

/// VA 007e9530: with no records return 0; when index < count and
/// duration > 0 return elapsed / duration; else return 1.
pub fn progress_fraction_7e9530(has_records: bool, index: u32, count: u32, elapsed: f32, duration: f32) -> f32 {
    if !has_records { return 0.0; }
    if index < count && !(duration <= 0.0) {
        return elapsed / duration;
    }
    1.0
}

/// VA 007eece0: constructor: target = helper (0x00), 0x04 = b, 0x08 = c,
/// 0x0c = 0; when target non-null, mark seam(target, true).
pub fn init_target_helper_7eece0(obj: &mut Bag, helper: u32, b: i32, c: i32, mark: &mut dyn FnMut(u32, bool)) {
    obj.set_u32(0x00, helper);
    obj.set_i32(0x04, b);
    obj.set_i32(0x08, c);
    obj.set_i32(0x0c, 0);
    if helper != 0 { mark(helper, true); }
}

/// VA 007f1420: base seam, then the load seam on fields 0x84 and 0x88.
pub fn load_fields_7f1420(base: &mut dyn FnMut(), load_field: &mut dyn FnMut(u32)) {
    base();
    load_field(0x84);
    load_field(0x88);
}

/// VA 007f1450: base seam, then the save seam on fields 0x84 and 0x88.
pub fn save_fields_7f1450(base: &mut dyn FnMut(), save_field: &mut dyn FnMut(u32)) {
    base();
    save_field(0x84);
    save_field(0x88);
}

/// VA 007f9890: reset: vtable = table seam constant; state words at
/// 0x44/0x48/0x4c = 0; visible byte = 0. Returns this (unit here).
pub fn reset_widget_7f9890(obj: &mut Bag, table: u32) {
    obj.set_u32(0x00, table);
    obj.set_u32(0x44, 0);
    obj.set_u32(0x48, 0);
    obj.set_u32(0x4c, 0);
    obj.set_u8(0x50, 0); // visible
}

/// VA 007fadb0: case-insensitive string hash: hash = hash*33 + tolower(c)
/// per byte (wrapping), returned modulo the bucket-count seam parameter.
pub fn string_hash_7fadb0(key: &[u8], buckets: u32) -> u32 {
    let mut hash: u32 = 0;
    for &ch in key {
        if ch == 0 { break; }
        let c = ch.to_ascii_lowercase() as u32;
        hash = (hash << 5).wrapping_add(hash).wrapping_add(c);
    }
    hash % buckets
}

/// VA 007e11d0: when dirty: clear dirty, out = pos, return true; else
/// out = zero-vector seam, return false. Dirty modelled at 0x00, pos at 0x04.
pub fn take_position_7e11d0(obj: &mut Bag, out: &mut Vec3, zero_vec: Vec3) -> bool {
    if obj.bool_at(0x00) {
        obj.set_bool(0x00, false);
        out.x = obj.f32_at(0x04);
        out.y = obj.f32_at(0x08);
        out.z = obj.f32_at(0x0c);
        return true;
    }
    *out = zero_vec;
    false
}

/// VA 007e30f0: when the model seam exists and i < its count, copy node
/// i's position (seam-provided slice) to out and return true.
pub fn node_position_7e30f0(positions: Option<&[Vec3]>, i: u32, out: &mut Vec3) -> bool {
    if let Some(nodes) = positions {
        if (i as usize) < nodes.len() {
            *out = nodes[i as usize];
            return true;
        }
    }
    false
}

/// VA 007ea390: linked-list membership over (data, next) nodes, head = 0.
pub fn list_has_7ea390(nodes: &[(i32, i32)], x: i32) -> bool {
    let mut cur: i32 = if nodes.is_empty() { -1 } else { 0 };
    while cur >= 0 {
        let (data, next) = nodes[cur as usize];
        if data == x { break; }
        cur = next;
    }
    cur >= 0
}

/// VA 007e88f0: init seam(flags); vtable = table seam constant; value =
/// zero-vector seam; first/second = 0; scale = global default seam.
pub fn init_mover_obj_7e88f0(
    obj: &mut Bag,
    flags: u32,
    init: &mut dyn FnMut(u32),
    table: u32,
    zero_vec: Vec3,
    default_scale: f64,
) {
    init(flags);
    obj.set_u32(0x00, table);
    obj.set_f32(0x04, zero_vec.x);
    obj.set_f32(0x08, zero_vec.y);
    obj.set_f32(0x0c, zero_vec.z);
    obj.set_u32(0x10, 0);
    obj.set_u32(0x14, 0);
    obj.set_f32(0x18, default_scale as f32);
}

/// VA 007f3450: save: base seam(buffer id), then write seams for fields
/// 0x80/0x84/0x90/0x94/0x98 (4 bytes each, in that order), then the two
/// form-pointer write seams for 0x88 and 0x8c.
pub fn save_package_7f3450(
    obj: &Bag,
    base: &mut dyn FnMut(),
    write4: &mut dyn FnMut(u32),
    write_form: &mut dyn FnMut(u32),
) {
    base();
    for off in [0x80u32, 0x84, 0x90, 0x94, 0x98] { write4(obj.u32_at(off)); }
    write_form(obj.u32_at(0x88));
    write_form(obj.u32_at(0x8c));
}

/// VA 007f34e0: load: base seam, then read seams fill fields
/// 0x80/0x84/0x90/0x94/0x98 in order, then form reads fill 0x88 and 0x8c.
pub fn load_package_7f34e0(
    obj: &mut Bag,
    base: &mut dyn FnMut(),
    read4: &mut dyn FnMut() -> u32,
    read_form: &mut dyn FnMut() -> u32,
) {
    base();
    for off in [0x80u32, 0x84, 0x90, 0x94, 0x98] {
        let v = read4();
        obj.set_u32(off, v);
    }
    let a = read_form(); obj.set_u32(0x88, a);
    let b = read_form(); obj.set_u32(0x8c, b);
}

/// VA 007e8e00: save mover state: base seam, then write the side vector
/// (12 bytes), state flags (4), mode (4), value (4) via the write seam
/// (tag, size) in that order.
pub fn save_mover_7e8e00(base: &mut dyn FnMut(), write: &mut dyn FnMut(u32, u32)) {
    base();
    write(0, 12); // side vector
    write(1, 4); // state flags
    write(2, 4); // mode
    write(3, 4); // value
}

/// VA 007e9100: save three 4-byte fields at 0x14, 0x18, 0x1c in order.
pub fn save_handler_fields_7e9100(obj: &Bag, write4: &mut dyn FnMut(u32)) {
    for off in [0x14u32, 0x18, 0x1c] { write4(obj.u32_at(off)); }
}
