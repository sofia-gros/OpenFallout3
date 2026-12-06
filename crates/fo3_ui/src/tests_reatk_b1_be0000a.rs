// Expectations written from the canon trace (MAPPING.md) BEFORE implementation.
use crate::m1::{axis_value, query_button, AxisFields, ButtonStates};
use crate::m2::{binding_query, BindingState};
use crate::m3::{force_control, ForceState};
use crate::m4::{motor_value, set_rumble, RumbleOut};
use crate::m5::{parse_hex_u32, read_colors, ColorReadSeams};

// ---- 00be8410 ----
fn bs(cur: u8, prev: u8) -> ButtonStates {
    let mut s = ButtonStates { current: [0; 256], previous: [0; 256] };
    s.current[7] = cur;
    s.previous[7] = prev;
    s
}
#[test]
fn t8410_modes() {
    assert_eq!(query_button(&bs(0x80, 0), 7, 0), 1);
    assert_eq!(query_button(&bs(0x00, 0x80), 7, 0), 0);
    assert_eq!(query_button(&bs(0x80, 0), 7, 1), 1); // pressed edge
    assert_eq!(query_button(&bs(0x80, 0x80), 7, 1), 0);
    assert_eq!(query_button(&bs(0x00, 0x80), 7, 2), 1); // released edge
    assert_eq!(query_button(&bs(0x80, 0x80), 7, 2), 0);
    assert_eq!(query_button(&bs(0x80, 0), 7, 3), 1); // changed
    assert_eq!(query_button(&bs(0x00, 0x80), 7, 3), 1);
    assert_eq!(query_button(&bs(0x80, 0x80), 7, 3), 0);
    assert_eq!(query_button(&bs(0x00, 0x00), 7, 3), 0);
}
#[test]
fn bnd_mode_range() {
    assert_eq!(query_button(&bs(0x80, 0), 7, -1), 0);
    assert_eq!(query_button(&bs(0x80, 0), 7, 4), 0);
}
#[test]
fn bnd_bit() {
    assert_eq!(query_button(&bs(0x7f, 0), 7, 0), 0);
    assert_eq!(query_button(&bs(0x80, 0), 7, 0), 1);
    assert_eq!(query_button(&bs(0xff, 0), 7, 0), 1);
    // only bit 0x80 matters: low bits set in both -> mode 3 is 0
    assert_eq!(query_button(&bs(0x01, 0x01), 7, 3), 0);
}

// ---- 00be8170 ----
#[test]
fn bnd_axis_index() {
    let f = AxisFields { at_1b24: 111, at_1b28: 222, at_1b2c: 333 };
    assert_eq!(axis_value(&f, 0), 0);
    assert_eq!(axis_value(&f, 1), 111);
    assert_eq!(axis_value(&f, 2), 222);
    assert_eq!(axis_value(&f, 3), 333);
    assert_eq!(axis_value(&f, 4), 0);
    assert_eq!(axis_value(&f, -1), 0);
}

