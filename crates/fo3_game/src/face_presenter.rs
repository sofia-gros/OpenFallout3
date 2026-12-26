//! # RaceSexMenu (レンダリング済みメニュー) の顔領域提示
//!
//! RaceSexMenu は原典ではエンジン描画メニュー
//! (`FORenderedMenuRaceSex::OnMenuOpen`、逆コンパイル
//! `interface/forenderedmenuracesex_decls.h`) で、プレイヤーの
//! FaceGen 頭部をライブ描画する。出荷 XML
//! (`menus\chargen\race_sex_menu.xml`) の `RSM_Face_Grab` hotrect
//! (実測 150,50 / 680×620 @1280×720) にはテクスチャ要素が無く、
//! その領域の内容は描画される頭部そのものである。
//!
//! 本モジュールはその領域へ `RenderedView` で頭部シーンを描く。
//! 頭部は世界の NPC 構築と同じ経路 (`RenderScene::add_actor`)
//! で構築し、メニューの完全な状態 (性別・種族・髪型・顔の髪・
//! 目の色・髪色・FaceGen 作業値) を反映する。FaceGen の適用は
//! 原典 `FUN_0066d910` と同じく、形状は EGM モーフ (作業値 =
//! 種族基礎 + セッション差分、FUN_0058e230 の合成)、色調は
//! EGT による頭部テクスチャ合成で効かせる。
//!
//! 装置提示 (Gene Projector の画面ジオメトリへメニュー
//! テクスチャを載せ、装置シーン全体を提示する形) は
//! `projector` サブモジュールが担う (S-GUI-4 (d) の本丸)。
//! 残るシームは user10-16 (開閉演出値) のみ。

mod head_scene;
mod projector;
mod projector_pick;

pub use projector::{ProjectorPresenter, MENU_CANVAS_H, MENU_CANVAS_W};

use head_scene::{build_head_scene, mesh_bounds};

use std::collections::HashMap;
use std::io::Cursor;
use std::sync::Arc;

use fo3_engine::chargen_menu::race_sex_state::RaceSexState;
use fo3_esm::EsmMasterContext;
use fo3_nif::NifFile;
use fo3_render::ui::font::UiTexture;
use fo3_render::{
    GpuTexture, LightingUniform, OrbitCamera, RenderContext, RenderScene, RenderedView,
    TextBatch, UiRenderer, RACESEX_FACE_VIEW_KEY,
};
use fo3_vfs::VfsManager;
use glam::Vec3;

use crate::tile_assets::{eval_env, load_tile_assets, TileAssets};

/// RaceSexMenu の XML 定義 (出荷データ)。
const RACESEX_XML_PATH: &str = "menus/chargen/race_sex_menu.xml";
/// 顔領域の hotrect 名 (出荷 XML)。
const FACE_GRAB_TILE: &str = "RSM_Face_Grab";

/// RaceSexMenu 顔領域の提示器。
pub struct FacePresenter {
    view: Option<RenderedView>,
    scene: Option<RenderScene>,
    /// 構築済みシーンに対応する (セッション, 顔リビジョン)。
    built_revision: Option<(u64, u64)>,
    assets: Option<TileAssets>,
    load_failed: bool,
    registered: bool,
}

impl Default for FacePresenter {
    fn default() -> Self {
        Self::new()
    }
}

impl FacePresenter {
    pub fn new() -> Self {
        Self {
            view: None,
            scene: None,
            built_revision: None,
            assets: None,
            load_failed: false,
            registered: false,
        }
    }

    /// 提示テクスチャ (検証・デバッグ用)。
    pub fn present_texture(&self) -> Option<&wgpu::Texture> {
        self.view.as_ref().map(|v| v.present_texture())
    }

