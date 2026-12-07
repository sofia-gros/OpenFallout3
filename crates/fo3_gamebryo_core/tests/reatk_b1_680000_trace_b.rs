//! トレース期待値その2（m05〜m07）。
use fo3_gamebryo_core::reatk_b1_680000::m05::*;
use fo3_gamebryo_core::reatk_b1_680000::m06::*;
use fo3_gamebryo_core::reatk_b1_680000::m07::*;
use std::cell::RefCell;

#[test]
fn stats_sequence_order() {
    let log = RefCell::new(Vec::new());
    stats_menu_sequence(&mut |e| log.borrow_mut().push(e));
    let expect = vec![
        "code16", "code12", "code24", "code54", "code20", "code25", "code26", "code27", "code28", "code29", "code30", "code31",
        "tile1_zero", "bind1", "tile2_zero", "bind2", "code23",
    ];
    assert_eq!(*log.borrow(), expect);
}

#[test]
fn remove_actor_entries_effects() {
    let mut entries = vec![Entry { actor: 5, data: 50 }, Entry { actor: 7, data: 70 }, Entry { actor: 5, data: 51 }];
    let log = RefCell::new(Vec::new());
    remove_actor_entries(&mut entries, true, 5, 7, true, &mut |e| log.borrow_mut().push(e));
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].actor, 7);
    // selected と一致するのは actor=7 のときだけ v0c が出る
    assert_eq!(log.borrow().len(), 0);
    let mut e2 = vec![Entry { actor: 7, data: 70 }];
    remove_actor_entries(&mut e2, true, 7, 7, true, &mut |e| log.borrow_mut().push(e));
    assert_eq!(*log.borrow(), vec!["v0c_2_0", "menu_call"]);
    assert!(e2.is_empty());
}

#[test]
fn progress_fraction_cases() {
    let side = RefCell::new(0);
    assert_eq!(progress_fraction(None, &mut || *side.borrow_mut() += 1, &mut || *side.borrow_mut() += 10), 0.0);
    assert_eq!(*side.borrow(), 11);
    let items = [ProgressItem { current: 30.0, start: 10.0, end: 50.0 }, ProgressItem { current: 10.0, start: 10.0, end: 20.0 }];
    // sum=20, total=50 -> 1 - 0.4 = 0.6
    let r = progress_fraction(Some(&items), &mut || {}, &mut || {});
    assert!((r - 0.6).abs() < 1e-6);
    let neg = [ProgressItem { current: 0.0, start: 10.0, end: 20.0 }];
    assert_eq!(progress_fraction(Some(&neg), &mut || {}, &mut || {}), 1.0);
}

#[test]
fn form_tiles_fill() {
    let log = RefCell::new(Vec::new());
    let form = Some(FormData { name: Some("nm"), description: Some("<desc") });
    fill_form_tiles(form, FormTiles { name: true, desc: true, value: true }, &mut |id, t| log.borrow_mut().push((id, t.to_string())), &mut |id, v| log.borrow_mut().push((id, v.to_string())));
    assert!(log.borrow().contains(&(0xfc4, "nm".to_string())));
    assert!(log.borrow().contains(&(0xfbe, "1".to_string())));
    assert!(log.borrow().contains(&(0xfc4, "<desc".to_string())));
    assert_eq!(log.borrow().len(), 4); // 最後に value 0.0
    log.borrow_mut().clear();
    fill_form_tiles(None, FormTiles { name: true, desc: true, value: true }, &mut |id, t| log.borrow_mut().push((id, t.to_string())), &mut |id, v| log.borrow_mut().push((id, v.to_string())));
    assert!(log.borrow().is_empty());
    // name が None なら空文字
    let form2 = Some(FormData { name: None, description: None });
    fill_form_tiles(form2, FormTiles { name: true, desc: true, value: false }, &mut |id, t| log.borrow_mut().push((id, t.to_string())), &mut |id, v| log.borrow_mut().push((id, v.to_string())));
    assert_eq!(*log.borrow(), vec![(0xfc4, String::new())]);
}

