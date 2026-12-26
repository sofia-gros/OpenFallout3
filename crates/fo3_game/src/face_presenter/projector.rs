//! # Gene Projector 装置提示 (FORenderedMenuRaceSex)
//!
//! RaceSexMenu の原典提示は、出生シーンへの平置きではなく、
//! 描画メニュー専用ターゲットへ装置シーンを描き、その上へ
//! メニュータイルを平たく重ねて全面提示する形。
//! 根拠 (全て実測、詳細は PROJECTOR-PRESENTATION-REPORT.md と
//! FACE-RENDER-REPORT.md の D1〜D6):
//! - 装置モデル: `MenuInit::FUN_0066ffc0` が
//!   `Terminals\RaceSexInterface01.NIF` を設定し、
//!   `RaceSexPreview::FUN_0069c6f0` (f3blk_00680000_o2.cpp)
//!   がタイルルート経由で読み込む。
//! - 提示フロー: `FUN_0069b430` が RT 0x2F を Terminal 緑で
//!   クリアし、プレビューカメラで装置シーンを描き、続いて
//!   基底 `FUN_0069a8a0` が同じ RT へタイルを直交フラスタム
//!   (0, 1280, 960, 0)・ポート全面で重ね描きする。
//!   `Screen:0` へメニューテクスチャを割り当てる機構は無い
//!   (`FUN_00697660` は m_spGeometry のセッタに過ぎないことを
//!   バイナリ @0x697660 で確定、D1)。画面ジオメトリは出荷
//!   テクスチャ `textures\pipboy3000\Screen.dds` のまま使う。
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
//! - タイル空間: 1280×960 固定 (`MENU_CANVAS_W` /
//!   `MENU_CANVAS_H`)。タイルは装置ビューの全面へ写る。
//! - 顔はタイルバッチ内の Face_Grab 領域へ合成する
//!   (出荷 XML 実測: 当該 hotrect にテクスチャ要素なし。
//!   原典では頭部はプレビューシーン側の 3D 内容で、本ポートの
//!   合成はその位置関係を再現する近似、D5)。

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

/// メニュータイルの描画空間 (原典タイル空間) 寸法。
/// `FUN_0069a8a0` がタイル描画に使う直交フラスタムは
/// left=0 / right=1280.0 / top=960.0 / bottom=0 で、右端は
/// exe .rdata の定数 1280.0 (@0xE03448)、上端は 960.0
/// (@0xE03784) をバイナリ実読した固定値 (D2)。タイル矩形は
/// この空間の絶対値で、窓寸法にもアスペクトにも依存しない。
/// RSM_Background の著述下端 (550+500=1050) は空間の下端を
/// 超えるが、原典でもフラスタムで切り取られる (D5)。
pub const MENU_CANVAS_W: f32 = 1280.0;
/// `MENU_CANVAS_W` の高さ側 (960)。
pub const MENU_CANVAS_H: f32 = 960.0;

/// `race_sex_menu.xml` が著述する右パネル (`RSM_Background`) の矩形 `[x0, y0, x1, y1]`。
const RSM_MENU_SRC: [f32; 4] = [930.0, 550.0, 1270.0, 1050.0];
/// `RaceSexInterface01.NIF` の `Screen:0` 右スクリーンガラス領域へ
/// 縁まで綺麗に収まるよう広げた `1280×960` `screen_rtt` 矩形 `[x0, y0, x1, y1]`。
const RIGHT_SCREEN_DST: [f32; 4] = [820.0, 310.0, 1190.0, 880.0];
/// `race_sex_menu.xml` の `RSM_Face_Grab` 矩形 `[x0, y0, x1, y1]`。
const FACE_GRAB_SRC: [f32; 4] = [150.0, 50.0, 830.0, 670.0];
/// `Screen:0` 丸窓 UV `[0.057..0.500] × [0.057..0.500]` を中心に、金属ベゼルで綺麗に
/// クリップされるわずかな塗り足しを持たせた `screen_rtt` 矩形 `[x0, y0, x1, y1]`。
const ROUND_SCREEN_DST: [f32; 4] = [50.0, 38.0, 665.0, 500.0];

