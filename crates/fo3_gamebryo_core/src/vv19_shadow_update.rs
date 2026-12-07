//! 影光源の状態更新。
//!
//! カメラ視錐台に対するカリング、距離による減衰係数と影係数の
//! 算出、状態変化時のシェーダ汚染標識付け、テクスチャ解放までを、
//! 条件評価と代入の順序を保って記述する。影カメラでのカリングと
//! 立方体面テスト、テクスチャ解放はシーム（トレイト）に分離する。

/// 視錐台の 1 平面（法線と定数）。距離は法線・点の内積から定数を引く。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CullPlane {
    /// 法線。
    pub normal: [f32; 3],
    /// 定数。
    pub constant: f32,
}

impl CullPlane {
    /// 点までの符号付き距離。
    pub fn distance(&self, point: [f32; 3]) -> f32 {
        self.normal[0] * point[0] + point[1] * self.normal[1] + point[2] * self.normal[2]
            - self.constant
    }
}

/// 帯状リストの 1 形状。シェーダ種別と汚染標識を持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StripGeometry {
    /// シェーダプロパティ種別。プロパティが無い場合は `None`。
    pub shader_type: Option<i32>,
    /// 汚染標識。
    pub dirty: bool,
}

/// 影更新の状態と入力。
#[derive(Clone, Debug, PartialEq)]
pub struct ShadowUpdateState {
    /// 光源位置。
    pub light_position: [f32; 3],
    /// 光源半径。
    pub light_radius: f32,
    /// 影を落とすか。
    pub cast_shadow: bool,
    /// 影カメラが存在するか。
    pub shadow_camera_present: bool,
    /// カメラ視錐台の 6 平面。
    pub frustum_planes: [CullPlane; 6],
    /// 平面の有効マスク。
    pub frustum_mask: u32,
    /// カメラ位置。
    pub camera_position: [f32; 3],
    /// 時間加算量の蓄積（入出力）。
    pub param1: f32,
    /// 混合方向の選択値。
    pub param2: f32,
    /// 減衰係数（入出力）。
    pub dimmer: f32,
    /// 影係数（入出力）。
    pub shadow: f32,
    /// 有効状態（入出力）。
    pub enabled_state: u16,
    /// 第 1 フラグ。
    pub flag1: bool,
    /// 光源ノードのアルファ値。ノードが無い場合は `None`。
    pub light_node_alpha: Option<f32>,
    /// 帯状リスト。要素が無い場合は `None`。
    pub strip: Vec<Option<StripGeometry>>,
    /// 描画済みテクスチャ。
    pub light_rendered_texture: Option<usize>,
    /// 減衰開始距離。
    pub fade_near: f32,
    /// 減衰終了距離。
    pub fade_far: f32,
    /// 影開始距離。
    pub shadow_near: f32,
    /// 影終了距離。
    pub shadow_far: f32,
    /// 時間加算量。
    pub time_step: f32,
    /// 混合比率の除数。
    pub blend_divisor: f32,
    /// 距離への倍率。対象が無い場合は `None`。
    pub distance_scale: Option<f32>,
    /// 品質段階。
    pub quality_level: i32,
    /// 機能フラグ群。
    pub feature_flags: u8,
    /// 最終的なカリングマスク（出力）。
    pub cull_mask: u16,
}

impl Default for ShadowUpdateState {
    fn default() -> Self {
        Self {
            light_position: [0.0; 3],
            light_radius: 0.0,
            cast_shadow: false,
            shadow_camera_present: false,
            frustum_planes: [CullPlane::default(); 6],
            frustum_mask: 0,
            camera_position: [0.0; 3],
            param1: 0.0,
            param2: 0.0,
            dimmer: 0.0,
            shadow: 0.0,
            enabled_state: 0,
            flag1: false,
            light_node_alpha: None,
            strip: Vec::new(),
            light_rendered_texture: None,
            fade_near: 0.0,
            fade_far: 0.0,
            shadow_near: 0.0,
            shadow_far: 0.0,
            time_step: 0.0,
            blend_divisor: 1.0,
            distance_scale: None,
            quality_level: 0,
            feature_flags: 0,
            cull_mask: 0,
        }
    }
}

