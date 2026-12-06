//! 共通の seam 入力／状態型。未同定の callee・定数・大域はここに named seam として
//! 切り出し、値は発明しない。副作用はイベント列（FnMut(String)）で記録する。

/// f32 は最短表現で出す（seam イベント列の表記規則）。
pub fn f(v: f32) -> String {
    format!("{v}")
}

pub fn v3(p: [f32; 3]) -> String {
    format!("{},{},{}", f(p[0]), f(p[1]), f(p[2]))
}

pub fn id(v: Option<i32>) -> String {
    match v {
        Some(n) => n.to_string(),
        None => "null".to_string(),
    }
}

/// 効果（GetEffect の結果）から読む値。
#[derive(Clone, Copy, Debug, Default)]
pub struct EffectInfo {
    pub age: f32,
    /// 設定フラグの bit10（反転して was_playing になる）。
    pub setting_flag400: bool,
    /// 効果フラグの bit4（立つとスケールが 100.0 になる）。
    pub flag10: bool,
}

/// 効果シェーダから読む値。
#[derive(Clone, Copy, Debug, Default)]
pub struct ShaderInfo {
    pub form_id: u32,
    /// フラグ検査 (引数 8) の結果。
    pub flag8: bool,
    /// フラグ検査 (引数 1) の結果。
    pub flag1: bool,
    pub has_addon_models: bool,
}

/// 粒子シェーダプロパティの可変フィールド。
#[derive(Clone, Copy, Debug, Default)]
pub struct PropertyState {
    /// モード（0=クリア / 1=アクター / 2=武器）。
    pub mode: i32,
    pub extent: f32,
    pub actor_effect: bool,
}

/// アドオンモデルの debris リスト要素。
#[derive(Clone, Debug, Default)]
pub struct AddonEntry {
    pub filename: String,
    pub chance: i32,
    pub empty: bool,
}

/// 最初のプロパティが保持する object 配列の要素。
#[derive(Clone, Copy, Debug, Default)]
pub struct SceneObj {
    pub id: i32,
    /// IsSceneNode の結果（シーンノードならその id）。
    pub scene_node: Option<i32>,
}

#[derive(Clone, Debug, Default)]
pub struct HitInput {
    pub effect: Option<EffectInfo>,
    pub has_target: bool,
    pub target_id: i32,
    pub target_is_player: bool,
    /// プレイヤーの一人称判定用ノードの有無。
    pub player_node_present: bool,
    pub player_node_culled: bool,
    pub player_has_active_effect: bool,
    /// プレイヤーのフィールドがこの効果自身か。
    pub player_field_is_this: bool,
    /// 視点に応じたプレイヤーノード取得結果。
    pub player_node_persp: Option<i32>,
    /// 対象から actor への型変換結果。
    pub target_actor: Option<i32>,
    pub target_is_actor: bool,
    pub target_base_is_weapon: bool,
    pub target_base_is_activator: bool,
    pub target_node: Option<i32>,
    pub node_world_radius: f32,
    /// ComputeExtent の結果（seam）。
    pub node_extent: f32,
    pub target_process_present: bool,
    pub use_actor_particles: bool,
    pub has_shader: bool,
    pub shader: ShaderInfo,
    pub target_pos: [f32; 3],
    pub process_v1b0: bool,
    pub process_v454: bool,
    pub particle_texture_name: String,
    pub particle_texture_model_len: u32,
    /// 出生ランプ／フルから未同定 callee が返す総数（seam）。
    pub particle_total: i32,
    /// シェーダ毎の粒子数取得 callee の結果（seam）。
    pub per_shader_count: i32,
    pub fill_texture_name: String,
    pub fill_texture_len: u32,
    pub holes_texture_name: String,
    pub holes_texture_len: u32,
    pub created_tex_present: bool,
    pub created_tex_has_texture: bool,
    /// 対象 actor の光量取得関数の結果。
    pub target_light_value: f64,
    pub addon_entries: Vec<AddonEntry>,
    pub addon_objects: Vec<SceneObj>,
    /// 重み付きリストの選択 callee の結果（seam）。
    pub weighted_pick: String,
    pub model_present: bool,
    pub model_controllers: Option<i32>,
    pub clone_obj: Option<i32>,
    /// 条件判定 callee の結果（seam）。
    pub condition_met: bool,
    /// 未同定の補間 callee が (0.01, addon scale) から返す値（seam）。
    pub addon_scale_result: f32,
    /// リセット時刻計算に使う未同定の大域 double（seam）。
    pub reset_time_offset: f64,
}

/// 効果オブジェクト自身の可変状態。
#[derive(Clone, Debug, Default)]
pub struct HitState {
    pub first_float: f32,
    pub was_playing: bool,
    pub shader_scale: f32,
    pub third_person: bool,
    pub particle_node_present: bool,
    pub properties: Vec<PropertyState>,
    /// テクスチャ効果データの有無と、そのテクスチャ保持有無。
    pub tex_data: Option<bool>,
    pub addon_objects: Vec<i32>,
    pub addon_timer: f32,
    pub addon_scale: f32,
}
