//! トレース期待値その3（m05〜m07）。
use fo3_gamebryo_core::reatk_b1_680000a::m05::*;
use fo3_gamebryo_core::reatk_b1_680000a::m06::*;
use fo3_gamebryo_core::reatk_b1_680000a::m07::*;
use std::cell::RefCell;

#[test]
fn gamepad_tabs_gate_and_dispatch() {
    let log = RefCell::new(Vec::new());
    let mut st = TabsState { button_present: true, gamepad: true };
    gamepad_tabs(&mut st, true, false, &mut |e| log.borrow_mut().push(e.to_string()));
    let l = log.borrow();
    assert!(l.contains(&"button_value=10".to_string()));
    assert!(l.contains(&"tab_enabled=false".to_string()));
    assert_eq!(l.last().unwrap(), "dispatch(true)");
    let log2 = RefCell::new(Vec::new());
    gamepad_tabs(&mut st, false, false, &mut |e| log2.borrow_mut().push(e.to_string()));
    assert_eq!(log2.borrow().len(), 1); // dispatch のみ
}

#[test]
fn global_value_gate() {
    let mut g = GState { enabled: true, value: 5 };
    assert_eq!(global_value(Some(&mut g)), Some(&mut 5));
    let mut g2 = GState { enabled: false, value: 5 };
    assert_eq!(global_value(Some(&mut g2)), None);
    assert_eq!(global_value(None), None);
}

#[test]
fn slots_refresh_mode_filter() {
    let log = RefCell::new(Vec::new());
    let mut st = SlotsState { slots: [Slot { id: 1, info: None }, Slot { id: 2, info: None }, Slot { id: 3, info: None }], unk21c: false };
    slots_refresh(&mut st, true, 1, &mut |id| Some(format!("n{id}")), &mut |id| { *id += 100; 7 }, &|id| format!("t{id}"), &|a, b| format!("{a}/{b}"), &mut |e| log.borrow_mut().push(e.to_string()));
    // mode=1 では slot1 のみ処理、check が id を 102 へ書き換える
    assert_eq!(st.slots[1].id, 102);
    assert!(log.borrow().contains(&"slot_text(1,n2/t102)".to_string()));
    assert_eq!(st.slots[0].id, 1);
}

#[test]
fn slots_refresh_no_info_branch() {
    let log = RefCell::new(Vec::new());
    let mut st = SlotsState { slots: [Slot { id: 1, info: None }, Slot { id: 2, info: None }, Slot { id: 3, info: None }], unk21c: true };
    slots_refresh(&mut st, true, 0, &mut |_| None, &mut |_| 0, &|id| format!("t{id}"), &|a, b| format!("{a}/{b}"), &mut |e| log.borrow_mut().push(e.to_string()));
    let l = log.borrow();
    assert!(l.contains(&"refresh_b10".to_string())); // i==0 かつ unk21c
    assert!(l.contains(&"tile98_faf=0".to_string()));
}

#[test]
fn clear_activities_order() {
    let log = RefCell::new(Vec::new());
    let mut st = ActState { active_b9: true, active_4d: true, active_60: true, related: Some(0), enabled: true, service_present: true };
    clear_activities(&mut st, &mut |e| log.borrow_mut().push(e.to_string()));
    assert!(!st.active_b9 && !st.active_4d && !st.active_60);
    assert_eq!(st.related, Some(1));
    assert_eq!(*log.borrow(), vec!["get_dest(3)".to_string(), "apply".to_string()]);
}

#[test]
fn start_menu_open_child_reject() {
    let log = RefCell::new(Vec::new());
    let inp = OpenIn { from_main: true, tls_flag: false, callbacks_present: false, init_done: true, children: vec![OpenChild { has_menu: true, has_tile: true, depth_mode: 8, fa7: 100.0 }], previous_present: false, root_float: 0.0, menu_id: 0x3f5, menu_present: true, menu_has_tile: false, depth: 1.0, mode: 0 };
    assert!(!start_menu_open(&inp, &mut |e| log.borrow_mut().push(e.to_string())));
}

#[test]
fn start_menu_open_success() {
    let log = RefCell::new(Vec::new());
    let inp = OpenIn { from_main: false, tls_flag: false, callbacks_present: true, init_done: false, children: vec![], previous_present: true, root_float: 6006.0, menu_id: 0x3f5, menu_present: true, menu_has_tile: false, depth: 2.5, mode: 3 };
    assert!(start_menu_open(&inp, &mut |e| log.borrow_mut().push(e.to_string())));
    let l = log.borrow();
    assert!(l.contains(&"wake(1)".to_string()));
    assert!(l.contains(&"set_depth(2.5)".to_string()));
    assert!(l.contains(&"open_menu(false,3)".to_string()));
}