    /// 顔領域を描く。XML / モデルの読み込みに失敗した場合は false
    /// (呼び出し側は従来提示を続ける)。
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        state: &RaceSexState,
        master_context: &EsmMasterContext,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        vfs: &mut VfsManager,
        surface_format: wgpu::TextureFormat,
        ui_renderer: &mut UiRenderer,
        batch: &mut TextBatch,
        screen_w: f32,
        screen_h: f32,
    ) -> bool {
        let Some(rect) = self.render_face_view(
            state,
            master_context,
            device,
            queue,
            context,
            vfs,
            surface_format,
            ui_renderer,
            screen_w,
            screen_h,
        ) else {
            return false;
        };
        let (rx, ry, rw, rh) = (rect[0], rect[1], rect[2], rect[3]);
        batch.set_texture(UiTexture::Image(RACESEX_FACE_VIEW_KEY.to_string()));
        batch.add_textured_rect(rx, ry, rw, rh, [0.0, 0.0, 1.0, 1.0], [1.0; 4]);
        true
    }

    /// 頭部シーンを顔ビューへ描画し UI レンダラへ登録する。
    /// 戻り値は XML 実測の `RSM_Face_Grab` 矩形 ([x, y, w, h])。
    ///
    /// バッチへの貼り付けは行わない。装置提示
    /// (`ProjectorPresenter`) がメニューテクスチャ側へ顔を
    /// 合成するために使う分割口で、平置き提示の `render` も
    /// 本メソッドの上に構築する。
    #[allow(clippy::too_many_arguments)]
    pub fn render_face_view(
        &mut self,
        state: &RaceSexState,
        master_context: &EsmMasterContext,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        vfs: &mut VfsManager,
        surface_format: wgpu::TextureFormat,
        ui_renderer: &mut UiRenderer,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<[f32; 4]> {
        if self.load_failed {
            return None;
        }
        if self.assets.is_none() {
            match load_tile_assets(vfs, RACESEX_XML_PATH, HashMap::new()) {
                Some(assets) => self.assets = Some(assets),
                None => {
                    self.load_failed = true;
                    return None;
                }
            }
        }
        // 顔領域の矩形は XML の trait 式から毎回評価する (解像度
        // 変換込み)。ハードコードしない。
        let rect = {
            let assets = self.assets.as_mut().expect("assets");
            let env = eval_env(
                &assets.fonts,
                &assets.strings,
                &assets.palette,
                &assets.io,
                screen_w,
                screen_h,
            );
            assets.menu.tile_box(&env, FACE_GRAB_TILE).map(|b| b.rect)
        };
        let Some(rect) = rect else {
            return None;
        };
        let (rx, ry, rw, rh) = (rect[0], rect[1], rect[2], rect[3]);
        if rw < 1.0 || rh < 1.0 {
            return None;
        }

        // 顔に効く状態が変わったら頭部シーンを再構築する
        // (face_revision は顔影響のある変更でのみ増える)。
        if self.built_revision != Some((state.session_id, state.face_revision)) {
            self.scene = build_head_scene(state, master_context, device, queue, context, vfs);
            self.built_revision = Some((state.session_id, state.face_revision));
            if self.scene.is_none() {
                return None;
            }
        }
        let (vw, vh) = (rw as u32, rh as u32);
        let size_changed = self
            .view
            .as_ref()
            .map_or(false, |v| v.width != vw || v.height != vh);
        if size_changed {
            self.view = None;
            self.registered = false;
        }
        if self.view.is_none() {
            self.view = Some(RenderedView::new(
                device,
                context,
                surface_format,
                vw,
                vh,
                RACESEX_FACE_VIEW_KEY,
            ));
        }

        let scene = self.scene.as_ref().expect("scene");
        // 構図は描画済みメッシュのワールドバウンド合算から取る。
        // scene.bounds_* は部品 NIF のローカル頂点範囲であり、
        // スケルトンの頭部ボーンへ取り付けられた後の描画位置と
        // 一致しない (実測: ローカル範囲で合わせると頭部が画角
        // 外になり画面が真っ黒になった)。
        let (center, half) = mesh_bounds(scene);
        let portrait_center = Vec3::new(center.x, center.y, center.z + half.z * 0.06);
        let mut camera = OrbitCamera::new(rw / rh);
        // 原典 RaceSexMenu のクローズアップ 3/4 ポートレート画角 (望遠寄り 30°)。
        camera.fov_y = 30.0_f32.to_radians();
        camera.focus(portrait_center, 100.0);
        camera.yaw = std::f32::consts::FRAC_PI_2 - 0.34;
        camera.pitch = 0.03;
        {
            let fov_y = camera.fov_y;
            let fov_x = 2.0 * ((fov_y * 0.5).tan() * (rw / rh)).atan();
            let fit = (half.x / (fov_x * 0.5).tan()).max(half.z / (fov_y * 0.5).tan());
            camera.distance = fit * 0.90;
        }
        // 原典 `RaceSexPreview::FUN_0069c6f0` (`f3blk_00680000_o2.cpp:37167-37173`):
        // NiPointLight (m_kTranslate = (0, -50, 0), m_kDiff = (0.75, 0.75, 0.75), radius = 1000.0)。
        let mut portrait_lights = scene.nif_lights.clone();
        portrait_lights.push(fo3_render::PlacedPointLight {
            position: portrait_center + Vec3::new(0.0, -50.0, 0.0),
            radius: 1000.0,
            color: [0.75, 0.75, 0.75],
            falloff: 1.0,
            cell_id: None,
            flags: 0,
        });
        let mut lighting = LightingUniform::from_cell_lighting_with_focus(
            None,
            &portrait_lights,
            camera.eye_position(),
            Some(portrait_center),
        );
        lighting.ambient_color = [0.15, 0.15, 0.15, 1.0];
        lighting.dir_light_color = [0.75, 0.75, 0.75, 0.0];
        lighting.dir_light_dir = [-0.42, -0.78, -0.46, 0.0];
        let post_params = fo3_render::ImageSpaceState::new().evaluate();
        {
            let view = self.view.as_mut().expect("view");
            // 顔 RTT 背景は完全な黒 (0.0, 0.0, 0.0, 1.0) でクリアし、
            // 髪・眉の半透明アルファからの緑滲みと、Screen:0 への灰矩形はみ出しを防ぐ。
            view.render(
                device,
                queue,
                context,
                scene,
                &camera,
                &lighting,
                &post_params,
                wgpu::Color {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 1.0,
                },
            );
        }
        if !self.registered {
            let view = self.view.as_ref().expect("view");
            view.register_into(device, ui_renderer);
            self.registered = true;
        }
        Some(rect)
    }
}

