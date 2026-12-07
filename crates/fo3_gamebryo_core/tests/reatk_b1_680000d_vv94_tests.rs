//! VV-94 判別テスト: 0068db00 のゲート seam 入力。
use fo3_gamebryo_core::reatk_b1_680000d::m03::*;

fn base() -> VatsExitIn {
    VatsExitIn {
        menu_present: true,
        menu_state: 1,
        unkf3: true,
        tile_present: true,
        ready: true,
        roll: 0.5,
        threshold: 0.9,
        entry_allowed: true,
        is_bit1: false,
        cam_mode: false,
        timer_dirty: true,
        controller_present: true,
    }
}

#[test]
fn vv94_vats_exit_sound_gated_by_bit1() {
    let mut inp = base();
    inp.is_bit1 = true;
    let ev = vats_exit(&inp);
    assert!(!ev.iter().any(|e| *e == "sound:UIVATSExit"), "{ev:?}");
    assert!(!ev.iter().any(|e| *e == "sound:UIVATSEnterFail"), "{ev:?}");
    // ready 音は別系統で影響を受けない
    assert!(ev.iter().any(|e| *e == "sound:UIVATSReady"));
}

#[test]
fn vv94_vats_exit_sound_name_selected_by_cam_mode() {
    let ev = vats_exit(&base());
    assert!(ev.iter().any(|e| *e == "sound:UIVATSExit"), "{ev:?}");
    let mut inp = base();
    inp.cam_mode = true;
    let ev2 = vats_exit(&inp);
    assert!(ev2.iter().any(|e| *e == "sound:UIVATSEnterFail"), "{ev2:?}");
}

#[test]
fn vv94_vats_exit_cleanup_and_delete_gated() {
    let mut inp = base();
    inp.timer_dirty = false;
    let ev = vats_exit(&inp);
    assert!(!ev.iter().any(|e| *e == "cleanup_input"), "{ev:?}");
    // 削除は未 ready 経路でのみ現れ、制御オブジェクト不在では記録されない
    let mut inp2 = base();
    inp2.ready = false;
    inp2.controller_present = false;
    let ev2 = vats_exit(&inp2);
    assert!(!ev2.iter().any(|e| *e == "delete_controller"), "{ev2:?}");
    let mut inp3 = base();
    inp3.ready = false;
    let ev3 = vats_exit(&inp3);
    assert!(ev3.iter().any(|e| *e == "delete_controller"), "{ev3:?}");
}
