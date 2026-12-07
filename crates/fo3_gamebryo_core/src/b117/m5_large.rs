//! Medium canon bodies from the 007e block, batch 5.
use crate::b117::model::{Bag, Vec3};

/// VA 007e4620: reload check chain: info disabled -> false; weapon count
/// + 1 != clip size -> false; actor state 4 or 9 -> false; otherwise run
/// the schedule seam with (time, 0, 0) and return the result field seam.
pub fn reload_check_7e4620(
    info_enabled: bool,
    weapon_count: i32,
    clip_size: i32,
    actor_state: i32,
    info_time: f32,
    schedule: &mut dyn FnMut(f32, i32, i32),
    result: &mut dyn FnMut() -> bool,
) -> bool {
    if !info_enabled { return false; }
    if weapon_count + 1 != clip_size { return false; }
    if actor_state == 4 || actor_state == 9 { return false; }
    schedule(info_time, 0, 0);
    result()
}

/// VA 007e9f50: count list nodes with non-null items; the empty-list
/// sentinel (head has no next and no item) yields 0 naturally.
pub fn count_list_items_7e9f50(nodes: &[(u32, i32)]) -> i32 {
    // nodes: (item, next index or -1); head is index 0
    if nodes.is_empty() { return 0; }
    let mut count = 0;
    let mut cur: i32 = 0;
    while cur >= 0 {
        let (item, next) = nodes[cur as usize];
        if item != 0 { count += 1; }
        cur = next;
    }
    count
}

/// VA 007f2820: clear the output (seam), set its capacity to count * 2
/// (seam), then add each non-null entry item in order (seam).
pub fn copy_entries_doubled_7f2820(
    items: &[u32],
    clear: &mut dyn FnMut(),
    set_capacity: &mut dyn FnMut(i32),
    add: &mut dyn FnMut(u32),
) {
    clear();
    set_capacity(items.len() as i32 * 2);
    for &item in items {
        if item != 0 { add(item); }
    }
}

/// VA 007ef130: when the global guard seam is null or its byte at 0x5a9
/// is 0: if the object at 0x3c is non-null, call the clear seam on it
/// with (byte at 0x40, 0). Then unconditionally: field 0x3c = 0, byte
/// 0x40 = 0x7f, byte 0x34 = 1, word at 4 = 1.
pub fn reset_watch_7ef130(
    obj: &mut Bag,
    guard: u32,
    guard_byte: &mut dyn FnMut(u32) -> u8,
    clear_other: &mut dyn FnMut(u32, u8, i32),
) {
    if guard == 0 || guard_byte(guard) == 0 {
        let other = obj.u32_at(0x3c);
        if other != 0 {
            let flag = obj.u8_at(0x40);
            clear_other(other, flag, 0);
        }
    }
    obj.set_u32(0x3c, 0);
    obj.set_u8(0x40, 0x7f);
    obj.set_u8(0x34, 1);
    obj.set_u32(0x04, 1);
}

/// VA 007f17c0: array resize: with existing data: when copyCount ==
/// capacity, reallocate in place (seam); else allocate a replacement,
/// copy (seam), free the old, swap. Without data: allocate and set
/// capacity = newSize. Fields: data 0x00, capacity 0x08 (model).
pub fn resize_array_7f17c0(
    obj: &mut Bag,
    new_size: u32,
    copy_count: u32,
    reallocate: &mut dyn FnMut(u32, u32) -> u32,
    allocate: &mut dyn FnMut(u32) -> u32,
    copy: &mut dyn FnMut(u32, u32, u32),
    free: &mut dyn FnMut(u32),
) {
    let data = obj.u32_at(0x00);
    if data != 0 {
        if copy_count == obj.u32_at(0x08) {
            let d = reallocate(data, new_size);
            obj.set_u32(0x00, d);
        } else {
            let replacement = allocate(new_size);
            copy(replacement, data, copy_count);
            free(data);
            obj.set_u32(0x00, replacement);
        }
    } else {
        let d = allocate(new_size);
        obj.set_u32(0x00, d);
        obj.set_u32(0x08, new_size);
    }
}

