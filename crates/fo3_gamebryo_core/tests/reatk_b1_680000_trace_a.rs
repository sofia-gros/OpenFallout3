//! トレース期待値（正典本体のトレースだけから先に確定）。
use fo3_gamebryo_core::reatk_b1_680000::m01::*;
use fo3_gamebryo_core::reatk_b1_680000::m02::*;
use fo3_gamebryo_core::reatk_b1_680000::m03::*;
use fo3_gamebryo_core::reatk_b1_680000::m04::*;
use std::cell::RefCell;

#[test]
fn notify_only_when_present_and_flag() {
    let mut n = 0;
    notify_menu_observer(true, 1, &mut || n += 1);
    assert_eq!(n, 1);
    notify_menu_observer(true, 0, &mut || n += 1);
    notify_menu_observer(false, 1, &mut || n += 1);
    assert_eq!(n, 1);
}

#[test]
fn selected_value_fallback_minus_one() {
    let mut get = || 7;
    let mut conv = |v: i32| v * 2;
    assert_eq!(selected_value(true, true, &mut get, &mut conv), 14);
    assert_eq!(selected_value(true, false, &mut get, &mut conv), -1);
    assert_eq!(selected_value(false, true, &mut get, &mut conv), -1);
}

#[test]
fn owner_item_lookup_breaks_on_empty() {
    let nodes = [
        ChainItem { empty: false, key: 3, item: 30 },
        ChainItem { empty: true, key: 9, item: 90 },
        ChainItem { empty: false, key: 9, item: 91 },
    ];
    assert_eq!(find_owner_item(&nodes, 3), Some(30));
    assert_eq!(find_owner_item(&nodes, 9), None); // empty で break
}

#[test]
fn timer_expired_strictly_over_500() {
    assert!(timer_expired(true, true, 1501, 1000));
    assert!(!timer_expired(true, true, 1500, 1000));
    assert!(!timer_expired(false, true, 9999, 0));
    assert!(!timer_expired(true, false, 9999, 0));
}

#[test]
fn key_lookup_zero_and_sentinel() {
    let nodes = [
        KeyNode { has_next: true, key: Some(5) },
        KeyNode { has_next: false, key: None },
    ];
    assert_eq!(find_key_node(&nodes, 0), None);
    assert_eq!(find_key_node(&nodes, 5), Some(0));
    assert_eq!(find_key_node(&nodes, 6), None);
}

#[test]
fn reset_order_and_flag_clear() {
    let log = RefCell::new(Vec::new());
    let mut first = || log.borrow_mut().push("first");
    let mut flag = 7u8;
    reset_owner_fields(&mut first, &mut |name| log.borrow_mut().push(name), &mut flag);
    assert_eq!(*log.borrow(), vec!["first", "f04", "f14", "f0c", "f10", "f1c", "f24", "fd4"]);
    assert_eq!(flag, 0);
}

#[test]
fn menu_timer_events_set_once() {
    let mut s = MenuTimer::default();
    menu_timer_event(&mut s, 2, 100);
    menu_timer_event(&mut s, 2, 200);
    assert_eq!(s.start, 100);
    assert!(s.first && !s.second);
    menu_timer_event(&mut s, 3, 300);
    assert_eq!(s.start, 300);
    menu_timer_event(&mut s, 9, 400);
    assert_eq!(s.start, 300);
}

#[test]
fn axis_bounds_store() {
    let mut b = AxisBounds::default();
    set_axis_bounds(&mut b, 1, -2.0, 3.5);
    assert_eq!(b.lower[1], -2.0);
    assert_eq!(b.upper[1], 3.5);
}

#[test]
fn clear_selection_order() {
    let log = RefCell::new(Vec::new());
    clear_selection(true, &mut |v| log.borrow_mut().push(v), &mut |v| log.borrow_mut().push(v));
    assert_eq!(*log.borrow(), vec![0, 0x20]);
    clear_selection(false, &mut |v| log.borrow_mut().push(v), &mut |v| log.borrow_mut().push(v));
    assert_eq!(log.borrow().len(), 2);
}

