use fo3_gamebryo_core::reatk_b1_e0000d::m01::*;

fn rf(id: i32) -> RefInfo {
    RefInfo { id, ..Default::default() }
}

#[test]
fn e0890_deleted_skipped_marker_and_lists() {
    let mut s = CellLoadState {
        loaded_present: false,
        refs: vec![
            RefInfo { deleted: true, ..rf(1) },
            RefInfo { marker: true, linked: Some(3), ..rf(2) },
            RefInfo { pred_be0: true, pred_78c0: true, ..rf(3) },
            RefInfo { is_actor: true, pred_be0: true, pred_78c0: false, ..rf(4) },
        ],
        node_ids: vec![10, 11, 12, 13],
        world_list: Some(vec![9]),
        ..Default::default()
    };
    let mut log = Vec::new();
    load_cell_refs(&mut s, &mut log);
    assert!(s.loaded_present);
    assert_eq!(log[0], "create_loaded");
    assert!(log.contains(&"lock".to_string()));
    assert!(log.contains(&"proc:2".to_string()));
    // list4C head-insert: only ref3 (non-actor, pred_be0)
    assert_eq!(s.list4c, vec![3]);
    // list54 head-insert: ref3 only (ref4 pred_78c0 false)
    assert_eq!(s.list54, vec![3]);
    // marker ref2 linked to index3 (node 13); child node 11 != 13 -> attach
    assert!(log.contains(&"attach:11:13".to_string()));
    // world list processed after unlock
    let unlock_pos = log.iter().position(|x| x == "unlock").unwrap();
    let proc9_pos = log.iter().position(|x| x == "proc:9").unwrap();
    assert!(proc9_pos > unlock_pos);
}

#[test]
fn e0890_flag24_bit0_skips_world() {
    let mut s = CellLoadState { loaded_present: true, flag24: 1, world_list: Some(vec![9]), ..Default::default() };
    let mut log = Vec::new();
    load_cell_refs(&mut s, &mut log);
    assert!(!log.contains(&"proc:9".to_string()));
    assert!(!log.contains(&"create_loaded".to_string()));
}

#[test]
fn e0b30_teardown_order() {
    let mut s = MgrState {
        mgr_present: true,
        map_entries: vec![
            MapEntry { key_present: true, value_present: true, file_type: 2, key_id: 7 },
            MapEntry { key_present: true, value_present: true, file_type: 1, key_id: 8 },
            MapEntry { key_present: false, value_present: true, file_type: 2, key_id: 9 },
        ],
        obj00_present: true,
        target_present: true,
    };
    let mut log = Vec::new();
    teardown_mgr(&mut s, &mut log);
    assert_eq!(log, vec!["clear4c", "clear54", "key_call:7", "self_call", "target_call", "delete_mgr"]);
    assert!(!s.mgr_present);
}

#[test]
fn e0b30_no_mgr_noop() {
    let mut s = MgrState::default();
    let mut log = Vec::new();
    teardown_mgr(&mut s, &mut log);
    assert!(log.is_empty());
}

#[test]
fn e25e0_empty_returns_default() {
    let mut s = BoundsState { default_out: [1.0, 2.0, 3.0], ..Default::default() };
    let mut log = Vec::new();
    let out = compute_cell_bounds(&mut s, &mut log);
    assert_eq!(out, [1.0, 2.0, 3.0]);
}

#[test]
fn e25e0_single_ref_center_is_pos() {
    let mut s = BoundsState {
        default_out: [0.0; 3],
        limit_xy: 100.0,
        limit_mid: 50.0,
        high_init: -3.4e38,
        refs: vec![BoundRef { present: true, base_present: true, base_type: 1, pos: [10.0, 20.0, 30.0], ..Default::default() }],
    };
    let mut log = Vec::new();
    let out = compute_cell_bounds(&mut s, &mut log);
    assert_eq!(out, [10.0, 20.0, 30.0]);
}

#[test]
fn e25e0_skips_excluded_types_and_far_ref_fallback() {
    let mut s = BoundsState {
        default_out: [0.0; 3],
        limit_xy: 100.0,
        limit_mid: 50.0,
        high_init: -3.4e38,
        refs: vec![
            BoundRef { present: true, base_present: true, base_type: 0x1e, pos: [5.0; 3], ..Default::default() },
            BoundRef { present: true, base_present: true, base_type: 1, pos: [1000.0, 0.0, 0.0], extra_f: false, id: 42, safe_pos: [1.0, 1.0, 1.0], ..Default::default() },
        ],
    };
    let mut log = Vec::new();
    let out = compute_cell_bounds(&mut s, &mut log);
    // far ref without extra -> fallback: not counted, out stays default
    assert_eq!(out, [0.0; 3]);
    assert!(log.contains(&"warn2:42".to_string()));
    assert!(log.contains(&"fix_safe:42".to_string()));
}

#[test]
fn e25e0_extra_fix_then_counted() {
    let mut s = BoundsState {
        default_out: [0.0; 3],
        limit_xy: 100.0,
        limit_mid: 50.0,
        high_init: -3.4e38,
        refs: vec![BoundRef { present: true, base_present: true, base_type: 1, pos: [1000.0, 0.0, 0.0], extra_f: true, id: 7, fixed_pos: [3.0, 4.0, 5.0], safe_pos: [9.0; 3], ..Default::default() }],
    };
    let mut log = Vec::new();
    let out = compute_cell_bounds(&mut s, &mut log);
    assert_eq!(out, [3.0, 4.0, 5.0]);
    assert!(log.contains(&"warn1:7".to_string()));
}
