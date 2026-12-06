// Havok-side remaining DX3 rows (30 drafted). Offsets are the canon
// struct byte offsets; objects other than `this` are caller-bound Obj
// blocks (MAPPING.md). 0x0094d910 was held by the predecessor lane
// without a recorded reason; WV-D2 identified its dispatch (see
// misc_94d910) and drafted it in the same wave.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT, SEAM_UNRESOLVED};

/// Heap allocation / free entries on the global heap object.
pub const HEAP_ALLOC: u32 = 0x0086_b930;
pub const HEAP_FREE: u32 = 0x0086_ba60;
/// Sized heap free entry.
pub const HEAP_FREE_SIZED: u32 = 0x008f_6d90;

/// 0x00942950 - ray cast through the collector: body = coll + the
/// signed owner-offset byte at coll +0x05 (caller binds `body`); when
/// the body has a shape (+0x00) and the filter enables the entry
/// (virtual at byte offset 0x04 on the filter), fill the collector
/// input at +0x20 from the body transform, using entry 0's `from` and
/// the indexed entry's `to` / filter info (+0x24) exactly as the canon
/// body writes, then dispatch the shape's cast at byte offset 0x10.
/// Returns the output hit fraction at out +0x04.
#[allow(clippy::too_many_arguments)]
pub fn misc_942950(
    seam: Seam,
    obj: &mut Obj,
    body: &Obj,
    xf: &Obj,
    entries: &Obj,
    filter: &mut Obj,
    shape: &mut Obj,
    out: &Obj,
    coll_id: i64,
    idx: i64,
) -> f32 {
    let shape_id = body.word(0x00);
    if shape_id != 0 {
        let stride = 0x30i64;
        let e_off = (idx * stride) as usize;
        let enabled = vdispatch(seam, filter, 0x04, &[coll_id, idx]);
        if enabled != 0 {
            // transform: rotation columns at xf +0x00..+0x30, origin +0x30
            let from0 = [
                entries.f32_at(0x00),
                entries.f32_at(0x04),
                entries.f32_at(0x08),
            ];
            let to_e = [
                entries.f32_at(e_off + 0x10),
                entries.f32_at(e_off + 0x14),
                entries.f32_at(e_off + 0x18),
            ];
            let rot = |r: usize, c: usize| xf.f32_at((c * 0x10) + r * 4);
            let t = [
                xf.f32_at(0x30),
                xf.f32_at(0x34),
                xf.f32_at(0x38),
            ];
            let mut write_inverse = |dst: usize, b: [f32; 3]| {
                let d = [b[0] - t[0], b[1] - t[1], b[2] - t[2]];
                obj.set_f32(dst, rot(0, 0) * d[0] + rot(1, 0) * d[1] + rot(2, 0) * d[2]);
                obj.set_f32(dst + 4, rot(0, 1) * d[0] + rot(1, 1) * d[1] + rot(2, 1) * d[2]);
                obj.set_f32(dst + 8, rot(0, 2) * d[0] + rot(1, 2) * d[1] + rot(2, 2) * d[2]);
                obj.set_f32(dst + 12, 0.0);
            };
            write_inverse(0x20, from0);
            write_inverse(0x30, to_e);
            let filter_info = entries.word(e_off + 0x24);
            obj.set_word(0x40, filter_info);
            vdispatch(seam, shape, 0x10, &[coll_id, idx]);
        }
    }
    out.f32_at(0x04)
}

/// 0x00943e20 - destructor body: when the owned flag at +0x10 is clear
/// and the inner object at +0x08 exists, run its scalar deleting
/// destructor 0x00943db0 with flags 1.
pub fn misc_943e20(seam: Seam, obj: &mut Obj, inner: &mut Obj) {
    if obj.word(0x10) == 0 && obj.word(0x08) != 0 {
        seam_call(seam, 0x0094_3db0, inner, &[1]);
    }
}

