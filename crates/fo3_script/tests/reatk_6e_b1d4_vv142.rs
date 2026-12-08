use fo3_script::reatk_6e_b1d4::m04::*;
use fo3_script::reatk_6e_b1d4::m07::*;
use fo3_script::reatk_6e_b1d4::m08::*;

fn frame_default() -> FrameIn {
    FrameIn { tab_down: false, alt_down: false, sky_mode: 0, different_menu: false,
        paused: false, f3: false, f5: false, f6: false, f3_b: false, f5_b: false, f6_b: false,
        has_cell_flag: false, start_menu_hidden: true, start_menu_active: false,
        alt_menu_check: false, tes_flag: false, tes_busy: false, havok_mode: 0,
        scene_mode: 0, flag_8f061: false, has_mgr: false, mgr_active: false,
        check19160: false, code_191a0: 0, code_19d10: false, iface_present: true,
        cursor_flag: false, cursor_obj_present: true, cursor_value: false,
        flag_74864: false, mode_value: 1, flag_6f4f3: false, flag_a0f7: false }
}

// 006edbe0: branches after the second flag refresh use the second reading,
// not the entry snapshot. First reading f3=true (step_ea9b0 off), second
// reading f3=false: the post-refresh steps must run.
#[test]
fn vv142_run_frame_uses_second_flag_reading() {
    let mut inp = frame_default();
    inp.f3 = true;
    inp.f3_b = false;
    let mut st = FrameState::default();
    let log = run_frame(&inp, &mut st);
    assert!(log.contains(&"step_ea9b0_off"));
    assert!(log.contains(&"step_4918f0"));
    assert_eq!(st.counter2, 1);
    // And the reverse: first false, second true -> post-refresh steps off.
    let mut inp2 = frame_default();
    inp2.f3 = false;
    inp2.f3_b = true;
    let mut st2 = FrameState::default();
    let log2 = run_frame(&inp2, &mut st2);
    assert!(log2.contains(&"step_ea9b0_on"));
    assert!(!log2.contains(&"step_4918f0"));
    assert_eq!(st2.counter2, 0);
}

// 006ee300: run_main drives startup -> message loop iterations -> shutdown
// and returns 0; an early startup exit returns before any loop step.
#[test]
fn vv142_run_main_runs_loop_and_shutdown() {
    let startup = startup_default();
    let mut it = loop_default();
    it.quit = true;
    let shutdown = shutdown_default();
    let (code, log) = run_main(&startup, &[it], &shutdown);
    assert_eq!(code, 0);
    let pos = |name: &str| log.iter().position(|e| e == &name).unwrap();
    assert!(pos("step_aa4b30") < pos("set_running0"));
    let mut early = startup_default();
    early.last_error_b7 = true;
    let (code2, log2) = run_main(&early, &[], &shutdown);
    assert_eq!(code2, 0);
    assert!(!log2.contains(&"set_running0"));
}
