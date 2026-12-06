//! 視錐台の視野角コントローラの下書き：旧版ファイルでの補間器リンク、
//! カメラからの視野角取得、対象種別の祖先判定、更新時の視錐台書き換え、
//! 生成ファクトリ。

/// 視錐台（左右・上下の境界）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Frustum {
    /// 左境界。
    pub left: f32,
    /// 右境界。
    pub right: f32,
    /// 上境界。
    pub top: f32,
    /// 下境界。
    pub bottom: f32,
}

/// 型情報ノード。基底へのリンクで祖先をたどる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RttiNode {
    /// この型の識別子。
    pub id: u32,
    /// 基底型（なしは None）。
    pub base: Option<&'static RttiNode>,
}

/// 対象の型連鎖に対象種別が含まれるかを判定する。対象がなければ偽。
/// 連鎖を基底方向へたどり、一致したら真、尽きたら偽。
pub fn rtti_chain_contains(mut node: Option<&RttiNode>, wanted_id: u32) -> bool {
    while let Some(n) = node {
        if n.id == wanted_id {
            return true;
        }
        node = n.base;
    }
    false
}

/// カメラの格納視野角から実視野角を求める：atan(v) * 2。
pub fn field_of_view_from_stored(stored: f32) -> f32 {
    stored.atan() * 2.0
}

/// 視野角コントローラの状態。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FovController {
    /// 管理下フラグ（真なら時刻はグローバル固定値へ差し替わる）。
    pub manager_controlled: bool,
    /// コントローラ時刻。
    pub controller_time: f32,
    /// 補間器があるか。
    pub has_interpolator: bool,
    /// 補間器が常時更新か。
    pub interpolator_always_update: bool,
    /// リンク済み補間器があるか。
    pub linked_interpolator: bool,
    /// リンク時に折りたたみ（Collapse）が呼ばれたか。
    pub interpolator_collapsed: bool,
}

/// グローバル固定時刻（管理下のときに使う）。
pub const MANAGER_TIME: f32 = 0.0;

/// 旧版ファイル（バージョン < 0x0A010068）のときだけ、読み込み済みデータを
/// 補間器としてリンクし、折りたたみを呼ぶ。基底リンクは常に行われる
/// （呼び出し側シームで表現）。
pub fn link_interpolator(controller: &mut FovController, file_version: u32, loaded_object_present: bool) {
    if file_version < 0x0A01_0068 && loaded_object_present {
        controller.linked_interpolator = true;
        controller.interpolator_collapsed = true;
    }
}

/// 更新処理。管理下なら時刻を固定値へ差し替える。そうでなく、時刻チェック
/// シームが真かつ補間器が常時更新でなければ何もしない。補間器がある場合は
/// その更新シームで値を得て、視錐台を左右 ±値、上下 ±値×0.75 で書き換える。
pub fn update_fov_controller(
    controller: &mut FovController,
    update_time: f32,
    time_check: impl FnOnce(f32) -> bool,
    interpolator_update: impl FnOnce(f32) -> Option<f32>,
    frustum: &mut Frustum,
) {
    if controller.manager_controlled {
        controller.controller_time = MANAGER_TIME;
    } else if time_check(update_time)
        && (!controller.has_interpolator || !controller.interpolator_always_update)
    {
        return;
    }
    if controller.has_interpolator {
        if let Some(value) = interpolator_update(controller.controller_time) {
            frustum.left = -value;
            frustum.right = value;
            frustum.top = value * 0.75;
            frustum.bottom = value * -0.75;
        }
    }
}

/// 生成ファクトリの結果。確保サイズと初期化済みかを持つ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CreatedController {
    /// 確保サイズ（0x38）。
    pub size: usize,
}

/// コントローラを生成する。確保に成功した場合のみ初期化済みの対象を返す。
pub fn create_fov_controller(allocated: bool) -> Option<CreatedController> {
    if allocated {
        Some(CreatedController { size: 0x38 })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: RttiNode = RttiNode { id: 1, base: None };
    static MID: RttiNode = RttiNode {
        id: 2,
        base: Some(&BASE),
    };
    static LEAF: RttiNode = RttiNode {
        id: 3,
        base: Some(&MID),
    };

    #[test]
    fn rtti_chain() {
        assert!(rtti_chain_contains(Some(&LEAF), 1));
        assert!(rtti_chain_contains(Some(&LEAF), 3));
        assert!(!rtti_chain_contains(Some(&LEAF), 9));
        assert!(!rtti_chain_contains(None, 1));
    }

    #[test]
    fn fov_value() {
        // atan(1) * 2 = π/2
        assert!((field_of_view_from_stored(1.0) - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert_eq!(field_of_view_from_stored(0.0), 0.0);
    }

    #[test]
    fn link_only_old_version() {
        let mut c = FovController::default();
        link_interpolator(&mut c, 0x0A01_0067, true);
        assert!(c.linked_interpolator && c.interpolator_collapsed);
        let mut c2 = FovController::default();
        link_interpolator(&mut c2, 0x0A01_0068, true);
        assert!(!c2.linked_interpolator);
    }

    #[test]
    fn update_writes_frustum() {
        let mut c = FovController {
            has_interpolator: true,
            ..Default::default()
        };
        let mut f = Frustum::default();
        update_fov_controller(&mut c, 1.0, |_| false, |_| Some(2.0), &mut f);
        assert_eq!(
            f,
            Frustum {
                left: -2.0,
                right: 2.0,
                top: 1.5,
                bottom: -1.5
            }
        );
    }

    #[test]
    fn update_early_return() {
        let mut c = FovController {
            has_interpolator: true,
            interpolator_always_update: false,
            ..Default::default()
        };
        let mut f = Frustum::default();
        update_fov_controller(&mut c, 1.0, |_| true, |_| Some(2.0), &mut f);
        assert_eq!(f, Frustum::default());
    }
}
