//! # Gene Projector 装置提示 (FORenderedMenuRaceSex)
//!
//! RaceSexMenu の原典提示は、出生シーンへの平置きではなく、
//! 描画メニュー専用シーンで装置モデルを描き、その画面
//! ジオメトリへメニューテクスチャを載せて全面提示する形。
//! 根拠 (全て実測、詳細は PROJECTOR-PRESENTATION-REPORT.md):
//! - 装置モデル: `MenuInit::FUN_0066ffc0` が
//!   `Terminals\RaceSexInterface01.NIF` を設定し、
//!   `RaceSexPreview::FUN_0069c6f0` (f3blk_00680000_o2.cpp)
//!   がタイルルート経由で読み込む。
//! - 画面: 同関数が `GetObjectByName("Screen")` の第 1 子
//!   ジオメトリ `Screen:0` (既定テクスチャ
//!   `textures\pipboy3000\Screen.dds`、NIF 実測) へ
//!   `FUN_00697660` でメニューテクスチャを割り当てる。
//!   本ポートの口は `RenderScene::set_mesh_diffuse_external`。
//! - ボタン/グロー: 同関数の名前引き `SexBtn:0` 等 4 件と
//!   `SexGlow:0` 等 4 件。グローはアクティブな上位カテゴリ
//!   のみ (帰属は RACESEX-FULL-REPORT のリスト木実測:
//!   Sex=0 / Race=1 / Face=2,4,8,9..19 / Hair(Body)=3,5,6,7)。
//! - 変換とカメラ: スケール = |fRaceSexMenuScale| = 0.5、
//!   平行移動 = (Zoom, VPos, HPos) = (92.0, 0.38, 0.0)
//!   (非ワイド時 Zoom ×0.75)、回転 = RotZ(1.57)·RotY(1.57)、
//!   カメラ回転 = 恒等 (GameSetting 既定値は exe 登録データ
//!   実測)。基底変換とモデル回転の合成は恒等になるため、
//!   本ポートでは無回転 + 基底変換した平行移動を使う。
//! - フラスタム: fFov = fFOV 75 度 × π/180 ×
//!   fRenderedTerminalFOV 0.15、左右 tan = tan(fFov)×0.75、
//!   上下 tan = tan(fFov)×(高さ/幅)×0.75 (同関数の式)。
//! - タイル写像: 著述空間 1280×1050 全体をメニュー
//!   テクスチャへ描く (`MENU_CANVAS_W` / `MENU_CANVAS_H`)。
//! - 顔はメニューテクスチャ内の Face_Grab 領域へ合成する
//!   (出荷 XML 実測: 当該 hotrect にテクスチャ要素なし)。

use std::io::Cursor;
use std::sync::Arc;

use fo3_engine::chargen_menu::race_sex::list;
use fo3_engine::chargen_menu::race_sex_state::RaceSexState;
use fo3_esm::EsmMasterContext;
use fo3_nif::NifFile;
use fo3_render::ui::font::UiTexture;
use fo3_render::{
    LightingUniform, OrbitCamera, RenderContext, RenderScene, RenderedView, TextBatch,
    UiRenderer, RACESEX_FACE_VIEW_KEY,
};
use fo3_vfs::VfsManager;
use glam::{Mat4, Vec3};

use super::FacePresenter;

/// メニュータイルの原典キャンバス寸法 (出荷 XML 実測)。
/// タイル矩形は著述空間の絶対値で窓寸法に依存しない
/// (race_sex_menu.xml の screen() 使用は 0 回)。幅 1280 は
/// 顔右端 830 / パネル左端 930 が Screen:0 のグレア分割
/// (u≈0.62 / 0.68) と一致することから、高さ 1050 は
/// RSM_Background 下端 (550+500) が下端と一致する著述から
/// 確定。ボタン帯は絶対 890..920 で、窓高 720 への 1:1
/// 写像では窓外へ落ちる (殻 E2E レーン実測 2026-12-18 の
/// 欠陥)。本提示はキャンバス全体をテクスチャ化して装置
/// 画面へ載せるため、著述空間全体が常に提示される。
pub const MENU_CANVAS_W: f32 = 1280.0;
/// `MENU_CANVAS_W` の高さ側 (1050)。
pub const MENU_CANVAS_H: f32 = 1050.0;

