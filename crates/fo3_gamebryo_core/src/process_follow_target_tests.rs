// Tests for 0x00734b00. Expectations written from MAPPING.md 2.2/4 only.
use crate::process_vtable_layout::HIGH_PROCESS;
use crate::process_follow_target_main::{follow_target, FollowTargetInputs, FollowTargetState};
use crate::process_model::Obj;
use std::cell::RefCell;

fn base() -> (FollowTargetInputs, FollowTargetState) {
    (FollowTargetInputs {
        time_pred: 0.0, self_state: 0, pkg_data_present: false,
        target_dead80: false, target_dead_a0: false, target_v22c: false,
        package_is_current: false, package_type: 0, package_subtype: 0,
        target_is_player: false, self_v2d8: false, player_distance: 0.0,
        player_dist_threshold: 100.0, player_moving: false, pkg_ref_present: false,
        ref_present: false, ref_is_furniture: false, actor_state: 0,
        form_special_a: false, form_special_b: false, cover_ref_present: true,
        package_radius: 200.0, target_is_furniture: false, marker_pred: false,
        marker_cell_match: false, marker_search_ok: false, marker_index: 0,
        marker_move_ok: false, cover_delta_len: 10.0, cover_limit: 20,
        package_v144_result: false, follow: false, current_pkg_present: false,
        current_pkg_type: 0, loc_ref_is_furniture: false, package_pred_9620: false,
        delta2_len: 0.0, actor_moving: false, threshold_value: 0.0,
        move_ok: true, pos_search_ok: false, pos_index: 0, path_ok: true,
        target_v100: false, target_actor_state: 0, target_pos_ptr_present: false,
        actor_pred_8220: false, package_pred_a480: false, actor_pred_3bb0: false,
        self_v22c_present: false, self_v22c_type: 0, actor_pred_e8f0: false,
        actor_pred_6950: false, player_pred_c200: false, actor_pred_c200: false,
        actor_blocked60: true, target_heading_z: 0.0, target_differs_actor: false,
        actor_flags_low: false, actor_pred_8da0: false, actor_pred_8d80: false,
        setup_result: false, frame_delta: 0.25, anim_present: false,
        anim_ready: false, data_unk4: 0, data_unkc: 0, table_value: 0,
        target_v0fc: false, actor_v218: false, target_v218: true,
        target_actor_pred: false, package_pred_3bb0: false,
        package_ref_present: false, package_ref_pred_zero: false,
        package_pred_49a0: false, package_pred_efd0: false,
        target_process_present: false, target_process_type: 0, current_time: 0.0,
    }, FollowTargetState {
        target: 5, data: 0, furniture: 0, marker: 0, flag22a: false, f44: 0,
        count58: 1, timer334: 0.0, flag375: false, f294: 0.0, f68: 0,
        self_pos_set: false,
    })
}

fn run(inp: &FollowTargetInputs, st: &mut FollowTargetState, flag_b: bool) -> (bool, Vec<(u32, Vec<i64>)>) {
    let log = RefCell::new(Vec::new());
    let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 { log.borrow_mut().push((c, a.to_vec())); 0 };
    let mut obj = Obj::new(Some(&HIGH_PROCESS));
    let mut actor = Obj::new(Some(&HIGH_PROCESS));
    let r = follow_target(&mut seam, &mut obj, &mut actor, flag_b, inp, st);
    (r, log.into_inner())
}

fn has(log: &[(u32, Vec<i64>)], callee: u32) -> bool {
    log.iter().any(|(c, _)| *c == callee)
}

#[test]
fn time_pred_blocks() {
    let (mut inp, mut st) = base();
    inp.time_pred = 0.5;
    let (r, log) = run(&inp, &mut st, true);
    assert!(!r);
    assert_eq!(log.len(), 1);
    inp.time_pred = 0.0;
    inp.self_state = 1;
    let (r2, _) = run(&inp, &mut st, true);
    assert!(!r2);
}

#[test]
fn no_target_returns() {
    let (inp, mut st) = base();
    st.target = 0;
    let (r, _) = run(&inp, &mut st, true);
    assert!(!r);
}

#[test]
fn dist600_boundary() {
    let (mut inp, mut st) = base();
    inp.package_type = 0x1c;
    inp.target_is_player = true;
    inp.self_v2d8 = true;
    inp.player_moving = true;
    inp.pkg_data_present = true;
    inp.player_distance = 700.0;
    let (r, log) = run(&inp, &mut st, false);
    assert!(!r);
    assert!(has(&log, 0x00704050));
    inp.player_distance = 600.0;
    let (_, log2) = run(&inp, &mut st, false);
    assert!(!has(&log2, 0x00704050));
}

#[test]
fn delta_equal_is_present() {
    let (mut inp, mut st) = base();
    inp.cover_delta_len = 20.0;
    inp.cover_limit = 20;
    inp.threshold_value = -1.0;
    let (_, log) = run(&inp, &mut st, false);
    assert!(!has(&log, 0x006f8a70)); // interact path, no approach move
    inp.cover_delta_len = 21.0;
    let (_, log2) = run(&inp, &mut st, false);
    assert!(has(&log2, 0x006f8a70)); // approach path
}

#[test]
fn marker_index_truncates_to_u8() {
    let (mut inp, mut st) = base();
    inp.target_is_furniture = true;
    st.furniture = 5;
    inp.actor_state = 1;
    st.marker = 0x7f;
    inp.marker_cell_match = true;
    inp.marker_search_ok = true;
    inp.marker_move_ok = true;
    inp.marker_index = 300;
    let (r, _) = run(&inp, &mut st, false);
    assert!(r);
    assert_eq!(st.marker, 44);
}

#[test]
fn timer334_decrements() {
    let (mut inp, mut st) = base();
    st.data = 9;
    st.flag375 = true;
    st.timer334 = 0.5;
    inp.anim_present = true;
    inp.anim_ready = false;
    let (r, _) = run(&inp, &mut st, true);
    assert!(!r);
    assert_eq!(st.timer334, 0.25);
    assert_eq!(st.count58, 1);
}

#[test]
fn timer334_zero_fires_and_counts() {
    let (mut inp, mut st) = base();
    st.data = 9;
    st.flag375 = true;
    st.timer334 = 0.0;
    inp.anim_present = true;
    inp.anim_ready = false;
    let (_, _) = run(&inp, &mut st, true);
    assert_eq!(st.count58, 0);
}

#[test]
fn table35_adds_v118_call() {
    let (mut inp, mut st) = base();
    st.flag375 = true;
    inp.table_value = 0x34;
    let (_, log) = run(&inp, &mut st, true);
    let (mut inp2, mut st2) = base();
    st2.flag375 = true;
    inp2.table_value = 0x35;
    let (_, log2) = run(&inp2, &mut st2, true);
    assert_eq!(log2.len(), log.len() + 1);
}

#[test]
fn tail_releases_data() {
    let (inp, mut st) = base();
    st.data = 9;
    st.flag375 = true;
    st.timer334 = 0.5;
    // anim absent -> tail condition can fire after the branch falls through
    let (r, _) = run(&inp, &mut st, true);
    assert!(r);
    assert_eq!(st.data, 0);
    assert_eq!(st.f68, 0);
}
