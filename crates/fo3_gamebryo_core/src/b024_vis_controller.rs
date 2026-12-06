//! # 可視性コントローラ（アニメーション）
//!
//! 可視性補間コントローラのリンク処理・更新処理と、対象種別判定、
//! 生成処理を実装する。ストリームや補間器への実接続は名前つきシーム
//! （トレイト／クロージャ）として明示し、中核の計算順序は原典通りとする。

/// リンク対象ストリームのシーム。
pub trait LinkStream {
    /// 基底クラスのリンク処理。
    fn base_link_object(&mut self);
    /// ストリームが保持するファイルバージョン。
    fn file_version(&self) -> u32;
    /// ストリーム状態のリセット。
    fn reset_stream_state(&mut self);
    /// 読み込み済みオブジェクトのハンドル取得。
    fn get_loaded_object(&mut self) -> usize;
}

/// バージョン境界（この値未満のファイルで旧形式の後処理が要る）。
const LEGACY_LINK_VERSION: u32 = 0x0A01_0068;

/// 可視性コントローラのストリーム登録後処理。
///
/// 順序: 基底リンク → ファイルバージョンが境界未満ならストリーム状態をリセット。
pub fn register_vis_controller_link(stream: &mut dyn LinkStream) {
    stream.base_link_object();
    if stream.file_version() < LEGACY_LINK_VERSION {
        stream.reset_stream_state();
    }
}

/// 可視性の読み取り。
///
/// 補間コントローラ（コントローラ本体から参照される）のフラグバイトの
/// 第 0 ビットが立っていないことが「可視」である。
pub fn read_visibility(interpolator_flag_byte: u8) -> bool {
    (interpolator_flag_byte & 1) == 0
}

/// 真偽補間器。読み込んだデータへの参照と折り畳み済みフラグを持つ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoolInterpolator {
    /// 読み込み済みデータのハンドル。
    pub data_handle: usize,
    /// 折り畳み（定数化）が済んだかどうか。
    pub collapsed: bool,
}

impl BoolInterpolator {
    /// データハンドルから補間器を作る。
    pub fn new(data_handle: usize) -> Self {
        Self {
            data_handle,
            collapsed: false,
        }
    }

    /// 補間器を折り畳む。
    pub fn collapse(&mut self) {
        self.collapsed = true;
    }
}

/// 真偽補間器のリンク。
///
/// 順序: 基底リンク → ファイルバージョンが境界未満の場合だけ、
/// 読み込み済みデータから補間器を生成して折り畳む。それ以外は `None`。
pub fn link_bool_interpolator(stream: &mut dyn LinkStream) -> Option<BoolInterpolator> {
    stream.base_link_object();
    if stream.file_version() < LEGACY_LINK_VERSION {
        let data_handle = stream.get_loaded_object();
        let mut interpolator = BoolInterpolator::new(data_handle);
        interpolator.collapse();
        return Some(interpolator);
    }
    None
}

/// 実行時型情報の連鎖ノード（基底へのリンクを持つ）。
pub struct RttiNode<'a> {
    /// この型記録の識別子。
    pub id: usize,
    /// 基底型の記録。なければ `None`。
    pub base: Option<&'a RttiNode<'a>>,
}

/// 対象の型連鎖に目的の型記録が含まれるかどうか。
///
/// 対象が無い、または型記録が無い場合は false。連鎖を基底へ辿り、
/// 一致した時点で true を返す。
pub fn is_target_of_type(target_rtti: Option<&RttiNode<'_>>, wanted_id: usize) -> bool {
    let mut current = target_rtti;
    while let Some(node) = current {
        if node.id == wanted_id {
            return true;
        }
        current = node.base;
    }
    false
}

/// 可視性補間器の更新シーム。
pub trait VisInterpolator {
    /// 常時更新が必要かどうか。
    fn always_update(&self) -> bool;
    /// 指定時刻で補間し、対象へ適用できたら補間値を返す。
    fn update(&mut self, time: f32) -> Option<bool>;
}

/// 可視性コントローラの状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VisControllerState {
    /// 管理側制御かどうか。
    pub manager_controlled: bool,
    /// コントローラ時刻。
    pub controller_time: f32,
    /// 対象の「アプリケーション側で除去」フラグ。
    pub target_app_culled: bool,
}

/// 更新データ（呼び出し側へ返す付帯情報）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VisUpdateData {
    /// 入力時刻。
    pub time: f32,
    /// 除去解除が起きたことを示すフラグ。
    pub became_visible: bool,
}