/// 0x009455c0 - base call 0x00845ca0; read the global value through
/// 0x00847b50 (global premise `table_id`); grow the info array when the
/// index (u16 at info +0x0a) reaches the capacity (u16 at +0x08) via
/// 0x00555790 with growth base u16 at +0x0e; store via 0x005b3880;
/// then dispatch byte offset 0x60 on every non-null item of this
/// object's array at +0x10 (count at +0x1c).
pub fn misc_9455c0(
    seam: Seam,
    obj: &mut Obj,
    info: &mut Obj,
    items: &mut [Obj],
    info_id: i64,
    table_id: i64,
) {
    seam_call(seam, 0x0084_5ca0, obj, &[info_id]);
    let value = seam_call(seam, 0x0084_7b50, obj, &[table_id]);
    let index = info.u16_at(0x0a) as i64;
    if index >= info.u16_at(0x08) as i64 {
        let grown = info.u16_at(0x0e) as i64 + index;
        seam_call(seam, 0x0055_5790, info, &[grown]);
    }
    seam_call(seam, 0x005b_3880, info, &[index, value]);
    let count = obj.word(0x1c) as usize;
    for i in 0..count {
        if obj.word(0x10 + i * 4) != 0 {
            if let Some(item) = items.get_mut(i) {
                vdispatch(seam, item, 0x60, &[info_id]);
            }
        }
    }
}

/// 0x00947240 - base call 0x008fba80 on the array; global value via
/// 0x00847b50; grow/store on the array exactly as 0x009455c0; then
/// build the zeroed descriptor in `desc` (floats at +0x30/+0x34 are
/// the two global constants, caller premises) and run 0x00946c30.
pub fn misc_947240(
    seam: Seam,
    obj: &mut Obj,
    array: &mut Obj,
    desc: &mut Obj,
    array_id: i64,
    table_id: i64,
    const_a: f32,
    const_b: f32,
) {
    seam_call(seam, 0x008f_ba80, obj, &[array_id]);
    let value = seam_call(seam, 0x0084_7b50, obj, &[table_id]);
    let count = array.u16_at(0x0a) as i64;
    if count >= array.u16_at(0x08) as i64 {
        let grown = array.u16_at(0x0e) as i64 + count;
        seam_call(seam, 0x0055_5790, array, &[grown]);
    }
    seam_call(seam, 0x005b_3880, array, &[count, value]);
    for off in [0x00usize, 0x04, 0x08] {
        desc.set_word(off, 0);
    }
    for i in 0..8 {
        desc.set_f32(0x10 + i * 4, 0.0);
    }
    desc.set_f32(0x30, const_a);
    desc.set_f32(0x34, const_b);
    seam_call(seam, 0x0094_6c30, obj, &[0]);
}

/// 0x00944b90 - stream load: base call 0x0078c030; read the first count
/// through the reader function pointer at reader +0x0c (reader at
/// stream block +0x250; the read seam writes the count into this +0x08
/// and returns the byte count, which advances the reader position at
/// reader +0x04); run 0x0082b000 per element; read the second count
/// into this +0x10 the same way; run 0x00944b30 per element object.
pub fn misc_944b90(
    seam: Seam,
    obj: &mut Obj,
    stream_block: &mut Obj,
    reader: &mut Obj,
    stream_id: i64,
) {
    seam_call(seam, 0x0078_c030, obj, &[stream_id]);
    let read_fn = reader.word(0x0c) as u32;
    let n = seam_call(seam, read_fn, reader, &[4, 4, 1]);
    let pos = reader.word(0x04) as i64 + n;
    reader.set_word(0x04, pos as u32);
    let count8 = obj.word(0x08);
    for i in 0..count8 {
        seam_call(seam, 0x0082_b000, stream_block, &[i as i64]);
    }
    let read_fn = reader.word(0x0c) as u32;
    let n = seam_call(seam, read_fn, reader, &[4, 4, 1]);
    let pos = reader.word(0x04) as i64 + n;
    reader.set_word(0x04, pos as u32);
    let count10 = obj.word(0x10);
    for i in 0..count10 {
        let el = obj.word(0x14 + (i as usize) * 4) as i64;
        seam_call(seam, 0x0094_4b30, obj, &[el, stream_id]);
    }
}

/// 0x0094ba20 - create the object when null (alloc + construct seams),
/// then the free call 0x009dd9b0 with (object, arg).
pub fn misc_94ba20(seam: Seam, obj: &mut Obj, target: i64, arg: i64, class_size: i64) -> i64 {
    let mut target = target;
    if target == 0 {
        target = seam_call(seam, HEAP_ALLOC, obj, &[class_size]);
        seam_call(seam, SEAM_CONSTRUCT, obj, &[target]);
    }
    seam_call(seam, 0x009d_d9b0, obj, &[target, arg]);
    target
}

