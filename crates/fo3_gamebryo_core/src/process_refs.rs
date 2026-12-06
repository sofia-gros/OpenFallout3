// Group 2: reference-slot setter/clearer family.
// Offsets are byte offsets derived from each canon body's struct declaration
// order (sequential 4-byte words, 1-byte flags). The shared refresh member is
// the canon function at 0x007307b0; the add-ref member is 0x004e6a90.

use crate::process_model::{seam_call, vdispatch, Obj, Seam};

const REFRESH: u32 = 0x007307b0;
const ADDREF: u32 = 0x004e6a90;
/// Global float read by the retain branch (canon global at 0x00f5e8fc),
/// modelled as seam arg marker.
const GLOBAL_FLOAT_ADDR: i64 = 0x00f5e8fc;

/// Common trace of the setter family: store value id at `slot_off`; when the
/// value is present set flag byte, refresh, then add-ref the value; when
/// absent clear the flag byte only.
fn set_reference(
    seam: Seam,
    obj: &mut Obj,
    slot_off: usize,
    flag_off: usize,
    value: Option<&mut Obj>,
    value_id: i64,
) {
    obj.set_word(slot_off, value_id as u32);
    match value {
        Some(v) => {
            obj.set_byte(flag_off, 1);
            seam_call(seam, REFRESH, obj, &[]);
            seam_call(seam, ADDREF, v, &[1]);
        }
        None => {
            obj.set_byte(flag_off, 0);
        }
    }
}

/// 0x00739730: value at 0x3ec, flag byte at 0x401.
pub fn set_reference_slot_a(seam: Seam, obj: &mut Obj, value: Option<&mut Obj>, value_id: i64) {
    set_reference(seam, obj, 0x3ec, 0x401, value, value_id);
}

/// 0x00739870: related at 0x3fc, active byte at 0x405.
pub fn set_related(seam: Seam, obj: &mut Obj, value: Option<&mut Obj>, value_id: i64) {
    set_reference(seam, obj, 0x3fc, 0x405, value, value_id);
}

/// 0x007397b0: target at 0x3f4, active byte at 0x403.
pub fn set_target_b(seam: Seam, obj: &mut Obj, value: Option<&mut Obj>, value_id: i64) {
    set_reference(seam, obj, 0x3f4, 0x403, value, value_id);
}

/// 0x00739770: value at 0x3f0, flag byte at 0x402.
pub fn set_reference_slot_b(seam: Seam, obj: &mut Obj, value: Option<&mut Obj>, value_id: i64) {
    set_reference(seam, obj, 0x3f0, 0x402, value, value_id);
}

/// 0x007396c0: values[0] at 0x3e8, flags[0] at 0x400; refresh is called
/// unconditionally BEFORE the add-ref, and also when target is absent.
pub fn set_first_reference(seam: Seam, obj: &mut Obj, target: Option<&mut Obj>, target_id: i64) {
    obj.set_word(0x3e8, target_id as u32);
    obj.set_byte(0x400, 1);
    seam_call(seam, REFRESH, obj, &[]);
    if let Some(t) = target {
        seam_call(seam, ADDREF, t, &[1]);
    }
}

/// 0x00739830: references[4] at 0x3f8, flags[4] at 0x404 (setter-family trace).
pub fn set_reference_slot4(seam: Seam, obj: &mut Obj, target: Option<&mut Obj>, target_id: i64) {
    set_reference(seam, obj, 0x3f8, 0x404, target, target_id);
}

/// 0x007398b0: references[0] = 0, flags[0] = false, then refresh.
pub fn clear_first_reference(seam: Seam, obj: &mut Obj) {
    obj.set_word(0x3e8, 0);
    obj.set_byte(0x400, 0);
    seam_call(seam, REFRESH, obj, &[]);
}

/// 0x00739980: recentReferences[3] = 0 (word at 0x3f4), flag byte 0x403 = false, then refresh.
pub fn clear_reference_slot3(seam: Seam, obj: &mut Obj) {
    obj.set_word(0x3f4, 0);
    obj.set_byte(0x403, 0);
    seam_call(seam, REFRESH, obj, &[]);
}

/// Shared trace of 0x00739940 / 0x00739900 / 0x007399d0 / 0x00739a10:
/// old = current word; current = 0; active/pending byte = 0;
/// if retain: saved word = old, then apply the global float through the
/// class-specific channel; else call the refresh member.
fn reset_current(
    seam: Seam,
    obj: &mut Obj,
    current_off: usize,
    saved_off: usize,
    flag_off: usize,
    retain: bool,
    apply: &dyn Fn(Seam, &mut Obj),
) {
    let old = obj.word(current_off);
    obj.set_word(current_off, 0);
    obj.set_byte(flag_off, 0);
    if retain {
        obj.set_word(saved_off, old);
        apply(seam, obj);
    } else {
        seam_call(seam, REFRESH, obj, &[]);
    }
}

/// 0x00739940: current at 0x3f0, previous at 0x3e8, active byte at 0x401;
/// retain applies via vtable byte offset 0x264 (slot 153).
pub fn reset_current_via_slot153(seam: Seam, obj: &mut Obj, retain: bool) {
    reset_current(seam, obj, 0x3f0, 0x3e8, 0x401, retain, &|s, o| {
        vdispatch(s, o, 0x264, &[GLOBAL_FLOAT_ADDR]);
    });
}

