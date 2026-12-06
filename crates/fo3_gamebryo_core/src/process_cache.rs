// Group 5: lazy cache/task-store bodies and field resets.
// The shared store object lives at byte offset 0x418 of the owner.
// Creating it is the allocation seam 0x00723fa0 (result id stored at 0x418);
// notifying it is the seam 0x00723fc0 with the index.
// The per-index skip flag is bit 8 of the entry flags word, read as an
// unsigned byte: ((flags >> 8) & 1).

use crate::process_model::{seam_call, Obj, Seam};

fn entry_skip_flag(seam: Seam, obj: &mut Obj, index: i64) -> bool {
    let flags = seam_call(seam, 0x007305a0, obj, &[index]) as u32;
    ((flags >> 8) & 1) != 0
}

fn ensure_store(seam: Seam, obj: &mut Obj) {
    if obj.word(0x418) == 0 {
        let id = seam_call(seam, 0x00723fa0, obj, &[]);
        obj.set_word(0x418, id as u32);
    }
}

/// 0x00730440: forward (object, id, value) to the update seam; then, unless
/// the entry skip flag is set, ensure the store and notify it with id.
pub fn update_then_ensure_store(seam: Seam, obj: &mut Obj, object: i64, id: i64, value: f32) {
    seam_call(seam, 0x00763bc0, obj, &[object, id, value.to_bits() as i64]);
    if !entry_skip_flag(seam, obj, id) {
        ensure_store(seam, obj);
        seam_call(seam, 0x00723fc0, obj, &[id]);
    }
}

/// 0x007305a0: same shape with the other update seam (a, index, c).
pub fn update_then_ensure_store_b(seam: Seam, obj: &mut Obj, a: i64, index: i64, c: f32) {
    seam_call(seam, 0x00763c00, obj, &[a, index, c.to_bits() as i64]);
    if !entry_skip_flag(seam, obj, index) {
        ensure_store(seam, obj);
        seam_call(seam, 0x00723fc0, obj, &[index]);
    }
}

/// 0x00730390: forward (a, index, value); return early when the skip flag
/// is set; otherwise ensure the store and notify it.
pub fn set_then_ensure_store(seam: Seam, obj: &mut Obj, a: i64, index: i64, value: i64) {
    seam_call(seam, 0x00763b90, obj, &[a, index, value]);
    if entry_skip_flag(seam, obj, index) {
        return;
    }
    ensure_store(seam, obj);
    seam_call(seam, 0x00723fc0, obj, &[index]);
}

/// 0x00730650: if the child word at 0x418 is null, create the store;
/// if it is (then) non-null, notify it with `a`.
pub fn ensure_child_then_notify(seam: Seam, obj: &mut Obj, a: i64) {
    ensure_store(seam, obj);
    if obj.word(0x418) != 0 {
        seam_call(seam, 0x00723fc0, obj, &[a]);
    }
}

/// 0x007302c0: cached value read. The cache lives at byte offset 0x418.
/// If absent it is created. If the entry is dirty (seam query), it is
/// refreshed with the computed value seam; the stored entry value (seam
/// query, f32 bits) is returned.
pub fn cached_value(seam: Seam, obj: &mut Obj, first: i64, index: u32, third: i64) -> f32 {
    ensure_store(seam, obj);
    let dirty = seam_call(seam, 0x007302c0, obj, &[index as i64, 0]);
    if dirty != 0 {
        let computed = seam_call(seam, 0x00763b20, obj, &[first, index as i64, third]);
        seam_call(seam, 0x00723f20, obj, &[index as i64, computed]);
    }
    let bits = seam_call(seam, 0x007302c0, obj, &[index as i64, 1]) as u32;
    f32::from_bits(bits)
}

/// 0x00731440: replace the anchor at byte offset 0x3d4.
/// If an old anchor exists it is freed through the heap seam first.
/// The new anchor (supplied as `anchor`) receives: word 0 = ref,
/// centre (3 words at byte offset 4) = pos, radius word at byte offset
/// 0x14... modelled here as the float whose bits are the global time seam
/// value, sink word at byte offset 0x18; then, if a sink exists, it is
/// add-ref'd with 1.
pub fn replace_anchor(
    seam: Seam,
    obj: &mut Obj,
    anchor: &mut Obj,
    reference: i64,
    pos: [f32; 3],
    sink: Option<&mut Obj>,
    sink_id: i64,
) {
    let old = obj.word(0x3d4);
    if old != 0 {
        seam_call(seam, 0x0086ba60, obj, &[old as i64]);
    }
    let new_id = seam_call(seam, 0x00731440, obj, &[]);
    obj.set_word(0x3d4, new_id as u32);
    anchor.set_word(0x00, reference as u32);
    for i in 0..3 {
        anchor.set_f32(0x04 + i * 4, pos[i]);
    }
    let t = seam_call(seam, 0x0108cba0, obj, &[]) as u32;
    anchor.set_word(0x14, t);
    anchor.set_word(0x18, sink_id as u32);
    if let Some(s) = sink {
        seam_call(seam, 0x004e6a90, s, &[1]);
    }
}

