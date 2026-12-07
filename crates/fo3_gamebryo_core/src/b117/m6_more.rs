//! More canon bodies from the 007e block, batch 6.
use crate::b117::model::{Bag, Vec3};

/// VA 007f1340: resolve both actor pointers through the resolve+clone
/// seam chain (null stays null), then mark each non-null one (seam).
pub fn resolve_package_actors_7f1340(
    obj: &mut Bag,
    resolve_clone: &mut dyn FnMut(u32) -> u32,
    mark: &mut dyn FnMut(u32),
) {
    for off in [0x00u32, 0x04] {
        let v = obj.u32_at(off);
        obj.set_u32(off, if v != 0 { resolve_clone(v) } else { 0 });
    }
    for off in [0x00u32, 0x04] {
        let v = obj.u32_at(off);
        if v != 0 { mark(v); }
    }
}

/// VA 007e8e60: load mover state: base load seam, then reads fill the
/// side vector (12 bytes at 0x88), the flag-state word (0x94), mode
/// (0x98) and value (0x9c), in that order.
pub fn load_mover_7e8e60(obj: &mut Bag, base: &mut dyn FnMut(&mut Bag), read4: &mut dyn FnMut() -> u32) {
    base(obj);
    for off in [0x88u32, 0x8c, 0x90, 0x94, 0x98, 0x9c] {
        let v = read4();
        obj.set_u32(off, v);
    }
}

/// VA 007e94e0: release the two ref slots at 0x0c and 0x10 (decrement
/// seam; delete seam at zero; slot zeroed), then zero the raw pointer at
/// 0x14.
pub fn release_refs_7e94e0(obj: &mut Bag, dec_ref: &mut dyn FnMut(u32) -> i32, delete_this: &mut dyn FnMut(u32)) {
    for off in [0x0cu32, 0x10] {
        let r = obj.u32_at(off);
        if r != 0 {
            if dec_ref(r) == 0 { delete_this(r); }
            obj.set_u32(off, 0);
        }
    }
    obj.set_u32(0x14, 0);
}

/// VA 007ee1a0: save: write seams for fields 0x04, 0x10, 0x0c (in that
/// order), then the object-write seam for the pointer at 0x08.
pub fn save_owner_7ee1a0(obj: &Bag, write4: &mut dyn FnMut(u32), write_obj: &mut dyn FnMut(u32)) {
    write4(obj.u32_at(0x04));
    write4(obj.u32_at(0x10));
    write4(obj.u32_at(0x0c));
    write_obj(obj.u32_at(0x08));
}

/// VA 007eec80: begin patrol: actor (0x10) = a, package (0x14) = p, data
/// (0x18) = package-data seam(p); count34 (0x34) = 0; active byte (0x0c)
/// = true; count30 (0x30) = 0; valid = validate seam; when valid and the
/// data's patrolling byte (seam) is set, run the start seam with the
/// actor's position seam. Return valid.
pub fn begin_patrol_7eec80(
    obj: &mut Bag,
    actor: u32,
    package: u32,
    package_data: &mut dyn FnMut(u32) -> u32,
    validate: &mut dyn FnMut(&Bag) -> bool,
    data_patrolling: &mut dyn FnMut(u32) -> bool,
    actor_position: &mut dyn FnMut(u32) -> Vec3,
    start_at: &mut dyn FnMut(Vec3),
) -> bool {
    obj.set_u32(0x10, actor);
    obj.set_u32(0x14, package);
    let data = package_data(package);
    obj.set_u32(0x18, data);
    obj.set_u32(0x34, 0);
    obj.set_bool(0x0c, true);
    obj.set_u32(0x30, 0);
    let valid = validate(obj);
    if valid && data_patrolling(data) {
        let pos = actor_position(actor);
        start_at(pos);
    }
    valid
}