/// VA 007e1110: rotation matrix from an angle via the sine/cosine table
/// seams: index = (int)(table_scale_const / table_step_const * angle)
/// & 0x1ff; s = sin_table[index], c = cos_table[index]; the 3x3 rows are
/// (c, s, 0), (-s, c, 0), (0, 0, 1) stored at words 0x00..0x20.
pub fn rotation_matrix_7e1110(
    obj: &mut Bag,
    angle: f32,
    scale_const: f32,
    step_const: f32,
    sin_table: &dyn Fn(i32) -> f32,
    cos_table: &dyn Fn(i32) -> f32,
) {
    let index = ((scale_const / step_const * angle) as i32) & 0x1ff;
    let s = sin_table(index);
    let c = cos_table(index);
    obj.set_f32(0x00, c);
    obj.set_f32(0x04, s);
    obj.set_f32(0x08, 0.0);
    obj.set_f32(0x0c, -s);
    obj.set_f32(0x10, c);
    obj.set_f32(0x14, 0.0);
    obj.set_f32(0x18, 0.0);
    obj.set_f32(0x1c, 0.0);
    obj.set_f32(0x20, 1.0);
}

/// VA 007f3370: load: base seam; read seams fill fields 0x80/0x84/0x90;
/// when the version seam >= 0x6c the read seams also fill 0x94/0x98;
/// then read seams fill 0x88 and 0x8c in order. Nothing is written out:
/// the write seam parameter is retained in the signature but never used.
pub fn save_package_v_7f3370(
    obj: &mut Bag,
    version: u32,
    base: &mut dyn FnMut(),
    _write4: &mut dyn FnMut(u32),
    read4: &mut dyn FnMut() -> u32,
) {
    base();
    // All five fields are read into the object, not written out.
    for off in [0x80u32, 0x84, 0x90] { let v = read4(); obj.set_u32(off, v); }
    if version >= 0x6c {
        for off in [0x94u32, 0x98] { let v = read4(); obj.set_u32(off, v); }
    }
    let a = read4(); obj.set_u32(0x88, a);
    let b = read4(); obj.set_u32(0x8c, b);
}

/// VA 007fad30: pump pending messages via the seam until none remain;
/// then return false when the interrupted byte (modelled at 0) is set,
/// else true. allowInterruption is accepted but unused by the canon body.
pub fn pump_messages_7fad30(obj: &Bag, _allow_interruption: bool, pump_one: &mut dyn FnMut() -> bool) -> bool {
    while pump_one() {}
    let c = obj.u8_at(0x00);
    if c != 0 { return false; }
    true
}

/// VA 007e0320: state advance: when state (0x6c) != 6: when the handler
/// at 0x24 exists and its ready seam reports false, state = 6; the
/// pending byte (0x72) is set true regardless. When the done byte (0x70)
/// is set, pending is set. Then done = false; flags byte (0x6a) |= 2.
/// When pending: clear it, run the finish seam(1), copy flags & 0xff00
/// from 0x34 into 0x3c, copy the zero-vector seam into 0x10.., set the
/// active byte (0x77) true.
pub fn advance_state_7e0320(
    obj: &mut Bag,
    handler_ready: &mut dyn FnMut(u32) -> bool,
    finish: &mut dyn FnMut(i32),
    zero_vec: Vec3,
) {
    if obj.u32_at(0x6c) != 6 {
        let handler = obj.u32_at(0x24);
        if handler != 0 && !handler_ready(handler) {
            obj.set_u32(0x6c, 6);
        }
        obj.set_bool(0x72, true);
    }
    if obj.bool_at(0x70) { obj.set_bool(0x72, true); }
    obj.set_bool(0x70, false);
    let f = obj.u8_at(0x6a);
    obj.set_u8(0x6a, f | 2);
    if obj.bool_at(0x72) {
        obj.set_bool(0x72, false);
        finish(1);
        let masked = obj.u32_at(0x34) & 0xff00;
        obj.set_u32(0x3c, masked);
        obj.set_f32(0x10, zero_vec.x);
        obj.set_f32(0x14, zero_vec.y);
        obj.set_f32(0x18, zero_vec.z);
        obj.set_bool(0x77, true);
    }
}

/// VA 007e1290: rotate the mobile's looking angle toward the target:
/// current = get seam; max step = delta_t * rate seam constant; the
/// signed angle delta comes from the angle seam (abs value + direction
/// out); clamp the delta to the max step; store current + clamped * dir.
pub fn rotate_toward_7e1290(
    delta_t: f32,
    looking_angle: f32,
    rate: f32,
    get_current: &mut dyn FnMut() -> f32,
    angle_delta: &mut dyn FnMut(f32, f32) -> (f32, f32),
    set_current: &mut dyn FnMut(f32),
) {
    let mut current = get_current();
    let rotate_max = delta_t * rate;
    let (delta_abs, dir) = angle_delta(current, looking_angle);
    let mut clamped = delta_abs.abs();
    if clamped > rotate_max { clamped = rotate_max; }
    current = clamped * dir + current;
    set_current(current);
}