/// `src` 矩形から `dst` 矩形へ 2D 座標を線形写像する。
#[inline]
fn remap_point(x: f32, y: f32, src: [f32; 4], dst: [f32; 4]) -> (f32, f32) {
    let u = (x - src[0]) / (src[2] - src[0]);
    let v = (y - src[1]) / (src[3] - src[1]);
    (
        dst[0] + u * (dst[2] - dst[0]),
        dst[1] + v * (dst[3] - dst[1]),
    )
}

/// `TextBatch` 内の全頂点座標を `src` 矩形から `dst` 矩形へ写像する。
fn remap_batch(batch: &mut TextBatch, src: [f32; 4], dst: [f32; 4]) {
    for v in &mut batch.vertices {
        let (nx, ny) = remap_point(v.position[0], v.position[1], src, dst);
        v.position[0] = nx;
        v.position[1] = ny;
    }
}

/// 装置シーンの CRT (RT 0x2F) クリア色。
/// 顔プレビューおよび CRT メニューの背面は黒 (0, 0, 0, 1) でクリアし、
/// 髪アルファからの緑滲みと丸窓の全面緑化を防ぐ。
const TERMINAL_CLEAR: wgpu::Color = wgpu::Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 1.0,
};

/// 描画ターゲット (原典 RT 0x2F) の寸法。FUN_00AEF570 の
/// ID 0x2F / 0x30 ケース実測 (D4): 幅は 1280 固定、高さは
/// trunc(1280 × 画面高 / 画面幅) = 画面解像度を幅 1280 へ
/// 正規化したサイズ。
fn render_target_size(screen_w: f32, screen_h: f32) -> (u32, u32) {
    if screen_w < 1.0 || screen_h < 1.0 {
        return (MENU_CANVAS_W as u32, MENU_CANVAS_H as u32);
    }
    let h = (MENU_CANVAS_W * screen_h / screen_w).trunc().max(1.0);
    (MENU_CANVAS_W as u32, h as u32)
}

/// 装置モデル (出荷データ、MenuInit の既定モード)。
const PROJECTOR_NIF_PATH: &str = "meshes\\terminals\\racesexinterface01.nif";
/// 装置ビューの UI テクスチャキー。
pub const PROJECTOR_VIEW_KEY: &str = "rtt://racesex-projector";
/// fRaceSexMenuZoom 既定値 (原典 exe 登録値 92.0; `f3blk_00680000_o2.cpp:37124`)。
const RS_MENU_ZOOM: f32 = 92.0;
/// fRaceSexMenuScale 既定値 (同上; `f3blk_00680000_o2.cpp:37098`)。
const RS_MENU_SCALE: f32 = 0.5;
/// fRaceSexMenuVPos 既定値 (同上; `f3blk_00680000_o2.cpp:37127`)。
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

/// 原典の装置カメラとズーム値を構築する。
/// 根拠はモジュール冒頭の実測一覧 (FUN_0069c6f0 の式)。
/// 戻り値は (カメラ, ズーム平行移動量)。
fn device_camera(screen_w: f32, screen_h: f32) -> (OrbitCamera, f32) {
    // 原典 `f3blk_00680000_o2.cpp:37124-37126`:
    // ワイド画面 (16:9) では `fScale *= 0.75` を適用し、垂直画角は
    // 4:3 基準と同じ見かけサイズを保つよう 0.75 * (screen_h / screen_w) で正規化する。
    // 非ワイド時はそのまま RS_MENU_ZOOM (92.0)。
    let wide = screen_w * 3.0 > screen_h * 4.0;
    let zoom = if wide { RS_MENU_ZOOM * 0.75 } else { RS_MENU_ZOOM };
    let center = Vec3::new(RS_MENU_HPOS, zoom, RS_MENU_VPOS);
    let f_fov = GAME_FOV_DEG.to_radians() * RENDERED_TERMINAL_FOV;
    let mut camera = OrbitCamera::new(screen_w / screen_h);
    camera.override_eye = Some(Vec3::ZERO);
    camera.target = center;
    camera.yaw = std::f32::consts::FRAC_PI_2;
    camera.pitch = 0.0;
    let height_ratio = if wide {
        (screen_h / screen_w).max(0.5625)
    } else {
        screen_h / screen_w
    };
    camera.fov_y = 2.0 * (0.75 * height_ratio * f_fov.tan()).atan();
    (camera, zoom)
}

