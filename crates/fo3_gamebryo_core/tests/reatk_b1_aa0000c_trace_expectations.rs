//! トレースだけから書いた期待値 (実装前に原典本体の計算手順から導出)。
use fo3_gamebryo_core::reatk_b1_aa0000c::m01::*;
use fo3_gamebryo_core::reatk_b1_aa0000c::m02::*;
use fo3_gamebryo_core::reatk_b1_aa0000c::m03::*;
use fo3_gamebryo_core::reatk_b1_aa0000c::m05::*;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn create_node_order() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let mut create = || {
        l.borrow_mut().push("create");
        77u32
    };
    let l = log.clone();
    let mut init = |id: u32, arg: i32| {
        l.borrow_mut().push(if id == 77 && arg == 5 { "init" } else { "bad" });
    };
    let l = log.clone();
    let mut fin = |id: u32| {
        l.borrow_mut().push(if id == 77 { "final" } else { "bad" });
    };
    assert_eq!(create_node(5, &mut create, &mut init, &mut fin), 77);
    assert_eq!(*log.borrow(), vec!["create", "init", "final"]);
}

#[test]
fn load_spawn_loads_when_zero() {
    let mut load = |a: u32, b: u32, c: u32| {
        assert_eq!((a, b, c), (9, 0, 0x2800));
        42u32
    };
    let mut fill = |_b: &mut [u8; 260], _a: u32| {};
    let mut release = |_b: &mut [u8; 260]| {};
    let mut check = |id: u32| id == 42;
    let mut destroyed = Vec::new();
    let mut destroy = |id: u32, f: i32| destroyed.push((id, f));
    assert!(load_spawn(9, 0, &mut load, &mut fill, &mut release, &mut check, &mut destroy));
    assert_eq!(destroyed, vec![(42, 1)]);
}

#[test]
fn load_spawn_zero_result_is_false() {
    let mut load = |_a: u32, _b: u32, _c: u32| 0u32;
    let mut fill = |_b: &mut [u8; 260], _a: u32| panic!("must not fill");
    let mut release = |_b: &mut [u8; 260]| {};
    let mut check = |_id: u32| true;
    let mut destroy = |_id: u32, _f: i32| panic!("must not destroy");
    assert!(!load_spawn(9, 0, &mut load, &mut fill, &mut release, &mut check, &mut destroy));
}

#[test]
fn state_result_mapping() {
    assert_eq!(state_result(0), 3);
    assert_eq!(state_result(6), 1);
    assert_eq!(state_result(2), 4);
}

#[test]
fn reg_setting_string_type_renames_and_sets() {
    let mut setting = RegSetting { value: 0, name: Some("Alpha".to_string()) };
    let mut key = Some(3u32);
    let mut open = |_k: &mut Option<u32>, _a: i32| panic!("must not open");
    let mut close = || panic!("must not close");
    let mut size_of = || 55u32;
    let mut state_of = |_n: &str| 6i32;
    let mut query = |name: &str, string_mode: bool, size: &mut u32| {
        assert_eq!(name, "slpha");
        assert!(string_mode);
        assert_eq!(*size, 0x104);
        RegOutcome { status: 0, reg_type: 1, text: "v".to_string(), value: 0 }
    };
    let mut set = String::new();
    let mut set_string = |t: &str| set = t.to_string();
    assert!(read_reg_setting(&mut setting, &mut key, &mut open, &mut close, &mut size_of, &mut state_of, &mut query, &mut set_string));
    assert_eq!(set, "v");
}

#[test]
fn merge_nav_adjusts_marked() {
    let mut this = NavData {
        elems: vec![Elem::default(); 4],
        elem_capacity: 10,
        entry_capacity: 10,
        entry_count: 2,
        elem_count: 1,
        ..Default::default()
    };
    this.entries = vec![[0; 25]; 4];
    let mut other = NavData {
        elems: vec![Elem::default(); 2],
        entry_count: 1,
        elem_count: 2,
        ..Default::default()
    };
    other.entries = vec![[0; 25]; 2];
    other.elems[0].field0 = 7;
    other.elems[1].field0 = 99;
    other.entries[0][0] = 5;
    let mut grow_e = |v: &mut Vec<Elem>, cap: i32, _b: bool| {
        v.resize(cap as usize, Elem::default());
    };
    let mut grow_n = |v: &mut Vec<Entry>, cap: i32, _b: bool| {
        v.resize(cap as usize, [0; 25]);
    };
    merge_nav(&mut this, &other, &mut grow_e, &mut grow_n);
    // 種別7の次要素 field0 へ自エントリ数 2 が加わる。
    assert_eq!(this.elems[2].field0, 99 + 2);
    assert_eq!(this.elem_count, 3);
    assert_eq!(this.entry_count, 3);
    assert_eq!(this.entries[2][0], 5);
    assert_eq!(this.flag0, 0);
}