#[test]
fn controller_event_branches() {
    // 特殊イベント: タイルが応答すれば invoke して true
    let mut inv = 0;
    assert!(controller_event(0x8000_0008, &mut |_| true, &mut |code| inv = code, &mut || true, &mut |_| {}, &mut || {}));
    assert_eq!(inv, 1);
    // タイル無応答なら false（後段へ進まない）
    assert!(!controller_event(0x8000_0008, &mut |_| false, &mut |_| {}, &mut || true, &mut |_| {}, &mut || {}));
    // 通常イベント: ready なら forward+refresh で true
    let log = RefCell::new(Vec::new());
    assert!(controller_event(5, &mut |_| false, &mut |_| {}, &mut || true, &mut |e| log.borrow_mut().push(e), &mut || log.borrow_mut().push(999)));
    assert_eq!(*log.borrow(), vec![5, 999]);
    assert!(!controller_event(5, &mut |_| false, &mut |_| {}, &mut || false, &mut |_| {}, &mut || {}));
}

#[test]
fn setting_change_plays_sound_only_on_change() {
    let mut s = SettingState { current: 1.0, settings: [1.0, 2.0, 3.0, 4.0], time: 0.0 };
    let mut played = 0;
    apply_setting(&mut s, 0, true, 9.0, true, &mut || played += 1);
    assert_eq!(played, 0);
    apply_setting(&mut s, 1, true, 9.0, true, &mut || played += 1);
    assert_eq!((s.current, s.time, played), (2.0, 9.0, 1));
    apply_setting(&mut s, 2, false, 8.0, true, &mut || played += 1);
    assert_eq!(played, 1);
}

#[test]
fn fade_update_threshold() {
    let mut f = FadeState { enabled: true, start: 0.0, progress: 0.0, duration: 2.0, next: 0.0 };
    update_fade(&mut f, 1.0, 10.0, 100, &mut || 250);
    assert_eq!(f.progress, 0.5);
    assert!(f.enabled);
    update_fade(&mut f, 30.0, 10.0, 100, &mut || 250);
    assert!(!f.enabled);
    assert_eq!(f.next, 30.0 + 50.0); // 250 % 100 = 50
}

#[test]
fn display_or_fallback_cases() {
    let log = RefCell::new(Vec::new());
    display_or_fallback(true, 0, &mut || log.borrow_mut().push("show"), &mut |a, b| log.borrow_mut().push(if a == 256 && b == 0 { "upd" } else { "?" }), &mut |v| log.borrow_mut().push(if v == 1 { "fb" } else { "?" }));
    assert_eq!(*log.borrow(), vec!["show", "upd"]);
    log.borrow_mut().clear();
    display_or_fallback(true, 1, &mut || log.borrow_mut().push("show"), &mut |_, _| {}, &mut |_| log.borrow_mut().push("fb"));
    assert_eq!(*log.borrow(), vec!["fb"]);
}

#[test]
fn member_display_callback_optional() {
    let log = RefCell::new(Vec::new());
    refresh_member_display(&mut |v| log.borrow_mut().push(v), &mut |code| code as u32 + 100, None, &mut || 7, &mut |v| log.borrow_mut().push(v as u32));
    assert_eq!(*log.borrow(), vec![101]);
    let mut cb = |arg: u32| (arg + 1) as u8;
    refresh_member_display(&mut |v| log.borrow_mut().push(v), &mut |_| 5, Some(&mut cb), &mut || 7, &mut |v| log.borrow_mut().push(v as u32));
    assert_eq!(*log.borrow(), vec![101, 5, 8]);
}

#[test]
fn hidden_group_by_index() {
    let mut flags = [Some(0u32), Some(0), None, Some(0)];
    set_hidden_group(&mut flags, 2);
    assert_eq!(flags[0], Some(1));
    assert_eq!(flags[1], Some(1));
    assert_eq!(flags[3], Some(1));
}

#[test]
fn alternate_dispatch_gate() {
    let log = RefCell::new(Vec::new());
    dispatch_alternate(false, true, true, (1, 2, 3, 4), &mut |a| log.borrow_mut().push(a.0), &mut |a| log.borrow_mut().push(a.0 + 10));
    assert_eq!(*log.borrow(), vec![1]);
    dispatch_alternate(true, true, true, (1, 2, 3, 4), &mut |a| log.borrow_mut().push(a.0), &mut |a| log.borrow_mut().push(a.0));
    dispatch_alternate(false, false, false, (1, 2, 3, 4), &mut |a| log.borrow_mut().push(a.0), &mut |a| log.borrow_mut().push(a.0));
    assert_eq!(log.borrow().len(), 1);
    dispatch_alternate(false, true, false, (5, 0, 0, 0), &mut |a| log.borrow_mut().push(a.0), &mut |a| log.borrow_mut().push(a.0 + 10));
    assert_eq!(*log.borrow(), vec![1, 15]);
}

