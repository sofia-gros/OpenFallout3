//! shadowscenelight.cpp 向け B055 テスト（共有 b055_tests.rs から MG-11 が verbatim 抽出）。

use crate::b055_shadow_light::*;
use crate::b055_shadow_list::*;

#[test]
fn pop_front_back_order() {
    let mut l: RefList<i32> = RefList::default();
    l.push_back(10);
    l.push_back(20);
    l.push_back(30);
    assert_eq!(l.pop_front(), Some(10));
    assert_eq!(l.pop_back(), Some(30));
    assert_eq!(l.count, 1);
    assert_eq!(l.pop_front(), Some(20));
    assert_eq!(l.count, 0);
}

#[test]
fn remove_at_middle_and_element() {
    let mut l: RefList<i32> = RefList::default();
    for v in [1, 2, 3] { l.push_back(v); }
    let pos = l.find_pos(&2);
    let mut p = pos;
    assert_eq!(l.remove_at(&mut p), Some(2));
    assert_eq!(l.count, 2);
    assert_eq!(l.remove_element(&99), Some(99));
    assert_eq!(l.remove_element(&3), Some(3));
}

#[test]
fn activate_pending_moves_last() {
    let mut m: MultiBoundLists<i32> = MultiBoundLists::default();
    m.pending.push_back(1);
    m.pending.push_back(2);
    assert_eq!(m.activate_pending(), Some(2));
    assert_eq!(m.active, vec![2]);
    let mut empty: MultiBoundLists<i32> = MultiBoundLists::default();
    assert_eq!(empty.activate_pending(), None);
}

#[test]
fn scalar_deleting_and_arg_store() {
    let log = std::cell::RefCell::new(Vec::new());
    let r = scalar_deleting_destructor(7, 1, 0x250, |_| log.borrow_mut().push("destroy"), |_, s| {
        assert_eq!(s, 0x250);
        log.borrow_mut().push("free");
    });
    assert_eq!(r, 7);
    assert_eq!(log.borrow().as_slice(), ["destroy", "free"]);
    let mut store = ArgStore::default();
    store.set_first(-5);
    store.set_second(9);
    assert_eq!((store.first, store.second), (-5, 9));
}

#[test]
fn attenuation_cases() {
    let light = LightSample { position: [0.0; 3], color: [0.2, 0.5, 0.3], dimmer: 2.0, radius: 10.0 };
    let mut stored = 0.0;
    assert_eq!(compute_light_attenuation(&mut stored, Some(&light), true, 0, false, [0.0; 3]), 0.0);
    assert_eq!(compute_light_attenuation(&mut stored, Some(&light), false, 1, false, [0.0; 3]), 0.0);
    // 距離なし: max(0.4,1.0,0.6)*1 = 1.0
    assert_eq!(compute_light_attenuation(&mut stored, Some(&light), false, 0, false, [3.0, 4.0, 0.0]), 1.0);
    // 距離あり: length=5, d=0.5, 係数=0.75, *1.0 = 0.75
    let v = compute_light_attenuation(&mut stored, Some(&light), false, 0, true, [3.0, 4.0, 0.0]);
    assert!((v - 0.75).abs() < 1e-6);
}

#[test]
fn shader_range_and_face_bit() {
    assert!(!is_shader_prop_in_range(0));
    assert!(is_shader_prop_in_range(1));
    assert!(is_shader_prop_in_range(11));
    assert!(!is_shader_prop_in_range(12));
    assert_eq!([face_bit(0), face_bit(1), face_bit(2), face_bit(3), face_bit(4), face_bit(5)], [1, 2, 4, 8, 16, 32]);
}

#[test]
fn shadow_defaults_and_translation() {
    let d = shadow_scene_light_defaults(100.0);
    assert_eq!(d.param2, 1.0);
    assert_eq!(d.shadow_light_data, 1.0);
    assert!(!d.flag1);
    assert_eq!(d.spotlight_parameter, 100.0);
    let t = shadow_matrix_translation([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], [2.0, 3.0, 4.0]);
    assert_eq!(t, [-4.0, -3.0, -2.0]);
}