#[test]
fn item_count_list_format() {
    let log = RefCell::new(Vec::new());
    let entries = [
        CountEntry { hidden: false, count: 3, name: Some("A") },
        CountEntry { hidden: true, count: 1, name: Some("B") },
        CountEntry { hidden: false, count: 1, name: None },
    ];
    item_count_list(true, true, &entries, &|n, c| format!("{n}x{c}"), &|n| n.to_string(), &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["menu_table7".to_string(), "add(Ax3)".to_string(), "add()".to_string()]);
    let log2 = RefCell::new(Vec::new());
    item_count_list(false, true, &entries, &|n, c| format!("{n}x{c}"), &|n| n.to_string(), &mut |e| log2.borrow_mut().push(e.to_string()));
    assert!(log2.borrow().is_empty());
}

#[test]
fn range_reset_restore() {
    let log = RefCell::new(Vec::new());
    let mut g = 55i32;
    let mut st = RangeState { e8: 0 };
    range_reset(true, &mut g, &mut st, &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(g, 55);
    assert_eq!(st.e8, 1);
    assert_eq!(*log.borrow(), vec!["range_set(0,0)".to_string()]);
}

#[test]
fn tile_text_global_gate() {
    let log = RefCell::new(Vec::new());
    tile_text_global(true, true, "hi", &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["set_text(hi)".to_string()]);
    tile_text_global(true, false, "hi", &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn help_page_walk() {
    let log = RefCell::new(Vec::new());
    let mut st = HelpState { current: 0, count: 3, pages: vec![10, 20, 30] };
    help_page(&mut st, 1, &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(st.current, 1);
    assert!(log.borrow().contains(&"show_page(20)".to_string()));
    help_page(&mut st, 5, &mut |e| log.borrow_mut().push(e.to_string())); // 範囲外は無効
    assert_eq!(st.current, 1);
}

#[test]
fn tile_insert_indexed_and_append() {
    let log = RefCell::new(Vec::new());
    let mut st = InsertState { parent_present: true, unk18: 4, unk2c: 1, counter: 0, items: Vec::new(), visible_items: 0.0 };
    let r = tile_insert(&mut st, 77, false, 5, Some("p"), 0, 0, -1.0, "post_a", &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(r, Some(77));
    let l = log.borrow();
    assert!(l.contains(&"set_faa(-1)".to_string()));
    assert!(l.contains(&"set_fac(0)".to_string())); // counter 0 を付け次に進む
    assert_eq!(st.counter, 1);
    // parent 無しは None
    let mut st2 = InsertState { parent_present: false, unk18: 4, unk2c: 0, counter: 0, items: Vec::new(), visible_items: 0.0 };
    assert_eq!(tile_insert(&mut st2, 1, true, 0, None, 0, 0, -1.0, "post_a", &mut |e| log.borrow_mut().push(e.to_string())), None);
}

#[test]
fn tile_insert_single_visible_scrollbar() {
    let log = RefCell::new(Vec::new());
    let mut st = InsertState { parent_present: true, unk18: 4, unk2c: 0, counter: 0, items: Vec::new(), visible_items: 2.0 };
    tile_insert(&mut st, 9, true, 1, None, 3, 0, -1.0, "post_a", &mut |e| log.borrow_mut().push(e.to_string()));
    assert!(log.borrow().contains(&"sb_bind(9)".to_string())); // count==1 かつ visible>0
}

#[test]
fn property_sync_replace() {
    let log = RefCell::new(Vec::new());
    let mut st = PropState { dest60: Some(1), dest38: 9, q2_counter: 0 };
    property_sync(&mut st, Some(2), true, true, 0xffff, &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(st.dest60, Some(2));
    assert_eq!(st.dest38, 0);
    assert_eq!(st.q2_counter, 1);
    // q0 無しで新規作成: flags=(0xffff & 0xfe0c)|0xc = 0xfe0c
    assert!(log.borrow().contains(&"create_prop(65036)".to_string()));
}

#[test]
fn find_node_by_key_walk() {
    let nodes = [
        KeyNode2 { key: 1, next: Some(1) },
        KeyNode2 { key: 2, next: None },
    ];
    assert_eq!(find_node_by_key(&nodes, 0, 2), Some(1));
    assert_eq!(find_node_by_key(&nodes, 0, 9), None);
    let sentinel = [KeyNode2 { key: 0, next: None }];
    assert_eq!(find_node_by_key(&sentinel, 0, 0), None); // 番兵条件で即終了
}

#[test]
fn fallback_open_gate() {
    let log = RefCell::new(Vec::new());
    assert!(fallback_open(true, false, true, &mut |e| log.borrow_mut().push(e.to_string())));
    assert_eq!(*log.borrow(), vec!["ui_call(0)".to_string()]);
    assert!(!fallback_open(true, true, false, &mut |e| log.borrow_mut().push(e.to_string())));
}

#[test]
fn stat_delta_signs() {
    let log = RefCell::new(Vec::new());
    // diff=10-4=6, delta=6-3+10=13 >0
    stat_delta(true, 10, 3, 10.0, 4.0, "+", "-", &mut |e| log.borrow_mut().push(e.to_string()));
    assert!(log.borrow().contains(&"text(+)".to_string()));
    let log2 = RefCell::new(Vec::new());
    // diff=0, delta=0-3+3=0
    stat_delta(true, 3, 3, 5.0, 5.0, "+", "-", &mut |e| log2.borrow_mut().push(e.to_string()));
    assert!(log2.borrow().contains(&"set_1004=0".to_string()));
}

#[test]
fn detach_attach_clamp() {
    let log = RefCell::new(Vec::new());
    let mut st = HudNodes { nodes: [10, 11, 12, 13, 14, 15, 16, 17], unk_e8: 0 };
    detach_attach(&mut st, 150, 2, 99, &mut |e| log.borrow_mut().push(e.to_string()));
    // a=150 は 100 以上で 0 に丸め -> nodes[0]=10 を detach
    assert!(log.borrow().contains(&"detach(10)".to_string()));
    assert!(log.borrow().contains(&"attach(12)".to_string()));
    assert_eq!(st.unk_e8, 99);
}

#[test]
fn option_gate_ranges() {
    let mut st = GateState { unk106: 7 };
    option_gate(0, 0, 1, &mut st);
    assert_eq!(st.unk106, 7); // <2 で return
    option_gate(0, 0, 6, &mut st);
    assert_eq!(st.unk106, 7); // >5 で return
    option_gate(0, 0, 3, &mut st);
    assert_eq!(st.unk106, 0);
    let mut st2 = GateState { unk106: 7 };
    option_gate(1, 0, 3, &mut st2);
    assert_eq!(st2.unk106, 7); // 条件外では何もしない
}

#[test]
fn global_dtor_order() {
    let log = RefCell::new(Vec::new());
    let mut g = true;
    global_dtor(true, &mut g, &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["sys(0,0)".to_string(), "clear_list".to_string(), "task_run(1)".to_string()]);
    assert!(!g);
}

#[test]
fn fade_start_values() {
    let mut s = FadeStart { enabled: true, start: 0.0, pending: false, value: 9.0 };
    fade_start(&mut s, false, 123);
    assert_eq!((s.start, s.pending, s.value), (123.0, true, 1.0));
    fade_start(&mut s, true, 5);
    assert_eq!(s.value, 0.0);
    let mut s2 = FadeStart { enabled: false, start: 0.0, pending: false, value: 9.0 };
    fade_start(&mut s2, false, 1);
    assert_eq!(s2.value, 9.0);
}

#[test]
fn timed_fraction_expire() {
    let mut s = Timed { start: 0.0, duration: 2.0, fraction: 0.0, active: true, next: 0.0 };
    timed_fraction(&mut s, 3.0, 0.5, 7);
    assert_eq!(s.fraction, 1.5);
    assert!(s.active); // 1.5 > 0.5+1.0 は false（境界は厳密に超えた場合のみ）
}

#[test]
fn timed_fraction_expire2() {
    let mut s = Timed { start: 0.0, duration: 2.0, fraction: 0.0, active: true, next: 0.0 };
    timed_fraction(&mut s, 4.0, 0.5, 7);
    assert_eq!(s.fraction, 2.0);
    assert!(!s.active);
    assert_eq!(s.next, 11.0); // rand_mod 7 + now 4
}

#[test]
fn stat_click_tab_and_option() {
    let log = RefCell::new(Vec::new());
    let mut st = ClickState { stat_update_pending: true };
    let inp = ClickIn { id: 1, tile: Some(5), tile_from_array: None, g1: false, g2: false, tile_faf_set: false, tab: Some(2), mode: -1, update_option: false, options: [None, None, None], effects: vec![], select_check: 0 };
    stat_tile_click(&mut st, &inp, &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["open_tab(2)".to_string()]);
    // option 一致経路
    let log2 = RefCell::new(Vec::new());
    let inp2 = ClickIn { id: 1, tile: Some(5), tile_from_array: None, g1: false, g2: false, tile_faf_set: false, tab: None, mode: -1, update_option: false, options: [Some(OptInfo { tile: 5, form: 8, name: "nm".into(), extra: None, effects: vec![4, 6] }), None, None], effects: vec![], select_check: 0 };
    stat_tile_click(&mut st, &inp2, &mut |e| log2.borrow_mut().push(e.to_string()));
    let l = log2.borrow();
    assert!(l.contains(&"effect(4)".to_string()));
    assert!(l.contains(&"refresh_slot(0)".to_string()));
    assert!(!st.stat_update_pending);
}

#[test]
fn big_dtor_clears() {
    let log = RefCell::new(Vec::new());
    let mut st = BigDtor { unk04: 3, m08: Some(1), m1bc: [1; 16], m1fc: [2; 16], m16c: [Some(5); 16], m12c: [None; 16], m2c4: Some(9) };
    big_dtor(&mut st, &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(st.unk04, 0);
    assert!(st.m1bc.iter().all(|&v| v == 0));
    assert!(st.m16c.iter().all(|v| v.is_none()));
    assert_eq!(st.m2c4, None);
    assert_eq!(log.borrow().last().unwrap(), "sub_dtor");
}

#[test]
fn receiver_dispatch_gate() {
    let log = RefCell::new(Vec::new());
    receiver_dispatch(true, 3.9, 1, &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["call(3,1)".to_string()]); // (unsigned)3.9 = 3
    receiver_dispatch(false, 3.9, 1, &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn release_refs_order() {
    let log = RefCell::new(Vec::new());
    let mut st = RelState { unk_d8: Some(1), unk_dc: None, unk_e4: Some(3), refs_a: [Some(4), None, None], refs_b: [None; 3], refs_c: [None; 3], values_a: [1.0; 3], values_b: [2.0; 3], values_c: [3.0; 3], unk_e0: Some(9) };
    release_refs(&mut st, &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["release(1)".to_string(), "release(3)".to_string(), "release(4)".to_string(), "release(9)".to_string(), "reset_owner".to_string()]);
    assert!(st.values_a.iter().all(|&v| v == 0.0));
}

#[test]
fn remove_list_node_head() {
    let log = RefCell::new(Vec::new());
    let mut nodes = vec![
        RemListNode { entry: Some(RemEntry { object: Some(10), flags08: false, info: None }), next: Some(1) },
        RemListNode { entry: Some(RemEntry { object: Some(20), flags08: false, info: None }), next: None },
    ];
    let mut st = RemListState { selected: Some(10), nodes, has_info: false, auto_refresh: true, tile_value: None };
    assert!(remove_list_node(&mut st, Some(0), Some(0), 1.0, &mut |e| log.borrow_mut().push(e.to_string())));
    assert_eq!(st.selected, Some(20)); // 次要素へ移る
    assert_eq!(st.nodes[0].entry.as_ref().unwrap().object, Some(20)); // head へ second の entry を移す
    assert!(log.borrow().contains(&"refresh".to_string()));
    assert!(!remove_list_node(&mut st, None, None, 1.0, &mut |e| log.borrow_mut().push(e.to_string())));
}

#[test]
fn pulse_light_color() {
    let log = RefCell::new(Vec::new());
    let mut st = PulseState { light: Some(PulseLight { unk_a8: 0, ambient: [0.0; 3] }), pulse_affects: true, burst_active: true, burst_intensity: 2.0, pulse_brighten: 1.0, vert_hold: false, screen_color: [1.0, 0.5, 0.0], flicker: 1.0, base_intensity: 0.5 };
    pulse_light(&mut st, 0.0, [9.0, 9.0, 9.0], 3.0, 4.0, 5.0, &mut |e| log.borrow_mut().push(e));
    let l = st.light.unwrap();
    // fD = (2*3 + 1*4) * 1 = 10; color = screen*10*1 = (10,5,0); pos = color + screen*0.5 = (10.5,5.25,0)
    assert_eq!(l.ambient, [10.5, 5.25, 0.0]);
    assert_eq!(l.unk_a8, 1);
}
