//! トレース期待値その1（m01〜m02）。正典本体のトレースだけから先に確定。
use fo3_gamebryo_core::reatk_b1_680000a::m01::*;
use fo3_gamebryo_core::reatk_b1_680000a::m02::*;
use std::cell::RefCell;

#[test]
fn effect_start_sets_fields_and_sound_gate() {
    let mut s = EffectState::default();
    let log = RefCell::new(Vec::new());
    effect_start(&mut s, 1.0, 2.0, 0.5, 700, true, &mut || 0u32, &mut || log.borrow_mut().push("sound"));
    assert!(s.active);
    assert_eq!((s.m54, s.m58, s.m5c, s.start), (1.0, 2.0, 2.0, 700.0));
    assert_eq!(log.borrow().len(), 1); // chance 0 <= 0.5
    let mut s2 = EffectState::default();
    effect_start(&mut s2, 1.0, 2.0, 0.5, 700, false, &mut || 0u32, &mut || log.borrow_mut().push("x"));
    assert_eq!(log.borrow().len(), 1); // sound_enabled=false で鳴らない
}

#[test]
fn camera_matrix_from_column() {
    let m = camera_matrix([1.0, 2.0, 3.0]);
    assert_eq!(m[0], [13.0, -2.0, -3.0]); // y*y+z*z=4+9, -x*y, -x*z
    assert_eq!(m[1], [-2.0, 10.0, -6.0]);
    assert_eq!(m[2], [-3.0, -6.0, 5.0]);
}

#[test]
fn owner_destroy_order() {
    let log = RefCell::new(Vec::new());
    let mut o = OwnerDtor { root: Some(1), target: Some(2) };
    owner_destroy(&mut o, &mut |e| log.borrow_mut().push(e));
    assert_eq!(*log.borrow(), vec!["root_clear", "target_destroy", "array_free"]);
    assert!(o.root.is_none());
}

#[test]
fn start_refresh_notify_gate() {
    let log = RefCell::new(Vec::new());
    start_menu_refresh(true, false, false, &mut |e| log.borrow_mut().push(e));
    assert_eq!(*log.borrow(), vec!["service_refresh", "pre", "notify"]);
    let log2 = RefCell::new(Vec::new());
    start_menu_refresh(false, true, false, &mut |e| log2.borrow_mut().push(e));
    assert_eq!(*log2.borrow(), vec!["pre"]);
}

#[test]
fn menu_pulse_alpha_and_angle() {
    let log = RefCell::new(Vec::new());
    // period=2*1000=2000, random=0 -> offset=-2000*0.5=-1000, time=max(0.5,0)=0.5
    // angle = 10 - (0.5-1000)/1000*2 = 10+1.999=11.999, alpha: 0<0.5<1 -> 1.0
    menu_pulse(2.0, 0, 0.5, 0.5, 2.0, 10.0, 3.0, &mut |_| 9.0, &mut |e| log.borrow_mut().push(e.to_string()));
    let l = log.borrow();
    assert!(l.iter().any(|e| e == "alpha=1"));
    assert!(l.iter().any(|e| e.starts_with("bounds(1,11.999")));
}

#[test]
fn find_item_setting_walk() {
    let nodes = [
        ItemStep::Item { id: 1, has_target: true },
        ItemStep::Empty,
        ItemStep::Item { id: 2, has_target: true },
    ];
    assert_eq!(find_item_setting(&nodes, 2, &|_| 5.0), None); // Empty で打ち切り(return)
    assert_eq!(find_item_setting(&nodes, 1, &|id| id as f32), Some(1.0));
    let nodes2 = [ItemStep::Item { id: 3, has_target: false }];
    assert_eq!(find_item_setting(&nodes2, 3, &|_| 5.0), None); // target 無し
}

#[test]
fn mode_value_cases() {
    let log = RefCell::new(Vec::new());
    let interp = |f: f32, _a: f32, _b: f32, _c: f64, _d: f64| f * 100.0;
    let step = |f: f32, _a: f32, _b: f32, _c: f64, _d: f64| f * 50.0;
    // mode4: fraction=1-0.25=0.75 -> interp=75
    assert_eq!(mode_value(4, 0.25, 1.0, 2.0, 3.0, &interp, &step, &mut |e| log.borrow_mut().push(e.to_string())), 75);
    // mode0: 100
    assert_eq!(mode_value(0, 0.25, 1.0, 2.0, 3.0, &interp, &step, &mut |e| log.borrow_mut().push(e.to_string())), 100);
    // 未知 mode: 0
    assert_eq!(mode_value(9, 0.25, 1.0, 2.0, 3.0, &interp, &step, &mut |e| log.borrow_mut().push(e.to_string())), 0);
}

#[test]
fn player_label_gate() {
    let log = RefCell::new(Vec::new());
    player_label(true, true, "nm", "lb", 7, &|a, b, c| format!("{a}|{b}|{c}"), &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["text=nm|lb|7".to_string(), "level=7".to_string()]);
    let log2 = RefCell::new(Vec::new());
    player_label(false, true, "nm", "lb", 7, &|a, b, c| format!("{a}|{b}|{c}"), &mut |e| log2.borrow_mut().push(e.to_string()));
    assert!(log2.borrow().is_empty());
}

#[test]
fn clear_global_list_counts() {
    let mut entries = vec![ListEntry { items: vec![1, 2] }, ListEntry { items: vec![3] }];
    let (items, freed) = clear_global_list(&mut entries);
    assert_eq!((items, freed), (3, 2));
    assert!(entries.is_empty());
}

