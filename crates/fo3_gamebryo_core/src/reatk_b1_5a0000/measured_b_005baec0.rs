// ---- 0x005baec0: form flag propagation ------------------------------------
// Trace: if bit 11 set, set flag 0x10 on the linked object; then if bit 5
// set, read the manager object's bit 1, run the reset routine, and write
// that value back as the manager flag; otherwise run the alternate routine.
pub trait FlagPropSeams {
    fn linked_object(&mut self) -> usize;
    fn set_flags_on(&mut self, object: usize, flags: u32);
    fn manager_test_bit1(&mut self) -> bool;
    fn reset_routine(&mut self, arg: i32);
    fn manager_set_flag(&mut self, value: bool);
    fn alternate_routine(&mut self);
}

// 0x005baec0
pub fn propagate_flags<S: FlagPropSeams>(flags: u32, seams: &mut S) {
    if flags & (1 << 11) != 0 {
        let obj = seams.linked_object();
        seams.set_flags_on(obj, 0x10);
    }
    if flags & (1 << 5) != 0 {
        let value = seams.manager_test_bit1();
        seams.reset_routine(0);
        seams.manager_set_flag(value);
    } else {
        seams.alternate_routine();
    }
}