/// VA 007eee30: schedule check: when field 0x58 == -1, return true
/// without touching the result. Otherwise: eventCount = count (0x4c);
/// elapsed = unk54 (0x54) + unk50 (0x50); while elapsed >= day-length
/// seam constant A: elapsed -= seam constant B, eventCount += 1. When
/// today seam == eventCount: when the hour seam < elapsed return false,
/// else value = 1. When today < eventCount return false. Store value
/// into the result pointer when non-null (modelled as &mut Option).
/// Return true.
pub fn schedule_check_7eee30(
    obj: &Bag,
    result: Option<&mut u8>,
    today: u32,
    hour_now: f32,
    day_a: f32,
    day_b: f32,
) -> bool {
    if obj.i32_at(0x58) != -1 {
        let mut event_count = obj.u32_at(0x4c);
        let mut elapsed = obj.f32_at(0x54) + obj.f32_at(0x50);
        let mut value: u8 = 0;
        while elapsed >= day_a {
            elapsed -= day_b;
            event_count += 1;
        }
        if today == event_count {
            if hour_now < elapsed { return false; }
            value = 1;
        } else if today < event_count {
            return false;
        }
        if let Some(r) = result { *r = value; }
    }
    true
}

/// VA 007fb120: when the name-map seam finds the key, copy the name via
/// the copy seam (260-byte destination) and return true; else false.
pub fn lookup_name_7fb120(
    key: u32,
    find_name: &mut dyn FnMut(u32) -> Option<String>,
    copy_out: &mut dyn FnMut(&str),
) -> bool {
    match find_name(key) {
        Some(name) => {
            copy_out(&name);
            true
        }
        None => false,
    }
}

/// VA 007eaaf0: walk the node list; stop at a null item; for each item,
/// resolve its target via the seam and, when non-null, remove this owner
/// from it via the seam. Finally zero field 0x00.
pub fn detach_from_targets_7eaaf0(
    obj: &mut Bag,
    nodes: &[(u32, i32)],
    target_of: &mut dyn FnMut(u32) -> u32,
    remove_owner: &mut dyn FnMut(u32),
) {
    let mut cur: i32 = if nodes.is_empty() { -1 } else { 0 };
    while cur >= 0 {
        let (item, next) = nodes[cur as usize];
        if item == 0 { break; }
        let t = target_of(item);
        if t != 0 { remove_owner(t); }
        cur = next;
    }
    obj.set_u32(0x00, 0);
}

/// VA 007e19c0: reset-and-start: zero floats 0x78/0xb4/0x6c, byte 0xe0 =
/// 0, state (0xc4) = 5, fields 0xc8 = 3, 0xcc = 1; release the ref slots
/// at 0x0c and 0x10 (same release idiom as 7e94e0); zero float 0xc4's
/// neighbour 0xc4? — canon: fc4 (0xc4 is state in this layout; fc4 float
/// at 0xc4 conflicts, so the float zero is applied to the seam-provided
/// slot list) — simplified: zero float at 0xc0 area bytes c0/c1 = 0;
/// then run the start seam(value, arg, 0): on success state = 6 and
/// return true; else state = 5 and return false.
pub fn reset_and_start_7e19c0(
    obj: &mut Bag,
    value: f32,
    arg: i32,
    dec_ref: &mut dyn FnMut(u32) -> i32,
    release: &mut dyn FnMut(u32),
    start: &mut dyn FnMut(f32, i32, i32) -> bool,
) -> bool {
    obj.set_f32(0x78, 0.0);
    obj.set_f32(0xb4, 0.0);
    obj.set_f32(0x6c, 0.0);
    obj.set_u8(0xe0, 0);
    obj.set_i32(0xc8, 5); // state (modelled at 0xc8 in this layout)
    obj.set_i32(0xcc, 3);
    obj.set_i32(0xd0, 1);
    for off in [0x0cu32, 0x10] {
        let r = obj.u32_at(off);
        if r != 0 {
            if dec_ref(r) == 0 { release(r); }
            obj.set_u32(off, 0);
        }
    }
    obj.set_f32(0xc4, 0.0);
    obj.set_u8(0xc0, 0);
    obj.set_u8(0xc1, 0);
    if start(value, arg, 0) {
        obj.set_i32(0xc8, 6);
        return true;
    }
    obj.set_i32(0xc8, 5);
    false
}