// ---- 00be81c0 ----
fn bind(axis: i32, swap: u32) -> BindingState {
    BindingState { axis_value: axis, swap_field: swap, tail: vec![0u8; 0x70] }
}
#[test]
fn t81c0_modes() {
    let mut s = bind(0, 0);
    s.tail[0x00 + 2] = 0x80; // current for idx 2
    s.tail[0x14 + 2] = 0x00; // previous for idx 2
    assert_eq!(binding_query(&s, 2, 0), 1);
    assert_eq!(binding_query(&s, 2, 1), 1);
    assert_eq!(binding_query(&s, 2, 2), 0);
    assert_eq!(binding_query(&s, 2, 3), 1);
    s.tail[0x14 + 2] = 0x80; // previous now set too
    assert_eq!(binding_query(&s, 2, 1), 0);
    assert_eq!(binding_query(&s, 2, 2), 0); // cur set -> break, prev never reached
    assert_eq!(binding_query(&s, 2, 3), 0);
    assert_eq!(binding_query(&s, 2, 5), 0); // unlisted b
}
#[test]
fn bnd_swap_remap() {
    let mut s = bind(0, 0);
    s.tail[0x00] = 0x80; // idx 0 current
    assert_eq!(binding_query(&s, 0, 0), 1);
    assert_eq!(binding_query(&s, 1, 0), 0);
    let mut s2 = bind(0, 9); // swap field != 0
    s2.tail[0x00] = 0x80;
    assert_eq!(binding_query(&s2, 0, 0), 0); // remapped to idx 1
    assert_eq!(binding_query(&s2, 1, 0), 1); // remapped to idx 0
}
#[test]
fn bnd_extra_byte() {
    let mut s = bind(0, 0);
    s.tail[0x28 + 7] = 5;
    assert_eq!(binding_query(&s, 7, 4), 1);
    s.tail[0x28 + 7] = 0;
    assert_eq!(binding_query(&s, 7, 4), 0);
    // a == 8 never reaches the b==4 branch even with byte set
    let mut s3 = bind(5, 0);
    s3.tail[0x28] = 9;
    assert_eq!(binding_query(&s3, 8, 4), 1); // from axis sign path (5 > 0)
}
#[test]
fn bnd_axis_sign() {
    assert_eq!(binding_query(&bind(-1, 0), 8, 0), 0);
    assert_eq!(binding_query(&bind(-1, 0), 9, 0), 1);
    assert_eq!(binding_query(&bind(0, 0), 8, 0), 0);
    assert_eq!(binding_query(&bind(0, 0), 9, 0), 0);
    assert_eq!(binding_query(&bind(1, 0), 8, 0), 1);
    assert_eq!(binding_query(&bind(1, 0), 9, 0), 0);
}

