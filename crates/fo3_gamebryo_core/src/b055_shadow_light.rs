//! 影シーン光源まわりの計算群。
//!
//! 光の減衰、シェーダ種別の範囲判定、型チェーンの一致判定、
//! 影対象の走査判定、生成時の既定値、面ビット変換など、
//! 計算トレースが確定している部分を記述する。描画器や大域状態への
//! 実際の呼び出しは名前付きシーム（クロージャ引数）として分離する。

/// 3 成分ベクトル。
pub type V3 = [f32; 3];

/// 光源の読み取り値。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightSample {
    /// 光源位置。
    pub position: V3,
    /// 光源色（減衰係数を掛ける前）。
    pub color: V3,
    /// ディマー値。
    pub dimmer: f32,
    /// 光源半径。
    pub radius: f32,
}

/// 点に対する光の減衰を計算する。
/// 無視対象と同一、または無効フラグが 1 なら 0 を返す。
/// 距離係数を使う場合は正規化距離を 0 未満なら 0、最大 1 に抑え、
/// `1 - d*d` を係数とし、最後に色成分の最大値を掛ける。
pub fn compute_light_attenuation(
    stored: &mut f32,
    light: Option<&LightSample>,
    is_ignored: bool,
    disabled_flag: u8,
    use_distance: bool,
    point: V3,
) -> f32 {
    if is_ignored || disabled_flag == 1 {
        return 0.0;
    }
    let light = light.expect("光源が存在する経路でのみ呼ばれる");
    let mut color = light.color;
    color = [color[0] * light.dimmer, color[1] * light.dimmer, color[2] * light.dimmer];
    *stored = 1.0;
    if use_distance {
        let d = [point[0] - light.position[0], point[1] - light.position[1], point[2] - light.position[2]];
        let length = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        let mut fdistance = length / light.radius;
        fdistance = 1.0f32.min(if fdistance < 0.0 { 0.0 } else { fdistance });
        *stored = 1.0 - fdistance * fdistance;
    }
    *stored = color[0].max(color[1].max(color[2])) * *stored;
    *stored
}

/// シェーダプロパティ種別が 1 から 11 の範囲内かどうか。
pub fn is_shader_prop_in_range(type_value: u32) -> bool {
    (1..=11).contains(&type_value)
}

/// 型チェーンを親へたどり、目標の型識別子と一致するか。
pub fn is_type_in_chain(mut current: Option<&TypeChain>, target: usize) -> bool {
    while let Some(node) = current {
        if node.id == target {
            return true;
        }
        current = node.parent;
    }
    false
}

/// 型チェーンの 1 節点。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeChain {
    /// 型識別子（アドレス相当の不透明値）。
    pub id: usize,
    /// 親型。
    pub parent: Option<&'static TypeChain>,
}

/// 影走査で使う対象オブジェクトの読み取り値。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShadowObjectView {
    /// オブジェクトフラグ。
    pub flags: u32,
    /// バウンド半径（バウンドが無い場合は `None`）。
    pub bound_radius: Option<f32>,
    /// 子を持つノードかどうか。
    pub is_node: bool,
    /// 形状を持つかどうか。
    pub has_geometry: bool,
    /// 光源ノードそのものかどうか。
    pub is_light_node: bool,
}

/// 子を再帰対象にするかの判定。
/// 子が存在し、（第 11 ビットが立つか、バウンド半径が非ゼロ）かつ
/// 第 0 ビットが立たない場合に真。
pub fn should_recurse_child(child: Option<&ShadowObjectView>) -> bool {
    match child {
        Some(c) => {
            (((c.flags >> 11) & 1) != 0 || c.bound_radius.unwrap_or(0.0) != 0.0)
                && (c.flags & 1) == 0
        }
        None => false,
    }
}

/// 処理対象走査の入口判定。光源ノード自身、または第 23 ビットの反転が
/// 0 の場合は走査しない。
pub fn process_entry_skips(object: &ShadowObjectView) -> bool {
    object.is_light_node || ((!(object.flags >> 23) & 1) as u8) == 0
}

