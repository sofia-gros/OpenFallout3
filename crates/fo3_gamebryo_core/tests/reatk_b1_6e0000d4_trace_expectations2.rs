//! Trace expectations for 006edbe0 / 006e6a40 / 006ee300, written before impl.
use fo3_gamebryo_core::reatk_b1_6e0000d4::m04::*;
use fo3_gamebryo_core::reatk_b1_6e0000d4::m05::*;
use fo3_gamebryo_core::reatk_b1_6e0000d4::m07::*;
use fo3_gamebryo_core::reatk_b1_6e0000d4::m08::*;

fn frame_default() -> FrameIn {
    FrameIn { tab_down: false, alt_down: false, sky_mode: 0, different_menu: false,
        paused: false, f3: false, f5: false, f6: false, has_cell_flag: false,
        start_menu_hidden: true, start_menu_active: false, alt_menu_check: false,
        tes_flag: false, tes_busy: false, havok_mode: 0, scene_mode: 0,
        flag_8f061: false, has_mgr: false, mgr_active: false, check19160: false,
        code_191a0: 0, code_19d10: false, iface_present: true, cursor_flag: false,
        cursor_obj_present: true, cursor_value: false, flag_74864: false,
        mode_value: 1, flag_6f4f3: false, flag_a0f7: false }
}

#[test]
fn edbe0_tab_alt_returns_immediately() {
    let mut inp = frame_default();
    inp.tab_down = true; inp.alt_down = true;
    let mut st = FrameState::default();
    let log = run_frame(&inp, &mut st);
    assert!(log.is_empty());
    assert_eq!(st.frame, 0);
}

#[test]
fn edbe0_havok1_branch_and_mode_clamp() {
    let mut inp = frame_default();
    inp.havok_mode = 1; inp.mode_value = 3;
    let mut st = FrameState::default();
    let log = run_frame(&inp, &mut st);
    // havok==1 branch inserts the extra physics step between de60 and ed50.
    let i = log.iter().position(|s| *s == "step_78de60").unwrap();
    assert_eq!(log[i + 1], "step_634f80");
    assert_eq!(log[i + 2], "step_78ed50");
    assert_eq!(st.mode4, 0); // mode 3 -> 0
    assert_eq!(st.frame, 1);
    assert_eq!(st.counter2, 1); // !f3
}

#[test]
fn edbe0_mode_clamp_other() {
    let mut inp = frame_default();
    inp.mode_value = 7;
    let mut st = FrameState::default();
    run_frame(&inp, &mut st);
    assert_eq!(st.mode4, 2); // >2 and !=3 -> 2
}

#[test]
fn e6a40_context_mode_and_port() {
    let mut inp = view_default();
    inp.context_type = 2; inp.context_single = 1;
    let mut st = ViewState::default();
    let log = run_view(&inp, &mut st);
    assert!(log.contains(&"context_set_mode"));
    assert!(log.contains(&"view_port_full")); // flag_16f216 default false -> actually full-rect branch
}

#[test]
fn e6a40_hidden_absent_skips_menu_block() {
    let inp = view_default();
    let mut st = ViewState::default();
    let log = run_view(&inp, &mut st);
    assert!(!log.contains(&"menu_699c10"));
    assert!(log.contains(&"resource_render"));
}

#[test]
fn ee300_already_running_returns_zero() {
    let mut inp = startup_default();
    inp.last_error_b7 = true;
    let (res, log) = run_startup(&inp);
    assert_eq!(res, StartupResult::Early(0));
    assert_eq!(log, vec!["create_mutex", "msgbox_already"]);
}

#[test]
fn ee300_single_processor_bumped_and_continues() {
    let mut inp = startup_default();
    inp.processors = 1;
    let (res, mut st_log) = run_startup(&inp);
    assert_eq!(res, StartupResult::Continue);
    assert!(st_log.contains(&"processors_bumped"));
    st_log.clear();
}

#[test]
fn ee300_loop_foreground_frame_and_break() {
    let mut inp = loop_default();
    inp.messages = vec![false];
    inp.quit = true;
    let mut st = LoopState::default();
    let (brk, log) = run_iteration(&inp, &mut st);
    assert!(brk);
    assert_eq!(log, vec!["msg_translate", "msg_dispatch", "main_loop_frame"]);
}

#[test]
fn ee300_loop_background_pauses() {
    let mut inp = loop_default();
    inp.foreground = false;
    let mut st = LoopState::default();
    let (brk, log) = run_iteration(&inp, &mut st);
    assert!(!brk);
    assert!(st.paused);
    assert!(log.contains(&"sleep50"));
    assert!(!log.contains(&"main_loop_frame"));
}

#[test]
fn ee300_shutdown_order() {
    let inp = shutdown_default();
    let (res, log) = run_shutdown(&inp);
    assert_eq!(res, 0);
    assert_eq!(log.first().copied(), Some("set_running0"));
    assert_eq!(log.last().copied(), Some("memctx_end"));
}
