// WV-D3 bundle A (D-undecidable rows identified from their canon bodies):
// process-family and small factory rows in the 0x0046xxxx range.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT};

/// Heap allocate entry used by several of these bodies.
pub const HEAP_ALLOC: u32 = 0x0086_b930;
/// Alternate heap allocate entry.
pub const MEM_ALLOC: u32 = 0x0089_eb90;
/// Process helper: reset/notify (two int args).
pub const PROC_NOTIFY: u32 = 0x0046_0090;
/// Process helper: target check.
pub const PROC_CHECK_TARGET: u32 = 0x0046_1a70;
/// Process helper: build result object.
pub const PROC_BUILD: u32 = 0x0046_1690;
/// Inner object query (returns int).
pub const INNER_QUERY: u32 = 0x0054_bef0;
/// Form query (returns int, used as a build argument).
pub const FORM_QUERY: u32 = 0x0055_2ad0;
/// Entry list append.
pub const ENTRY_LIST_ADD: u32 = 0x0061_c430;
/// Step finish call.
pub const STEP_FINISH: u32 = 0x0045_ddd0;
/// Sibling process update (the 0x00463650 body itself, called by 4649f0).
pub const PROC_UPDATE: u32 = 0x0046_3650;
/// Object configure virtual (byte offset 0x08 on the created object).
pub const OBJ_CONFIGURE_BYTE_OFF: usize = 0x08;
/// Created-object method taking the float argument (0x0046d800).
pub const OBJ_SET_FLOAT: u32 = 0x0046_d800;

/// 0x00463650 - process step update. When the next step (at this +0x11c)
/// exists: when its state word (+0x08) is 1, notify (0, 0); otherwise
/// return false at once. When the current step (at this +0x118) exists
/// and its state is 1: take its target (+0x10); when the target exists,
/// the target check passes and the target's inner pointer (+0x08) is
/// non-null, build a result: the fourth build argument is the step's
/// word at +0x14; the third is -1 when the step's +0x14 word is 0 and
/// the inner query returns 1, else the form query result; the first is
/// a fresh inner query and the second is 1. When the build returns
/// non-null: when the form's unsigned-short field at +0x3c is above 0,
/// allocate an entry, store the form id in it and the field converted
/// to float at +0x04, and append it to the list at this +0x128; then
/// run the step finish call with the result and return true. On build
/// failure or a failed precondition: set the step state to 3 and, when
/// the step's word at +0x0c is 2 or 3, notify (1, 0). Falls through to
/// false otherwise.
#[allow(clippy::too_many_arguments)]
pub fn und_463650(
    seam: Seam,
    proc: &mut Obj,
    next_step: &mut Obj,
    next_present: bool,
    cur_step: &mut Obj,
    cur_present: bool,
    target: &mut Obj,
    inner: &mut Obj,
    form: &mut Obj,
    form_id: i64,
    entry: &mut Obj,
) -> bool {
    if next_present {
        if next_step.word(0x08) == 1 {
            seam_call(seam, PROC_NOTIFY, proc, &[0, 0]);
        } else {
            return false;
        }
    }
    if cur_present && cur_step.word(0x08) == 1 {
        let target_id = cur_step.word(0x10) as i64;
        let checked = if target_id != 0 {
            seam_call(seam, PROC_CHECK_TARGET, proc, &[target_id, 0])
        } else {
            0
        };
        if target_id != 0 && checked != 0 && target.word(0x08) != 0 {
            let a4 = cur_step.word(0x14) as i64;
            let third: i64;
            if cur_step.word(0x14) == 0 {
                let q = seam_call(seam, INNER_QUERY, inner, &[]);
                if q == 1 {
                    let first = seam_call(seam, INNER_QUERY, inner, &[]);
                    let r = seam_call(seam, PROC_BUILD, proc, &[first, 1, -1, a4]);
                    return finish_463650(seam, proc, cur_step, form, form_id, entry, r);
                }
            }
            let first = seam_call(seam, INNER_QUERY, inner, &[]);
            third = seam_call(seam, FORM_QUERY, form, &[]);
            let r = seam_call(seam, PROC_BUILD, proc, &[first, 1, third, a4]);
            return finish_463650(seam, proc, cur_step, form, form_id, entry, r);
        }
        cur_step.set_word(0x08, 3);
        let fc = cur_step.word(0x0c);
        if fc == 2 || fc == 3 {
            seam_call(seam, PROC_NOTIFY, proc, &[1, 0]);
        }
    }
    false
}