// ---- 00be9590 ----
fn fs() -> ForceState {
    ForceState::default()
}
#[test]
fn bnd_control_range() {
    let mut s = fs();
    s.controls[0][0x0c] = 3;
    force_control(&mut s, 0x0c);
    assert_eq!(s.keyboard[3], 0x80);
    let mut s2 = fs();
    s2.controls[0][0] = 3;
    force_control(&mut s2, 0x0d);
    assert_eq!(s2.keyboard[3], 0);
    force_control(&mut s2, 0x0e);
    assert_eq!(s2.keyboard[3], 0);
}
#[test]
fn bnd_slot_probes() {
    let mut s = fs();
    s.controls[0][1] = 0xff;
    s.controls[1][1] = 0xff;
    s.controls[2][1] = 0x05; // joystick button 5 via slot 2
    force_control(&mut s, 1);
    assert_eq!(s.joy_buttons[5], 0x80);
    let mut s2 = fs();
    s2.controls[0][1] = 0xff;
    s2.controls[1][1] = 0xff;
    s2.controls[2][1] = 0xff;
    force_control(&mut s2, 1);
    assert_eq!(s2.joy_buttons[0xff.min(31) as usize], 0);
    assert!(s2.slot3_calls.is_empty());
}
#[test]
fn t9590_mouse_swap() {
    let mut s = fs();
    s.controls[0][2] = 0xff;
    s.controls[1][2] = 0;
    s.swap_mouse = 1;
    force_control(&mut s, 2);
    assert_eq!(s.mouse_buttons[1], 0x80); // swapped 0 -> 1
    assert_eq!(s.mouse_buttons[0], 0);
    let mut s2 = fs();
    s2.controls[0][2] = 0xff;
    s2.controls[1][2] = 1;
    s2.swap_mouse = 0;
    force_control(&mut s2, 2);
    assert_eq!(s2.mouse_buttons[1], 0x80); // no swap
    let mut s3 = fs();
    s3.controls[0][2] = 0xff;
    s3.controls[1][2] = 2;
    s3.swap_mouse = 1;
    force_control(&mut s3, 2);
    assert_eq!(s3.mouse_buttons[2], 0x80); // other buttons untouched by swap
}
#[test]
fn t9590_forced_slot3() {
    let mut s = fs();
    s.controls[0][3] = 0xff;
    s.controls[1][3] = 0xff;
    s.controls[2][3] = 0xff;
    s.controls[3][3] = 0x42;
    s.force_slot3 = true;
    // slot probes: slot0 ff -> 1, slot1 ff -> 2, slot2 ff -> return happens BEFORE
    // the global flag is applied, so no call is expected here.
    force_control(&mut s, 3);
    assert!(s.slot3_calls.is_empty());
    let mut s2 = fs();
    s2.controls[0][3] = 9;
    s2.controls[3][3] = 0x42;
    s2.force_slot3 = true;
    force_control(&mut s2, 3);
    assert_eq!(s2.slot3_calls, vec![0x42]);
    assert_eq!(s2.keyboard[9], 0); // keyboard write was skipped by slot override
}
#[test]
fn bnd_joy_split() {
    let mut s = fs();
    s.controls[0][4] = 0xff;
    s.controls[1][4] = 0xff;
    s.controls[2][4] = 0x1f;
    force_control(&mut s, 4);
    assert_eq!(s.joy_buttons[31], 0x80);
    let mut s2 = fs();
    s2.controls[0][4] = 0xff;
    s2.controls[1][4] = 0xff;
    s2.controls[2][4] = 0x20;
    s2.joy_axis[0] = -1;
    force_control(&mut s2, 4);
    assert_eq!(s2.joy_axis[0], 0);
    let mut s3 = fs();
    s3.controls[0][4] = 0xff;
    s3.controls[1][4] = 0xff;
    s3.controls[2][4] = 0x22;
    s3.joy_axis[0] = -1;
    force_control(&mut s3, 4);
    assert_eq!(s3.joy_axis[0], 9000);
}
#[test]
fn bnd_axis_delta() {
    let run = |prev: i32, byte: u8| -> i32 {
        let mut s = fs();
        s.controls[0][4] = 0xff;
        s.controls[1][4] = 0xff;
        s.controls[2][4] = byte;
        s.joy_axis[0] = prev;
        force_control(&mut s, 4);
        s.joy_axis[0]
    };
    assert_eq!(run(18000, 0x22), 13500); // delta 9000 -> 9000 + 4500
    assert_eq!(run(27000, 0x20), 31500); // delta 27000 -> 31500
    assert_eq!(run(-4500, 0x21), 0); // delta -9000 -> 4500 + (-4500)
    assert_eq!(run(17999, 0x22), 9000); // delta 8999 -> unchanged
    assert_eq!(run(18001, 0x22), 9000); // delta 9001 -> unchanged
    assert_eq!(run(-1, 0x22), 9000); // prev -1 -> no adjustment
}

