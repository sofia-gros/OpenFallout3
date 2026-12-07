// WV-D3 bundle A continued: enchantment notify (0x00721590), the
// refcounted assign (0x00723710), the restore (0x00723840), and
// two small constructors (0x00727020, 0x00727210).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

/// Enchantment projection (named seam, shared value with the other
/// modules' projection seam).
pub const ENCH_OF: u32 = 0xFFFF_00ec;
/// Assign sibling, handler factory, timer.
pub const OWNER_RESET: u32 = 0x0072_3670;
pub const HANDLER_CREATE: u32 = 0x0072_3d70;
pub const TIMER_NOW: u32 = 0x006e_2a90;
/// Restore: manager read/readback/skip, form lookup, object
/// factory, the assign sibling itself, and the object apply.
pub const MGR_READ: u32 = 0x006d_cdd0;
pub const MGR_READBACK: u32 = 0x006d_b490;
pub const MGR_SKIP: u32 = 0x006d_82a0;
pub const FORM_LOOKUP: u32 = 0x0045_5190;
pub const OBJECT_FACTORY: u32 = 0x00c0_050a;
pub const OWNER_ASSIGN: u32 = 0x0072_3710;
pub const OBJECT_APPLY: u32 = 0x005a_9540;
/// Member constructors.
pub const MEMBER_CTOR_A: u32 = 0x0072_3640;
pub const MEMBER_CTOR_B: u32 = 0x0072_3660;

/// The shared final vtable value installed by both constructors.
pub const FINAL_VTABLE: u32 = 0x00e1_3a34;

/// 0x00721590 - when the form's type byte (+0x04) is 0x18 or 0x1a,
/// project it to its enchantable form (named seam); the item is
/// its word at +0x04 (zero without a projection); when the item
/// exists, notify the owner's embedded target (at +0x80) through
/// its virtual at byte offset 0x14 with (the item's sub-field at
/// +0x18, the form, 0) - the sub-field is passed as the item id
/// with the offset recorded here.
pub fn und_721590(seam: Seam, owner: &mut Obj, forms: &mut [Obj], form_id: i64) {
    if form_id == 0 {
        return;
    }
    let ty = forms[(form_id - 1) as usize].byte(0x04);
    if ty == 0x18 || ty == 0x1a {
        let e = seam_call(seam, ENCH_OF, owner, &[form_id]);
        let value = if e != 0 { forms[(e - 1) as usize].word(0x04) as i64 } else { 0 };
        if value != 0 {
            vdispatch(seam, owner, 0x14, &[value, form_id, 0]);
        }
    }
}

/// 0x00723710 - assign a refcounted object to the owner: when the
/// value differs from the current object word (+0x00), reset the
/// owner (0x00723670); when the value exists: increment its
/// refcount word at +0x04, stamp the owner's time word (+0x10)
/// from the timer (0x006e2a90), store the object, create the
/// handler (0x00723d70) from the value's type byte (+0x00) into
/// the handle word (+0x04), clear the state word (+0x0c), and
/// store the argument into the context word (+0x08).
pub fn und_723710(seam: Seam, owner: &mut Obj, objects: &mut [Obj], timer: &mut Obj, value_id: i64, arg: i64) {
    if value_id == owner.word(0x00) as i64 {
        return;
    }
    seam_call(seam, OWNER_RESET, owner, &[]);
    if value_id != 0 {
        let obj = &mut objects[(value_id - 1) as usize];
        let refs = obj.word(0x04);
        obj.set_word(0x04, refs + 1);
        let now = seam_call(seam, TIMER_NOW, timer, &[]);
        owner.set_word(0x10, now as u32);
        owner.set_word(0x00, value_id as u32);
        let ty = obj.byte(0x00) as i8 as i64;
        let handle = seam_call(seam, HANDLER_CREATE, owner, &[ty]);
        owner.set_word(0x04, handle as u32);
        owner.set_word(0x0c, 0);
        owner.set_word(0x08, arg as u32);
    }
}

/// 0x00723840 - restore the owner from the manager stream: read
/// the id (0x006dcdd0 with size 4; the seam leaves the id in the
/// manager's word +0x00 and returns whether the read succeeded);
/// reset the owner (0x00723670). When the id is non-zero: look the
/// form up (0x00455190), build the object (0x00c0050a with the
/// form, 0, and the two premise table ids), assign it (the sibling
/// 0x00723710 with 0); when the owner then has an object, apply it
/// (0x005a9540 with the context word); otherwise mark invalid;
/// read the state back (0x006db490, copied from the manager word
/// +0x00). When the id is zero but the read succeeded: skip 4
/// (0x006d82a0), clear the state and mark invalid. An invalid
/// restore sets the state word (+0x0c) to -1. Finally read the
/// time back (0x006db490) into the time word (+0x10). The owner's
/// id word is modelled at +0x14.
pub fn und_723840(seam: Seam, owner: &mut Obj, mgr: &mut Obj, objects: &mut [Obj], table_ids: [i64; 2]) {
    let ok = seam_call(seam, MGR_READ, mgr, &[4]);
    let id = mgr.word(0x00) as i64;
    owner.set_word(0x14, id as u32);
    seam_call(seam, OWNER_RESET, owner, &[]);
    let mut invalid = false;
    if id != 0 {
        let form = seam_call(seam, FORM_LOOKUP, mgr, &[id]);
        let obj = seam_call(seam, OBJECT_FACTORY, mgr, &[form, 0, table_ids[0], table_ids[1], 0]);
        seam_call(seam, OWNER_ASSIGN, owner, &[obj, 0]);
        if owner.word(0x00) != 0 {
            let ctx = owner.word(0x08) as i64;
            let oid = owner.word(0x00) as i64;
            seam_call(seam, OBJECT_APPLY, &mut objects[(oid - 1) as usize], &[ctx]);
        } else {
            invalid = true;
        }
        seam_call(seam, MGR_READBACK, mgr, &[4]);
        let state = mgr.word(0x00);
        owner.set_word(0x0c, state);
    } else if ok != 0 {
        seam_call(seam, MGR_SKIP, mgr, &[4]);
        owner.set_word(0x0c, 0);
        invalid = true;
    }
    if invalid {
        owner.set_word(0x0c, 0xffff_ffff);
    }
    seam_call(seam, MGR_READBACK, mgr, &[4]);
    let time = mgr.word(0x00);
    owner.set_word(0x10, time);
}

/// 0x00727020 - construct: install the final vtable value into
/// word +0x00, construct the member at +0x04 (0x00723640), clear
/// the state word at +0x08.
pub fn und_727020(seam: Seam, owner: &mut Obj) {
    owner.set_word(0x00, FINAL_VTABLE);
    seam_call(seam, MEMBER_CTOR_A, owner, &[4]);
    owner.set_word(0x08, 0);
}

/// 0x00727210 - construct: install the final vtable value into
/// word +0x00, then run the member at +0x04's own reset
/// (0x00723660).
pub fn und_727210(seam: Seam, owner: &mut Obj) {
    owner.set_word(0x00, FINAL_VTABLE);
    seam_call(seam, MEMBER_CTOR_B, owner, &[4]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assign_same_is_noop() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut owner = Obj::new(None);
        owner.set_word(0x00, 3);
        let mut objects = vec![Obj::new(None); 3];
        let mut timer = Obj::new(None);
        und_723710(&mut seam, &mut owner, &mut objects, &mut timer, 3, 0);
        assert_eq!(objects[2].word(0x04), 0);
    }
}
