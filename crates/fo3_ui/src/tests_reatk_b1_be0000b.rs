// Expectations written from the canon trace (MAPPING.md) before the implementation.
use crate::g2a::apply_bindings;
use crate::g2b::{GamepadState, PollDevice, PollState};
use std::cell::RefCell;
use std::rc::Rc;

// ---------- 00be8850: apply_bindings ----------

fn filled(v: u8) -> [u8; 112] {
    [v; 112]
}

#[test]
fn bnd_param_0_block0_and_gap() {
    let mut t = filled(0xaa);
    apply_bindings(&mut t, 0, 0);
    assert_eq!(t[0], 0x11);
    assert_eq!(t[3], 0x20);
    assert_eq!(t[4], 0xff, "index 4 is skipped by block0, stays at reset value");
    assert_eq!(t[5], 0x12);
    assert_eq!(t[14], 0x0f);
    assert_eq!(t[15], 0x14);
    assert_eq!(t[27], 0x2c);
    assert_eq!(t[28], 0xaa, "row 1 untouched for param 0");
    assert_eq!(t[111], 0xaa, "row 3 untouched for param 0");
}

#[test]
fn bnd_param_1_block1() {
    let mut t = filled(0xaa);
    apply_bindings(&mut t, 0, 1);
    assert_eq!(t[32], 0x00);
    assert_eq!(t[34], 0x01);
    assert_eq!(t[41], 0x02);
    assert_eq!(t[28], 0xff, "row 1 reset");
    assert_eq!(t[55], 0xff, "row 1 reset");
    assert_eq!(t[0], 0xaa, "row 0 untouched for param 1");
    assert_eq!(t[56], 0xaa, "row 2 untouched for param 1");
}

#[test]
fn bnd_param_3_block3() {
    let mut t = filled(0xaa);
    apply_bindings(&mut t, 0, 3);
    assert_eq!(t[84], 0x13);
    assert_eq!(t[87], 0x16);
    assert_eq!(t[111], 0x09);
    assert_eq!(t[100], 0x0e);
    assert_eq!(t[101], 0xff, "row 3 reset, unwritten slot");
    assert_eq!(t[83], 0xaa, "row 2 untouched for param 3");
}

#[test]
fn bnd_param_4_all_blocks() {
    let mut t = filled(0xaa);
    apply_bindings(&mut t, 1, 4);
    assert_eq!(t[0], 0x11, "block0");
    assert_eq!(t[32], 0x00, "block1");
    assert_eq!(t[41], 0x02, "block1");
    assert_eq!(t[64], 0x00, "block2 (flags bit0 set)");
    assert_eq!(t[63], 0x02, "block2");
    assert_eq!(t[80], 0x27, "block2");
    assert_eq!(t[84], 0x13, "block3");
    assert_eq!(t[111], 0x09, "block3");
    assert_eq!(t[28], 0xff, "reset gap stays 0xff");
    assert_eq!(t[104], 0xff, "reset gap stays 0xff");
}

#[test]
fn bnd_param_5_reset_only() {
    let mut t = filled(0xaa);
    apply_bindings(&mut t, 1, 5);
    assert!(t.iter().all(|&b| b == 0xff), "param>=4 resets all rows; param 5 applies no block");
}

#[test]
fn bnd_flags_gate_block2() {
    for (flags, applied) in [(0u32, false), (1, true), (2, false), (3, true)] {
        let mut t = filled(0xaa);
        apply_bindings(&mut t, flags, 2);
        if applied {
            assert_eq!(t[64], 0x00, "flags={flags}");
            assert_eq!(t[83], 0x07, "flags={flags}");
        } else {
            assert_eq!(t[64], 0xff, "flags={flags}: row reset only");
            assert_eq!(t[83], 0xff, "flags={flags}: row reset only");
        }
        assert_eq!(t[56], 0xff, "row 2 reset for param 2 regardless of flags");
        assert_eq!(t[0], 0xaa, "row 0 untouched for param 2");
    }
}

// ---------- 00be8fd0: poll_input ----------

struct MockDevice {
    acquire_result: i32,
    fill: u8,
    log: Rc<RefCell<Vec<String>>>,
    name: &'static str,
}

impl PollDevice for MockDevice {
    fn acquire(&mut self) -> i32 {
        self.log.borrow_mut().push(format!("{}:acquire", self.name));
        self.acquire_result
    }
    fn poll(&mut self) {
        self.log.borrow_mut().push(format!("{}:poll", self.name));
    }
    fn get_device_state(&mut self, size: u32, out: &mut [u8]) {
        self.log.borrow_mut().push(format!("{}:get:{}", self.name, size));
        for b in out.iter_mut() {
            *b = self.fill;
        }
    }
}

fn mock(name: &'static str, acquire_result: i32, fill: u8, log: &Rc<RefCell<Vec<String>>>) -> Box<dyn PollDevice> {
    Box::new(MockDevice { acquire_result, fill, log: log.clone(), name })
}

fn pad_query_ok(_user: u32, state: &mut GamepadState) -> i32 {
    state.packet_number = 7;
    state.buttons = 0x1234;
    0
}