// ---- 00be9c50 ----
fn rum(enabled: bool, force: bool, ca: i32, cb: i32, l: f32, r: f32) -> RumbleOut {
    let mut out = RumbleOut::default();
    set_rumble(enabled, force, ca, cb, l, r, 10, 20, 30, 0x5a, true, &mut out);
    out
}
#[test]
fn bnd_queue_gate() {
    assert!(rum(false, true, 0, 0, 0.5, 0.5).enqueued.is_empty());
    assert!(rum(true, false, 1, 0, 0.5, 0.5).enqueued.is_empty());
    assert!(rum(true, false, 0, 1, 0.5, 0.5).enqueued.is_empty());
    assert_eq!(rum(true, false, 0, 0, 0.5, 0.5).enqueued.len(), 2);
    assert_eq!(rum(true, true, 3, 4, 0.5, 0.5).enqueued.len(), 2);
}
#[test]
fn t9c50_event_order() {
    let out = rum(true, true, 0, 0, 0.5, 1.0);
    // first enqueue: queue arg 1 with RIGHT time; second: arg 0 with LEFT time
    assert_eq!(out.enqueued[0].0, 1);
    assert_eq!(out.enqueued[0].1.time, 65535);
    assert_eq!(out.enqueued[1].0, 0);
    assert_eq!(out.enqueued[1].1.time, 32767);
    let e = out.enqueued[0].1;
    assert_eq!((e.a, e.b, e.value, e.state, e.next, e.prev), (10, 20, 30, 0x5a, 0, 0));
    assert_eq!(out.device_calls, vec![[32767u16, 65535u16]]);
}
#[test]
fn bnd_motor() {
    assert_eq!(motor_value(1.5), 32766);
    assert_eq!(motor_value(1.0), 65535);
    assert_eq!(motor_value(2.0), 65535);
    assert_eq!(motor_value(0.0), 0);
    assert_eq!(motor_value(0.5), 32767);
}
#[test]
fn bnd_time() {
    let out = rum(true, true, 0, 0, 0.0, 0.5);
    assert_eq!(out.enqueued[1].1.time, 0);
    assert_eq!(out.enqueued[0].1.time, 32767);
}

// ---- 00be8e80 ----
const KEYS: [&str; 28] = [
    "k0", "k1", "k2", "k3", "k4", "k5", "k6", "k7", "k8", "k9", "k10", "k11", "k12",
    "k13", "k14", "k15", "k16", "k17", "k18", "k19", "k20", "k21", "k22", "k23", "k24",
    "k25", "k26", "k27",
];
fn seams(config_byte: u8, dir: Option<&'static str>) -> ColorReadSeams<'static> {
    ColorReadSeams {
        base: "BASE",
        mid: "\\MID",
        dir_suffix: "\\SUF",
        file_suffix: "\\FILE",
        config_byte,
        dir,
        keys: KEYS,
    }
}
#[test]
fn bnd_config_branch() {
    let out = read_colors(&seams(0, Some("DIR")), |_, _| None);
    assert_eq!(out.path, "BASE\\FILE");
    assert!(out.dir_created.is_none());
    let out2 = read_colors(&seams(1, None), |_, _| None);
    assert_eq!(out2.path, "BASE\\FILE");
    assert!(out2.dir_created.is_none());
    let out3 = read_colors(&seams(1, Some("DIR")), |_, _| None);
    assert_eq!(out3.path, "BASE\\MIDDIR\\SUF\\FILE");
    assert_eq!(out3.dir_created.as_deref(), Some("BASE\\MIDDIR\\SUF"));
}
#[test]
fn colour_full() {
    let out = read_colors(&seams(0, None), |key, _| {
        if key == "k27" {
            Some("010203".to_string())
        } else {
            None
        }
    });
    assert_eq!((out.red[27], out.green[27], out.blue[27]), (0x01, 0x02, 0x03));
    assert_eq!((out.red[0], out.green[0], out.blue[0]), (0, 0, 0));
}
#[test]
fn bnd_strtoul() {
    assert_eq!(parse_hex_u32(""), 0);
    assert_eq!(parse_hex_u32("ff8000"), 0xff8000);
    assert_eq!(parse_hex_u32("0x1a2b3c"), 0x1a2b3c);
    assert_eq!(parse_hex_u32("  10zz"), 0x10);
    assert_eq!(parse_hex_u32("fffffffff"), u32::MAX);
    assert_eq!(parse_hex_u32("-1"), u32::MAX);
    // a successful read of empty text still writes zeros over prior content
    let out = read_colors(&seams(0, None), |_, _| Some(String::new()));
    assert_eq!((out.red[3], out.green[3], out.blue[3]), (0, 0, 0));
    let out2 = read_colors(&seams(0, None), |_, _| Some("ff8000".to_string()));
    assert_eq!((out2.red[3], out2.green[3], out2.blue[3]), (0xff, 0x80, 0x00));
}