#[test]
fn target_position_and_args() {
    let mut pos = Some([9.0, 9.0, 9.0]);
    let seen = RefCell::new(Vec::new());
    place_target(&mut pos, 4.5, &mut |args| seen.borrow_mut().push(args));
    assert_eq!(pos, Some([4.5, 0.0, 0.0]));
    assert_eq!(*seen.borrow(), vec![[0.0, 0.0, 0.0, 0.0, 0.0, 0.0]]);
    let mut none: Option<[f32; 3]> = None;
    place_target(&mut none, 1.0, &mut |_| panic!("呼ばれない"));
}

#[test]
fn terminal_power_down_sequence() {
    let log = RefCell::new(Vec::new());
    let mut obj = Some(42u32);
    terminal_power_down(&mut obj, &mut |e| log.borrow_mut().push(e));
    assert_eq!(*log.borrow(), vec!["sound", "play", "destroy", "global0"]);
    assert_eq!(obj, None);
    log.borrow_mut().clear();
    let mut none = None;
    terminal_power_down(&mut none, &mut |e| log.borrow_mut().push(e));
    assert_eq!(*log.borrow(), vec!["sound", "play", "global0"]);
}

#[test]
fn widget_construction_values() {
    let w = construct_widget(WidgetGlobals { a: 11, b: 22, f58: 1.5, f5c: 2.5, f60: 3.5 });
    assert_eq!((w.widget_a, w.widget_b, w.widget_val), (0, 0, 1));
    assert!(w.widget_created && w.smart_reset);
    assert_eq!((w.a, w.b), (11, 22));
    assert_eq!((w.f58, w.f5c, w.f60), (1.5, 2.5, 3.5));
    assert!(!w.flag28 && !w.flag54);
}

#[test]
fn notify_entries_breaks_on_empty() {
    let log = RefCell::new(Vec::new());
    let nodes = [EntryNode { empty: false }, EntryNode { empty: false }, EntryNode { empty: true }, EntryNode { empty: false }];
    notify_all_entries(true, &nodes, &mut || log.borrow_mut().push(1));
    assert_eq!(log.borrow().len(), 2);
    notify_all_entries(false, &nodes, &mut || log.borrow_mut().push(1));
    assert_eq!(log.borrow().len(), 2);
}

#[test]
fn head_ensure_branches() {
    // head も data もある: activate のみ
    let log = RefCell::new(Vec::new());
    ensure_head(true, true, true, &mut || log.borrow_mut().push("init"), &mut || log.borrow_mut().push("act"), &mut || log.borrow_mut().push("err"), &mut || log.borrow_mut().push("fin"));
    assert_eq!(*log.borrow(), vec!["act", "fin"]);
    // head 無し: init 後も empty なら err
    log.borrow_mut().clear();
    ensure_head(false, false, false, &mut || log.borrow_mut().push("init"), &mut || log.borrow_mut().push("act"), &mut || log.borrow_mut().push("err"), &mut || log.borrow_mut().push("fin"));
    assert_eq!(*log.borrow(), vec!["init", "err", "fin"]);
}

#[test]
fn power_down_sound_call() {
    let seen = RefCell::new(Vec::new());
    play_power_down_sound("snd_name", &mut |name, flags, deferred| seen.borrow_mut().push((name.to_string(), flags, deferred)));
    assert_eq!(*seen.borrow(), vec![("snd_name".to_string(), 0x121, false)]);
}

#[test]
fn release_global_ref_order() {
    let log = RefCell::new(Vec::new());
    let mut present = true;
    release_global_ref(&mut present, &mut || log.borrow_mut().push("mgr"), &mut || log.borrow_mut().push("drop"));
    assert_eq!(*log.borrow(), vec!["mgr", "drop"]);
    assert!(!present);
    release_global_ref(&mut present, &mut || log.borrow_mut().push("mgr"), &mut || log.borrow_mut().push("drop"));
    assert_eq!(log.borrow().len(), 2);
}

#[test]
fn menu_tiles_unhide_selected() {
    let mut flags = [1u32, 1, 1];
    show_menu_tiles([true, false, true], &mut flags);
    assert_eq!(flags, [0, 1, 0]);
}

