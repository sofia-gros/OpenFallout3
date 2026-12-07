//! VV-94 判別テスト: 本クレート分 (0068c4e0 / 0069a4b0 / 0069e2a0)。
use fo3_gamebryo_core::reatk_b1_680000c::m01::*;
use fo3_gamebryo_core::reatk_b1_680000c::m04::*;
use fo3_gamebryo_core::reatk_b1_680000c::m08::*;
use std::cell::RefCell;

#[test]
fn vv94_pain_increment_uses_double_chain() {
    // diff = 2^24+1 は f32 へ先に丸めると 2^24 になり増分がずれる。
    // 開始値を負にして 100 の頭打ちに当たらない範囲で観測する
    let mut s = PainState { pain: -503316.48, last: 0, last_hurt: 0, value_id: 0, current37: 0.0, speed: 0.0 };
    let log = RefCell::new(Vec::new());
    pain_update(&mut s, 16777217, 0, 0, &mut |t| log.borrow_mut().push(t));
    // 倍精度チェーン: -503316.48 + (16777217/1000)*30 ≒ 0.04125
    // 旧形 (f32 逐次) では 0.03125 になる
    assert!((s.pain - 0.04125).abs() < 0.001, "pain={}", s.pain);
}

#[test]
fn vv94_rendered_menu_accum_mode_is_100() {
    let log = RefCell::new(Vec::new());
    rendered_menu_init(1.0, 2.0, &mut |t| log.borrow_mut().push(t));
    assert_eq!(log.borrow()[0], "accum_new:100,1,2f7");
}

#[test]
fn vv94_timer_threshold_compare_uses_double() {
    // threshold = 1 - 2^-24、v = 2.0: 倍精度でのみ境界を超える
    let mut s = TimerState { base: 0.0, norm: 0.0, flag_b5: true, flag_b4: true, active: 0, a0: 0.0, a8: 0.0, a4: 0.0, tick_f: 0.0 };
    timer_update(&mut s, 4.0, 2.0, 0.99999994, 3.0, 7.0, 42);
    assert_eq!(s.norm, 2.0);
    assert_eq!(s.active, 1);
    assert_eq!(s.a0, 3.0);
    assert_eq!(s.a8, 7.0);
}
