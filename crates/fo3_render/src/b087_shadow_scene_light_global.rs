//! B087 バンドル: 影シーンライトのグローバルオブジェクト初期化子 1 件。
//!
//! 原典では、影シーンライトの静的グローバルオブジェクトが起動時の動的
//! 初期化子によって無引数コンストラクタで構築される (台帳 ledger-S052
//! 行 925)。本モジュールはそのコンストラクタの代入列を、トレースの
//! 順序そのままで再現する。
//!
//! 代入列の要点:
//! - 影パラメータ 3・4・5 は 0.0、パラメータ 1 は 0.0、パラメータ 2 は 1.0。
//! - ライトフラグ 1 は一度 true にされた後、volatile 経由で false に
//!   上書きされる (最終値は false。トレースの順序をそのまま残す)。
//! - 影行列は単位行列化ヘルパで初期化される (対角 1.0、それ以外 0.0)。
//! - スポットライトパラメータは実行時 float 設定の既定値で初期化される。
//!   その値は外部データ (原典では extern の float 定数) のため、本モデル
//!   ではコンストラクタ引数の名前つきシームとして受け取る。
//! - 影錐台データは float 24 要素で、全要素が 0 で埋められる。
//! - ポインタ類・スマートポインタ類は全て空 (None) で初期化される。

use glam::Vec3;

/// 影シーンライトのグローバルオブジェクト (コンストラクタ初期化後の状態)。
#[derive(Clone, Debug, PartialEq)]
pub struct GlobalShadowSceneLight {
    /// 影パラメータ 1 (0.0)。
    pub shadow_parameter_1: f32,
    /// 影パラメータ 2 (1.0)。
    pub shadow_parameter_2: f32,
    /// 影パラメータ 3 (0.0)。
    pub shadow_parameter_3: f32,
    /// 影パラメータ 4 (0.0)。
    pub shadow_parameter_4: f32,
    /// 影パラメータ 5 (0.0)。
    pub shadow_parameter_5: f32,
    /// ライトフラグ 0 (false)。
    pub light_flag_0: bool,
    /// ライトフラグ 1 (true で初期化された後に volatile 書込で false)。
    pub light_flag_1: bool,
    /// ライトフラグ 2 (false)。
    pub light_flag_2: bool,
    /// ライトフラグ 3 (false)。
    pub light_flag_3: bool,
    /// ライトフラグ 4 (false)。
    pub light_flag_4: bool,
    /// ライトオブジェクトをスキップするか (false)。
    pub skip_light_object: bool,
    /// ピップライトかどうか (false)。
    pub is_pip_light: bool,
    /// ピップライト位置 (零ベクトル)。
    pub pip_light_position: Vec3,
    /// 有効状態 (0)。
    pub enabled_state: u16,
    /// スポットライトパラメータ (実行時設定の既定値で初期化)。
    pub spotlight_parameter: f32,
    /// 影ライトデータ (1.0)。
    pub shadow_light_data: f32,
    /// 影錐台が初期化済みか (false)。
    pub shadow_frustum_initialized: bool,
    /// 影錐台データ (float 24 要素、全て 0)。
    pub shadow_frustum_data: [f32; 24],
    /// 影行列 (単位行列)。行優先 4x4。
    pub shadow_matrix: [f32; 16],
    /// 影テクスチャ参照があるか (無し)。
    pub has_shadow_texture: bool,
    /// メニューライト参照があるか (無し)。
    pub has_menu_light: bool,
    /// シーンオブジェクト参照があるか (無し)。
    pub has_scene_object: bool,
    /// ライト描画テクスチャ参照があるか (無し)。
    pub has_light_rendered_texture: bool,
    /// ライトノード参照があるか (無し)。
    pub has_light_node: bool,
    /// 影データ参照があるか (無し)。
    pub has_shadow_data: bool,
    /// 影ジオメトリ参照があるか (無し)。
    pub has_shadow_geometry: bool,
    /// カメラ参照があるか (無し)。
    pub has_camera: bool,
}

