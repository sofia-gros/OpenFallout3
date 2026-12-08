use fo3_script::reatk_6e_b1d::m01::*;
use std::cell::RefCell;
use std::rc::Rc;

// 006e9720: the constructor really assigns the global to 0 and keeps the
// two initialiser-list workers in the result.
#[test]
fn vv142_audio_system_new_assigns_global_and_workers() {
    struct S;
    impl AudioSeams for S {
        fn link_workers(&mut self) {}
        fn wake_first(&mut self) {}
        fn wake_second(&mut self) {}
        fn current_thread(&mut self) -> u32 { 3 }
        fn register_thread(&mut self, _t: u32) {}
        fn init_in_context(&mut self, _c: i32, _b: u32) {}
        fn startup_service(&mut self) {}
        fn open_menu(&mut self) {}
    }
    let mut global = 12345u32;
    let sys = audio_system_new(1, 2, 1, &mut global, &mut S);
    assert_eq!(global, 0);
    assert_eq!(sys.workers_built, [true, true]);
    let _ = Rc::new(RefCell::new(()));
}
