use crate::big_b::*;
use std::collections::VecDeque;

fn maker(w: u32, h: u32) -> SceneMaker {
    SceneMaker {
        depth: 7.5,
        aspect: 0.0,
        buffer_size: Some((w, h)),
        next_graph_id: 42,
        events: vec![],
    }
}

#[test]
fn scene_1280x960_orthographic() {
    let mut m = maker(1280, 960);
    let g = m.create_graph(None, "ui", false);
    assert_eq!(g.id, 42);
    assert!((m.aspect - 1.0).abs() < 1e-6);
    let f = g.frustum.unwrap();
    assert!((f.right - 1280.0).abs() < 0.01);
    assert_eq!(f.top, 960.0);
    assert_eq!(f.far, 10000.0);
    assert!(f.orthographic);
    assert_eq!(g.camera_translate, Some((-640.0, 0.0, -480.0)));
    assert_eq!(g.rotation[0], [0.0, 0.0, 1.0]);
    assert!(m.events.iter().any(|e| e == "name:InterfaceManager: Main Root"));
    assert!(m.events.iter().any(|e| e == "name:InterfaceManager: Cursor Root"));
    assert_eq!(m.events.first().map(|s| s.as_str()), Some("memory_scope"));
}

#[test]
fn scene_1920x1080_aspect() {
    let mut m = maker(1920, 1080);
    let g = m.create_graph(None, "ui", true);
    let f = g.frustum.unwrap();
    assert!((f.right - 1706.667).abs() < 0.01, "right={}", f.right);
    assert!(m.events.iter().any(|e| e == "setup_perspective:35"));
    assert!(!m.events.iter().any(|e| e.starts_with("create_main_root")));
}

#[test]
fn scene_missing_buffer_nan() {
    let mut m = maker(0, 0);
    m.buffer_size = None;
    let g = m.create_graph(None, "ui", false);
    assert!(g.frustum.unwrap().right.is_nan());
}

fn action(entry: Option<Entry>) -> MenuAction {
    MenuAction {
        flag24: true,
        key28: 9,
        has_inventory: true,
        entry,
        state_check_results: VecDeque::from(vec![-1, -1]),
        lookup_form_zero: Form { id: 999, type_id: 0, byte_f4: 0 },
        counter_count: 0,
        counter_max: 1,
        message_text: "full".into(),
        events: vec![],
    }
}
fn entry(type_id: u8, byte: u8, check: bool) -> Entry {
    Entry {
        form: Form { id: 5, type_id, byte_f4: byte },
        extra_first: Some(77),
        check_zero: check,
        ranged_count: 7,
    }
}

#[test]
fn ranged_gun_byte11_add_a_count7() {
    let mut a = action(Some(entry(0x28, 11, false)));
    a.run();
    assert!(a.events.iter().any(|e| e == "add_a:5:7:Some(77)"), "{:?}", a.events);
    assert_eq!(a.events.last().map(|s| s.as_str()), Some("pool_release"));
}

#[test]
fn small_gun_byte5_count1_add_b() {
    let mut a = action(Some(entry(0x28, 5, true)));
    a.run();
    assert!(a.events.iter().any(|e| e == "add_b:5:1:Some(77)"), "{:?}", a.events);
}

#[test]
fn type18_state_active_returns_after_one_check() {
    let mut a = action(Some(entry(0x18, 0, false)));
    a.state_check_results = VecDeque::from(vec![0, 0]);
    a.run();
    assert_eq!(a.events.iter().filter(|e| *e == "state_check").count(), 1);
    assert!(!a.events.iter().any(|e| e.starts_with("add_")));
}

#[test]
fn type28_state_active_returns_after_two_checks() {
    let mut a = action(Some(entry(0x28, 11, false)));
    a.state_check_results = VecDeque::from(vec![-1, 0]);
    a.run();
    assert_eq!(a.events.iter().filter(|e| *e == "state_check").count(), 2);
    assert!(!a.events.iter().any(|e| e.starts_with("add_")));
}

#[test]
fn cap_reached_shows_message_only() {
    let mut e = entry(0x30, 0, false);
    e.form = Form { id: 999, type_id: 0x30, byte_f4: 0 };
    let mut a = action(Some(e));
    a.counter_count = 3;
    a.counter_max = 3;
    a.run();
    assert!(a.events.iter().any(|x| x == "message:full:2"), "{:?}", a.events);
    assert!(!a.events.iter().any(|x| x.starts_with("add_")));
}

#[test]
fn flag24_false_returns_early() {
    let mut a = action(Some(entry(0x28, 11, false)));
    a.flag24 = false;
    a.run();
    assert_eq!(a.events, vec!["get_inventory", "get_entry:9"]);
}

#[test]
fn gun_ranges() {
    assert!(is_gun(3) && is_gun(12) && !is_gun(13) && !is_gun(2));
    assert!(is_small(9) && !is_small(10));
}