/// VA 007f15d0: destructor: when the data pointer (modelled word 0) is
/// non-null: when its notify slot (seam) exists, notify it; then
/// decrement its refcount via the seam and delete it when it reaches 0;
/// zero the pointer.
pub fn release_ref_7f15d0(
    obj: &mut Bag,
    notify_of: &mut dyn FnMut(u32) -> u32,
    notify: &mut dyn FnMut(u32, u32),
    dec_ref: &mut dyn FnMut(u32) -> i32,
    delete_this: &mut dyn FnMut(u32),
) {
    let p = obj.u32_at(0x00);
    if p != 0 {
        let n = notify_of(p);
        if n != 0 { notify(n, p); }
        if obj.u32_at(0x00) != 0 {
            let p2 = obj.u32_at(0x00);
            if dec_ref(p2) == 0 { delete_this(p2); }
            obj.set_u32(0x00, 0);
        }
    }
}

/// VA 007ebe30: load-time pointer resolution: base seam(buffer), then
/// five pointer fields (modelled at 0x00,0x04,0x08,0x0c,0x10) are each
/// replaced by resolve seam(value) when non-null else 0; finally, when
/// the conversation field (0x14) is non-null, its load seam runs.
pub fn resolve_dialogue_refs_7ebe30(
    obj: &mut Bag,
    base: &mut dyn FnMut(),
    resolve: &mut dyn FnMut(u32) -> u32,
    load_conversation: &mut dyn FnMut(u32),
) {
    base();
    for off in [0x00u32, 0x04, 0x08, 0x0c, 0x10] {
        let v = obj.u32_at(off);
        obj.set_u32(off, if v != 0 { resolve(v) } else { 0 });
    }
    let conv = obj.u32_at(0x14);
    if conv != 0 { load_conversation(conv); }
}

/// VA 007eed10: target selection switch on the location kind seam:
/// 0 -> location's found ref seam; 4/5 -> actor process's slot seam (only
/// when a process exists); 6 -> actor's linked ref seam; else 0. Then,
/// when the target is non-null and its extra seam yields a time pointer,
/// nextTime (0x1c) = 0 first, and when the time seam returns a value,
/// nextTime = now seam - (int)(time * scale seam constant).
pub fn select_target_7eed10(
    obj: &mut Bag,
    actor: u32,
    location: u32,
    kind: &mut dyn FnMut(u32) -> i32,
    found_at: &mut dyn FnMut(u32) -> u32,
    process_of: &mut dyn FnMut(u32) -> u32,
    process_target: &mut dyn FnMut(u32) -> u32,
    linked_of: &mut dyn FnMut(u32) -> u32,
    extra_time: &mut dyn FnMut(u32) -> Option<f32>,
    now: i32,
    scale: f64,
) {
    let target = match kind(location) {
        0 => found_at(location),
        4 | 5 => {
            let proc = process_of(actor);
            if proc != 0 { process_target(proc) } else { obj.u32_at(0x10) }
        }
        6 => linked_of(actor),
        _ => 0,
    };
    obj.set_u32(0x10, target);
    if target != 0 {
        if let Some(t) = extra_time(target) {
            obj.set_i32(0x1c, 0);
            obj.set_i32(0x1c, now - (t as f64 * scale) as u32 as i32);
        }
    }
}

/// VA 007ef780: clear all references to `r`: null the fields at 0x10 and
/// 0x44 when equal; flag reset when field 0x3c equals; remove every entry
/// whose key equals (fast-remove, re-examining the same index), flagging
/// reset; when reset: 0x08 = -1, 0x0c float = 0, 0x3c = 0, 0x44 = 0,
/// byte 0x40 = 0x7f, byte 0x34 = true, 0x30 = 0.
pub fn clear_reference_7ef780(obj: &mut Bag, entries: &mut Vec<u32>, r: u32) {
    if r == 0 { return; }
    let mut reset = false;
    if obj.u32_at(0x10) == r { obj.set_u32(0x10, 0); }
    if obj.u32_at(0x44) == r { obj.set_u32(0x44, 0); }
    if obj.u32_at(0x3c) == r { reset = true; }
    let mut n = entries.len();
    let mut i = 0;
    while i < n {
        if entries[i] == r {
            reset = true;
            entries.swap_remove(i);
            n -= 1;
        } else {
            i += 1;
        }
    }
    if reset {
        obj.set_i32(0x08, -1);
        obj.set_f32(0x0c, 0.0);
        obj.set_u32(0x3c, 0);
        obj.set_u32(0x44, 0);
        obj.set_u8(0x40, 0x7f);
        obj.set_bool(0x34, true);
        obj.set_u32(0x30, 0);
    }
}