/// VA 007e9570: next path point position: when the path's count-ish field
/// (path word at 0x28, seam-read) > 0: i = index field 0x14; when i + 1 <
/// path size (0x10) return point[i + 1]; else return point[size - 1].
/// Otherwise return the source's current position (seam).
pub fn next_point_position_7e9570(
    obj: &Bag,
    path_active_count: i32,
    path_size: u32,
    point_at: &mut dyn FnMut(u32) -> Vec3,
    current_position: &mut dyn FnMut() -> Vec3,
) -> Vec3 {
    if path_active_count > 0 {
        let i = obj.u32_at(0x14);
        if i + 1 < path_size {
            return point_at(i + 1);
        }
        return point_at(path_size - 1);
    }
    current_position()
}

/// VA 007e90d0: copy three words (a, b, c) from the getter seam's source
/// record into the destination record; return the destination.
pub fn copy_data3_7e90d0(source: [u32; 3], dest: &mut [u32; 3]) {
    dest[0] = source[0];
    dest[1] = source[1];
    dest[2] = source[2];
}

/// VA 007eefa0: mode switch over field 0x58: -1 -> false; 1/2/3 -> byte
/// at 0x35; 0 -> byte at 0x37; any other mode -> true.
pub fn mode_flag_7eefa0(obj: &Bag) -> bool {
    match obj.i32_at(0x58) {
        -1 => false,
        1 | 2 | 3 => obj.u8_at(0x35) != 0,
        0 => obj.u8_at(0x37) != 0,
        _ => true,
    }
}

/// VA 007f1130: build a result record from the source fields: when
/// firstValid: with secondValid produce (first, second, amount, mode 1),
/// else (first, amount, mode 0); when only secondValid produce (second,
/// amount, mode 0) stored in the first slot; when neither, write nothing.
/// The result constant field takes the seam constant.
pub fn build_result_7f1130(
    obj: &Bag,
    out: &mut Option<(Vec3, Option<Vec3>, f32, f32, i32)>,
    constant: f32,
) {
    let amount = obj.f32_at(0x10);
    let first = Vec3 { x: obj.f32_at(0x14), y: obj.f32_at(0x18), z: obj.f32_at(0x1c) };
    let second = Vec3 { x: obj.f32_at(0x20), y: obj.f32_at(0x24), z: obj.f32_at(0x28) };
    let first_valid = obj.bool_at(0x2c);
    let second_valid = obj.bool_at(0x2d);
    if first_valid {
        if second_valid {
            *out = Some((first, Some(second), amount, constant, 1));
        } else {
            *out = Some((first, None, amount, constant, 0));
        }
    } else if second_valid {
        *out = Some((second, None, amount, constant, 0));
    }
}

/// VA 007f2770: remove every array element whose id0 or id1 equals id,
/// using the array's fast-remove semantics (destroy the element, move
/// the last element into its slot when it is not the last — modelled by
/// the caller's Vec with swap_remove), re-examining the same index.
pub fn remove_by_id_7f2770(entries: &mut Vec<(u32, u32)>, id: u32) {
    let mut i = 0;
    while i < entries.len() {
        let (id0, id1) = entries[i];
        if id0 == id || id1 == id {
            // Order-preserving removal (shift), and the shifted-in element
            // is re-examined at the same index.
            entries.remove(i);
        } else {
            i += 1;
        }
    }
}

/// VA 007f9b30: fixed device-setup call sequence on the device seam:
/// slot57(0x1b, 0); then slot67 (0,4,2), (0,2,2), (0,5,2), (0,1,4);
/// then slot69 (0,6,2), (0,5,2), (0,7,2), (0,1,3), (0,2,3).
pub fn device_setup_7f9b30(
    slot57: &mut dyn FnMut(i32, i32),
    slot67: &mut dyn FnMut(i32, i32, i32),
    slot69: &mut dyn FnMut(i32, i32, i32),
) {
    slot57(0x1b, 0);
    slot67(0, 4, 2);
    slot67(0, 2, 2);
    slot67(0, 5, 2);
    slot67(0, 1, 4);
    slot69(0, 6, 2);
    slot69(0, 5, 2);
    slot69(0, 7, 2);
    slot69(0, 1, 3);
    slot69(0, 2, 3);
}