/// 装置モデル (出荷データ、MenuInit の既定モード)。
const PROJECTOR_NIF_PATH: &str = "meshes\\terminals\\racesexinterface01.nif";
/// 装置ビューの UI テクスチャキー。
pub const PROJECTOR_VIEW_KEY: &str = "rtt://racesex-projector";
/// メニューテクスチャを受ける画面ジオメトリ名 (NIF 実測)。
const SCREEN_GEOMETRY: &str = "Screen:0";
/// fRaceSexMenuZoom 既定値 (exe 登録データ実測)。
const RS_MENU_ZOOM: f32 = 92.0;
/// fRaceSexMenuScale 既定値 (同上)。
const RS_MENU_SCALE: f32 = 0.5;
/// fRaceSexMenuVPos 既定値 (同上)。
const RS_MENU_VPOS: f32 = 0.38;
/// fRaceSexMenuHPos 既定値 (登録コードのリテラル 0.0)。
const RS_MENU_HPOS: f32 = 0.0;
/// fRenderedTerminalFOV 既定値 (exe 登録データ実測)。
const RENDERED_TERMINAL_FOV: f32 = 0.15;
/// fFOV 既定値 (度)。fo3_engine::camera のゲームカメラ既定と同一。
const GAME_FOV_DEG: f32 = 75.0;

/// アクティブリストの上位カテゴリに対応するグロー名。
fn glow_for_list(active: usize) -> &'static str {
    match active {
        list::SEX => "SexGlow:0",
        list::RACE => "RaceGlow:0",
        list::HAIR | list::HAIR_STYLE | list::HAIR_COLOR | list::FACIAL_HAIR => "BodyGlow:0",
        // Face 本体とその配下 (Customize / 目の色 / 形状 / 色調)。
        _ => "FaceGlow:0",
    }
}

/// 原典の装置カメラとズーム値を構築する (提示とピッキングで共有)。
/// 根拠はモジュール冒頭の実測一覧 (FUN_0069c6f0 の式)。
/// 戻り値は (カメラ, ズーム平行移動量)。
fn device_camera(screen_w: f32, screen_h: f32) -> (OrbitCamera, f32) {
    let wide = screen_w * 3.0 > screen_h * 4.0;
    let zoom = if wide { RS_MENU_ZOOM } else { RS_MENU_ZOOM * 0.75 };
    let center = Vec3::new(RS_MENU_HPOS, zoom, RS_MENU_VPOS);
    let f_fov = GAME_FOV_DEG.to_radians() * RENDERED_TERMINAL_FOV;
    let mut camera = OrbitCamera::new(screen_w / screen_h);
    camera.override_eye = Some(Vec3::ZERO);
    camera.target = center;
    camera.yaw = std::f32::consts::FRAC_PI_2;
    camera.pitch = 0.0;
    camera.fov_y = 2.0 * (0.75 * (screen_h / screen_w) * f_fov.tan()).atan();
    (camera, zoom)
}

/// Gene Projector 装置提示器。
pub struct ProjectorPresenter {
    face: FacePresenter,
    view: Option<RenderedView>,
    scene: Option<RenderScene>,
    nif: Option<Arc<NifFile>>,
    /// 構築時のメッシュ変換と中心 (原典ルート変換の適用基準)。
    base_worlds: Vec<Mat4>,
    base_centers: Vec<Vec3>,
    /// 適用済みのズーム値 (画面比で変わるためフレーム側で追随)。
    applied_zoom: Option<f32>,
    menu_texture: Option<wgpu::Texture>,
    menu_view: Option<wgpu::TextureView>,
    menu_sampler: Option<wgpu::Sampler>,
    screen_bound: bool,
    applied_glow: Option<&'static str>,
    registered: bool,
    load_failed: bool,
    /// `Screen:0` の三角形 (NIF ルート空間座標 + UV)。
    /// 窓ピクセル→キャンバス座標の逆引き (ピッキング) 用。
    screen_tris: Vec<([Vec3; 3], [[f32; 2]; 3])>,
    /// 直近フレームで装置提示が成功したか (入力変換の適用条件)。
    presenting: bool,
}

impl Default for ProjectorPresenter {
    fn default() -> Self {
        Self::new()
    }
}

impl ProjectorPresenter {
    pub fn new() -> Self {
        Self {
            face: FacePresenter::new(),
            view: None,
            scene: None,
            nif: None,
            base_worlds: Vec::new(),
            base_centers: Vec::new(),
            applied_zoom: None,
            menu_texture: None,
            menu_view: None,
            menu_sampler: None,
            screen_bound: false,
            applied_glow: None,
            registered: false,
            load_failed: false,
            screen_tris: Vec::new(),
            presenting: false,
        }
    }