/// 0x0094c7d0 - create the value when null, then continuation
/// 0x008fc3f0 with (value, flags).
pub fn misc_94c7d0(seam: Seam, obj: &mut Obj, value: i64, flags: i64, class_size: i64) -> i64 {
    let mut value = value;
    if value == 0 {
        value = seam_call(seam, HEAP_ALLOC, obj, &[class_size]);
        seam_call(seam, SEAM_CONSTRUCT, obj, &[value]);
    }
    seam_call(seam, 0x008f_c3f0, obj, &[value, flags]);
    value
}

/// 0x0094d4a0 - return the virtual at byte offset 0x14 of the target
/// pointer at this +0x34.
pub fn misc_94d4a0(seam: Seam, obj: &mut Obj, target: &mut Obj) -> i64 {
    let _ = obj.word(0x34);
    vdispatch(seam, target, 0x14, &[])
}

/// 0x0094da10 - compare through 0x009522b0; when it holds, build both
/// rotations through 0x0094d4e0 (stack locals: id 0 premise).
pub fn misc_94da10(seam: Seam, obj: &mut Obj, other: &mut Obj, other_id: i64) -> bool {
    let result = seam_call(seam, 0x0095_22b0, obj, &[other_id]);
    if result != 0 {
        seam_call(seam, 0x0094_d4e0, obj, &[0]);
        seam_call(seam, 0x0094_d4e0, other, &[0]);
    }
    result != 0
}

/// 0x0094efa0 - target pointer at this +0x08 (null this yields 0);
/// when the argument is not -1, look the entry up through 0x009e34d0
/// and return its flags word at +0x04 masked with 0x1f.
pub fn misc_94efa0(
    seam: Seam,
    obj: &mut Obj,
    target: &mut Obj,
    entry: &Obj,
    this_present: bool,
    argument: i64,
) -> i64 {
    let mut result = 0i64;
    let target_id = if this_present { obj.word(0x08) as i64 } else { 0 };
    let _ = target_id;
    if argument != -1 {
        seam_call(seam, 0x009e_34d0, target, &[argument]);
        result = (entry.word(0x04) & 0x1f) as i64;
    }
    result
}

/// 0x0094efd0 - when the index is not -1, test the entry flags (word
/// at +0x04, via 0x009e34d0 on the table from the named GetTable seam)
/// against the mask.
pub fn misc_94efd0(seam: Seam, obj: &mut Obj, table: &mut Obj, entry: &Obj, index: i64, mask: u32) -> bool {
    let mut res = false;
    seam_call(seam, SEAM_UNRESOLVED, obj, &[0]);
    if index != -1 {
        seam_call(seam, 0x009e_34d0, table, &[index]);
        res = entry.word(0x04) & mask != 0;
    }
    res
}

/// 0x0094f940 - read the count (4 bytes) through the reader's stream
/// (named read seam; the seam writes the count into this +0x00),
/// allocate the item array (count at +0x00, items at +0x04 premise),
/// then load each item (named seam) in order.
pub fn misc_94f940(seam: Seam, obj: &mut Obj, stream: &mut Obj, item_size: i64) {
    seam_call(seam, SEAM_UNRESOLVED, stream, &[4]);
    let count = obj.word(0x00);
    let items = seam_call(seam, HEAP_ALLOC, obj, &[item_size * count as i64]);
    obj.set_word(0x04, items as u32);
    for i in 0..count {
        seam_call(seam, SEAM_UNRESOLVED, obj, &[i as i64]);
    }
}

/// 0x00950070 - when releasing and the member at +0x0c exists: run its
/// cleanup 0x00911510, free the block start (member minus its pad byte,
/// caller premise `pad`), clear the member.
pub fn misc_950070(seam: Seam, obj: &mut Obj, member: &mut Obj, release: bool, pad: i64) {
    if release {
        let p = obj.word(0x0c) as i64;
        if p != 0 {
            seam_call(seam, 0x0091_1510, member, &[]);
            seam_call(seam, HEAP_FREE, obj, &[p - pad]);
        }
        obj.set_word(0x0c, 0);
    }
}