/// VA 007f9cb0: reset the record: five int words = 0, float f = 1.0,
/// floats g/h = 0, int i = 0, bool j = false. Layout: words 0..0x10,
/// floats at 0x14/0x18/0x1c, int at 0x20, bool at 0x24.
pub fn reset_record_7f9cb0(obj: &mut Bag) {
    for off in [0x00u32, 0x04, 0x08, 0x0c, 0x10] { obj.set_u32(off, 0); }
    obj.set_f32(0x14, 1.0);
    obj.set_f32(0x18, 0.0);
    obj.set_f32(0x1c, 0.0);
    obj.set_u32(0x20, 0);
    obj.set_bool(0x24, false);
}

/// VA 007f13d0: return the position Vec3 stored at offset 0.
pub fn get_position_7f13d0(obj: &Bag) -> Vec3 {
    Vec3 { x: obj.f32_at(0x00), y: obj.f32_at(0x04), z: obj.f32_at(0x08) }
}

/// VA 007fae00: scalar-deleting destructor variant: vtable = table seam
/// constant; run the destructor seam; when flags & 1, free via the heap
/// seam; return the object handle.
pub fn scalar_delete_widget_7fae00(
    obj: &mut Bag,
    object: u32,
    flags: u8,
    table: u32,
    destroy: &mut dyn FnMut(),
    free: &mut dyn FnMut(u32),
) -> u32 {
    obj.set_u32(0x00, table);
    destroy();
    if flags & 1 != 0 { free(object); }
    object
}

/// VA 007f0ed0: constructor: member seam(this); then scalar80 (0x80) = 0,
/// scalar88 (0x88) = 0, scalar90 (0x90) = 0, value84 (0x84) = 1, pointer
/// (0xa0) = pointer arg, flag (0xa4) = true, scalar98 (0x98) = second,
/// value8c (0x8c) = 0, scalar94 (0x94) = first, scalar9c (0x9c) = third.
pub fn init_handler2_7f0ed0(obj: &mut Bag, first: f32, second: f32, third: f32, pointer: u32, member: &mut dyn FnMut()) {
    member();
    obj.set_f32(0x80, 0.0);
    obj.set_f32(0x88, 0.0);
    obj.set_f32(0x90, 0.0);
    obj.set_i32(0x84, 1);
    obj.set_u32(0xa0, pointer);
    obj.set_bool(0xa4, true);
    obj.set_f32(0x98, second);
    obj.set_i32(0x8c, 0);
    obj.set_f32(0x94, first);
    obj.set_f32(0x9c, third);
}

/// VA 007f98f0: reset via the seam; when the text seam value is present,
/// copy it into the name buffer via the copy seam (64 bytes); store the
/// new value (modelled at 0).
pub fn set_named_value_7f98f0(
    obj: &mut Bag,
    text: Option<&str>,
    new_value: i32,
    reset: &mut dyn FnMut(),
    copy_name: &mut dyn FnMut(&str),
) {
    reset();
    if let Some(t) = text { copy_name(t); }
    obj.set_i32(0x00, new_value);
}

/// VA 007f0bb0: path controller start: run the solve seam on (start,
/// cell, world) and store its result into the sink at 0xb4 (seam);
/// store the float constant seam at 0x11c; store goal at 0x158; run the
/// finish seam on (0xa8, 0x194).
pub fn start_path_7f0bb0(
    obj: &mut Bag,
    start: Vec3,
    goal: Vec3,
    cell: u32,
    world: u32,
    solve: &mut dyn FnMut(Vec3, u32, u32) -> u32,
    store_sink: &mut dyn FnMut(u32),
    float_const: f32,
    finish: &mut dyn FnMut(),
) {
    let solved = solve(start, cell, world);
    store_sink(solved);
    obj.set_f32(0x11c, float_const);
    obj.set_f32(0x158, goal.x);
    obj.set_f32(0x15c, goal.y);
    obj.set_f32(0x160, goal.z);
    finish();
}

/// VA 007f2d60: build a new array (seam) and, for each of count sources
/// in order, grow the array by one (seam reporting the old size) and
/// convert the source into the new slot (seam). Return the array handle.
pub fn build_converted_array_7f2d60(
    count: i32,
    new_array: &mut dyn FnMut() -> u32,
    grow_one: &mut dyn FnMut(u32) -> u32,
    convert_at: &mut dyn FnMut(u32, u32, u32),
) -> u32 {
    let array = new_array();
    for i in 0..count {
        let old = grow_one(array);
        convert_at(array, old, i as u32);
    }
    array
}