#[test]
fn bnd_pad_flag() {
    // query == 0 && flag byte == 0 -> true; previous receives the old current record.
    let mut s = PollState::default();
    s.gamepad_current.packet_number = 3;
    poll_with(&mut s, &mut pad_query_ok);
    assert!(s.gamepad_flag);
    assert_eq!(s.gamepad_previous.packet_number, 3, "copy happens before the query");
    assert_eq!(s.gamepad_current.packet_number, 7);

    // flag byte != 0 -> false
    let mut s = PollState::default();
    s.flag_byte0 = 1;
    poll_with(&mut s, &mut pad_query_ok);
    assert!(!s.gamepad_flag);

    // query != 0 -> false
    let mut s = PollState::default();
    poll_with(&mut s, &mut |_u: u32, _st: &mut GamepadState| -1);
    assert!(!s.gamepad_flag);
}

fn poll_with(s: &mut PollState, q: &mut dyn FnMut(u32, &mut GamepadState) -> i32) {
    crate::g2b::poll_input(s, q);
}

#[test]
fn bnd_count_0_no_keyboard_calls() {
    let log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let mut s = PollState::default();
    poll_with(&mut s, &mut pad_query_ok);
    assert!(log.borrow().is_empty());
}

#[test]
fn bnd_acquire_results_keyboard() {
    for (result, success) in [(-1i32, false), (0, true), (1, true), (2, false)] {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut s = PollState::default();
        s.add_keyboard(mock("kb", result, 0x5a, &log), [0x11; 80]);
        poll_with(&mut s, &mut pad_query_ok);
        let slot = &s.keyboards[0];
        assert_eq!(slot.previous, [0x11; 80], "result={result}: current copied to previous first");
        if success {
            assert_eq!(slot.current, [0x5a; 80], "result={result}");
            assert_eq!(*log.borrow(), vec!["kb:acquire", "kb:poll", "kb:get:80"], "result={result}");
        } else {
            assert_eq!(slot.current, [0u8; 80], "result={result}: zero-filled");
            assert_eq!(*log.borrow(), vec!["kb:acquire"], "result={result}");
        }
    }
}

#[test]
fn bnd_count_2_order() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut s = PollState::default();
    s.add_keyboard(mock("k0", 0, 0x01, &log), [0u8; 80]);
    s.add_keyboard(mock("k1", 0, 0x02, &log), [0u8; 80]);
    poll_with(&mut s, &mut pad_query_ok);
    assert_eq!(
        *log.borrow(),
        vec!["k0:acquire", "k0:poll", "k0:get:80", "k1:acquire", "k1:poll", "k1:get:80"]
    );
    assert_eq!(s.keyboards[0].current, [0x01; 80]);
    assert_eq!(s.keyboards[1].current, [0x02; 80]);
}

#[test]
fn wide_device_paths() {
    // absent: buffers untouched
    let mut s = PollState::default();
    s.wide_current = [0x77; 256];
    s.wide_previous = [0x33; 256];
    poll_with(&mut s, &mut pad_query_ok);
    assert_eq!(s.wide_current, [0x77; 256]);
    assert_eq!(s.wide_previous, [0x33; 256]);

    // present, acquire fails: previous = old current, current zeroed
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut s = PollState::default();
    s.wide_current = [0x77; 256];
    s.wide_device = Some(mock("wide", 2, 0x99, &log));
    poll_with(&mut s, &mut pad_query_ok);
    assert_eq!(s.wide_previous, [0x77; 256]);
    assert_eq!(s.wide_current, [0u8; 256]);
    assert_eq!(*log.borrow(), vec!["wide:acquire"]);

    // present, acquire ok: state read with size 256
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut s = PollState::default();
    s.wide_device = Some(mock("wide", 1, 0x99, &log));
    poll_with(&mut s, &mut pad_query_ok);
    assert_eq!(s.wide_current, [0x99; 256]);
    assert_eq!(*log.borrow(), vec!["wide:acquire", "wide:poll", "wide:get:256"]);
}

#[test]
fn mouse_paths() {
    // absent: previous and tail untouched
    let mut s = PollState::default();
    s.mouse_previous = [9; 5];
    s.mouse_tail = [9; 8];
    poll_with(&mut s, &mut pad_query_ok);
    assert_eq!(s.mouse_previous, [9; 5]);
    assert_eq!(s.mouse_tail, [9; 8]);

    // present, acquire fails: previous copied (LE i32s), tail zeroed, current zeroed
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut s = PollState::default();
    let mut cur = [0u8; 20];
    cur[0..4].copy_from_slice(&(-3i32).to_le_bytes());
    cur[4..8].copy_from_slice(&17i32.to_le_bytes());
    cur[16..20].copy_from_slice(&5i32.to_le_bytes());
    s.mouse_current = cur;
    s.mouse_tail = [9; 8];
    s.mouse_device = Some(mock("mouse", 7, 0x42, &log));
    poll_with(&mut s, &mut pad_query_ok);
    assert_eq!(s.mouse_previous, [-3, 17, 0, 0, 5]);
    assert_eq!(s.mouse_tail, [0; 8]);
    assert_eq!(s.mouse_current, [0u8; 20]);
    assert_eq!(*log.borrow(), vec!["mouse:acquire"]);

    // present, acquire ok: state read with size 20
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut s = PollState::default();
    s.mouse_device = Some(mock("mouse", 0, 0x42, &log));
    poll_with(&mut s, &mut pad_query_ok);
    assert_eq!(s.mouse_current, [0x42; 20]);
    assert_eq!(*log.borrow(), vec!["mouse:acquire", "mouse:poll", "mouse:get:20"]);
}
