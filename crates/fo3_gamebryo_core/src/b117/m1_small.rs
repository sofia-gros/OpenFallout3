//! Small canon bodies from the 007e block, batch 1.
//! Unmodelled callees and unidentified global constants are named seams
//! (closure parameters); field offsets follow the canon struct layouts.
use crate::b117::model::{Bag, Vec3};

/// VA 007e0080: build a mover request via the build seam, then submit it
/// via the submit seam; the submit result is returned.
pub fn submit_mover_request_7e0080(
    actor: u32,
    a: i32,
    b: i32,
    c: i32,
    d: f32,
    e: i32,
    build: &mut dyn FnMut(u32, &mut Bag, i32, i32, i32, f32, i32),
    submit: &mut dyn FnMut(&Bag) -> bool,
) -> bool {
    let mut request = Bag::new();
    build(actor, &mut request, a, b, c, d, e);
    submit(&request)
}

/// VA 007e0180: like 7e0080, but the request gets `extra` stored and its
/// enabled flag set after the build, before submit. Argument order in the
/// build call is (a, b, c, d, e) where d is the fifth parameter.
pub fn submit_mover_request_extra_7e0180(
    actor: u32,
    a: i32,
    b: i32,
    c: i32,
    extra: f32,
    d: f32,
    e: i32,
    build: &mut dyn FnMut(u32, &mut Bag, i32, i32, i32, f32, i32),
    submit: &mut dyn FnMut(&Bag) -> bool,
) -> bool {
    let mut request = Bag::new();
    build(actor, &mut request, a, b, c, d, e);
    request.set_f32(0x8c, extra); // request.extra slot (named field in trace)
    request.set_bool(0x99, true); // request.enabled
    submit(&request)
}

/// VA 007e0140: read target field 0x3c, recompute via the target seam,
/// atomically replace via the replace seam, and resubmit the replaced
/// value through the 7e0080 path (modelled here as the submit seam).
pub fn recompute_and_resubmit_7e0140(
    target: &Bag,
    time: f32,
    flags: i32,
    recompute: &mut dyn FnMut(f32, i32) -> i32,
    replace: &mut dyn FnMut(i32, i32) -> i32,
    resubmit: &mut dyn FnMut(i32),
) {
    let old_value = target.i32_at(0x3c);
    let new_value = recompute(time, flags);
    let replaced = replace(old_value, new_value);
    resubmit(replaced);
}

/// VA 007e0260: x = actor field 0x3c; y = actor recompute seam applied to
/// (actor field 0x28, f, arg); return the sibling seam called with the
/// run seam's result of (x, y).
pub fn mover_step_7e0260(
    actor: &Bag,
    f: f32,
    arg: i32,
    recompute: &mut dyn FnMut(i32, f32, i32) -> i32,
    run: &mut dyn FnMut(i32, i32) -> i32,
    sibling: &mut dyn FnMut(i32) -> i32,
) -> i32 {
    let x = actor.i32_at(0x3c);
    let y = recompute(actor.i32_at(0x28), f, arg);
    sibling(run(x, y))
}

/// VA 007e11c0: return field at 0xd0 == 2.
pub fn is_value_two_7e11c0(obj: &Bag) -> bool { obj.i32_at(0xd0) == 2 }

/// VA 007e1260: copy the Vec3 at 0x34 to `out`; return 1.
pub fn copy_position_7e1260(obj: &Bag, out: &mut Vec3) -> u8 {
    out.x = obj.f32_at(0x34);
    out.y = obj.f32_at(0x38);
    out.z = obj.f32_at(0x3c);
    1
}

/// VA 007e16d0: flags = source flags & 0xff00; first and second take the
/// global zero-vector seam value; amount = 0.
pub fn reset_mover_fields_7e16d0(obj: &mut Bag, source_flags: u32, zero_vec: Vec3) {
    obj.set_u32(0x00, source_flags & 0xff00); // flags slot
    obj.set_f32(0x04, zero_vec.x);
    obj.set_f32(0x08, zero_vec.y);
    obj.set_f32(0x0c, zero_vec.z);
    obj.set_f32(0x10, 0.0); // amount
    obj.set_f32(0x14, zero_vec.x);
    obj.set_f32(0x18, zero_vec.y);
    obj.set_f32(0x1c, zero_vec.z);
}

/// VA 007e23d0: if field 0x0c == 0 return 0.0 else return float at 0xb4.
pub fn gated_float_7e23d0(obj: &Bag) -> f32 {
    if obj.i32_at(0x0c) == 0 { return 0.0; }
    obj.f32_at(0xb4)
}

/// VA 007e8dd0: side = v (Vec3 stored at the side slot, modelled at 0).
pub fn set_side_7e8dd0(obj: &mut Bag, v: Vec3) {
    obj.set_f32(0x00, v.x);
    obj.set_f32(0x04, v.y);
    obj.set_f32(0x08, v.z);
}

