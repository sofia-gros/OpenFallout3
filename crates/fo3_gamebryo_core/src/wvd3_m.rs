// WV-D3 bundle A continued: payload update, setting registration,
// pointer-clearing constructor and owner assignment
// (0x00574xxx-0x00575xxx).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT};

pub const HEAP_ALLOC: u32 = 0x0086_b930;
/// Named seam: add a setting to the global collection.
pub const SEAM_COLLECTION_ADD: u32 = 0xFFFF_0080;

/// 0x005741b0 - merge a value into the holder's payload: read the
/// current payload value (the holder's block pointer at holder +0x08
/// leads to the payload, whose value word is at payload +0x1c; a
/// missing holder or block gives 0), store the argument at target
/// +0x08, combine (current & 0xffff) | (arg << 16), write it back
/// when a payload exists, and dispatch the holder at byte offset
/// 0xc0 (only reachable with a holder present).
pub fn und_5741b0(seam: Seam, target: &mut Obj, holder: &mut Obj, payload: &mut Obj, arg: i64) {
    let has_payload = target.word(0x00) != 0 && holder.word(0x08) != 0;
    let v = if has_payload { payload.word(0x1c) } else { 0 };
    target.set_word(0x08, arg as u32);
    let merged = (v & 0xffff) | ((arg as u32) << 16);
    if has_payload {
        payload.set_word(0x1c, merged);
    }
    if target.word(0x00) != 0 {
        vdispatch(seam, holder, 0xc0, &[]);
    }
}

/// 0x00575370 - setting constructor: the base construction stores
/// the value float at +0x04 and the name id at +0x08 (premise). When
/// the global collection (word 0 of the globals block) is missing,
/// allocate and construct it (its construction zeroes its head, path,
/// next and count - premises). Then add this setting to the
/// collection through the named seam.
pub fn und_575370(
    seam: Seam,
    setting: &mut Obj,
    globals: &mut Obj,
    collection: &mut Obj,
    setting_id: i64,
    name_id: i64,
    value: f32,
) {
    setting.set_f32(0x04, value);
    setting.set_word(0x08, name_id as u32);
    if globals.word(0x00) == 0 {
        let id = seam_call(seam, HEAP_ALLOC, globals, &[0x114]);
        seam_call(seam, SEAM_CONSTRUCT, collection, &[]);
        globals.set_word(0x00, id as u32);
    }
    seam_call(seam, SEAM_COLLECTION_ADD, collection, &[setting_id]);
}

/// Clear one smart-pointer member for 0x00575540: when it holds a
/// target, decrement the target's count (at target +0x08) and
/// dispatch its delete slot (byte offset 0x04) at zero; zero the
/// member.
fn clear_ptr(seam: Seam, obj: &mut Obj, off: usize, targets: &mut [Obj]) {
    let p = obj.word(off);
    if p != 0 {
        let t = &mut targets[(p - 1) as usize];
        let refs = (t.word(0x08) as i32).wrapping_sub(1);
        t.set_word(0x08, refs as u32);
        if refs == 0 {
            vdispatch(seam, t, 0x04, &[]);
        }
        obj.set_word(off, 0);
    }
}

/// 0x00575540 - constructor: clear the four smart-pointer members in
/// the order first (+0x08), fourth (+0x14), third (+0x10), second
/// (+0x0c) - they start null from their own constructions, so the
/// clears normally do nothing - then set the enabled byte at +0x18
/// to true.
pub fn und_575540(seam: Seam, obj: &mut Obj, targets: &mut [Obj]) {
    clear_ptr(seam, obj, 0x08, targets);
    clear_ptr(seam, obj, 0x14, targets);
    clear_ptr(seam, obj, 0x10, targets);
    clear_ptr(seam, obj, 0x0c, targets);
    obj.set_byte(0x18, 1);
}

/// 0x00575e30 - owner reference assignment (value at owner +0x70):
/// when the new target differs, decrement the old target's count (at
/// +0x08) and dispatch its destroy slot (byte offset 0x04) at zero;
/// store the new target and increment its count when non-null.
pub fn und_575e30(seam: Seam, owner: &mut Obj, old: &mut Obj, new: &mut Obj, new_id: i64) {
    let old_id = owner.word(0x70) as i64;
    if old_id != new_id {
        if old_id != 0 {
            let refs = (old.word(0x08) as i32).wrapping_sub(1);
            old.set_word(0x08, refs as u32);
            if refs == 0 {
                vdispatch(seam, old, 0x04, &[]);
            }
        }
        owner.set_word(0x70, new_id as u32);
        if new_id != 0 {
            let refs = (new.word(0x08) as i32).wrapping_add(1);
            new.set_word(0x08, refs as u32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_merge() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let (mut t, mut h, mut p) = (Obj::new(None), Obj::new(None), Obj::new(None));
        t.set_word(0x00, 1);
        h.set_word(0x08, 1);
        p.set_word(0x1c, 0x1234_5678);
        und_5741b0(&mut seam, &mut t, &mut h, &mut p, 0xabcd);
        assert_eq!(p.word(0x1c), 0xabcd_5678);
        assert_eq!(t.word(0x08), 0xabcd);
    }

    #[test]
    fn owner_assign_refcounts() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let (mut owner, mut old, mut new) = (Obj::new(None), Obj::new(None), Obj::new(None));
        owner.set_word(0x70, 1);
        old.set_word(0x08, 2);
        new.set_word(0x08, 5);
        und_575e30(&mut seam, &mut owner, &mut old, &mut new, 2);
        assert_eq!(old.word(0x08), 1);
        assert_eq!(new.word(0x08), 6);
        assert_eq!(owner.word(0x70), 2);
    }
}