#[test]
fn add_item_record_paths() {
    let mut recs: Vec<Record> = Vec::new();
    let item = ItemRec { key: 5, delta: 3, value: 9, setting_flags: 0, type_flags: 2 };
    add_item_record(&mut recs, Some(&item), &mut |_| None);
    assert_eq!(recs.len(), 1);
    assert_eq!((recs[0].key, recs[0].count, recs[0].value), (5, 3, 9)); // !bit1(setting) で value 設定
    add_item_record(&mut recs, Some(&item), &mut |_| Some(0));
    assert_eq!(recs[0].count, 6); // 既存へ加算
    let neg = ItemRec { key: 6, delta: 4, value: 1, setting_flags: 4, type_flags: 0 };
    add_item_record(&mut recs, Some(&neg), &mut |_| None);
    assert_eq!((recs[1].key, recs[1].count), (-1, -4)); // type bit1 無しで key=-1、setting bit2 で負転
    add_item_record(&mut recs, None, &mut |_| None);
    assert_eq!(recs.len(), 2);
}

#[test]
fn group_message_named_and_status() {
    let mut groups: Vec<GroupMsg> = Vec::new();
    group_message(&mut groups, 11, 22, "grp", 33, "def", true);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].named_defs, vec![(33, "def".to_string())]);
    group_message(&mut groups, 11, 22, "grp", 33, "def", true); // 重複は追加しない
    assert_eq!(groups[0].named_defs.len(), 1);
    group_message(&mut groups, 11, 22, "grp", 44, "def", false);
    assert_eq!(groups[0].status_msgs, vec![44]);
}

#[test]
fn start_ctor_defaults() {
    let s = start_ctor(42);
    assert_eq!(s.enabled_name, 42);
    assert_eq!(s.index, -1);
    assert_eq!(s.unk1c4, 0xff);
    assert_eq!(s.timer, 0.0);
    assert!(s.ui_registered);
}

#[test]
fn fx_step_selected_zero() {
    let log = RefCell::new(Vec::new());
    let mut s = FxStep { has_service: true, vt_ok: true, selected: 0, count: 3, cur: 2.0, tile_value: 0.0, flags: 0xffff_ffff, range: None };
    fx_list_step(&mut s, &mut |e| log.borrow_mut().push(e));
    assert_eq!(s.flags & 0x0004_0000, 0);
    assert!(log.borrow().contains(&"menu_default"));
}

#[test]
fn fx_step_decrement() {
    let log = RefCell::new(Vec::new());
    let mut s = FxStep { has_service: true, vt_ok: true, selected: 1, count: 3, cur: 2.0, tile_value: 0.0, flags: 0, range: None };
    fx_list_step(&mut s, &mut |e| log.borrow_mut().push(e));
    assert_eq!(s.cur, 1.0);
}

#[test]
fn menu_clear_selection_gate() {
    let log = RefCell::new(Vec::new());
    menu_clear_selection(true, &mut |e| log.borrow_mut().push(e));
    assert_eq!(log.borrow().len(), 3);
    let log2 = RefCell::new(Vec::new());
    menu_clear_selection(false, &mut |e| log2.borrow_mut().push(e));
    assert!(log2.borrow().is_empty());
}

#[test]
fn projected_visible_nan_and_bounds() {
    let nodes = [ProjNode { has_next: false, data: Some(ProjData { disabled: false, pos: [0.0; 3] }) }];
    assert!(any_projected_visible(&nodes, &mut |_| (0.5, 0.5)));
    assert!(!any_projected_visible(&nodes, &mut |_| (0.0, 0.5))); // x<=0
    assert!(any_projected_visible(&nodes, &mut |_| (f32::NAN, 0.5))); // NaN は全否定形を通過
    let sentinel = [ProjNode { has_next: false, data: None }];
    assert!(!any_projected_visible(&sentinel, &mut |_| (0.5, 0.5)));
}

#[test]
fn point_light_setup_gate() {
    let log = RefCell::new(Vec::new());
    let mut st = LightState::default();
    point_light_setup(true, true, [9.0, 1.0, 2.0, 3.0, 4.0], &mut st, &mut |e| log.borrow_mut().push(e));
    assert_eq!(st.position, [1.0, 2.0, 3.0]);
    assert_eq!((st.scale_x, st.scale_y), (4.0, 1.0));
    assert!(log.borrow().contains(&"specular(9,0,0)".to_string()));
    let mut st2 = LightState::default();
    point_light_setup(false, true, [9.0; 5], &mut st2, &mut |e| log.borrow_mut().push(e));
    assert_eq!(st2, LightState::default());
}

#[test]
fn locate_removal_by_index_and_value() {
    let nodes = [
        RemNode { item: Some(RemItem { tile_value: 1.0 }), next: Some(1) },
        RemNode { item: Some(RemItem { tile_value: 2.0 }), next: None },
    ];
    assert_eq!(locate_removal(&nodes, 1, true), Some((Some(1), 0)));
    assert_eq!(locate_removal(&nodes, 2, false), Some((Some(1), 0)));
    assert_eq!(locate_removal(&nodes, 9, true), Some((None, 1))); // 走査し切り node=null
    let empty = [RemNode { item: None, next: None }];
    assert_eq!(locate_removal(&empty, 0, true), None); // 番兵空で false
}

#[test]
fn rect_refresh_gate() {
    let log = RefCell::new(Vec::new());
    let mut st = ([0.0; 4], [0.0; 4]);
    rect_refresh(&mut || Some([1.0, 2.0, 3.0, 4.0]), &mut st, &mut |e| log.borrow_mut().push(e));
    assert_eq!(st, ([1.0, 2.0, 3.0, 4.0], [1.0, 2.0, 3.0, 4.0]));
    rect_refresh(&mut || None, &mut st, &mut |e| log.borrow_mut().push(e));
    assert_eq!(log.borrow().len(), 1);
}