#[test]
fn select_part_scans_until_sentinel() {
    let nodes = [
        PartNode { sentinel: false, value: Some(3), part: 30 },
        PartNode { sentinel: false, value: Some(9), part: 90 },
        PartNode { sentinel: true, value: None, part: 0 },
    ];
    assert_eq!(select_part(true, Some(&nodes), 9), Some(90));
    assert_eq!(select_part(true, Some(&nodes), 4), None);
    assert_eq!(select_part(false, Some(&nodes), 9), None);
    assert_eq!(select_part(true, None, 9), None);
}

#[test]
fn tier_thresholds() {
    for (value, expect) in [(100, 0), (99, 1), (75, 1), (74, 2), (50, 2), (49, 3), (25, 3), (24, 4)] {
        let mut o = TierOwner { dirty: false, tier: -1 };
        let entries = [true, false];
        let r = refresh_owner_tier(&mut o, &entries, value, &mut || {}, &mut || {});
        assert_eq!(r, expect);
        assert_eq!(o.tier, expect);
        assert!(o.dirty);
    }
}

#[test]
fn cef0_branches() {
    let log = RefCell::new(Vec::new());
    refresh_cef0(true, &mut |id, v| log.borrow_mut().push(format!("tile{id}:{v}")), &mut || 1, &mut || log.borrow_mut().push("a".into()), &mut || log.borrow_mut().push("b".into()), &mut || log.borrow_mut().push("fin".into()));
    assert_eq!(*log.borrow(), vec!["tile6002:1", "a", "fin"]);
    log.borrow_mut().clear();
    refresh_cef0(true, &mut |_, _| {}, &mut || 0, &mut || log.borrow_mut().push("a".into()), &mut || log.borrow_mut().push("b".into()), &mut || log.borrow_mut().push("fin".into()));
    assert_eq!(*log.borrow(), vec!["b", "fin"]);
    refresh_cef0(false, &mut |_, _| panic!("呼ばれない"), &mut || 0, &mut || {}, &mut || {}, &mut || {});
}

#[test]
fn scale_values_then_finish() {
    let log = RefCell::new(Vec::new());
    let nodes = [ScaleNode { empty: false, value: 2.0 }, ScaleNode { empty: false, value: 3.0 }, ScaleNode { empty: true, value: 9.0 }];
    scale_list_values(Some(&nodes), 10.0, &mut |v, flag| log.borrow_mut().push(format!("{v}:{flag}")), &mut |p| log.borrow_mut().push(format!("fin{:?}", p)));
    assert_eq!(*log.borrow(), vec!["20:true", "30:true", "fin[0.0, 1.0, 0.0, 0.0, 0.0, 0.0]"]);
    // リスト取得が None でも finish は呼ばれる（正典は head 参照で進む前提のため Some 前提の seam）
}

#[test]
fn queue_drain_order() {
    let mut q = Queue::default();
    let n1 = q.push_node(10);
    let n2 = q.push_node(20);
    q.head = Some(n1);
    q.nodes[n1].next = Some(n2);
    q.current = Some(99);
    let log = RefCell::new(Vec::new());
    drain_queue(&mut q, &mut |e| log.borrow_mut().push(e));
    assert_eq!(*log.borrow(), vec!["release:99".to_string(), "target:10".to_string(), "release:10".to_string(), "release:10".to_string(), "target:20".to_string(), "release:20".to_string(), "release:20".to_string()]);
    assert!(q.head.is_none() && q.current.is_none());
}

#[test]
fn project_point_bounds() {
    let mut d = ProjData { visible: false };
    assert!(project_point(&mut d, &mut || (0.5, 0.5)));
    assert!(d.visible);
    assert!(!project_point(&mut d, &mut || (0.0, 0.5)));
    assert!(!d.visible);
    assert!(!project_point(&mut d, &mut || (0.5, 1.0)));
}