impl GlobalShadowSceneLight {
    /// 無引数コンストラクタの再現。代入は原典のトレース順に行う。
    ///
    /// `spotlight_parameter_default` は実行時 float 設定の既定値
    /// (原典の extern 定数が指す値) を受け取る名前つきシーム。
    pub fn new(spotlight_parameter_default: f32) -> Self {
        let mut light = Self {
            shadow_parameter_1: 0.0,
            shadow_parameter_2: 0.0,
            shadow_parameter_3: 0.0,
            shadow_parameter_4: 0.0,
            shadow_parameter_5: 0.0,
            light_flag_0: false,
            light_flag_1: false,
            light_flag_2: false,
            light_flag_3: false,
            light_flag_4: false,
            skip_light_object: false,
            is_pip_light: false,
            pip_light_position: Vec3::ZERO,
            enabled_state: 0,
            spotlight_parameter: 0.0,
            shadow_light_data: 0.0,
            shadow_frustum_initialized: false,
            shadow_frustum_data: [0.0; 24],
            shadow_matrix: [0.0; 16],
            has_shadow_texture: false,
            has_menu_light: false,
            has_scene_object: false,
            has_light_rendered_texture: false,
            has_light_node: false,
            has_shadow_data: false,
            has_shadow_geometry: false,
            has_camera: false,
        };
        // ここから原典コンストラクタの代入列 (トレース順)。
        light.shadow_parameter_3 = 0.0;
        light.shadow_parameter_4 = 0.0;
        light.light_flag_1 = true;
        light.shadow_parameter_5 = 0.0;
        light.skip_light_object = false;
        light.light_flag_0 = false;
        light.light_flag_2 = false;
        light.is_pip_light = false;
        light.pip_light_position = Vec3::ZERO;
        light.enabled_state = 0;
        light.has_shadow_texture = false;
        light.has_menu_light = false;
        light.has_scene_object = false;
        light.has_light_rendered_texture = false;
        // 影行列の単位行列化: 非対角 0.0、対角 1.0。
        light.shadow_matrix = [0.0; 16];
        light.shadow_matrix[0] = 1.0;
        light.shadow_matrix[5] = 1.0;
        light.shadow_matrix[10] = 1.0;
        light.shadow_matrix[15] = 1.0;
        // volatile 経由の上書き: フラグ 1 は最終的に false になる。
        light.light_flag_1 = false;
        light.spotlight_parameter = spotlight_parameter_default;
        light.light_flag_3 = false;
        light.light_flag_4 = false;
        light.shadow_light_data = 1.0;
        light.has_light_node = false;
        light.has_shadow_data = false;
        light.has_shadow_geometry = false;
        light.has_camera = false;
        light.shadow_parameter_1 = 0.0;
        light.shadow_parameter_2 = 1.0;
        light.shadow_frustum_initialized = false;
        // 影錐台データの全要素 0 埋め。
        light.shadow_frustum_data = [0.0; 24];
        light
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b087_shadow_scene_light_ctor_scalar_defaults() {
        let light = GlobalShadowSceneLight::new(100.0);
        assert_eq!(light.shadow_parameter_1, 0.0);
        assert_eq!(light.shadow_parameter_2, 1.0);
        assert_eq!(light.shadow_parameter_3, 0.0);
        assert_eq!(light.shadow_parameter_4, 0.0);
        assert_eq!(light.shadow_parameter_5, 0.0);
        assert_eq!(light.shadow_light_data, 1.0);
        // スポットライトパラメータはシーム経由の既定値 (データ名が示す 100)。
        assert_eq!(light.spotlight_parameter, 100.0);
        assert_eq!(light.enabled_state, 0);
        assert_eq!(light.pip_light_position, Vec3::ZERO);
    }

    #[test]
    fn b087_shadow_scene_light_ctor_flags_all_false() {
        let light = GlobalShadowSceneLight::new(100.0);
        // フラグ 1 は true 初期化の後に上書きされるため最終値も false。
        assert!(!light.light_flag_0);
        assert!(!light.light_flag_1);
        assert!(!light.light_flag_2);
        assert!(!light.light_flag_3);
        assert!(!light.light_flag_4);
        assert!(!light.skip_light_object);
        assert!(!light.is_pip_light);
        assert!(!light.shadow_frustum_initialized);
    }

    #[test]
    fn b087_shadow_scene_light_ctor_matrix_and_frustum() {
        let light = GlobalShadowSceneLight::new(100.0);
        let mut expected = [0.0f32; 16];
        expected[0] = 1.0;
        expected[5] = 1.0;
        expected[10] = 1.0;
        expected[15] = 1.0;
        assert_eq!(light.shadow_matrix, expected);
        assert_eq!(light.shadow_frustum_data, [0.0; 24]);
    }

    #[test]
    fn b087_shadow_scene_light_ctor_references_all_empty() {
        let light = GlobalShadowSceneLight::new(100.0);
        assert!(!light.has_shadow_texture);
        assert!(!light.has_menu_light);
        assert!(!light.has_scene_object);
        assert!(!light.has_light_rendered_texture);
        assert!(!light.has_light_node);
        assert!(!light.has_shadow_data);
        assert!(!light.has_shadow_geometry);
        assert!(!light.has_camera);
    }
}