fn finish_463650(
    seam: Seam,
    proc: &mut Obj,
    cur_step: &mut Obj,
    form: &mut Obj,
    form_id: i64,
    entry: &mut Obj,
    r: i64,
) -> bool {
    if r != 0 {
        if form.u16_at(0x3c) > 0 {
            seam_call(seam, HEAP_ALLOC, proc, &[8]);
            entry.set_word(0x00, form_id as u32);
            entry.set_f32(0x04, form.u16_at(0x3c) as f32);
            seam_call(seam, ENTRY_LIST_ADD, proc, &[form_id]);
        }
        seam_call(seam, STEP_FINISH, cur_step, &[r]);
        return true;
    }
    cur_step.set_word(0x08, 3);
    let fc = cur_step.word(0x0c);
    if fc == 2 || fc == 3 {
        seam_call(seam, PROC_NOTIFY, proc, &[1, 0]);
    }
    false
}

/// 0x004649f0 - start a process on an actor: under a memory-tag scope
/// of 0x33 (modelled as the tag premise; the scope only restores the
/// previous tag afterwards), the mode becomes 3 when the type is 0, 1
/// or 20. A new object is allocated and constructed with (first, type,
/// mode, actor id, 0, owner id) and assigned to the owner's smart
/// pointer at +0x11c: the old object's reference count (at +0x08) is
/// decremented and its destroy slot (byte offset 0x04) dispatched when
/// it reaches zero; the new object's count is incremented. Then the
/// actor's process pointer (actor +0x60) is dispatched at byte offset
/// 0x38c with `first`, and the sibling process update runs.
#[allow(clippy::too_many_arguments)]
pub fn und_4649f0(
    seam: Seam,
    owner: &mut Obj,
    owner_id: i64,
    created: &mut Obj,
    old: &mut Obj,
    actor: &mut Obj,
    actor_id: i64,
    actor_proc: &mut Obj,
    first: u32,
    ty: i64,
    mode: u32,
) {
    let m = if ty == 0 || ty == 1 || ty == 20 { 3 } else { mode };
    let new_id = seam_call(seam, MEM_ALLOC, owner, &[0x38]);
    seam_call(
        seam,
        SEAM_CONSTRUCT,
        created,
        &[first as i64, ty, m as i64, actor_id, 0, owner_id],
    );
    let old_id = owner.word(0x11c);
    if old_id != new_id as u32 {
        if old_id != 0 {
            let refs = (old.word(0x08) as i32).wrapping_sub(1);
            old.set_word(0x08, refs as u32);
            if refs == 0 {
                vdispatch(seam, old, 0x04, &[]);
            }
        }
        owner.set_word(0x11c, new_id as u32);
        if new_id != 0 {
            let refs = (created.word(0x08) as i32).wrapping_add(1);
            created.set_word(0x08, refs as u32);
        }
    }
    let _ = actor;
    vdispatch(seam, actor_proc, 0x38c, &[first as i64]);
    seam_call(seam, PROC_UPDATE, owner, &[]);
}

/// 0x0046b560 - constructor: create the object at +0x20 with arguments
/// (0x63, 1, 0x2f7) and the object at +0x24 with no arguments, in that
/// order; each creation allocates, constructs and increments the new
/// object's reference count at +0x08 (the smart-pointer members start
/// empty, so no release happens).
pub fn und_46b560(seam: Seam, obj: &mut Obj, first: &mut Obj, second: &mut Obj) {
    let id1 = seam_call(seam, HEAP_ALLOC, obj, &[0x280]);
    seam_call(seam, SEAM_CONSTRUCT, first, &[0x63, 1, 0x2f7]);
    obj.set_word(0x20, id1 as u32);
    if id1 != 0 {
        let refs = (first.word(0x08) as i32).wrapping_add(1);
        first.set_word(0x08, refs as u32);
    }
    let id2 = seam_call(seam, HEAP_ALLOC, obj, &[0x114]);
    seam_call(seam, SEAM_CONSTRUCT, second, &[]);
    obj.set_word(0x24, id2 as u32);
    if id2 != 0 {
        let refs = (second.word(0x08) as i32).wrapping_add(1);
        second.set_word(0x08, refs as u32);
    }
}