#[test]
fn singleton_creates_once() {
    let mut state: Option<u32> = None;
    let mut made = 0;
    assert_eq!(get_singleton(&mut state, &mut || { made += 1; 77 }), 77);
    assert_eq!(get_singleton(&mut state, &mut || { made += 1; 78 }), 77);
    assert_eq!(made, 1);
}

#[test]
fn anim_update_gates() {
    let log = RefCell::new(Vec::new());
    anim_update(true, 3, 0, 2, true, &mut |e| log.borrow_mut().push(e));
    assert!(log.borrow().is_empty());
    anim_update(false, 2, 0, 2, true, &mut |e| log.borrow_mut().push(e));
    assert!(log.borrow().is_empty());
    anim_update(false, 3, 4, 2, true, &mut |e| log.borrow_mut().push(e));
    assert!(log.borrow().is_empty());
    // weapon kind=2 (!=1) かつ check 成功で play、続けて 3 呼び
    anim_update(false, 3, 0, 2, true, &mut |e| log.borrow_mut().push(e));
    assert_eq!(*log.borrow(), vec!["play", "call17", "move", "follow"]);
    log.borrow_mut().clear();
    // weapon kind==1 では再生だけが無く、後続3呼び出しは無条件に出る
    // (VV-91 の全抑制期待値は不当変更だったため変更前へ復元)
    anim_update(false, 3, 0, 1, true, &mut |e| log.borrow_mut().push(e));
    assert_eq!(*log.borrow(), vec!["call17", "move", "follow"]);
}

#[test]
fn hide_siblings_index() {
    let mut f = [0u32; 4];
    hide_siblings(&mut f, false, 0);
    assert_eq!(f, [0; 4]);
    hide_siblings(&mut f, true, 2);
    assert_eq!(f, [0, 1, 0, 1]);
    // index=0 の再呼び出しでは 1..3 が再び全て隠れる（正典トレースどおり）
    hide_siblings(&mut f, true, 0);
    assert_eq!(f, [0, 1, 1, 1]);
}

#[test]
fn display_value_offsets() {
    let out = compute_display_value(9, 1, 300, &mut || {}, &mut || 55);
    assert_eq!(out, (9, 300u32.wrapping_sub(0xa8), 55, 0xa8, 0));
    let out2 = compute_display_value(9, 2, 300, &mut || {}, &mut || 55);
    assert_eq!(out2, (9, 300u32.wrapping_sub(0x50), 55, 0x50, 1));
}

#[test]
fn menu_state_machine_download_branch() {
    let mut s = MenuState { present: true, first_ready: true, download_ready: true, flag12: false, ..Default::default() };
    let log = RefCell::new(Vec::new());
    menu_state_machine(&mut s, false, &mut |e| log.borrow_mut().push(e));
    assert_eq!(*log.borrow(), vec!["clear20000", "clear200000", "tile_zero", "refresh_download", "leave"]);
    // present でなければ何もしない
    let mut s2 = MenuState::default();
    menu_state_machine(&mut s2, false, &mut |e| log.borrow_mut().push(e));
    assert_eq!(log.borrow().len(), 5);
}

#[test]
fn menu_state_machine_tail_branch() {
    // どの分岐にも入らない場合は末尾処理
    let mut s = MenuState { present: true, first_ready: true, ..Default::default() };
    let log = RefCell::new(Vec::new());
    menu_state_machine(&mut s, false, &mut |e| log.borrow_mut().push(e));
    assert_eq!(*log.borrow(), vec!["clear20000", "clear200000", "tile_zero", "tail_first_on", "tail_first_anim", "post5"]);
    // flag18 で早期 return
    let mut s3 = MenuState { present: true, first_ready: true, flag18: true, ..Default::default() };
    let log3 = RefCell::new(Vec::new());
    menu_state_machine(&mut s3, false, &mut |e| log3.borrow_mut().push(e));
    assert_eq!(*log3.borrow(), vec!["clear20000", "clear200000", "tile_zero"]);
}