/// VA 007e1fe0: pair matching: first = match seam(world1, id1), second =
/// match seam(world2, id2); when !first byte 0x0a = 0; when !second byte
/// 0x0a = 0; when first and !second byte 0x09 = 1; when !first and second
/// byte 0x08 = 1; always return true.
pub fn match_pair_7e1fe0(
    obj: &mut Bag,
    w1: u32,
    id1: u16,
    w2: u32,
    id2: u16,
    matches: &mut dyn FnMut(u32, u16) -> bool,
) -> bool {
    let first = matches(w1, id1);
    let second = matches(w2, id2);
    if !first { obj.set_u8(0x0a, 0); }
    if !second { obj.set_u8(0x0a, 0); }
    if first {
        if !second { obj.set_u8(0x09, 1); }
    } else if second {
        obj.set_u8(0x08, 1);
    }
    true
}

/// VA 007eeee0: sandbox activity window check. activity == -1 -> true.
/// end hour = start hour + duration, wrapping by 24h and advancing the
/// end day per wrap. Outside [start day, end day] -> false; on the start
/// day before the start hour -> false; on the end day at/after the end
/// hour -> false; else true.
pub fn sandbox_in_window_7eeee0(
    activity: i32,
    end_day_field: u32,
    start_hour: f32,
    duration_hours: f32,
    today: u32,
    hour_now: f32,
) -> bool {
    if activity == -1 { return true; }
    let mut end_day = end_day_field;
    let mut end_hour = start_hour + duration_hours;
    while end_hour >= 24.0 {
        end_hour -= 24.0;
        end_day += 1;
    }
    if today < end_day_field || today > end_day { return false; }
    if today == end_day_field && hour_now < start_hour { return false; }
    if today == end_day && hour_now >= end_hour { return false; }
    true
}

/// VA 007eae60: constructor: base seam; vtable = table seam constant;
/// then the long zero/one init sequence over the named fields, in canon
/// order (offsets are the field-name suffixes in hex).
pub fn init_dialogue_package_7eae60(obj: &mut Bag, base: &mut dyn FnMut(&mut Bag), table: u32) {
    base(obj);
    obj.set_u32(0x00, table);
    obj.set_u8(0x84, 0); // flag84
    obj.set_u32(0x88, 0);
    obj.set_i32(0x80, -1);
    obj.set_f32(0x90, 0.0);
    obj.set_u32(0xa8, 0);
    obj.set_u32(0xac, 0);
    obj.set_u32(0xa4, 0);
    obj.set_u32(0x8c, 0);
    obj.set_u32(0x94, 0);
    obj.set_u32(0xb0, 0);
    obj.set_u8(0x98, 0);
    obj.set_u8(0xbc, 1);
    obj.set_u8(0xbd, 0);
    obj.set_u8(0xbe, 0);
    obj.set_u8(0xbf, 0);
    obj.set_u8(0xc0, 0);
    obj.set_u8(0xc1, 0);
    obj.set_u32(0x9c, 0);
    obj.set_u32(0xb4, 0);
    obj.set_u32(0xc4, 0);
    obj.set_u8(0xa0, 0);
    obj.set_u32(0xb8, 0);
    obj.set_u8(0xc2, 0);
    obj.set_u32(0xc8, 0x32);
    obj.set_u8(0xcc, 1);
}

/// VA 007f94a0: reset: call the slot-8 seam on each of the six singleton
/// seam objects in order, then zero the 0x80-byte region starting at
/// offset 4 (modelled as words 4..0x84), then store zeros in the order:
/// byte 0x94, word 0x90, word 0x84, word 0x88.
pub fn reset_strings_owner_7f94a0(obj: &mut Bag, slot_call: &mut dyn FnMut(u32)) {
    for handle in [0x7f9750u32, 0x7f96e0, 0x7f91b0, 0x7f9640, 0x7f95a0, 0x7f9530] {
        slot_call(handle);
    }
    let mut off = 4u32;
    while off < 0x84 {
        obj.set_u32(off, 0);
        off += 4;
    }
    obj.set_u8(0x94, 0);
    obj.set_u32(0x90, 0);
    obj.set_u32(0x84, 0);
    obj.set_u32(0x88, 0);
}
