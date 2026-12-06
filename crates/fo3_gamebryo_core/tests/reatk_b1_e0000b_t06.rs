//! トレースだけから書いた期待値 (実装前作成)。
use fo3_gamebryo_core::reatk_b1_e0000b::m06::*;
use fo3_gamebryo_core::reatk_b1_e0000b::m06b::*;
use fo3_gamebryo_core::reatk_b1_e0000b::Log;

#[test]
fn f1750_ref_check() {
    let base = R1750 { present: true, vptr_match: true, kind: 9, cell_match: true, loaded: true, default_result: false };
    assert!(ref_check(&base));
    assert!(!ref_check(&R1750 { kind: 8, ..base }));
    assert!(!ref_check(&R1750 { loaded: false, kind: 9, ..base }));
    assert!(!ref_check(&R1750 { cell_match: false, ..base }));
    assert!(ref_check(&R1750 { kind: 3, default_result: true, ..base }));
    assert!(!ref_check(&R1750 { present: false, ..base }));
    assert!(!ref_check(&R1750 { vptr_match: false, ..base }));
}
#[test]
fn f1810_event() {
    let base = E1810 { present: true, type_match: true, kind: 6, target_ok: true, loaded: false, default_result: false, a: true, b: false };
    assert!(!event_check(&E1810 { a: false, ..base }));
    assert!(event_check(&E1810 { a: true, b: true, ..base }));
    assert!(event_check(&E1810 { a: true, b: false, kind: 8, loaded: true, ..base }));
    assert!(event_check(&E1810 { a: true, b: false, kind: 8, loaded: false, ..base }));
    assert!(!event_check(&E1810 { a: true, b: true, kind: 8, loaded: false, ..base }));
    assert!(event_check(&E1810 { a: true, b: false, kind: 9, loaded: false, ..base }));
    assert!(!event_check(&E1810 { a: true, target_ok: false, ..base }));
    assert!(event_check(&E1810 { a: true, kind: 2, default_result: true, ..base }));
    assert!(!event_check(&E1810 { a: false, kind: 2, default_result: true, ..base }));
}
#[test]
fn f1e90_size() {
    // visitor sets unk02=2, unk04=3
    let mut data = DataRec::default();
    let (size, out) = report_size(true, Some(&mut data), 11, 22, 33, &mut |d| { d.unk02 = 2; d.unk04 = 3; });
    assert_eq!(out.unk08, 22);
    assert_eq!(out.unk0c, 33);
    assert_eq!(out.unk10, 11);
    assert_eq!(out.unk00 & 4, 4);
    // result = 3 + (2+3) + 2*0x18 + 5*0x1c = 3+5+48+140 = 196
    assert_eq!(size, 196);
    // no obj -> 0
    let (size, _) = report_size(false, None, 11, 22, 33, &mut |_| {});
    assert_eq!(size, 0);
    // only unk02: flags |= 1, result = 3 + 0 + 2*24 + 2*28 = 107
    let mut data = DataRec::default();
    let (size, out) = report_size(true, Some(&mut data), 0, 22, 33, &mut |d| { d.unk02 = 2; });
    assert_eq!(out.unk00 & 1, 1);
    assert_eq!(size, 107);
}
#[test]
fn f1fa0_append() {
    let mut log = Log::new();
    append_report(true, 2, 3, &mut log);
    assert_eq!(log, ["append_data", "append_count5", "traverse"]);
    let mut log = Log::new();
    append_report(false, 2, 3, &mut log);
    assert!(log.is_empty());
}
#[test]
fn f2040_teleport() {
    let base = Tp { dest_ok: true, resolved_cell: Some(1), world_present: false, world_cell: None, loaded: true, match_ok: false };
    let mut log = Log::new();
    assert!(teleport(&base, &mut log));
    assert_eq!(log, ["get_dest", "resolve", "set_pos", "set_rot", "enter_cell", "root_write"]);
    // not loaded and no cell -> false
    let mut log = Log::new();
    assert!(!teleport(&Tp { resolved_cell: None, loaded: false, ..base }, &mut log));
    // world present replaces cell; world cell flags24 bit0 clear -> enter_world
    let mut log = Log::new();
    assert!(teleport(&Tp { world_present: true, world_cell: Some(0), ..base }, &mut log));
    assert!(log.contains(&"enter_world"));
    let mut log = Log::new();
    assert!(!teleport(&Tp { dest_ok: false, ..base }, &mut log));
    assert!(log.is_empty());
}
#[test]
fn f21d0_report() {
    let mut log = Log::new();
    let r = fill_report(true, 11, 22, 33, (2, 3, 0), &mut log).unwrap();
    assert_eq!((r.unk10, r.unk14, r.unk18), (22, 33, 11));
    assert_eq!(r.flags & 4, 4);
    assert_eq!(r.flags & 1, 0);
    let r = fill_report(true, 11, 22, 33, (2, 0, 5), &mut Log::new()).unwrap();
    assert_eq!(r.flags, 5);
    assert!(fill_report(false, 11, 22, 33, (0, 0, 0), &mut Log::new()).is_none());
}
#[test]
fn f27c0_chain() {
    assert_eq!(lock_level(-1, Some(-1), Some((false, 4)), None), 4);
    assert_eq!(lock_level(3, None, None, None), 3);
    assert_eq!(lock_level(-1, Some(8), None, None), 8);
    assert_eq!(lock_level(-1, None, Some((true, 4)), Some(6)), 6);
    assert_eq!(lock_level(-1, None, Some((false, -1)), Some(-1)), 0);
    assert_eq!(lock_level(-1, None, None, None), 0);
}
#[test]
fn f2840_traverse() {
    let leaf = QNode { visited: false, head: None, items: vec![] };
    let root = QNode { visited: false, head: Some(Box::new(leaf)), items: vec![] };
    let mut log = Log::new();
    traverse(&root, &mut log);
    assert_eq!(log, ["insert", "self_call", "insert", "cleanup", "cleanup"]);
    let root = QNode { visited: true, head: None, items: vec![] };
    let mut log = Log::new();
    traverse(&root, &mut log);
    assert_eq!(log, ["cleanup"]);
}
#[test]
fn f2970_scan() {
    // global 10, delta 2 -> value 12; elem 5 (>2, <=12) -> call; elem 20 (>12) -> found
    let nodes = vec![
        N2970 { has_next: true, data: Some((5.0, 1)) },
        N2970 { has_next: false, data: Some((20.0, 2)) },
    ];
    let mut log = Log::new();
    let (found, stored) = scan_list(10.0, 2.0, &nodes, &mut log);
    assert!(found);
    assert_eq!(stored, 12.0);
    assert_eq!(log, ["call_elem", "store"]);
    // nothing beyond -> set flag, store 0
    let nodes = vec![N2970 { has_next: false, data: Some((1.0, 1)) }];
    let mut log = Log::new();
    let (found, stored) = scan_list(10.0, 2.0, &nodes, &mut log);
    assert!(!found);
    assert_eq!(stored, 0.0);
    assert_eq!(log, ["set_flag", "store"]);
    // terminator node: no next and no data -> break
    let nodes = vec![N2970 { has_next: false, data: None }];
    let mut log = Log::new();
    let (found, _) = scan_list(10.0, 2.0, &nodes, &mut log);
    assert!(!found);
}
#[test]
fn f3090_cleanup() {
    let mut log = Log::new();
    cleanup_refs(Some(X3090 { abc_owner: Some(7), self_owner: 7, target: Some(vec![true, false]) }), 1, 2, &mut log);
    assert_eq!(log, ["clear_extra", "item_set_self", "item_set_zero", "list_cleanup", "tail_call"]);
    let mut log = Log::new();
    cleanup_refs(None, 1, 2, &mut log);
    assert_eq!(log, ["tail_call"]);
    // abc owner different -> no clear
    let mut log = Log::new();
    cleanup_refs(Some(X3090 { abc_owner: Some(8), self_owner: 7, target: None }), 1, 2, &mut log);
    assert_eq!(log, ["tail_call"]);
}
#[test]
fn f3150_stage() {
    let mut log = Log::new();
    stage_notify(Some((1, true, false)), &mut log);
    assert_eq!(log, ["holder_call1", "holder_call2", "holder_call3"]);
    let mut log = Log::new();
    stage_notify(Some((0, false, true)), &mut log);
    assert_eq!(log, ["holder_call1", "holder_call2", "holder_call3"]);
    let mut log = Log::new();
    stage_notify(Some((1, false, false)), &mut log);
    assert!(log.is_empty());
    let mut log = Log::new();
    stage_notify(None, &mut log);
    assert!(log.is_empty());
}
#[test]
fn f3990_ownership() {
    let base = Own { owner: None, actor: None, owner_type8_flag9: None, global_value: None, use_faction: false };
    assert!(is_owned(&base));
    // owner == base id -> true
    let o = Own { owner: Some(5), actor: Some(ActorIn { base_id: 5, form_type: 0, in_faction: false }), ..base };
    assert!(is_owned(&o));
    // owner != base, no faction, global 0 -> false
    let o = Own { owner: Some(5), actor: Some(ActorIn { base_id: 6, form_type: 0, in_faction: false }), global_value: Some(0.0), ..base };
    assert!(!is_owned(&o));
    // faction flag9, use via faction, actor base type 42 and in faction -> true
    let o = Own { owner: Some(5), actor: Some(ActorIn { base_id: 6, form_type: 42, in_faction: true }), owner_type8_flag9: Some(true), ..base };
    assert!(is_owned(&o));
    // owner present, actor absent -> false
    let o = Own { owner: Some(5), ..base };
    assert!(!is_owned(&o));
}
#[test]
fn f41c0_refresh() {
    let mut log = Log::new();
    refresh_ref(R41 { global_present: false, tls1: false, tls2: false, tls3: false, x: 0, has3d: true, extra_present: true }, &mut log);
    assert_eq!(log, ["pre_call", "refresh_call", "get_extra", "remove_extra0", "mode_call", "extra_mode250", "readd_extra", "set3d", "remove_extra1"]);
    // tls all true, no extra, x nonzero
    let mut log = Log::new();
    refresh_ref(R41 { global_present: true, tls1: true, tls2: true, tls3: true, x: 9, has3d: false, extra_present: false }, &mut log);
    assert_eq!(log, ["refresh_call", "mode_call", "extra_modeb90", "apply_x"]);
}