#[test]
fn decision_tree_walk() {
    // 種別7 -> 真で 2 番へ、種別2 が終端。
    let nodes = vec![
        DecisionNode { node_type: 7, true_index: 2, false_index: 3 },
        DecisionNode { node_type: 0, true_index: 0, false_index: 0 },
        DecisionNode { node_type: 2, true_index: 0, false_index: 0 },
        DecisionNode { node_type: 3, true_index: 0, false_index: 0 },
    ];
    let volumes = vec![55u32];
    let mut bounds = || true;
    let mut point = |v: u32| v == 55;
    let mut contains = |_v: u32| true;
    assert!(eval_decision_tree(false, &nodes, &volumes, 0, &mut bounds, &mut point, &mut contains));
    let mut point2 = |_v: u32| false;
    assert!(!eval_decision_tree(false, &nodes, &volumes, 0, &mut bounds, &mut point2, &mut contains));
}

#[test]
fn decision_tree_bounds_short_circuit() {
    let nodes: Vec<DecisionNode> = vec![];
    let volumes: Vec<u32> = vec![];
    let mut bounds = || false;
    let mut point = |_v: u32| panic!("must not run");
    let mut contains = |_v: u32| true;
    assert!(!eval_decision_tree(false, &nodes, &volumes, 0, &mut bounds, &mut point, &mut contains));
    // skip_bounds=true なら検査なしで真。
    let mut bounds2 = || panic!("must not run");
    assert!(eval_decision_tree(true, &nodes, &volumes, 0, &mut bounds2, &mut point, &mut contains));
}

#[test]
fn color_modifier_phases() {
    let m = ColorModifier {
        color1: Color { r: 0.0, g: 0.0, b: 0.0, a: 0.0 },
        color2: Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 },
        color3: Color { r: 0.0, g: 0.0, b: 0.0, a: 0.0 },
        fade_in_percent: 0.5,
        fade_out_percent: 0.0,
        color1_end: 0.25,
        color2_start: 0.75,
        color2_end: 0.8,
        color3_start: 0.9,
    };
    let mut colors = vec![Color::default(); 3];
    let infos = vec![
        ParticleInfo { x_value: 0.0, y_value: 1.0 },
        ParticleInfo { x_value: 0.5, y_value: 1.0 },
        ParticleInfo { x_value: 1.0, y_value: 1.0 },
    ];
    apply_color_modifier(&m, &mut colors, &infos);
    assert_eq!(colors[0].r, 0.0);
    assert_eq!(colors[0].a, 0.0); // フェードイン 0/0.5 -> 色1のa
    assert_eq!(colors[1].r, 0.5); // 区間補間 (0.5-0.25)/0.5
    assert_eq!(colors[1].a, 1.0);
    assert_eq!(colors[2].r, 0.0); // 色3
    assert_eq!(colors[2].a, 1.0);
}

#[test]
fn owners_equal_leftover() {
    let a = ListOwner { list: vec![1, 2], ..Default::default() };
    let b = ListOwner { list: vec![1], ..Default::default() };
    let mut base = |_id: u32| true;
    let mut child = |_x: u32, _y: u32| true;
    assert!(!owners_equal(&a, &b, 1, 2, &mut base, &mut child));
    let c = ListOwner { list: vec![1, 2], ..Default::default() };
    assert!(owners_equal(&a, &c, 1, 2, &mut base, &mut child));
}

#[test]
fn query_chain_skips_groups_when_d8_zero() {
    let chain = QueryChain { owner_object: 1, groups: vec![2, 3], field_d8: 0 };
    let mut calls = Vec::new();
    let mut q = |id: u32, _a: i32| {
        calls.push(id);
        0i32
    };
    assert_eq!(query_chain_a(&chain, 7, &mut q), 0);
    assert_eq!(calls, vec![1]);
}

#[test]
fn query_chain_group_overwrite_and_stop() {
    let chain = QueryChain { owner_object: 1, groups: vec![2, 3, 4], field_d8: 1 };
    let mut q = |id: u32, _a: i32| match id {
        1 => 0,
        2 => 5,
        3 => 1,
        _ => 9,
    };
    assert_eq!(query_chain_b(&chain, 7, &mut q), 1);
}