/// 影更新から呼ばれる外部処理のシーム。
pub trait ShadowUpdateSeams {
    /// 影カメラでのカリング。真なら完全に見える。
    fn cull_with_shadow_camera(&mut self) -> bool;
    /// 立方体面の可視テスト。真なら見える。
    fn cube_face_visible(&mut self, face: u16) -> bool;
    /// 描画済みテクスチャを解放する。
    fn release_rendered_texture(&mut self, texture: usize);
}

/// 立方体描画が可能か。品質段階が 3 以上で機能ビット 16 が立つ場合のみ。
fn can_cube(state: &ShadowUpdateState) -> bool {
    state.quality_level >= 3 && (state.feature_flags & 16) > 0
}

/// 影更新本体。結果は状態へ書き戻される。
pub fn update_shadow_light(state: &mut ShadowUpdateState, seams: &mut impl ShadowUpdateSeams) {
    let mut cull_mask: u32 = 0;
    let center = state.light_position;
    let radius = state.light_radius;
    let mut contained = true;
    let mut fully_culled = false;
    if state.cast_shadow && state.shadow_camera_present {
        cull_mask = if seams.cull_with_shadow_camera() { 0 } else { 255 };
    } else {
        for plane_index in 0..6 {
            if state.frustum_mask & (1 << plane_index) != 0 {
                let plane = state.frustum_planes[plane_index];
                let distance = plane.distance(center);
                if distance <= -radius {
                    cull_mask = 255;
                    fully_culled = true;
                    break;
                }
                if distance < 0.0 {
                    contained = false;
                }
            }
        }
        if !fully_culled && !contained && state.cast_shadow && can_cube(state) && state.flag1 {
            for face in 0..6u16 {
                if !seams.cube_face_visible(face) {
                    cull_mask |= 1 << face;
                }
            }
        }
    }
    let mut dimmer = state.dimmer;
    let mut shadow = state.shadow;
    if (cull_mask as u16) != 255 {
        let delta = [
            center[0] - state.camera_position[0],
            center[1] - state.camera_position[1],
            center[2] - state.camera_position[2],
        ];
        let mut distance = ((delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2])
            as f64)
            .sqrt() as f32
            - radius;
        if let Some(scale) = state.distance_scale {
            distance *= scale;
        }
        let mut do_shadow_fade = true;
        if distance < state.fade_near || state.fade_far == 0.0 {
            dimmer = 1.0;
        } else if state.fade_far < distance {
            cull_mask = 255;
            shadow = 0.0;
            dimmer = 0.0;
            do_shadow_fade = false;
        } else {
            dimmer = 1.0 - (distance - state.fade_near) / (state.fade_far - state.fade_near);
            if !(dimmer > 0.0) {
                do_shadow_fade = false;
            }
        }
        if do_shadow_fade && state.cast_shadow {
            if distance < state.shadow_near || state.shadow_far == 0.0 {
                shadow = 1.0;
            } else if distance > state.shadow_far {
                shadow = 0.0;
            } else {
                shadow = 1.0
                    - (distance - state.shadow_near) / (state.shadow_far - state.shadow_near);
            }
        }
        if let Some(alpha) = state.light_node_alpha {
            shadow *= alpha;
        }
        state.param1 += state.time_step;
        let ratio = state.param1 / state.blend_divisor;
        let blend = if 1.0 < ratio { 1.0 } else { ratio };
        if state.param2 == 0.0 {
            shadow = (1.0 - blend) * shadow;
        } else {
            shadow = blend * shadow;
        }
    }
    let state_changed = (state.enabled_state == 255 && (cull_mask as u16) != 255)
        || (state.enabled_state != 255 && (cull_mask as u16) == 255)
        || (state.dimmer == 0.0 && dimmer > 0.0)
        || (state.dimmer > 0.0 && dimmer == 0.0)
        || (state.shadow == 0.0 && shadow > 0.0)
        || (state.shadow > 0.0 && shadow == 0.0);
    if state_changed {
        for entry in state.strip.iter_mut() {
            if let Some(geometry) = entry {
                let lighting = match geometry.shader_type {
                    Some(type_value) => (1..=11).contains(&type_value),
                    None => false,
                };
                if lighting {
                    geometry.dirty = true;
                }
            }
        }
        if state.shadow == 0.0 {
            if let Some(texture) = state.light_rendered_texture.take() {
                seams.release_rendered_texture(texture);
            }
        }
    }
    state.enabled_state = cull_mask as u16;
    state.cull_mask = cull_mask as u16;
    state.dimmer = dimmer;
    state.shadow = shadow;
}
