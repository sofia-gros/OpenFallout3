//! Module group F: four drafted functions from the 0x005a0000 staging file.
//! Hex addresses in comments are evidence pointers to the canon bodies.

// ---- 0x005a0140: guarded actor-value adjustment ----------------------------------
// Trace: a TLS scope sets the global codex value to 30 for the duration
// (restored on exit, modelled by the seam scope call order); when the
// global table exists and the checker object's enabled flag is set, and
// (the value is not > 0 or the membership test passes), adjust through the
// table and run the post routine with (value, arg).
pub trait AdjustSeams {
    fn tls_enter(&mut self);
    fn tls_exit(&mut self);
    fn table_exists(&mut self) -> bool;
    fn checker_enabled(&mut self) -> bool;
    fn membership(&mut self) -> bool;
    fn table_adjust(&mut self, value: f32);
    fn post_routine(&mut self, value: &mut f32, arg: i32);
}

// 0x005a0140
pub fn adjust_actor_value<S: AdjustSeams>(value: &mut f32, arg: i32, seams: &mut S) {
    seams.tls_enter();
    if seams.table_exists() && seams.checker_enabled() {
        if !(*value > 0.0) || seams.membership() {
            seams.table_adjust(*value);
            seams.post_routine(value, arg);
        }
    }
    seams.tls_exit();
}