/// VA 007e8f30: field at 0x94 &= !mask.
pub fn clear_bits_7e8f30(obj: &mut Bag, mask: u32) {
    let v = obj.u32_at(0x94);
    obj.set_u32(0x94, v & !mask);
}

/// VA 007e9080: forward f to the virtual slot-3 seam.
pub fn forward_float_7e9080(f: f32, slot3: &mut dyn FnMut(f32)) { slot3(f); }

/// VA 007e90a0: duration = end - start, clamped to 0 when not positive.
pub fn duration_7e90a0(obj: &Bag) -> f32 {
    let mut duration = obj.f32_at(0x1c) - obj.f32_at(0x18);
    if !(duration > 0.0) { duration = 0.0; }
    duration
}

/// VA 007e9180: constructor; base initialisation is the seam, then the
/// two float fields at 0x18 and 0x1c are zeroed.
pub fn init_handler_7e9180(obj: &mut Bag, base: &mut dyn FnMut(&mut Bag)) {
    base(obj);
    obj.set_f32(0x18, 0.0);
    obj.set_f32(0x1c, 0.0);
}

/// VA 007e9260: ticks = value as u32; elapsed = 0; started = clock seam;
/// if value == 0.0 return update seam(option) else return 0.
pub fn start_timer_7e9260(
    obj: &mut Bag,
    value: f32,
    option: f32,
    clock_now: &mut dyn FnMut() -> f32,
    update: &mut dyn FnMut(f32) -> i32,
) -> i32 {
    obj.set_u32(0x14, value as u32); // ticks
    obj.set_f32(0x18, 0.0); // elapsed
    let now = clock_now();
    obj.set_f32(0x1c, now); // started
    if value == 0.0 { return update(option); }
    0
}

/// VA 007e9600: if records exist and index < count, copy record words
/// (record fields +8, +0xc, +0x10) into output words 0, 4, 8; return true.
pub fn fetch_record_7e9600(records: Option<&[[u32; 3]]>, index: u32, out: &mut Bag) -> bool {
    if let Some(recs) = records {
        if (index as usize) < recs.len() {
            let rec = &recs[index as usize];
            out.set_u32(0, rec[0]);
            out.set_u32(4, rec[1]);
            out.set_u32(8, rec[2]);
            return true;
        }
    }
    false
}

/// VA 007e9f20: walk the node list; return 1 when an item equals x.
/// Nodes are (item, next index or -1); the head is index 0.
pub fn list_contains_7e9f20(nodes: &[(i32, i32)], x: i32) -> u8 {
    let mut cur: i32 = if nodes.is_empty() { -1 } else { 0 };
    while cur >= 0 {
        let (item, next) = nodes[cur as usize];
        if item == x { break; }
        cur = next;
    }
    (cur >= 0) as u8
}

/// One argument handed to a print seam: either a float or an unsigned
/// integer, matching the argument type in the canon structure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PrintArg {
    F32(f32),
    U32(u32),
}

/// VA 007e9640: print the referenced position; then, when a related
/// object exists, print (value, related value), else print the bare form.
/// Format strings are unidentified globals: the print seam receives a
/// format id (0 = position, 1 = pair, 2 = bare).
pub fn print_position_7e9640(
    obj: &Bag,
    writer: u32,
    a: i32,
    b: i32,
    position_of: &mut dyn FnMut(u32) -> Vec3,
    print: &mut dyn FnMut(u32, i32, i32, u32, &[PrintArg]),
) {
    let pos = position_of(obj.u32_at(0x04)); // ref
    print(writer, a, b, 0, &[PrintArg::F32(pos.x), PrintArg::F32(pos.y), PrintArg::F32(pos.z)]);
    let related = obj.u32_at(0x0c);
    if related != 0 {
        // value and the related value are unsigned integers in the canon
        // structure: pass them to the print seam as integers, not floats.
        print(writer, a, b, 1, &[PrintArg::U32(obj.u32_at(0x14)), PrintArg::U32(obj.u32_at(0x18))]);
    } else {
        print(writer, a, b, 2, &[]);
    }
}

/// VA 007ea900: destructor; the list cleanup is the seam.
pub fn destroy_list_owner_7ea900(cleanup_list: &mut dyn FnMut()) { cleanup_list(); }

/// VA 007eca90: destructor; the entries cleanup is the seam.
pub fn destroy_entries_owner_7eca90(cleanup_entries: &mut dyn FnMut()) { cleanup_entries(); }

/// VA 007e1060: empty destructor body.
pub fn destroy_empty_7e1060() {}

/// VA 007ea8e0: empty constructor body.
pub fn construct_empty_7ea8e0() {}

/// VA 007f0fa0: empty destructor body.
pub fn destroy_empty_7f0fa0() {}
