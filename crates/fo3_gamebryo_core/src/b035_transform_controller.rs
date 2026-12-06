//! 変換コントローラ（別系統の変種）の下書き。
//!
//! 対象オブジェクトの平行移動・回転・拡縮を補間器から書き込む
//! 本体群。未設定センチネルと異なる成分だけを保持値へ反映し、
//! 変更通知を成分ごとに送る。

use crate::b035_single_interp_controller::RefCounted;

/// 未設定を表す浮動小数センチネル（負の最大有限値）。
pub const TRANSFORM_UNSET: f32 = -3.402_823_5e38;

/// 四元数（x, y, z, w の順ではなく原典の並びを配列で保持）。
pub type Quat4 = [f32; 4];
/// 3 成分ベクトル。
pub type Vec3 = [f32; 3];

/// 変換コントローラの状態。
#[derive(Clone, Debug, PartialEq)]
pub struct TransformControllerState {
    /// 保持する補間器。
    pub interpolator: Option<RefCounted>,
    /// 対象オブジェクトへの参照。
    pub target_present: bool,
    /// 現在の補間時刻。
    pub current_time: f32,
    /// 管理側制御かどうか。
    pub manager_controlled: bool,
    /// 保持する回転。
    pub rotation: Quat4,
    /// 保持する拡縮。
    pub scale: f32,
    /// 保持する平行移動。
    pub translate: Vec3,
    /// 通知先があるかどうか。
    pub notify_present: bool,
}

impl Default for TransformControllerState {
    fn default() -> Self {
        Self {
            interpolator: None,
            target_present: false,
            current_time: 0.0,
            manager_controlled: false,
            rotation: [0.0; 4],
            scale: 1.0,
            translate: [0.0; 3],
            notify_present: false,
        }
    }
}

/// 生成本体。コントローラ有効化フックを呼ぶ。
pub fn create_transform_controller_shell(activate: &mut dyn FnMut()) {
    activate();
}

/// 破棄本体。補間器があれば参照を減らし 0 で削除フックを呼び、
/// その後基底破棄フックを呼ぶ。
pub fn destroy_transform_controller(
    state: &mut TransformControllerState,
    delete_interp: &mut dyn FnMut(),
    base_destroy: &mut dyn FnMut(),
) {
    if let Some(mut p) = state.interpolator.take() {
        if p.dec_ref() {
            delete_interp();
        }
    }
    base_destroy();
}

/// 対象の現在変換から補間器を生成する本体。対象の回転行列を
/// 四元数へ変換し、拡縮・平行移動・回転を集めた変換で生成
/// フックを呼ぶ。確保失敗時は None を返す（部分着地：確保と
/// 生成は名前つきシーム）。
pub fn create_interpolator_from_target(
    target_scale: f32,
    target_translate: Vec3,
    quat_from_matrix: &mut dyn FnMut() -> Quat4,
    create: &mut dyn FnMut(f32, Vec3, Quat4) -> Option<RefCounted>,
) -> Option<RefCounted> {
    let rotate = quat_from_matrix();
    create(target_scale, target_translate, rotate)
}

/// バイナリ読み込み本体。基底読み込みの後、ストリーム版数が
/// 境界値未満ならストリーム状態のリセットフックを呼ぶ。
pub fn load_binary_transform_controller(
    stream_version: u32,
    base_load: &mut dyn FnMut(),
    reset_stream: &mut dyn FnMut(),
) {
    base_load();
    if stream_version < 0x0A01_0068 {
        reset_stream();
    }
}

/// 変換値の設定本体。回転第 2 成分、拡縮、平行移動第 1 成分の
/// 順にセンチネルと比較し、異なる場合だけ保持値へ代入して
/// 対応する通知フックを呼ぶ。
pub fn set_transform_values(
    state: &mut TransformControllerState,
    translate: Vec3,
    rotation: Quat4,
    scale: f32,
    notify_rotate: &mut dyn FnMut(),
    notify_scale: &mut dyn FnMut(),
    notify_translate: &mut dyn FnMut(),
) {
    if rotation[1] != TRANSFORM_UNSET {
        state.rotation = rotation;
        if state.notify_present {
            notify_rotate();
        }
    }
    if scale != TRANSFORM_UNSET {
        state.scale = scale;
        if state.notify_present {
            notify_scale();
        }
    }
    if translate[0] != TRANSFORM_UNSET {
        state.translate = translate;
        if state.notify_present {
            notify_translate();
        }
    }
}

/// 初期化オブジェクト生成の振り分け本体。種別バイトが 0 で
/// なければ大きい方の初期化、0 なら小さい方の初期化を生成
/// フックへ委ねる（部分着地：確保と初期化は名前つきシーム）。
pub fn create_transform_init(
    kind: u8,
    a2: i32,
    a4: f32,
    a5: i32,
    create_a: &mut dyn FnMut(i32, f32, i32) -> Option<i32>,
    create_b: &mut dyn FnMut(i32, f32, i32) -> Option<i32>,
) -> Option<i32> {
    if kind != 0 {
        create_a(a2, a4, a5)
    } else {
        create_b(a2, a4, a5)
    }
}