    /// 装置ビューの提示テクスチャ (検証用)。
    pub fn present_texture(&self) -> Option<&wgpu::Texture> {
        self.view.as_ref().map(|v| v.present_texture())
    }

    /// メニューテクスチャ (検証用)。
    pub fn menu_texture(&self) -> Option<&wgpu::Texture> {
        self.menu_texture.as_ref()
    }

    /// 装置提示を 1 フレーム行う。`menu_batch` はタイル提示器の
    /// RaceSexMenu 専用バッチ。本提示器が顔を合成してメニュー
    /// テクスチャ化し、装置ビューを `screen_batch` の全面へ
    /// 追加する。失敗時は false (呼び出し側は従来提示へ戻れる)。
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
        menu_batch: &mut TextBatch,
        screen_batch: &mut TextBatch,
        screen_w: f32,
        screen_h: f32,
    ) -> bool {
        self.presenting = false;
        if self.load_failed || screen_w < 1.0 || screen_h < 1.0 {
            return false;
        }
        // 1) 顔ビューを描き、メニューバッチの Face_Grab へ合成。
        let Some(rect) = self.face.render_face_view(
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
        menu_batch.set_texture(UiTexture::Image(RACESEX_FACE_VIEW_KEY.to_string()));
        menu_batch.add_textured_rect(rect[0], rect[1], rect[2], rect[3], [0.0, 0.0, 1.0, 1.0], [1.0; 4]);

        // 2) 装置シーンとメニューテクスチャの用意。
        if !self.ensure_loaded(device, queue, context, vfs, surface_format, screen_w, screen_h) {
            self.load_failed = true;
            return false;
        }

        // 3) メニューバッチをメニューテクスチャへ描く。バッチの
        // 座標は原典キャンバス (著述空間) の値なので、解決度も
        // キャンバス寸法で与える (窓寸法ではない)。
        {
            ui_renderer.update_resolution(queue, MENU_CANVAS_W, MENU_CANVAS_H);
            ui_renderer.upload_batch(device, queue, menu_batch, vfs);
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Projector Menu Texture Encoder"),
            });
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Projector Menu Texture Pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: self.menu_view.as_ref().expect("menu view"),
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                ui_renderer.render(&mut pass);
            }
            queue.submit(std::iter::once(encoder.finish()));
        }

        // 4) グローの出し分け。
        let glow = glow_for_list(state.active_list);
        if self.applied_glow != Some(glow) {
            let scene = self.scene.as_mut().expect("scene");
            for name in ["SexGlow:0", "RaceGlow:0", "FaceGlow:0", "BodyGlow:0"] {
                scene.set_mesh_visible(name, name == glow);
            }
            self.applied_glow = Some(glow);
        }

        // 5) 装置シーンを原典カメラで描く。ルート変換の平行移動
        // (ズーム) は画面比で変わるため、変わった時だけ再適用する。
        let (camera, zoom) = device_camera(screen_w, screen_h);
        let root = Mat4::from_translation(Vec3::new(RS_MENU_HPOS, zoom, RS_MENU_VPOS))
            * Mat4::from_scale(Vec3::splat(RS_MENU_SCALE));
        if self.applied_zoom != Some(zoom) {
            let scene = self.scene.as_mut().expect("scene");
            for (i, m) in scene.meshes.iter_mut().enumerate() {
                let w = root * self.base_worlds[i];
                queue.write_buffer(
                    &m.model_uniform_buffer,
                    0,
                    bytemuck::cast_slice(&[w.to_cols_array_2d()]),
                );
                m.world_center = root.transform_point3(self.base_centers[i]);
            }
            self.applied_zoom = Some(zoom);
        }
        let center = Vec3::new(RS_MENU_HPOS, zoom, RS_MENU_VPOS);
        let scene = self.scene.as_ref().expect("scene");
        // 装置 NIF 内蔵の点光源はモデル階層の子であり、原典では
        // ルート変換 (スケール+平行移動) を継承する。本ポートの
        // メッシュ側は同じ変換をモデル行列へ適用済みのため、
        // 光源位置にも同一変換を通して整合させる (従来は未変換の
        // NIF 座標のまま渡され、装置から大きく外れた位置で
        // 照らして陰影が平たく化けていた)。
        let lights: Vec<fo3_render::PlacedPointLight> = scene
            .nif_lights
            .iter()
            .map(|l| fo3_render::PlacedPointLight {
                position: root.transform_point3(l.position),
                ..*l
            })
            .collect();
        let lighting = LightingUniform::from_cell_lighting_with_focus(
            None,
            &lights,
            camera.eye_position(),
            Some(center),
        );
        let post_params = fo3_render::ImageSpaceState::new().evaluate();
        {
            let view = self.view.as_mut().expect("view");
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

        // 6) 装置ビューを画面バッチの全面へ。
        screen_batch.set_texture(UiTexture::Image(PROJECTOR_VIEW_KEY.to_string()));
        screen_batch.add_textured_rect(0.0, 0.0, screen_w, screen_h, [0.0, 0.0, 1.0, 1.0], [1.0; 4]);
        self.presenting = true;
        true
    }

    /// 窓ピクセル座標を原典キャンバス座標へ逆変換する。
    /// 提示が成功しているフレームでのみ有効 (それ以外は None で、
    /// 呼び出し側は従来の座標解釈へ戻る)。変換は提示と同一の
    /// 原典カメラ・ルート変換の逆引き (`projector_pick`)。
    pub fn canvas_from_window(
        &self,
        x: f32,
        y: f32,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<(f32, f32)> {
        if !self.presenting {
            return None;
        }
        let (camera, zoom) = device_camera(screen_w, screen_h);
        let root = Mat4::from_translation(Vec3::new(RS_MENU_HPOS, zoom, RS_MENU_VPOS))
            * Mat4::from_scale(Vec3::splat(RS_MENU_SCALE));
        super::projector_pick::pick_canvas(&self.screen_tris, &camera, root, x, y, screen_w, screen_h)
    }

    /// 装置シーン・ビュー・メニューテクスチャを遅延構築する。
    fn ensure_loaded(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        vfs: &mut VfsManager,
        surface_format: wgpu::TextureFormat,
        screen_w: f32,
        screen_h: f32,
    ) -> bool {
        let (tw, th) = (screen_w as u32, screen_h as u32);
        // 装置ビューは窓寸法に追随するが、メニューテクスチャは
        // 原典キャンバス寸法で固定 (窓リサイズで作り直さない)。
        let size_changed = self
            .view
            .as_ref()
            .map_or(false, |v| v.width != tw || v.height != th);
        if size_changed {
            self.view = None;
            self.registered = false;
        }
        if self.view.is_none() {
            self.view = Some(RenderedView::new(
                device,
                context,
                surface_format,
                tw,
                th,
                PROJECTOR_VIEW_KEY,
            ));
        }
        if self.menu_texture.is_none() {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("RaceSex Menu Texture"),
                size: wgpu::Extent3d {
                    width: MENU_CANVAS_W as u32,
                    height: MENU_CANVAS_H as u32,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: surface_format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            self.menu_view = Some(texture.create_view(&wgpu::TextureViewDescriptor::default()));
            self.menu_texture = Some(texture);
            self.menu_sampler = Some(device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("RaceSex Menu Texture Sampler"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }));
        }
        if self.scene.is_none() {
            let Ok(bytes) = vfs.read(PROJECTOR_NIF_PATH) else {
                return false;
            };
            let Ok(nif) = NifFile::read(&mut Cursor::new(&bytes[..])) else {
                return false;
            };
            let nif = Arc::new(nif);
            let scene = RenderScene::from_nif(device, queue, context, &nif, vfs);
            // 原典のルート変換 (スケール + 平行移動) は render 側で
            // 画面比に応じて適用するため、構築時の変換を保持する。
            self.base_worlds = scene.meshes.iter().map(|m| m.base_world).collect();
            self.base_centers = scene.meshes.iter().map(|m| m.world_center).collect();
            self.scene = Some(scene);
            self.screen_tris =
                super::projector_pick::extract_geometry_tris(&nif, SCREEN_GEOMETRY);
            self.nif = Some(nif);
            self.applied_glow = None;
            self.applied_zoom = None;
        }
        if !self.screen_bound {
            let scene = self.scene.as_mut().expect("scene");
            let nif = self.nif.as_ref().expect("nif");
            let count = scene.set_mesh_diffuse_external(
                device,
                queue,
                context,
                nif,
                vfs,
                SCREEN_GEOMETRY,
                self.menu_view.as_ref().expect("menu view"),
                self.menu_sampler.as_ref().expect("menu sampler"),
            );
            if count == 0 {
                return false;
            }
            self.screen_bound = true;
        }
        true
    }
}