/// 可視性コントローラの更新。
///
/// 順序: 管理側制御ならコントローラ時刻へ管理側時刻定数（シーム引数）を入れる。
/// そうでなく時刻前進チェックが真で、補間器が無いか常時更新でなければ即座に戻る。
/// 補間器がある場合は補間し、対象の除去フラグを補間値の否定で上書きし、
/// 「除去されていた かつ 補間値が真」なら更新データのフラグを立てる。
pub fn update_vis_controller(
    state: &mut VisControllerState,
    update_data: &mut VisUpdateData,
    manager_time: f32,
    time_advances: &dyn Fn(f32) -> bool,
    interpolator: Option<&mut dyn VisInterpolator>,
) {
    if state.manager_controlled {
        state.controller_time = manager_time;
    } else if time_advances(update_data.time)
        && match &interpolator {
            None => true,
            Some(interp) => !interp.always_update(),
        }
    {
        return;
    }
    if let Some(interp) = interpolator {
        if let Some(value) = interp.update(state.controller_time) {
            let old = state.target_app_culled;
            state.target_app_culled = !value;
            if old && value {
                update_data.became_visible = true;
            }
        }
    }
}

/// 可視性コントローラの実行時オブジェクト（生成時の初期状態）。
///
/// 確保サイズ 0x38 バイトに対応する生成処理の下書き。
/// 仮想関数表の設定は名前つきシーム（型そのものが表す）として扱う。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VisControllerObject {
    /// 管理側制御かどうか。
    pub manager_controlled: bool,
    /// コントローラ時刻。
    pub controller_time: f32,
    /// 補間器（未リンクなら `None`）。
    pub interpolator: Option<BoolInterpolator>,
}

/// 可視性コントローラを生成する。
pub fn create_vis_controller() -> VisControllerObject {
    VisControllerObject::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeStream {
        version: u32,
        calls: Vec<&'static str>,
    }

    impl LinkStream for FakeStream {
        fn base_link_object(&mut self) {
            self.calls.push("base");
        }
        fn file_version(&self) -> u32 {
            self.version
        }
        fn reset_stream_state(&mut self) {
            self.calls.push("reset");
        }
        fn get_loaded_object(&mut self) -> usize {
            self.calls.push("loaded");
            77
        }
    }

    #[test]
    fn register_link_resets_only_for_legacy_version() {
        let mut old = FakeStream {
            version: 0x0A01_0067,
            calls: Vec::new(),
        };
        register_vis_controller_link(&mut old);
        assert_eq!(old.calls, ["base", "reset"]);
        let mut new = FakeStream {
            version: 0x0A01_0068,
            calls: Vec::new(),
        };
        register_vis_controller_link(&mut new);
        assert_eq!(new.calls, ["base"]);
    }

    #[test]
    fn visibility_is_negation_of_flag_bit() {
        assert!(read_visibility(0));
        assert!(!read_visibility(1));
        assert!(read_visibility(0xFE));
        assert!(!read_visibility(0xFF));
    }

    #[test]
    fn link_bool_interpolator_only_for_legacy_version() {
        let mut old = FakeStream {
            version: 0x0A01_0000,
            calls: Vec::new(),
        };
        let interp = link_bool_interpolator(&mut old).expect("legacy creates");
        assert_eq!(interp.data_handle, 77);
        assert!(interp.collapsed);
        let mut new = FakeStream {
            version: 0x0A01_0068,
            calls: Vec::new(),
        };
        assert!(link_bool_interpolator(&mut new).is_none());
    }

    #[test]
    fn rtti_chain_search() {
        let root = RttiNode { id: 1, base: None };
        let mid = RttiNode {
            id: 2,
            base: Some(&root),
        };
        let leaf = RttiNode {
            id: 3,
            base: Some(&mid),
        };
        assert!(is_target_of_type(Some(&leaf), 1));
        assert!(is_target_of_type(Some(&leaf), 3));
        assert!(!is_target_of_type(Some(&leaf), 9));
        assert!(!is_target_of_type(None, 1));
    }

    struct FakeInterp {
        always: bool,
        value: Option<bool>,
    }

    impl VisInterpolator for FakeInterp {
        fn always_update(&self) -> bool {
            self.always
        }
        fn update(&mut self, _time: f32) -> Option<bool> {
            self.value
        }
    }

    #[test]
    fn update_manager_controlled_sets_time_and_applies() {
        let mut state = VisControllerState {
            manager_controlled: true,
            controller_time: 0.0,
            target_app_culled: true,
        };
        let mut data = VisUpdateData {
            time: 5.0,
            became_visible: false,
        };
        let mut interp = FakeInterp {
            always: false,
            value: Some(true),
        };
        update_vis_controller(&mut state, &mut data, -1.0, &|_| false, Some(&mut interp));
        assert_eq!(state.controller_time, -1.0);
        assert!(!state.target_app_culled);
        assert!(data.became_visible);
    }

    #[test]
    fn update_early_return_when_time_advances_without_always_update() {
        let mut state = VisControllerState {
            manager_controlled: false,
            controller_time: 2.0,
            target_app_culled: false,
        };
        let mut data = VisUpdateData::default();
        let mut interp = FakeInterp {
            always: false,
            value: Some(true),
        };
        update_vis_controller(&mut state, &mut data, 0.0, &|_| true, Some(&mut interp));
        assert!(!state.target_app_culled);
        assert!(!data.became_visible);
    }

    #[test]
    fn create_vis_controller_defaults() {
        let obj = create_vis_controller();
        assert!(!obj.manager_controlled);
        assert_eq!(obj.controller_time, 0.0);
        assert!(obj.interpolator.is_none());
    }
}