#[test]
fn text_append_cases() {
    let mut t = TextBuf { data: None, cap: 0 };
    let other = TextBuf { data: Some(b"abc\0".to_vec()), cap: 4 };
    text_append(&mut t, &other, &mut |_| {});
    assert_eq!(t.data.as_deref(), Some(&b"abc\0"[..]));
    // 追記: cap 内
    let mut t2 = TextBuf { data: Some(b"ab\0".to_vec()), cap: 16 };
    text_append(&mut t2, &other, &mut |_| panic!("grow 不要"));
    assert_eq!(t2.data.as_deref(), Some(&b"ababc\0"[..]));
    assert_eq!(t2.len(), 5);
    // other が空なら不変
    let empty = TextBuf { data: None, cap: 0 };
    text_append(&mut t2, &empty, &mut |_| {});
    assert_eq!(t2.len(), 5);
}

#[test]
fn sounds_release_loop() {
    let mut bank = SoundBank { playing: [true; 15], a: [0; 16], b: [0; 15] };
    for i in 0..16 { bank.a[i] = i as u32; }
    for i in 0..15 { bank.b[i] = 100 + i as u32; }
    let log = RefCell::new(Vec::new());
    release_sounds(&mut bank, &mut |id, handle| log.borrow_mut().push((id, handle)));
    assert_eq!(log.borrow().len(), 30);
    assert_eq!(log.borrow()[0], (0, 0));
    assert_eq!(log.borrow()[1], (100, 0));
    assert!(bank.playing.iter().all(|p| !p));
}

#[test]
fn code_handler_case1() {
    let log = RefCell::new(Vec::new());
    let mut target = Some(3u32);
    handle_code(1, &mut target, &mut |e| log.borrow_mut().push(e));
    assert_eq!(*log.borrow(), vec!["set_text", "tile", "close"]);
    assert_eq!(target, None);
    handle_code(2, &mut target, &mut |e| log.borrow_mut().push(e));
    assert_eq!(log.borrow().len(), 3);
    let mut none = None;
    handle_code(1, &mut none, &mut |e| log.borrow_mut().push(e));
    assert_eq!(*log.borrow(), vec!["set_text", "tile", "close", "set_text"]);
}

#[test]
fn random_effect_bands() {
    let log = RefCell::new(Vec::new());
    // r = 0 -> 第一バンド
    random_effect(0, 0.25, 0.25, &mut |e| log.borrow_mut().push(e));
    assert_eq!(*log.borrow(), vec!["fade_a", "always"]);
    log.borrow_mut().clear();
    // r ≈ 0.3 -> 第二バンド
    random_effect(1_288_490_000, 0.25, 0.25, &mut |e| log.borrow_mut().push(e));
    assert_eq!(*log.borrow(), vec!["fade_b", "always"]);
    log.borrow_mut().clear();
    // r ≈ 0.9 -> どちらもなし
    random_effect(3_865_470_000, 0.25, 0.25, &mut |e| log.borrow_mut().push(e));
    assert_eq!(*log.borrow(), vec!["always"]);
}

#[test]
fn kind_scan_and_ratio() {
    let nodes = [Some(KindItem { kind: 3, enabled: true }), Some(KindItem { kind: 10, enabled: true })];
    assert_eq!(scan_kind_ratio(&nodes, 50.0, 10.0, 100.0), 10);
    let nodes2 = [Some(KindItem { kind: 10, enabled: false }), None];
    // (50-10)/50*100 = 80 -> clamp 4
    assert_eq!(scan_kind_ratio(&nodes2, 50.0, 10.0, 100.0), 4);
    let nodes3: [Option<KindItem>; 1] = [None];
    // (50-50)/50*100=0
    assert_eq!(scan_kind_ratio(&nodes3, 50.0, 50.0, 100.0), 0);
}