/// Gene Projector 装置提示器。
///
/// 原典 `FORenderedMenuRaceSex` (`f3blk_00680000_o2.cpp`:
/// `FUN_0069c6f0` / `FUN_0069b430` / `FUN_0069a8a0`):
/// 1. `screen_rtt` (RT 0x2F 相当, 1280×960) へ顔ビューと `race_sex_menu.xml`
///    タイルを描画する。
/// 2. `RaceSexInterface01.NIF` 内の `"Screen"` ジオメトリ (`m_spGeometry` =
///    `Screen:0`) のテクスチャバインドへ `screen_rtt` を直接割り当てる。
/// 3. `RaceSexInterface01.NIF` を `view` (背景透過 `a=0.0`) へ描画することで、
///    3D 端末の金属ベゼルが物理的に最前面から CRT 画面と丸窓をクリッピングする。
pub struct ProjectorPresenter {
    face: FacePresenter,
    view: Option<RenderedView>,
    /// RT 0x2F 相当: `Screen:0` へ貼る 1280×960 メニュー＋顔テクスチャ。
    screen_rtt_tex: Option<wgpu::Texture>,
    screen_rtt_view: Option<wgpu::TextureView>,
    screen_rtt_sampler: Option<wgpu::Sampler>,
    screen_bound: bool,
    scene: Option<RenderScene>,
    /// 構築時のメッシュ変換と中心 (原典ルート変換の適用基準)。
    base_worlds: Vec<Mat4>,
    base_centers: Vec<Vec3>,
    /// `Screen:0` の UV 逆投影用三角形キャッシュ。
    screen_tris: Vec<super::projector_pick::ScreenTri>,
    /// 直近フレームの装置ルート変換とカメラ射影行列 (`pick_screen_uv` 用)。
    last_root: Mat4,
    last_view_proj: Mat4,
    /// `Screen:0` が 1280×960 キャンバス上に占める射影矩形 `[cx0, cy0, cx1, cy1]`。
    last_screen_rect: [f32; 4],
    /// 適用済みのズーム値 (画面比で変わるためフレーム側で追随)。
    applied_zoom: Option<f32>,
    applied_glow: Option<&'static str>,
    registered: bool,
    load_failed: bool,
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
            screen_rtt_tex: None,
            screen_rtt_view: None,
            screen_rtt_sampler: None,
            screen_bound: false,
            scene: None,
            base_worlds: Vec::new(),
            base_centers: Vec::new(),
            screen_tris: Vec::new(),
            last_root: Mat4::IDENTITY,
            last_view_proj: Mat4::IDENTITY,
            last_screen_rect: [0.0, 0.0, MENU_CANVAS_W, MENU_CANVAS_H],
            applied_zoom: None,
            applied_glow: None,
            registered: false,
            load_failed: false,
            presenting: false,
        }
    }

    /// 装置ビューの提示テクスチャ (検証用)。
    pub fn present_texture(&self) -> Option<&wgpu::Texture> {
        self.view.as_ref().map(|v| v.present_texture())
    }

    /// 装置提示を 1 フレーム行う。`menu_batch` はタイル提示器の
    /// RaceSexMenu 専用バッチ。本提示器が顔をバッチへ合成し、
    /// 装置ビュー (装置シーン + タイルの重ね描き) を
    /// `screen_batch` の全面へ追加する。失敗時は false
    /// (呼び出し側は従来提示へ戻れる)。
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
        // 1) 顔ビューを描き、メニュータイルを `Screen:0` 右スクリーン UV へ、
        //    顔クワッドを丸窓 UV へ写像して `screen_rtt` (1280×960) へ合成する。
        let Some(_rect) = self.face.render_face_view(
            state,
            master_context,
            device,
            queue,
            context,
            vfs,
            surface_format,
            ui_renderer,
            MENU_CANVAS_W,
            MENU_CANVAS_H,
        ) else {
            return false;
        };
        remap_batch(menu_batch, RSM_MENU_SRC, RIGHT_SCREEN_DST);
        menu_batch.set_texture(UiTexture::Image(RACESEX_FACE_VIEW_KEY.to_string()));
        menu_batch.add_textured_rect(
            ROUND_SCREEN_DST[0],
            ROUND_SCREEN_DST[1],
            ROUND_SCREEN_DST[2] - ROUND_SCREEN_DST[0],
            ROUND_SCREEN_DST[3] - ROUND_SCREEN_DST[1],
            [0.0, 0.0, 1.0, 1.0],
            [1.0; 4],
        );

        // 2) 装置シーン・ビュー (RT 0x2F) の用意。
        if !self.ensure_loaded(device, queue, context, vfs, surface_format, screen_w, screen_h) {
            self.load_failed = true;
            return false;
        }

        // 3) グローの出し分け。
        let glow = glow_for_list(state.active_list);
        if self.applied_glow != Some(glow) {
            let scene = self.scene.as_mut().expect("scene");
            for name in ["SexGlow:0", "RaceGlow:0", "FaceGlow:0", "BodyGlow:0"] {
                scene.set_mesh_visible(name, name == glow);
            }
            self.applied_glow = Some(glow);
        }

        // 4) 装置シーンを原典カメラで描く。ルート変換の平行移動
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
        let view_proj = camera.view_proj_matrix();
        // `Screen:0` の 3D 三角形群を原典 4:3 (1280×960, zoom=92.0) 基準カメラで射影し、
        // race_sex_menu.xml が著述した 1280×960 空間上で `Screen:0` UV (0..1, 0..1) が
        // 対応する矩形 [cx0, cy0, cx1, cy1] を求める。
        let screen_rect = {
            let (cam43, zoom43) = device_camera(MENU_CANVAS_W, MENU_CANVAS_H);
            let root43 = Mat4::from_translation(Vec3::new(RS_MENU_HPOS, zoom43, RS_MENU_VPOS))
                * Mat4::from_scale(Vec3::splat(RS_MENU_SCALE));
            let mvp = cam43.view_proj_matrix() * root43;
            let mut min_x = f32::INFINITY;
            let mut min_y = f32::INFINITY;
            let mut max_x = f32::NEG_INFINITY;
            let mut max_y = f32::NEG_INFINITY;
            for tri in &self.screen_tris {
                for v in &tri.v {
                    let c = mvp * glam::Vec4::new(v.x, v.y, v.z, 1.0);
                    if c.w > 1e-4 {
                        let cx = ((c.x / c.w) * 0.5 + 0.5) * MENU_CANVAS_W;
                        let cy = (0.5 - (c.y / c.w) * 0.5) * MENU_CANVAS_H;
                        min_x = min_x.min(cx);
                        min_y = min_y.min(cy);
                        max_x = max_x.max(cx);
                        max_y = max_y.max(cy);
                    }
                }
            }
            if min_x.is_finite() && max_x > min_x + 16.0 && max_y > min_y + 16.0 {
                [min_x, min_y, max_x, max_y]
            } else {
                [0.0, 0.0, MENU_CANVAS_W, MENU_CANVAS_H]
            }
        };
        self.last_screen_rect = screen_rect;

        // 4a) 原典 FUN_0069a8a0 (`f3blk_00680000_o2.cpp:1310-1314`) 準拠:
        //     直交フラスタム [0..1280, 0..960] で menu_batch を RT 0x2F (`screen_rtt_view`) へ
        //     1:1 描画する。`RaceSexInterface01.NIF` の `Screen:0` UV は [0.005, 0.996] であり、
        //     追加のスケーリング再マップを行うと顔とメニューが拡大して画面外へ押し出される。
        if let Some(rtt_view) = self.screen_rtt_view.as_ref() {
            ui_renderer.update_resolution(queue, MENU_CANVAS_W, MENU_CANVAS_H);
            ui_renderer.upload_batch(device, queue, menu_batch, vfs);
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Projector Screen:0 RTT Encoder"),
            });
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Projector Screen:0 RTT Pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: rtt_view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(TERMINAL_CLEAR),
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

        // 4b) `Screen:0` メッシュのディフューズへ RT 0x2F (`screen_rtt_view`) をバインドする (B7/MO-1)。
        if !self.screen_bound {
            if let (Some(scene_mut), Some(rtt_view), Some(rtt_sampler)) = (
                self.scene.as_mut(),
                self.screen_rtt_view.as_ref(),
                self.screen_rtt_sampler.as_ref(),
            ) {
                let default_normal = fo3_render::GpuTexture::create_default_normal(device, queue);
                let default_black = fo3_render::GpuTexture::create_default_black(device, queue);
                let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("GeneProjector Screen:0 RTT BindGroup"),
                    layout: &context.texture_bind_group_layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(rtt_view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(rtt_sampler),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::TextureView(&default_normal.view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 3,
                            resource: wgpu::BindingResource::TextureView(&default_black.view),
                        },
                    ],
                });
                let mut bound_any = false;
                for m in &mut scene_mut.meshes {
                    if m.name.to_ascii_lowercase().contains("screen") {
                        m.texture_bind_group = bg;
                        bound_any = true;
                        break;
                    }
                }
                self.screen_bound = bound_any;
            }
        }

        let scene = self.scene.as_ref().expect("scene");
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
        self.last_root = root;
        self.last_view_proj = camera.view_proj_matrix();
        {
            let view = self.view.as_mut().expect("view");
            // 3D 端末シーン自体は背景透過 (a=0.0) で描画し、背後の Vault 101 を透過表示する。
            view.render(
                device,
                queue,
                context,
                scene,
                &camera,
                &lighting,
                &post_params,
                wgpu::Color::TRANSPARENT,
            );
        }

        // 5) 装置ビューを UI レンダラへ登録。
        if !self.registered {
            let view = self.view.as_ref().expect("view");
            view.register_into(device, ui_renderer);
            self.registered = true;
        }

        // 6) 装置ビューを画面バッチの全面へ（背景は透過 a=0.0 なので
        //    背後の Vault 101 3D シーンがそのまま透けて見える）。
        screen_batch.set_texture(UiTexture::Image(PROJECTOR_VIEW_KEY.to_string()));
        screen_batch.add_textured_rect(0.0, 0.0, screen_w, screen_h, [0.0, 0.0, 1.0, 1.0], [1.0; 4]);
        self.presenting = true;
        true
    }

    /// 窓ピクセル座標をタイル空間座標へ逆変換する。
    /// 提示が成功しているフレームでのみ有効 (それ以外は None で、
    /// 呼び出し側は従来の座標解釈へ戻る)。原典ではタイルが
    /// 装置ビューの全面へ平たく描かれるため、逆写像は単純な
    /// スケールになる (`projector_pick`、D5)。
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
        // Screen:0 へ RT 0x2F がバインド済みなら UV 逆投影後に各画面の写像を戻す。
        if self.screen_bound && !self.screen_tris.is_empty() {
            let (ux, uy) = super::projector_pick::pick_screen_uv(
                &self.screen_tris,
                self.last_root,
                self.last_view_proj,
                x,
                y,
                screen_w,
                screen_h,
            )?;
            if ux >= 800.0 && uy >= 290.0 && uy <= 900.0 {
                return Some(remap_point(ux, uy, RIGHT_SCREEN_DST, RSM_MENU_SRC));
            }
            if ux >= ROUND_SCREEN_DST[0] - 20.0
                && ux <= ROUND_SCREEN_DST[2] + 20.0
                && uy >= ROUND_SCREEN_DST[1] - 20.0
                && uy <= ROUND_SCREEN_DST[3] + 20.0
            {
                return Some(remap_point(ux, uy, ROUND_SCREEN_DST, FACE_GRAB_SRC));
            }
            return Some((ux, uy));
        }
        Some(super::projector_pick::pick_canvas(x, y, screen_w, screen_h))
    }

    /// 装置シーン・ビューを遅延構築する。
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
        // ビュー寸法は原典 RT 0x2F の式 (D4) で決まる
        // (窓寸法そのままではない)。
        let (tw, th) = render_target_size(screen_w, screen_h);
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
        if self.screen_rtt_tex.is_none() {
            let tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("GeneProjector Screen:0 RTT (RT 0x2F)"),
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
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
            let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("GeneProjector Screen:0 Sampler"),
                address_mode_u: wgpu::AddressMode::ClampToEdge,
                address_mode_v: wgpu::AddressMode::ClampToEdge,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            });
            self.screen_rtt_tex = Some(tex);
            self.screen_rtt_view = Some(view);
            self.screen_rtt_sampler = Some(sampler);
            self.screen_bound = false;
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
            let screen_world = scene
                .meshes
                .iter()
                .find(|m| m.name.to_ascii_lowercase().contains("screen"))
                .map(|m| m.base_world)
                .unwrap_or(Mat4::IDENTITY);
            self.screen_tris =
                super::projector_pick::extract_screen_triangles(&nif, screen_world);
            self.scene = Some(scene);
            self.applied_glow = None;
            self.applied_zoom = None;
        }
        true
    }
}