/// 0x00951300 - when clearing and the item at +0x0c exists: run
/// 0x00950d10 on it, free it through the heap, clear the field.
pub fn misc_951300(seam: Seam, obj: &mut Obj, item: &mut Obj, clear: bool) {
    if clear {
        let p = obj.word(0x0c) as i64;
        if p != 0 {
            seam_call(seam, 0x0095_0d10, item, &[]);
            seam_call(seam, HEAP_FREE, obj, &[p]);
        }
        obj.set_word(0x0c, 0);
    }
}

/// 0x00952210 - when the value is non-zero, free the object at +0x0c
/// through the heap and clear the field.
pub fn misc_952210(seam: Seam, obj: &mut Obj, value: u8) {
    if value != 0 {
        let p = obj.word(0x0c) as i64;
        seam_call(seam, HEAP_FREE, obj, &[p]);
        obj.set_word(0x0c, 0);
    }
}

/// Shared shape of 0x00952320 / 0x00952340 / 0x00952360: when this
/// exists and the target at +0x08 exists, dispatch the tail virtual.
fn tail_dispatch(
    seam: Seam,
    obj: &mut Obj,
    target: &mut Obj,
    this_present: bool,
    byte_offset: usize,
    args: &[i64],
) {
    if this_present {
        let p = obj.word(0x08);
        if p != 0 {
            vdispatch(seam, target, byte_offset, args);
        }
    }
}

/// 0x00952320 - tail virtual at byte offset 0x30 with (a, b).
pub fn misc_952320(seam: Seam, obj: &mut Obj, target: &mut Obj, this_present: bool, a: i64, b: i64) {
    tail_dispatch(seam, obj, target, this_present, 0x30, &[a, b]);
}

/// 0x00952340 - tail virtual at byte offset 0x34 with (a, b, c).
pub fn misc_952340(seam: Seam, obj: &mut Obj, target: &mut Obj, this_present: bool, a: i64, b: i64, c: i64) {
    tail_dispatch(seam, obj, target, this_present, 0x34, &[a, b, c]);
}

/// 0x00952360 - tail virtual at byte offset 0x2c with (a).
pub fn misc_952360(seam: Seam, obj: &mut Obj, target: &mut Obj, this_present: bool, a: i64) {
    tail_dispatch(seam, obj, target, this_present, 0x2c, &[a]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn misc_943e20_only_when_unowned_and_inner_present() {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 {
            log.borrow_mut().push((c, a.to_vec()));
            0
        };
        let mut o = Obj::new(None);
        let mut inner = Obj::new(None);
        misc_943e20(&mut seam, &mut o, &mut inner);
        assert!(log.borrow().is_empty(), "inner null: no call");
        o.set_word(0x08, 5);
        misc_943e20(&mut seam, &mut o, &mut inner);
        assert_eq!(log.borrow().len(), 1);
        o.set_word(0x10, 1);
        misc_943e20(&mut seam, &mut o, &mut inner);
        assert_eq!(log.borrow().len(), 1, "owned: no call");
    }

    #[test]
    fn misc_952210_clears_only_on_nonzero_value() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut o = Obj::new(None);
        o.set_word(0x0c, 0x1234);
        misc_952210(&mut seam, &mut o, 0);
        assert_eq!(o.word(0x0c), 0x1234);
        misc_952210(&mut seam, &mut o, 1);
        assert_eq!(o.word(0x0c), 0);
    }

    #[test]
    fn misc_9455c0_grows_at_capacity_boundary() {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 {
            log.borrow_mut().push((c, a.to_vec()));
            if c == 0x0084_7b50 {
                77
            } else {
                0
            }
        };
        let mut o = Obj::new(None);
        let mut info = Obj::new(None);
        info.set_u16(0x08, 3);
        info.set_u16(0x0a, 3);
        info.set_u16(0x0e, 5);
        let mut items: Vec<Obj> = Vec::new();
        misc_9455c0(&mut seam, &mut o, &mut info, &mut items, 1, 2);
        let grow = log.borrow().iter().find(|e| e.0 == 0x0055_5790).cloned();
        assert_eq!(grow, Some((0x0055_5790, vec![8])));
        let store = log.borrow().iter().find(|e| e.0 == 0x005b_3880).cloned();
        assert_eq!(store, Some((0x005b_3880, vec![3, 77])));
    }
}
