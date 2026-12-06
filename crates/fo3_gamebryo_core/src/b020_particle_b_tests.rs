use crate::b020_particle_b::*;

struct FakeInterp {
    always: bool,
    value: Option<f32>,
}
impl InterpolatorSeam for FakeInterp {
    fn always_update(&self) -> bool {
        self.always
    }
    fn update(&self, _t: f32) -> Option<f32> {
        self.value
    }
}

/// フラグ 0x20 でコントローラ時刻は外部定数へ設定される。
#[test]
fn float_ctlr_flagged_sets_time() {
    let mut time = 1.0;
    update_float_controller(0x20, &mut time, 7.5, &|_| false, 0.0, None, &|_| {});
    assert_eq!(time, 7.5);
}

/// 前進し補間子が値を返せば対象設定へ渡る。
#[test]
fn float_ctlr_advance_evaluates() {
    let mut time = 2.0;
    let interp = FakeInterp { always: true, value: Some(3.25) };
    let got = std::cell::Cell::new(0.0);
    update_float_controller(0, &mut time, 7.5, &|_| true, 0.0, Some(&interp), &|v| got.set(v));
    assert_eq!(got.get(), 3.25);
}

/// 常時更新でない補間子は評価されない。
#[test]
fn float_ctlr_not_always_update_skips() {
    let mut time = 2.0;
    let interp = FakeInterp { always: false, value: Some(3.25) };
    let got = std::cell::Cell::new(0.0);
    update_float_controller(0, &mut time, 7.5, &|_| true, 0.0, Some(&interp), &|v| got.set(v));
    assert_eq!(got.get(), 0.0);
}

/// 放射フィールド: 経過時間 1.0、影響度 3.0、位置 (1,0,0)、
/// 差分 (0.5,0,0) → 0.5×3 = 1.5 が第 1 成分へ加算される。
/// 経過時間 0 の粒子は位置カーソルを消費しない。
#[test]
fn radial_field_update_skips_zero_dt() {
    let mut infos = [
        RadialParticleInfo { z_value: 1.0, value: [0.0; 3] },
        RadialParticleInfo { z_value: 0.0, value: [0.0; 3] },
    ];
    let positions = [[1.0, 0.0, 0.0], [9.0, 9.0, 9.0]];
    update_radial_field(3.0, 1.0, [0.5, 0.0, 0.0], &positions, &mut infos);
    assert_eq!(infos[0].value, [0.0; 3]);
    assert_eq!(infos[1].value, [1.5, 0.0, 0.0]);
}

/// 種別チェーンにトークンがあれば真。
#[test]
fn reset_target_type_walks_chain() {
    assert!(is_reset_target_of_type(Some(&[1, RESET_TARGET_RTTI_TOKEN, 3])));
    assert!(!is_reset_target_of_type(Some(&[1, 2])));
    assert!(!is_reset_target_of_type(None));
}

/// リセット更新: フラグは 0xfff9 でマスクされ、現在値が開始値より
/// 大きければ通知が立ち、現在値は開始値へ戻る。
#[test]
fn reset_on_loop_updates() {
    let mut s = ResetOnLoopState {
        flags: 0xffff,
        start_value: 2.0,
        current_value: 5.0,
        has_target: true,
    };
    let notify = update_reset_on_loop(&mut s, 0.0, -1.0, &|_| 0);
    assert_eq!(s.flags, 0xfff9);
    assert!(notify);
    assert_eq!(s.current_value, 2.0);
}