#[test]
fn empty_destructor_is_noop() {
    destroy_leaf_shader();
}

#[test]
fn node_move_applies_after_translate() {
    let mut node = Some(NodePos { translate: [0.0; 3] });
    let mut applied = false;
    move_node(&mut node, [1.0, 2.0, 3.0], &mut || applied = true);
    assert_eq!(node.unwrap().translate, [1.0, 2.0, 3.0]);
    assert!(applied);
}

#[test]
fn stop_both_players_order() {
    let log = RefCell::new(Vec::new());
    let mut set = PlaySet { first_playing: true, second_playing: true };
    let mut global = 9i32;
    stop_both_players(&mut set, &mut |e| log.borrow_mut().push(e), &mut global);
    assert_eq!(*log.borrow(), vec!["stop_first", "stop_second"]);
    assert!(!set.first_playing && !set.second_playing && global == 0);
}

#[test]
fn process_close_sequence() {
    let log = RefCell::new(Vec::new());
    let mut flag = true;
    close_process_menu(&mut |e| log.borrow_mut().push(e), &mut flag);
    assert_eq!(*log.borrow(), vec!["global5", "v92", "v281_1", "v280", "v10", "v9"]);
    assert!(!flag);
}

#[test]
fn stat_tile_branches() {
    let log = RefCell::new(Vec::new());
    let mut tile = Some(StatTile::default());
    update_stat_tile(7, &mut tile, &mut |_| 50, &mut |_| 50, &mut |id, v| log.borrow_mut().push((id, v, String::new())), &mut |id, m| log.borrow_mut().push((id, 0.0, m.to_string())));
    assert_eq!(*log.borrow(), vec![(0x1005, 50.0, String::new()), (0x1004, 0.0, String::new())]);
    log.borrow_mut().clear();
    update_stat_tile(7, &mut tile, &mut |_| 80, &mut |_| 50, &mut |id, v| log.borrow_mut().push((id, v, String::new())), &mut |id, m| log.borrow_mut().push((id, 0.0, m.to_string())));
    assert_eq!(log.borrow()[1], (0x1004, 1.0, String::new()));
    assert_eq!(log.borrow()[2].0, 0x1006);
    assert_eq!(log.borrow()[2].2, "up");
    assert_eq!(log.borrow()[3], (0x1004, 1.0, String::new())); // parent 側
}

#[test]
fn a11_check_paths() {
    let log = RefCell::new(Vec::new());
    a11_check(Some((true, 1)), &mut || 3, &mut |v| log.borrow_mut().push(v), &mut || log.borrow_mut().push(-1));
    assert_eq!(*log.borrow(), vec![1]);
    a11_check(Some((true, 0)), &mut || 3, &mut |v| log.borrow_mut().push(v), &mut || log.borrow_mut().push(-1));
    assert_eq!(*log.borrow(), vec![1, -1]);
    a11_check(None, &mut || panic!("呼ばれない"), &mut |_| {}, &mut || {});
    a11_check(Some((false, 1)), &mut || panic!("呼ばれない"), &mut |_| {}, &mut || {});
}

#[test]
fn find_kind_and_call() {
    let nodes = [KindNode { empty: false, kind: 1 }, KindNode { empty: false, kind: 7 }, KindNode { empty: true, kind: 7 }];
    let mut calls = 0;
    assert!(find_and_call(true, false, &nodes, 7, &mut || calls += 1));
    assert_eq!(calls, 1);
    assert!(!find_and_call(true, true, &nodes, 7, &mut || calls += 1));
    assert!(!find_and_call(false, false, &nodes, 7, &mut || calls += 1));
}

#[test]
fn angle_compare_sign() {
    // pvA が正面（horizontal 小）なら -1
    let r = compare_target_angles([0.0, 0.0], 0.0, 1.0, 10.0, 360.0, &mut |_| 0.0, &mut |_| 1.0);
    assert_eq!(r, -1);
    let r = compare_target_angles([0.0, 0.0], 0.0, 1.0, 10.0, 360.0, &mut |_| 1.0, &mut |_| 0.0);
    assert_eq!(r, 1);
    let r = compare_target_angles([0.0, 0.0], 0.0, 1.0, 10.0, 360.0, &mut |_| 0.5, &mut |_| 0.5);
    assert_eq!(r, 0);
}
