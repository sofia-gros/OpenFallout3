//! Batch H drafts.
use super::Log;

// 0x007da8e0: if field38 == x: field38 = 0; pointer field = the shared
// empty-string address (modelled as a tag); field8 = 1.
pub struct ClearableSlot {
    pub field38: i32,
    pub pointer_tag: &'static str,
    pub field8: i32,
}
pub fn clear_matching_slot(slot: &mut ClearableSlot, x: i32) {
    if slot.field38 == x {
        slot.field38 = 0;
        slot.pointer_tag = "shared_empty";
        slot.field8 = 1;
    }
}

// 0x007da910: if byte54 set: call the global setter with the nested value
// (manager.record.value); byte54 = 0.
pub fn flush_pending_byte(byte54: &mut u8, nested_value: i32, log: &mut Log) {
    if *byte54 != 0 {
        log.rec("global_set(nested_value)");
        let _ = nested_value;
        *byte54 = 0;
    }
}

// 0x007da940: if field10 == 2 or field10 == 3: call the global setter with
// the nested value; byte54 = 1.
pub fn arm_pending_byte(field10: i32, byte54: &mut u8, nested_value: i32, log: &mut Log) {
    if field10 == 2 || field10 == 3 {
        log.rec("global_set(nested_value)");
        let _ = nested_value;
        *byte54 = 1;
    }
}

// 0x007db5c0: build a temporary smart pointer (null), fill it via the
// getter, return the checker's verdict on it; the temporary's destructor
// decrefs (deleting at zero) on scope exit.
pub fn query_via_temp_pointer(check_result: bool, log: &mut Log) -> bool {
    log.rec("temp_pointer_new(null)");
    log.rec("fill_pointer(temp)");
    log.rec("check_pointer(temp)");
    log.rec("temp_pointer_drop()");
    check_result
}

// 0x007dc270: constructor: fields 04/08/0c/10 = 0, two vectors zero,
// position = shared default, fields 38/3c = 0.
pub struct DualVectorState {
    pub position: [f32; 3],
    pub vec_a: [f32; 3],
    pub vec_b: [f32; 3],
}
pub fn dual_vector_state_new(default_point: [f32; 3]) -> DualVectorState {
    DualVectorState { position: default_point, vec_a: [0.0; 3], vec_b: [0.0; 3] }
}

// 0x007dc2c0: detach: r = owner query; slot = manager.slot80; if slot
// present and slot.field_ec == r, clear it; r.step_b(); sibling call; if
// field10 == 5 or 4, r.extra(); if field10 == 2 and slot present and
// field3c present, slot.rebind(field3c).
pub struct DetachState {
    pub field10: i32,
    pub slot_matches: bool,
    pub has_slot: bool,
    pub has_field3c: bool,
    pub slot_cleared: bool,
}
pub fn detach_current(state: &mut DetachState, log: &mut Log) {
    log.rec("owner_query()");
    if state.has_slot && state.slot_matches {
        state.slot_cleared = true;
    }
    log.rec("current_step_b()");
    log.rec("sibling_a()");
    if state.field10 == 5 || state.field10 == 4 {
        log.rec("current_extra()");
    }
    if state.field10 == 2 && state.has_slot && state.has_field3c {
        log.rec("slot_rebind(field3c)");
    }
}

// 0x007dc330: if the stored value equals the first argument, clear it to 0
// (the other three arguments are unused).
pub fn clear_if_matches(value: &mut i32, a: i32) {
    if *value == a {
        *value = 0;
    }
}

// 0x007dc350: save: base save; write field10 (4,0); save the sub at 0x2c;
// save refs in the order 1c, 14, 24 (note: not offset order); write the
// pointer at 0x3c (class 0).
pub fn save_with_refs(log: &mut Log) {
    log.rec("base_save(stream)");
    log.rec("write(field10,4,0)");
    log.rec("sub2c_save(stream)");
    log.rec("ref1c_save(stream)");
    log.rec("ref14_save(stream)");
    log.rec("ref24_save(stream)");
    log.rec("write_ptr(field3c,0)");
}

