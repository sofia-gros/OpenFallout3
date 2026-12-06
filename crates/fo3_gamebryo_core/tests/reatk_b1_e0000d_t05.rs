use fo3_gamebryo_core::reatk_b1_e0000d::m05::*;

#[test]
fn ebb30_bound_base_type_blocks() {
    let mut s = ScaleState { has_bound_base: true, base_type: 3, ..Default::default() };
    let mut log = Vec::new();
    set_scale(&mut s, 2.0, &mut log);
    assert!(log.is_empty());
}

#[test]
fn ebb30_rounds_and_clamps() {
    let mut s = ScaleState { node_default: true, ..Default::default() };
    let mut log = Vec::new();
    set_scale(&mut s, 20.567, &mut log);
    assert_eq!(s.object_scale, 10.0);
    assert!(log.contains(&"mark:16".to_string()));
    assert!(log.contains(&"node_scale:10".to_string()));
    assert_eq!(log.last().map(|x| x.as_str()), Some("free_buf"));
    let mut s2 = ScaleState::default();
    let mut log2 = Vec::new();
    set_scale(&mut s2, 0.001, &mut log2);
    assert_eq!(s2.object_scale, 0.01);
}

#[test]
fn ebb30_actor_controller_save_restore() {
    let mut s = ScaleState {
        node_default: true,
        is_actor: true,
        controller_present: true,
        ctrl_saved: (3.0, 4.0),
        process_present: true,
        ..Default::default()
    };
    let mut log = Vec::new();
    set_scale(&mut s, 1.5, &mut log);
    let rp = log.iter().position(|x| x == "refresh_physics").unwrap();
    let rs = log.iter().position(|x| x == "restore:3:4").unwrap();
    assert!(rp < rs);
    assert!(log.contains(&"reset_idle".to_string()));
}

#[test]
fn ebb30_player_two_nodes() {
    let mut s = ScaleState { is_player: true, node_true: true, node_false: false, ..Default::default() };
    let mut log = Vec::new();
    set_scale(&mut s, 2.0, &mut log);
    // first node scaled+updated; second node null -> no further node work
    assert_eq!(log.iter().filter(|x| x.starts_with("node_scale")).count(), 1);
}

#[test]
fn ed420_skip_by_form() {
    let mut s = UpdateRefState { form_present: true, form_is_x: true, form_type: 0x20, has_rec: false, mgr_pred: false, ..Default::default() };
    let mut log = Vec::new();
    update_ref(&mut s, &mut log);
    assert!(log.is_empty());
}

#[test]
fn ed420_ai_path() {
    let mut s = UpdateRefState { has_rec: false, has_ai: true, mgr_pred: false, ..Default::default() };
    let mut log = Vec::new();
    update_ref(&mut s, &mut log);
    assert_eq!(log, vec!["do240", "tbl_f2d0", "mgr_28e90_key"]);
}

#[test]
fn ed420_bit11_collect_path() {
    let mut s = UpdateRefState { flags: 1 << 11, mgr244_bit1: false, ..Default::default() };
    let mut log = Vec::new();
    update_ref(&mut s, &mut log);
    assert_eq!(log, vec!["collect1", "collect2:4096"]);
}

#[test]
fn ed420_rec_with_ai() {
    let mut s = UpdateRefState { has_rec: true, has_ai: true, ..Default::default() };
    let mut log = Vec::new();
    update_ref(&mut s, &mut log);
    assert_eq!(log, vec!["rec_update", "call_717b40", "list_e010", "update1c4", "call_6f6d20", "call_70a7a0"]);
}

#[test]
fn ed420_no_rec_list_nonempty_updates() {
    let mut s = UpdateRefState { has_rec: true, ..Default::default() };
    let mut log = Vec::new();
    update_ref(&mut s, &mut log);
    // has_rec true path includes update1c4; use list branch instead:
    let mut s2 = UpdateRefState { has_rec: false, mgr_pred: true, list_nonempty: true, ..Default::default() };
    let mut log2 = Vec::new();
    update_ref(&mut s2, &mut log2);
    assert_eq!(log2, vec!["update1c4"]);
    let _ = log;
}

#[test]
fn f2280_no_obj_returns() {
    let mut s = ReportState::default();
    let mut log = Vec::new();
    write_report(&mut s, &mut log);
    assert!(log.is_empty());
}

#[test]
fn f2280_writes_total() {
    let mut s = ReportState { holder_parent: Some(3), rep04: 5, rep08: 7, ..Default::default() };
    let mut log = Vec::new();
    write_report(&mut s, &mut log);
    assert_eq!(log, vec!["build_report", "write_flags:1:0", "write_total:12", "traverse"]);
}

#[test]
fn f2340_count_mismatch_actor() {
    let mut s = ReportState {
        holder_parent: Some(3),
        is_actor: true,
        process_present: true,
        stream_flags: 2,
        stream_count: 99,
        rep04: 1,
        rep08: 2,
        ..Default::default()
    };
    let mut log = Vec::new();
    read_report(&mut s, &mut log);
    assert_eq!(log, vec!["build_report", "error1", "proc_call:1", "reset_pose"]);
}

#[test]
fn f2340_match_motion6() {
    let mut s = ReportState {
        holder_parent: Some(3),
        is_actor: true,
        unk0fc: 1,
        stream_flags: 2,
        stream_count: 3,
        rep04: 1,
        rep08: 2,
        ..Default::default()
    };
    let mut log = Vec::new();
    read_report(&mut s, &mut log);
    assert_eq!(log, vec!["build_report", "apply_motion:6", "node_update", "traverse", "node_update"]);
}

#[test]
fn f2340_no_node_error2() {
    let mut s = ReportState::default();
    let mut log = Vec::new();
    read_report(&mut s, &mut log);
    assert_eq!(log, vec!["error2"]);
}