/// 0x00731510: if the word at 0x3d4 is non-zero, free that pointer value
/// through the heap seam; then clear the word. (The canon body passes the
/// stored value itself as the pointer.)
pub fn free_stored_pointer(seam: Seam, obj: &mut Obj) {
    let v = obj.word(0x3d4);
    if v != 0 {
        seam_call(seam, 0x0086ba60, obj, &[v as i64]);
    }
    obj.set_word(0x3d4, 0);
}

/// 0x00731540: if the record word at 0x3d4 is set and
/// (now - record_time) > threshold, free the record and clear the word.
/// Equality does not free (strictly greater).
pub fn expire_record(seam: Seam, obj: &mut Obj, record_time: f32, now: f32, threshold: f32) {
    if obj.word(0x3d4) != 0 {
        let elapsed = now - record_time;
        if elapsed > threshold {
            let v = obj.word(0x3d4);
            seam_call(seam, 0x0086ba60, obj, &[v as i64]);
            obj.set_word(0x3d4, 0);
        }
    }
}

/// 0x0072b540: reset seam first, then the field stores in canon order.
/// Types follow the canon declarations: float fields at 0x2b4, 0x370,
/// 0x2b0, 0x2d8; word fields at 0x2b8, 0x2bc; u16 at 0x2ba = 0xffff;
/// byte fields at 0x36d, 0x341, 0x398, 0x194, 0x3d8.
pub fn reset_process_fields(seam: Seam, obj: &mut Obj) {
    seam_call(seam, 0x00752560, obj, &[]);
    obj.set_f32(0x2b4, 0.0);
    obj.set_f32(0x370, 0.0);
    obj.set_byte(0x36d, 0);
    obj.set_f32(0x2b0, 0.0);
    obj.set_word(0x2b8, 0);
    obj.set_f32(0x2d8, 0.0);
    obj.set_u16(0x2ba, 0xffff);
    obj.set_word(0x2bc, 0);
    obj.set_byte(0x398, 0);
    obj.set_byte(0x341, 0);
    obj.set_byte(0x194, 0);
    obj.set_byte(0x3d8, 0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn ensure_store_creates_once() {
        let creates = RefCell::new(0);
        let mut seam = |addr: u32, _: &mut Obj, _: &[i64]| -> i64 {
            if addr == 0x00723fa0 {
                *creates.borrow_mut() += 1;
                return 1234;
            }
            0
        };
        let mut obj = Obj::new(None);
        ensure_child_then_notify(&mut seam, &mut obj, 5);
        ensure_child_then_notify(&mut seam, &mut obj, 6);
        assert_eq!(*creates.borrow(), 1);
        assert_eq!(obj.word(0x418), 1234);
    }

    #[test]
    fn skip_flag_blocks_store() {
        let creates = RefCell::new(0);
        let mut seam = |addr: u32, _: &mut Obj, _: &[i64]| -> i64 {
            match addr {
                0x007305a0 => 0x100, // bit 8 set
                0x00723fa0 => {
                    *creates.borrow_mut() += 1;
                    1
                }
                _ => 0,
            }
        };
        let mut obj = Obj::new(None);
        set_then_ensure_store(&mut seam, &mut obj, 0, 2, 0);
        assert_eq!(*creates.borrow(), 0);
    }

    #[test]
    fn expire_boundary() {
        let mut seam = |_: u32, _: &mut Obj, _: &[i64]| -> i64 { 0 };
        let mut obj = Obj::new(None);
        obj.set_word(0x3d4, 77);
        expire_record(&mut seam, &mut obj, 10.0, 15.0, 5.0); // elapsed == threshold
        assert_eq!(obj.word(0x3d4), 77);
        expire_record(&mut seam, &mut obj, 10.0, 15.5, 5.0); // elapsed > threshold
        assert_eq!(obj.word(0x3d4), 0);
    }

    #[test]
    fn reset_fields_values() {
        let mut seam = |_: u32, _: &mut Obj, _: &[i64]| -> i64 { 0 };
        let mut obj = Obj::new(None);
        obj.set_u16(0x2ba, 0);
        obj.set_f32(0x2b4, 9.0);
        reset_process_fields(&mut seam, &mut obj);
        assert_eq!(obj.u16_at(0x2ba), 0xffff);
        assert_eq!(obj.f32_at(0x2b4), 0.0);
    }

    #[test]
    fn anchor_replacement_frees_old() {
        let freed = RefCell::new(Vec::new());
        let mut seam = |addr: u32, _: &mut Obj, args: &[i64]| -> i64 {
            if addr == 0x0086ba60 {
                freed.borrow_mut().push(args[0]);
            }
            if addr == 0x00731440 {
                return 555;
            }
            0
        };
        let mut obj = Obj::new(None);
        obj.set_word(0x3d4, 42);
        let mut anchor = Obj::new(None);
        replace_anchor(&mut seam, &mut obj, &mut anchor, 7, [1.0, 2.0, 3.0], None, 0);
        assert_eq!(*freed.borrow(), vec![42]);
        assert_eq!(obj.word(0x3d4), 555);
        assert_eq!(anchor.word(0), 7);
        assert_eq!(anchor.f32_at(0x04), 1.0);
        assert_eq!(anchor.f32_at(0x0c), 3.0);
    }
}