#[cfg(test)]
impl FacePresenter {
    /// テスト用: 構築済み頭部シーンのメッシュ分類を返す
    /// (名前, is_transparent, is_visible, blend_funcs)。
    pub fn debug_mesh_flags(&self) -> Vec<(String, bool, bool, Option<(u8, u8)>)> {
        self.scene
            .as_ref()
            .map(|s| {
                s.meshes
                    .iter()
                    .map(|m| (m.name.clone(), m.is_transparent, m.is_visible, m.blend_funcs))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// テスト用: メッシュ名とワールド境界 (中心・半径) を返す。
    pub fn debug_mesh_bounds(&self) -> Vec<(String, [f32; 3], f32)> {
        self.scene
            .as_ref()
            .map(|s| {
                s.meshes
                    .iter()
                    .map(|m| {
                        (
                            m.name.clone(),
                            [m.world_bound.center.x, m.world_bound.center.y, m.world_bound.center.z],
                            m.world_bound.radius,
                        )
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
}

#[cfg(test)]
impl FacePresenter {
    /// テスト用: 指定名を含むメッシュだけを表示する。
    pub fn debug_show_only(&mut self, keep: &str) {
        if let Some(s) = self.scene.as_mut() {
            for m in s.meshes.iter_mut() {
                m.is_visible = m.name.contains(keep);
            }
        }
    }
}

#[cfg(test)]
impl FacePresenter {
    /// テスト用: メッシュの base_world 平行移動と、アクターの
    /// スキン/剛体登録 (mesh_index 列) を返す。
    pub fn debug_base_worlds(&self) -> (Vec<(String, [f32; 3])>, Vec<usize>, Vec<usize>) {
        let Some(s) = self.scene.as_ref() else {
            return (Vec::new(), Vec::new(), Vec::new());
        };
        let worlds = s
            .meshes
            .iter()
            .map(|m| {
                let t = m.base_world.w_axis;
                (m.name.clone(), [t.x, t.y, t.z])
            })
            .collect();
        let (skins, rigids) = s
            .actors
            .first()
            .map(|a| {
                (
                    a.anim_skin_meshes.iter().map(|r| r.mesh_index).collect(),
                    a.anim_rigid_meshes.iter().map(|r| r.mesh_index).collect(),
                )
            })
            .unwrap_or_default();
        (worlds, skins, rigids)
    }
}