/// 更新本体。管理側制御なら補間時刻へ管理センチネルを書き込む。
/// そうでなく時刻前進フックが成功し、かつ補間器が無いか常時
/// 更新でない場合は何もしない。補間器の更新フックが成功した
/// とき、センチネルでない成分だけを対象へ書き込み、拡縮は
/// 絶対値を取る。
#[allow(clippy::too_many_arguments)]
pub fn update_transform_controller(
    state: &mut TransformControllerState,
    manager_sentinel: f32,
    advance: &mut dyn FnMut() -> bool,
    always_update: &mut dyn FnMut() -> bool,
    interp_update: &mut dyn FnMut(f32) -> Option<(Vec3, Quat4, f32)>,
    target: &mut TransformTarget,
    rotate_to_matrix: &mut dyn FnMut(Quat4, &mut [f32; 9]),
) {
    if state.manager_controlled {
        state.current_time = manager_sentinel;
    } else if advance() && (state.interpolator.is_none() || !always_update()) {
        return;
    }
    if state.interpolator.is_none() {
        return;
    }
    if let Some((translate, rotation, scale)) = interp_update(state.current_time) {
        if translate[0] != TRANSFORM_UNSET {
            target.translate = translate;
        }
        if rotation[1] != TRANSFORM_UNSET {
            rotate_to_matrix(rotation, &mut target.rotate_matrix);
        }
        if scale != TRANSFORM_UNSET {
            target.scale = scale.abs();
        }
    }
}

/// 更新対象オブジェクトの状態。
#[derive(Clone, Debug, PartialEq)]
pub struct TransformTarget {
    /// 平行移動。
    pub translate: Vec3,
    /// 回転行列（行優先 9 成分）。
    pub rotate_matrix: [f32; 9],
    /// 拡縮。
    pub scale: f32,
}

/// 複製処理本体。基底複製フックの後、補間器があれば複製フック
/// で新しい補間器を得て、複製先の保持補間器を参照カウント
/// 調整つきで差し替える。
pub fn process_clone_transform_controller(
    state: &TransformControllerState,
    dest: &mut TransformControllerState,
    base_clone: &mut dyn FnMut(),
    clone_interp: &mut dyn FnMut() -> RefCounted,
    delete_old: &mut dyn FnMut(),
) {
    base_clone();
    if state.interpolator.is_some() {
        let mut new = clone_interp();
        if dest.interpolator != Some(new) {
            if let Some(mut old) = dest.interpolator.take() {
                let _ = old.dec_ref();
                if old.deleted {
                    delete_old();
                }
            }
            new.inc_ref();
            dest.interpolator = Some(new);
        }
    }
}

/// 変換コントローラ生成本体。補間器と追加語を 0 で初期化し、
/// 基底生成フックへ 2 引数を渡す。
pub fn new_transform_controller(
    a1: i32,
    a2: i32,
    base_ctor: &mut dyn FnMut(i32, i32),
) -> TransformControllerState {
    let state = TransformControllerState::default();
    base_ctor(a1, a2);
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_binary_resets_only_below_boundary() {
        let mut reset = false;
        load_binary_transform_controller(0x0A01_0067, &mut || {}, &mut || reset = true);
        assert!(reset);
        let mut reset2 = false;
        load_binary_transform_controller(0x0A01_0068, &mut || {}, &mut || reset2 = true);
        assert!(!reset2);
    }

    #[test]
    fn set_values_skips_sentinel_components() {
        let mut s = TransformControllerState {
            notify_present: true,
            rotation: [9.0; 4],
            scale: 9.0,
            translate: [9.0; 3],
            ..Default::default()
        };
        let (mut nr, mut ns, mut nt) = (0, 0, 0);
        set_transform_values(
            &mut s,
            [1.0, 2.0, 3.0],
            [0.0, TRANSFORM_UNSET, 0.0, 0.0],
            TRANSFORM_UNSET,
            &mut || nr += 1,
            &mut || ns += 1,
            &mut || nt += 1,
        );
        assert_eq!(s.rotation, [9.0; 4]);
        assert_eq!(s.scale, 9.0);
        assert_eq!(s.translate, [1.0, 2.0, 3.0]);
        assert_eq!((nr, ns, nt), (0, 0, 1));
    }

    #[test]
    fn update_applies_absolute_scale_and_skips_sentinels() {
        let mut s = TransformControllerState {
            interpolator: Some(RefCounted { ref_count: 1, deleted: false }),
            current_time: 3.0,
            ..Default::default()
        };
        let mut target = TransformTarget { translate: [9.0; 3], rotate_matrix: [0.0; 9], scale: 9.0 };
        update_transform_controller(
            &mut s,
            -1.0,
            &mut || true,
            &mut || true,
            &mut |_| Some(([5.0, 6.0, 7.0], [0.0, TRANSFORM_UNSET, 0.0, 1.0], -2.5)),
            &mut target,
            &mut |_, _| panic!("rotation is sentinel"),
        );
        assert_eq!(target.translate, [5.0, 6.0, 7.0]);
        assert_eq!(target.scale, 2.5);
    }

    #[test]
    fn create_init_dispatches_on_kind() {
        assert_eq!(create_transform_init(1, 0, 0.0, 0, &mut |_, _, _| Some(58), &mut |_, _, _| Some(30)), Some(58));
        assert_eq!(create_transform_init(0, 0, 0.0, 0, &mut |_, _, _| Some(58), &mut |_, _, _| Some(30)), Some(30));
    }
}