// 0x007dc3b0: load search: base load; read field10 (4); load the point at
// 0x2c; load timers in the order 1c, 14, 24; read the form id into
// field3c.
pub fn load_search(log: &mut Log) {
    log.rec("base_load(buffer)");
    log.rec("read(field10,4)");
    log.rec("point2c_load(buffer)");
    log.rec("timer1c_load(buffer)");
    log.rec("timer14_load(buffer)");
    log.rec("timer24_load(buffer)");
    log.rec("read_form(field3c)");
}

// 0x007dc400: rebind reference: run the sibling setter with the flags;
// reference = reference ? lookup-as-object(reference id) : null. (No
// register call in this sibling, unlike 0x007d1a80.)
pub fn rebind_object_reference(has_ref: bool, log: &mut Log) -> bool {
    log.rec("sibling_set(flags)");
    if has_ref {
        log.rec("lookup_form(reference_id)");
        true
    } else {
        false
    }
}

// 0x007dd5b0: constructor: base array default (null, 0, 0); owner = the
// argument; flag = false.
pub struct OwnedArray {
    pub has_owner: bool,
    pub flag: bool,
    pub len: usize,
}
pub fn owned_array_new(has_owner: bool) -> OwnedArray {
    OwnedArray { has_owner, flag: false, len: 0 }
}

// 0x007dd710: save: base save; write the weapon pointer (class 0); write
// the flag byte (1,0).
pub fn save_weapon_and_flag(log: &mut Log) {
    log.rec("base_save(buffer)");
    log.rec("write_ptr(weapon,0)");
    log.rec("write(flag,1,0)");
}

// 0x007dd740: load: base load; resolve the form id through the lookup as
// the weapon; read value14 (1 byte).
pub fn load_weapon_and_value(log: &mut Log) {
    log.rec("base_load(buffer)");
    log.rec("lookup_form(buffer_read_id())");
    log.rec("read(value14,1)");
}

// 0x007dd790: constructor: field10 = the argument; field14 byte = 0.
pub struct ArgAndByte {
    pub field10: i32,
    pub field14: u8,
}
pub fn arg_and_byte_new(x: i32) -> ArgAndByte {
    ArgAndByte { field10: x, field14: 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_and_bytes() {
        let mut s = ClearableSlot { field38: 5, pointer_tag: "", field8: 0 };
        clear_matching_slot(&mut s, 4);
        assert_eq!(s.field38, 5);
        clear_matching_slot(&mut s, 5);
        assert_eq!((s.field38, s.field8), (0, 1));
        let mut log = Log::default();
        let mut b = 1u8;
        flush_pending_byte(&mut b, 9, &mut log);
        assert_eq!(b, 0);
        let mut b2 = 0u8;
        arm_pending_byte(3, &mut b2, 9, &mut log);
        assert_eq!(b2, 1);
        arm_pending_byte(1, &mut b2, 9, &mut log);
        assert_eq!(log.0.len(), 2);
    }

    #[test]
    fn detach_paths() {
        let mut log = Log::default();
        let mut s = DetachState { field10: 2, slot_matches: true, has_slot: true, has_field3c: true, slot_cleared: false };
        detach_current(&mut s, &mut log);
        assert!(s.slot_cleared);
        assert_eq!(log.0.last().unwrap(), &"slot_rebind(field3c)");
        let mut s2 = DetachState { field10: 5, slot_matches: false, has_slot: false, has_field3c: false, slot_cleared: false };
        detach_current(&mut s2, &mut log);
        assert!(log.0.contains(&"current_extra()"));
    }

    #[test]
    fn save_orders_h() {
        let mut log = Log::default();
        save_with_refs(&mut log);
        assert_eq!(log.0[3], "ref1c_save(stream)");
        assert_eq!(log.0[4], "ref14_save(stream)");
        let mut log = Log::default();
        load_search(&mut log);
        assert_eq!(log.0[3], "timer1c_load(buffer)");
        assert_eq!(log.0[4], "timer14_load(buffer)");
    }

    #[test]
    fn misc_h() {
        let mut v = 7;
        clear_if_matches(&mut v, 7);
        assert_eq!(v, 0);
        assert!(query_via_temp_pointer(true, &mut Log::default()));
        assert!(!query_via_temp_pointer(false, &mut Log::default()));
        assert_eq!(arg_and_byte_new(3).field14, 0);
        assert!(!owned_array_new(true).flag);
    }
}