/// 0x00739900: current word at 0x3e8, saved word at 0x3e4, flag byte at 0x3ec;
/// retain applies via the direct set-value seam with the global float marker.
pub fn reset_current_via_set_value(seam: Seam, obj: &mut Obj, retain: bool) {
    reset_current(seam, obj, 0x3e8, 0x3e4, 0x3ec, retain, &|s, o| {
        seam_call(s, 0x00739900, o, &[GLOBAL_FLOAT_ADDR]);
    });
}

/// 0x007399d0: current at 0x3f0, saved at 0x3e8, pending byte at 0x3f8;
/// apply goes through the table seam Apply(self, global float).
pub fn reset_current_via_table_apply(seam: Seam, obj: &mut Obj, apply_flag: bool) {
    reset_current(seam, obj, 0x3f0, 0x3e8, 0x3f8, apply_flag, &|s, o| {
        seam_call(s, 0x007399d0, o, &[GLOBAL_FLOAT_ADDR]);
    });
}

/// 0x00739a10: like the reset family but the saved array element is index 5:
/// old = word at 0x3e8 + 5*4 = 0x3fc; that word = 0; flag byte at 0x400 + 5 = 0x405;
/// if enable: word at 0x3e8 = old; (barrier, no observable effect modelled);
/// dispatch via vtable byte offset 0x264 with the global float; else refresh.
pub fn reset_index5(seam: Seam, obj: &mut Obj, enable: bool) {
    let old = obj.word(0x3fc);
    obj.set_word(0x3fc, 0);
    obj.set_byte(0x405, 0);
    if enable {
        obj.set_word(0x3e8, old);
        vdispatch(seam, obj, 0x264, &[GLOBAL_FLOAT_ADDR]);
    } else {
        seam_call(seam, REFRESH, obj, &[]);
    }
}

/// 0x007397f0: store item id at 0x3e8 + index*4 (element size 4);
/// if item present: flag byte at 0x400 + index = 1, refresh, add-ref item with 1;
/// else flag byte = 0.
pub fn set_indexed_item(
    seam: Seam,
    obj: &mut Obj,
    index: u32,
    item: Option<&mut Obj>,
    item_id: i64,
) {
    let idx = index as usize;
    obj.set_word(0x3e8 + idx * 4, item_id as u32);
    match item {
        Some(it) => {
            obj.set_byte(0x400 + idx, 1);
            seam_call(seam, REFRESH, obj, &[]);
            seam_call(seam, ADDREF, it, &[1]);
        }
        None => {
            obj.set_byte(0x400 + idx, 0);
        }
    }
}

/// 0x00731980: item field at 0x2a4 = p; if p non-null, add-ref p with 1.
pub fn set_item_2a4(seam: Seam, obj: &mut Obj, p: Option<&mut Obj>, p_id: i64) {
    obj.set_word(0x2a4, p_id as u32);
    if let Some(it) = p {
        seam_call(seam, ADDREF, it, &[1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn setter_present_sets_flag_and_calls_in_order() {
        let order = RefCell::new(Vec::new());
        let mut seam = |addr: u32, _: &mut Obj, _: &[i64]| -> i64 {
            order.borrow_mut().push(addr);
            0
        };
        let mut obj = Obj::new(None);
        let mut val = Obj::new(None);
        set_reference_slot_a(&mut seam, &mut obj, Some(&mut val), 42);
        assert_eq!(obj.word(0x3ec), 42);
        assert_eq!(obj.byte(0x401), 1);
        assert_eq!(*order.borrow(), vec![REFRESH, ADDREF]);
    }

    #[test]
    fn setter_absent_clears_flag_only() {
        let order = RefCell::new(Vec::new());
        let mut seam = |addr: u32, _: &mut Obj, _: &[i64]| -> i64 {
            order.borrow_mut().push(addr);
            0
        };
        let mut obj = Obj::new(None);
        obj.set_byte(0x401, 1);
        set_reference_slot_a(&mut seam, &mut obj, None, 0);
        assert_eq!(obj.word(0x3ec), 0);
        assert_eq!(obj.byte(0x401), 0);
        assert!(order.borrow().is_empty());
    }

    #[test]
    fn indexed_item_offsets() {
        // Boundary indices 0 and 1 from MAPPING 2.4.
        let mut seam = |_: u32, _: &mut Obj, _: &[i64]| -> i64 { 0 };
        let mut obj = Obj::new(None);
        set_indexed_item(&mut seam, &mut obj, 0, None, 0);
        assert_eq!(obj.byte(0x400), 0);
        let mut it = Obj::new(None);
        set_indexed_item(&mut seam, &mut obj, 1, Some(&mut it), 9);
        assert_eq!(obj.word(0x3ec), 9);
        assert_eq!(obj.byte(0x401), 1);
    }

    #[test]
    fn reset_retain_and_clear_branches() {
        let mut seam = |_: u32, _: &mut Obj, _: &[i64]| -> i64 { 0 };
        let mut obj = Obj::new(None);
        obj.set_word(0x3f0, 77);
        reset_current_via_slot153(&mut seam, &mut obj, true);
        assert_eq!(obj.word(0x3f0), 0);
        assert_eq!(obj.word(0x3e8), 77);
        obj.set_word(0x3f0, 55);
        reset_current_via_slot153(&mut seam, &mut obj, false);
        assert_eq!(obj.word(0x3e8), 77);
    }

    #[test]
    fn first_reference_refresh_always() {
        let order = RefCell::new(Vec::new());
        let mut seam = |addr: u32, _: &mut Obj, _: &[i64]| -> i64 {
            order.borrow_mut().push(addr);
            0
        };
        let mut obj = Obj::new(None);
        set_first_reference(&mut seam, &mut obj, None, 0);
        assert_eq!(*order.borrow(), vec![REFRESH]);
    }
}