/// 追加対象走査の入口で距離テストを行うか。第 11 ビットが立たない場合のみ行う。
pub fn add_entry_needs_distance_test(object: &ShadowObjectView) -> bool {
    ((object.flags >> 11) & 1) == 0
}

/// 影シーン光源の生成時既定値。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowSceneLightDefaults {
    /// 影パラメータ 3。
    pub param3: f32,
    /// 影パラメータ 4。
    pub param4: f32,
    /// 光フラグ 1（一旦真にし、後で偽へ上書きされる）。
    pub flag1: bool,
    /// 影パラメータ 5。
    pub param5: f32,
    /// 光オブジェクトを飛ばすか。
    pub skip_light_object: bool,
    /// スポットライトパラメータ（実行時既定値 100 相当を引数で受ける）。
    pub spotlight_parameter: f32,
    /// 影光データ（スカラー初期値）。
    pub shadow_light_data: f32,
    /// 影パラメータ 1。
    pub param1: f32,
    /// 影パラメータ 2。
    pub param2: f32,
    /// 視錐台が初期化済みか。
    pub frustum_initialized: bool,
    /// 有効状態。
    pub enabled_state: u16,
}

/// 生成時既定値を、代入順序どおりに組み立てる。
/// 第 1 フラグは真で初期化した後に偽へ上書きされ、スポットライト値は
/// 実行時既定値を読み取ってから格納される。
pub fn shadow_scene_light_defaults(spotlight_default: f32) -> ShadowSceneLightDefaults {
    let mut d = ShadowSceneLightDefaults {
        param3: 0.0,
        param4: 0.0,
        flag1: true,
        param5: 0.0,
        skip_light_object: false,
        spotlight_parameter: 0.0,
        shadow_light_data: 1.0,
        param1: 0.0,
        param2: 1.0,
        frustum_initialized: false,
        enabled_state: 0,
    };
    d.flag1 = false;
    d.spotlight_parameter = spotlight_default;
    d
}

/// 面番号（0 から 5）から面ビットへの変換。
/// 0→1、1→2、2→4、3→8、4→16、5→32。
pub fn face_bit(face: i32) -> u16 {
    match face {
        1 => 2,
        0 => 1,
        3 => 8,
        2 => 4,
        5 => 32,
        4 => 16,
        _ => 0,
    }
}

/// 影行列 2 の平行移動成分。視点行列へ光源の平行移動と
/// カメラの上・右・前方向との内積の負値を書き込む部分の計算。
pub fn shadow_matrix_translation(
    rotate_rows: [[f32; 3]; 3],
    light_translation: V3,
) -> [f32; 3] {
    let up = [rotate_rows[0][2], rotate_rows[1][2], rotate_rows[2][2]];
    let right = [rotate_rows[0][1], rotate_rows[1][1], rotate_rows[2][1]];
    let dir = [rotate_rows[0][0], rotate_rows[1][0], rotate_rows[2][0]];
    let dot = |a: V3, b: V3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    [
        -dot(light_translation, up),
        -dot(light_translation, right),
        -dot(light_translation, dir),
    ]
}

/// フェンス確保の判定。既存フェンスが無ければ新規作成が必要。
pub fn fence_needs_creation(existing: Option<usize>) -> bool {
    existing.is_none()
}

/// 破棄時に消去するフィールド名の順序（記録用シーム）。
/// 基底破棄の後、影テクスチャ、メニュー光、描画済みテクスチャ返却と消去、
/// 有効状態、シーン、カメら、光ノード、蓄積器、影データ、影形状の順。
pub const TEARDOWN_FIELD_ORDER: &[&str] = &[
    "shadow_texture",
    "menu_light",
    "light_rendered_texture_return",
    "light_rendered_texture",
    "enabled_state",
    "scene_object",
    "camera",
    "light_node",
    "shadow_shader_accumulator",
    "shadow_data",
    "shadow_geometry",
    "multi_bound_nodes",
    "shadow_light_data1",
    "shadow_light_data2",
];
