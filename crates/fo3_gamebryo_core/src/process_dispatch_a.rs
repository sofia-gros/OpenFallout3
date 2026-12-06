// Group 1: small dispatch thunks and one-call bodies.
// Canon addresses are given in each function's comment as evidence.

use crate::process_model::{seam_call, vdispatch, Obj, Seam};

/// 0x007279b0: if object is non-null, call its ref-count decrement (seam).
pub fn release_if_present(seam: Seam, object_is_null: bool, object: &mut Obj) {
    if !object_is_null {
        seam_call(seam, 0x004e6a90, object, &[-1]);
    }
}

/// 0x00727130: return self vtable slot at index 0x8D (byte offset 0x234) called with (self).
pub fn dispatch_slot_141(seam: Seam, obj: &mut Obj) -> i64 {
    vdispatch(seam, obj, 0x234, &[])
}

/// 0x00727120: call self vtable[0x238 / 4] (byte offset 0x238) with (self); no return value used.
pub fn dispatch_byte_238(seam: Seam, obj: &mut Obj) {
    vdispatch(seam, obj, 0x238, &[]);
}

/// 0x00727140: return self vtbl[0x8F] (byte offset 0x23c) called with (self, b).
/// The first argument `a` is not forwarded.
pub fn dispatch_slot_143_with_second(seam: Seam, obj: &mut Obj, _a: i64, b: i64) -> i64 {
    vdispatch(seam, obj, 0x23c, &[b])
}

/// 0x0072b6f0: call self vtable[0x60c / 4] (byte offset 0x60c) with (self, 0x800).
/// The argument x is not forwarded.
pub fn dispatch_byte_60c_with_2048(seam: Seam, obj: &mut Obj, _x: i64) {
    vdispatch(seam, obj, 0x60c, &[0x800]);
}

/// 0x0072b610: table->setEnabled(self, 1) first; then, if other is non-null,
/// call other's flag-clear seam.
pub fn enable_then_notify(seam: Seam, obj: &mut Obj, other: Option<&mut Obj>) {
    seam_call(seam, 0x0072b610, obj, &[1]); // setEnabled(self, 1) via table seam
    if let Some(o) = other {
        seam_call(seam, 0x006f8ce0, o, &[]);
    }
}

/// 0x007309e0: call virtual slot 297 (byte offset 0x4a4) on self, then store value at 0x3b4.
pub fn call_slot297_then_store(seam: Seam, obj: &mut Obj, value: f32) {
    vdispatch(seam, obj, 297 * 4, &[]);
    obj.set_f32(0x3b4, value);
}

/// 0x00730e30: if child (word at 0x04 in the owner record as modelled here at
/// byte offset 0x04 of the child pointer field) is non-null: call its seam,
/// then free it through the heap seam; finally set the field to 0.
pub fn destroy_child(seam: Seam, obj: &mut Obj, child: Option<&mut Obj>) {
    if let Some(c) = child {
        seam_call(seam, 0x007c6dd0, c, &[]);
        seam_call(seam, 0x0086ba60, c, &[]);
        obj.set_word(0x04, 0);
    }
}

/// 0x0072fff0: entries[index].Reset() — modelled as a seam call carrying the index.
pub fn reset_entry(seam: Seam, obj: &mut Obj, index: u32) {
    seam_call(seam, 0x0072fff0, obj, &[index as i64]);
}

/// 0x0073bd80: forward value to the list seam of the member at byte offset 0x25c.
pub fn forward_to_member_list(seam: Seam, obj: &mut Obj, value: i64) {
    seam_call(seam, 0x00421610, obj, &[0x25c, value]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process_vtable_layout as layout;
    use std::cell::RefCell;

    #[test]
    fn dispatch_uses_proven_layout() {
        // BaseProcess slot 142 target is 0x00727220 in the proven layout.
        let mut obj = Obj::new(Some(&layout::BASE_PROCESS));
        let seen = RefCell::new(0u32);
        let mut seam = |target: u32, _: &mut Obj, _: &[i64]| -> i64 {
            *seen.borrow_mut() = target;
            7
        };
        let r = dispatch_slot_141(&mut seam, &mut obj);
        assert_eq!(r, 7);
        // slot 141 (byte 0x234): read expected from the layout table itself
        assert_eq!(*seen.borrow(), layout::BASE_PROCESS.slots[141] as u32);
    }

    #[test]
    fn release_skips_null() {
        let calls = RefCell::new(0);
        let mut seam = |_: u32, _: &mut Obj, _: &[i64]| -> i64 {
            *calls.borrow_mut() += 1;
            0
        };
        let mut obj = Obj::new(None);
        release_if_present(&mut seam, true, &mut obj);
        assert_eq!(*calls.borrow(), 0);
        release_if_present(&mut seam, false, &mut obj);
        assert_eq!(*calls.borrow(), 1);
    }

    #[test]
    fn store_after_dispatch() {
        let mut obj = Obj::new(None);
        let mut seam = |_: u32, _: &mut Obj, _: &[i64]| -> i64 { 0 };
        call_slot297_then_store(&mut seam, &mut obj, 2.5);
        assert_eq!(obj.f32_at(0x3b4), 2.5);
    }
}