/// 0x0046b690 - lazy singleton: when the stored table pointer (word 0
/// of the globals block) is zero, allocate and construct the table and
/// store the resulting id; return the stored id.
pub fn und_46b690(seam: Seam, globals: &mut Obj, table: &mut Obj) -> i64 {
    if globals.word(0x00) == 0 {
        let id = seam_call(seam, MEM_ALLOC, globals, &[0x28]);
        seam_call(seam, SEAM_CONSTRUCT, table, &[]);
        globals.set_word(0x00, id as u32);
    }
    globals.word(0x00) as i64
}

/// 0x0046dd60 - factory: allocate and construct an object, configure
/// it with `ui` (virtual at byte offset 0x08), then store
/// values[0] * 0.5 at +0x18, 1.0 at +0x1c, values[1] * 0.5 at +0x20
/// and the type word 3 at +0x04; return the new object's id.
pub fn und_46dd60(seam: Seam, host: &mut Obj, created: &mut Obj, values: &[f32; 2], ui: u32) -> i64 {
    let id = seam_call(seam, HEAP_ALLOC, host, &[0x34]);
    seam_call(seam, SEAM_CONSTRUCT, created, &[]);
    vdispatch(seam, created, OBJ_CONFIGURE_BYTE_OFF, &[ui as i64]);
    created.set_f32(0x18, values[0] * 0.5);
    created.set_f32(0x1c, 1.0);
    created.set_f32(0x20, values[1] * 0.5);
    created.set_word(0x04, 3);
    id
}

/// 0x0046deb0 - factory: allocate and construct an object, dispatch
/// its slot at byte offset 0x08 with `n`, call its float setter with
/// `f`, store 2 at +0x04 and return the new object's id.
pub fn und_46deb0(seam: Seam, host: &mut Obj, created: &mut Obj, f: f32, n: i64) -> i64 {
    let id = seam_call(seam, HEAP_ALLOC, host, &[0x34]);
    seam_call(seam, SEAM_CONSTRUCT, created, &[]);
    vdispatch(seam, created, 0x08, &[n]);
    seam_call(seam, OBJ_SET_FLOAT, created, &[f.to_bits() as i64]);
    created.set_word(0x04, 2);
    id
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn singleton_creates_once() {
        let calls = RefCell::new(0u32);
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            if c == MEM_ALLOC {
                *calls.borrow_mut() += 1;
                0x77
            } else {
                0
            }
        };
        let mut g = Obj::new(None);
        let mut t = Obj::new(None);
        assert_eq!(und_46b690(&mut seam, &mut g, &mut t), 0x77);
        assert_eq!(und_46b690(&mut seam, &mut g, &mut t), 0x77);
        assert_eq!(*calls.borrow(), 1);
    }

    #[test]
    fn factory_46dd60_field_order() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0x55 };
        let mut host = Obj::new(None);
        let mut created = Obj::new(None);
        let id = und_46dd60(&mut seam, &mut host, &mut created, &[4.0, 6.0], 9);
        assert_eq!(id, 0x55);
        assert_eq!(created.f32_at(0x18), 2.0);
        assert_eq!(created.f32_at(0x1c), 1.0);
        assert_eq!(created.f32_at(0x20), 3.0);
        assert_eq!(created.word(0x04), 3);
    }

    #[test]
    fn update_463650_next_step_gate() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut proc = Obj::new(None);
        let mut next = Obj::new(None);
        next.set_word(0x08, 2);
        let mut cur = Obj::new(None);
        let mut target = Obj::new(None);
        let mut inner = Obj::new(None);
        let mut form = Obj::new(None);
        let mut entry = Obj::new(None);
        // next step present but state != 1: immediate false
        assert!(!und_463650(
            &mut seam,
            &mut proc,
            &mut next,
            true,
            &mut cur,
            false,
            &mut target,
            &mut inner,
            &mut form,
            0,
            &mut entry
        ));
    }
}
