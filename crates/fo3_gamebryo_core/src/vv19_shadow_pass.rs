//! 影パスの描画手順。
//!
//! パス開始通知、描画色の退避と復元、蓄積器での描画、蓄積器と
//! 対象の参照解放、カメラからの影行列構築、効果適用、
//! デバッグ登録までを、呼び出し順序を保って記述する。
//! 描画器や大域状態への実際の呼び出しはシーム（トレイト）に分離する。

use crate::b055_shadow_light::shadow_matrix_translation;

/// 4x4 行列（行優先）。
pub type Mat4 = [[f32; 4]; 4];

/// 影パスの状態。
#[derive(Clone, Debug, PartialEq)]
pub struct ShadowPassState {
    /// 描画済みテクスチャ。
    pub light_rendered_texture: Option<usize>,
    /// 蓄積器そのもの。
    pub accumulator: Option<usize>,
    /// 蓄積器の対象。
    pub accumulator_target: Option<usize>,
    /// カメラ。
    pub camera: Option<usize>,
    /// カメラの回転行（3x3）。
    pub camera_rotate: [[f32; 3]; 3],
    /// メニュー光の平行移動。
    pub menu_light_translate: [f32; 3],
    /// 影行列 1。
    pub shadow_matrix1: Mat4,
    /// 影行列 2。
    pub shadow_matrix2: Mat4,
    /// 影行列 3。
    pub shadow_matrix3: Mat4,
    /// デバッグ登録を行うかのフラグ。
    pub flag4: bool,
    /// 視錐台初期化済みフラグ。
    pub frustum_initialized: bool,
    /// 呼び出し側コンテキストの蓄積器。
    pub context_accumulator: Option<usize>,
}

impl Default for ShadowPassState {
    fn default() -> Self {
        Self {
            light_rendered_texture: None,
            accumulator: None,
            accumulator_target: None,
            camera: None,
            camera_rotate: [[0.0; 3]; 3],
            menu_light_translate: [0.0; 3],
            shadow_matrix1: [[0.0; 4]; 4],
            shadow_matrix2: [[0.0; 4]; 4],
            shadow_matrix3: [[0.0; 4]; 4],
            flag4: false,
            frustum_initialized: false,
            context_accumulator: None,
        }
    }
}

/// 影パスから呼ばれる外部処理のシーム。
pub trait ShadowPassSeams {
    /// パス開始通知。第 1 引数は常に 1、第 2 引数はパス番号 + 17。
    fn begin_pass(&mut self, one: i32, pass_plus_17: i32);
    /// 現在の描画色を取得する。
    fn get_color(&mut self, color: &mut [f32; 4]);
    /// 描画色を設定する。
    fn set_color(&mut self, color: &[f32; 4]);
    /// テクスチャのグループ識別子を得る。
    fn texture_group(&mut self, texture: usize) -> usize;
    /// 描画対象グループを束縛する。
    fn bind_render_target(&mut self, seven: u32, group: usize);
    /// 蓄積器で描画する。
    fn render_with_accumulator(&mut self, camera: usize, accumulator: usize, zero: i32);
    /// 参照カウントを減らす。
    fn dec_ref(&mut self, object: usize);
    /// カメラから描画器状態を設定する。
    fn set_from_camera(&mut self, camera: usize);
    /// 描画器のビュー行列。
    fn renderer_view(&mut self) -> Mat4;
    /// 描画器の射影行列。
    fn renderer_proj(&mut self) -> Mat4;
    /// 行列積。左辺と右辺の積を返す。
    fn matrix_multiply(&mut self, left: &Mat4, right: &Mat4) -> Mat4;
    /// 描画終了処理。
    fn finish_render(&mut self);
    /// 保留テクスチャを有効化して得る。
    fn activate_pending_texture(&mut self) -> Option<usize>;
    /// イメージ空間効果を適用する。
    fn apply_image_space(&mut self, texture: Option<usize>, rendered_texture: Option<usize>);
    /// テクスチャを管理側へ返却する。
    fn release_texture(&mut self, texture: Option<usize>);
    /// デバッグ用テクスチャを得る。
    fn debug_texture(&mut self, texture: usize) -> usize;
    /// デバッグ用テクスチャを登録する。
    fn add_debug_texture(&mut self, texture: usize);
}

/// 影パス本体。`saved_color` は大域の保存色、`apply_effect` は
/// 効果適用を行うかの大域フラグの反転値。
pub fn run_shadow_pass(
    state: &mut ShadowPassState,
    saved_color: [f32; 4],
    apply_effect: bool,
    pass: i32,
    seams: &mut impl ShadowPassSeams,
) {
    seams.begin_pass(1, pass + 17);
    let mut previous = saved_color;
    seams.get_color(&mut previous);
    seams.set_color(&[1.0, 1.0, 1.0, 1.0]);
    let group = seams.texture_group(state.light_rendered_texture.unwrap_or(0));
    seams.bind_render_target(7, group);
    seams.set_color(&previous);
    state.context_accumulator = state.accumulator;
    seams.render_with_accumulator(
        state.camera.unwrap_or(0),
        state.accumulator.unwrap_or(0),
        0,
    );
    if let Some(target) = state.accumulator_target.take() {
        seams.dec_ref(target);
    }
    if let Some(accumulator) = state.context_accumulator.take() {
        seams.dec_ref(accumulator);
    }
    seams.set_from_camera(state.camera.unwrap_or(0));
    let view = seams.renderer_view();
    let proj = seams.renderer_proj();
    let translation = shadow_matrix_translation(state.camera_rotate, state.menu_light_translate);
    let mut matrix2 = view;
    matrix2[3][0] = translation[0];
    matrix2[3][1] = translation[1];
    matrix2[3][2] = translation[2];
    state.shadow_matrix2 = matrix2;
    state.shadow_matrix3 = proj;
    let product = seams.matrix_multiply(&state.shadow_matrix2, &state.shadow_matrix3);
    state.shadow_matrix1 = product;
    seams.finish_render();
    if apply_effect {
        let texture = seams.activate_pending_texture();
        seams.apply_image_space(texture, state.light_rendered_texture);
        seams.release_texture(texture);
    }
    if state.flag4 {
        let texture = seams.debug_texture(state.light_rendered_texture.unwrap_or(0));
        seams.add_debug_texture(texture);
    }
    state.frustum_initialized = false;
}
