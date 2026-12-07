//! 立方体テクスチャの面描画。
//!
//! 保存色の退避、モード 7 での面マスク取得と消去色設定、
//! 6 面ぶんの描画ループ、面ごとの更新とカリング・マスク判定、
//! 最後に保存色の復元までを、呼び出し順序を保って記述する。
//! 描画器への実際の呼び出しはシーム（トレイト）に分離する。

use crate::b055_shadow_light::face_bit;

/// 蓄積器の状態。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FaceAccumulator {
    /// 参照カウント。
    pub ref_count: u32,
    /// 終了フラグ。
    pub finished_flag: bool,
}

/// 面描画の状態。
#[derive(Clone, Debug, PartialEq)]
pub struct RenderFacesState {
    /// 自身の識別子。
    pub this_id: usize,
    /// 立方体テクスチャの識別子。
    pub cube_texture: Option<usize>,
    /// 内側テクスチャの面添字。
    pub inner_face_index: i32,
    /// 内側テクスチャの現在の面テクスチャ。
    pub inner_current: Option<usize>,
    /// 内側テクスチャの面別テクスチャ。
    pub inner_faces: [Option<usize>; 6],
    /// テクスチャのグループ識別子。
    pub texture_group: usize,
    /// 水面側が存在するか。
    pub has_water: bool,
    /// 水面側の面マスク。
    pub water_face_mask: u16,
    /// 水面側の立方体テクスチャ。
    pub water_cube_texture: Option<usize>,
    /// シーンの識別子。
    pub scene: Option<usize>,
    /// 蓄積器。
    pub accumulator: Option<FaceAccumulator>,
    /// 蓄積器の識別子。
    pub accumulator_id: usize,
}

impl Default for RenderFacesState {
    fn default() -> Self {
        Self {
            this_id: 0,
            cube_texture: None,
            inner_face_index: 0,
            inner_current: None,
            inner_faces: [None; 6],
            texture_group: 0,
            has_water: false,
            water_face_mask: 0,
            water_cube_texture: None,
            scene: None,
            accumulator: None,
            accumulator_id: 0,
        }
    }
}

/// 面描画から呼ばれる外部処理のシーム。
pub trait RenderFacesSeams {
    /// 描画器スロット 45（保存色の受け渡し）。
    fn renderer_slot45(&mut self, color: &[f32; 4]);
    /// 描画器スロット 43（色の設定）。
    fn renderer_slot43(&mut self, color: &[f32; 4]);
    /// 面添字の設定。
    fn set_face_index(&mut self, face: i32);
    /// グループの束縛。
    fn bind_group(&mut self, seven: u32, group: usize);
    /// シーン更新。
    fn update_scene(&mut self);
    /// 参照カウントを増やす。
    fn inc_ref(&mut self, object: usize);
    /// 参照カウントを減らす。
    fn dec_ref(&mut self, object: usize);
    /// 蓄積器への自身の登録。
    fn accumulator_register(&mut self, this_id: usize);
    /// カリング処理のリスト設定。
    fn culling_setup_list(&mut self, this_id: usize);
    /// シーングラフのカリングと描画。
    fn cull_scene_graph(&mut self, this_id: usize, scene: usize);
    /// 蓄積器での描画。
    fn render_accumulator(&mut self, this_id: usize, accumulator: usize, zero: i32);
    /// 水面側の事前処理。
    fn prepare_water(&mut self, zero: u32, one: f32);
    /// 水面シーンのカリング。
    fn cull_water_scene(&mut self);
    /// 面の描画終了処理。
    fn finish_face(&mut self);
}

/// 面描画本体。`saved_color` は大域の保存色、`clear_default` は
/// 消去色の各成分の実行時既定値、`mode` は描画モード値。
pub fn render_faces(
    state: &mut RenderFacesState,
    saved_color: [f32; 4],
    clear_default: f32,
    mode: u32,
    seams: &mut impl RenderFacesSeams,
) {
    let old = saved_color;
    let mut face_mask: u16 = 0;
    seams.renderer_slot45(&old);
    if mode == 7 {
        face_mask = state.water_face_mask;
        let clear = [clear_default, clear_default, clear_default, 1.0];
        seams.renderer_slot43(&clear);
    }
    for face in 0..6i32 {
        seams.set_face_index(face);
        state.inner_face_index = face;
        state.inner_current = state.inner_faces[face as usize];
        seams.bind_group(7, state.texture_group);
        let face_bit_value = face_bit(face);
        if (face_bit_value & face_mask) == 0 {
            seams.update_scene();
            if mode != 7 {
                if state.scene.is_some() {
                    let scene = state.scene.unwrap_or(0);
                    if let Some(accumulator) = &mut state.accumulator {
                        if accumulator.ref_count == 1 {
                            seams.inc_ref(state.accumulator_id);
                            accumulator.ref_count += 1;
                        }
                        seams.accumulator_register(state.this_id);
                        accumulator.finished_flag = true;
                    }
                    seams.culling_setup_list(state.this_id);
                    let mut culling_accumulator: Option<usize> = None;
                    if culling_accumulator != Some(state.accumulator_id) {
                        if let Some(current) = culling_accumulator {
                            seams.dec_ref(current);
                        }
                        culling_accumulator = Some(state.accumulator_id);
                        seams.inc_ref(state.accumulator_id);
                        if let Some(accumulator) = &mut state.accumulator {
                            accumulator.ref_count += 1;
                        }
                    }
                    seams.cull_scene_graph(state.this_id, scene);
                    seams.render_accumulator(state.this_id, state.accumulator_id, 0);
                    if let Some(current) = culling_accumulator.take() {
                        seams.dec_ref(current);
                        if let Some(accumulator) = &mut state.accumulator {
                            accumulator.ref_count -= 1;
                        }
                    }
                }
            } else if state.has_water {
                seams.prepare_water(0, 1.0);
                state.cube_texture = state.water_cube_texture;
                seams.cull_water_scene();
            }
        }
        seams.finish_face();
    }
    seams.renderer_slot43(&old);
}
