//! # SPECIAL ブックメニュー (種別 1060) のレンダリング済み提示
//!
//! 原典の SPECIALBookMenu は `FORenderedMenu` 系のレンダリング済み
//! メニューで、実モデル `meshes\terminals\babybook02.nif` を
//! メニュー専用カメラで描く。XML (`menus\specialbookmenu.xml`) には
//! 8 タイルしか無く見開きレイアウトは存在しない (実測:
//! CHARGEN-TILES-REPORT)。本モジュールはその提示を再現する:
//! モデルを `RenderedView` へ描き、ページ状態をモデルの名前付き
//! メッシュの可視性・テクスチャ差し替え・葉ピボット回転で駆動する。
//!
//! モデル側の契約 (出荷データ実測センサス、2026-12-17):
//! - 葉は読み順に cover → S → P → E → C → I → A → L → L01 と
//!   ネストしたピボット (各段 y=-1.5 の積層) で、ページ k の表示は
//!   「読み順で 1 つ前の葉のピボットだけをヒンジ軸 (ローカル Z)
//!   周りに π 回す」姿勢になる (ネストの prefix 合成による)。
//! - ページ k (1..7) のコントロールは `Pk_` 接頭辞のメッシュ群:
//!   `Pk_PointVal:0` は値ディジットのテクスチャ差し替え
//!   (`BBNumber{値}.dds`)、`Pk_Increase_Btn:0` /
//!   `Pk_Decrease_Btn:0` は可否で On/Off テクスチャ、
//!   `Pk_PointsRemainDigit1/2:0` は残点数の 10 の位 / 1 の位、
//!   `Pk_LT_Btn:0` / `Pk_RT_Btn:0` はページ送り提示 (PC 版は
//!   `textures\terminals\pc\` の同名テクスチャが同梱される)。
//! - 見開きの本文・イラストはページ表面メッシュのテクスチャ
//!   (`english\BabyBook01..05.dds`) に焼き込み済みで、動的に
//!   描かれるのは上記の値・ボタン類だけである。
//! - `Pk_Message:0` の差し替え対応表はクラス側の知識で、データ
//!   側には `english\BBMessage01..04.dds` の 4 種しか存在せず
//!   9 つのメッセージメッシュへの対応を導けないため、初期
//!   テクスチャ (BBMessage01) のまま保持する (シーム S-GUI-18)。
//!
//! 状態モデルは `fo3_engine::chargen_points::SpecialDistribution`
//! (選択 = ページ、値、残点数) をそのまま使う。

use std::collections::HashMap;
use std::io::Cursor;

use fo3_engine::chargen_points::SpecialDistribution;
use fo3_nif::{NifBlock, NifFile};
use fo3_render::ui::font::UiTexture;
use fo3_render::{
    LightingUniform, OrbitCamera, RenderContext, RenderScene, RenderedView, TextBatch,
    UiRenderer, SPECIAL_BOOK_VIEW_KEY,
};
use glam::{Mat4, Vec3};

use crate::book_model::{
    apply_book_values, compute_pivots, geometry_vertices, AppliedState, PivotInfo, LEAF_PIVOTS,
};

/// ブックのメニューモデル (出荷データ)。
const BOOK_NIF_PATH: &str = "meshes/terminals/babybook02.nif";

/// めくれた葉のローカル Z 回転 (rad)。モデル内蔵シーケンス群の
/// 終端キー実測値 -2.79 (≈ -160°、03節 IM-3 是正)。
const PAGE_TURN_RAD: f32 = -std::f32::consts::PI;

/// 開いた本の L01 移動量。閉じた本の L01 移動 x = -69.1 から
/// 開いた本の -0.2 へ (Forward シーケンスの移動キー実測)。
const OPEN_SHIFT_X: f32 = 68.9;



/// SPECIAL ブックの提示器。
pub struct BookPresenter {
    view: Option<RenderedView>,
    scene: Option<RenderScene>,
    nif: Option<NifFile>,
    pivots: Vec<PivotInfo>,
    base_centers: HashMap<String, Vec3>,
    /// 姿勢適用後の頂点 AABB (中心と半寸法)。構図はこちらを
    /// 使う (バウンド球合算は平たい面と影プレーンで膨らみ、
    /// 本が小さく写ってコントロールが潰れるため)。
    posed_center: Vec3,
    posed_half: Vec3,
    applied: Option<AppliedState>,
    registered: bool,
    click_zones: Vec<fo3_engine::chargen_menu::ChargenClickZone>,
}

impl Default for BookPresenter {
    fn default() -> Self {
        Self::new()
    }
}

impl BookPresenter {
    pub fn new() -> Self {
        Self {
            view: None,
            scene: None,
            nif: None,
            pivots: Vec::new(),
            base_centers: HashMap::new(),
            posed_center: Vec3::ZERO,
            posed_half: Vec3::ONE,
            applied: None,
            registered: false,
            click_zones: Vec::new(),
        }
    }

    pub fn click_zones(&self) -> &[fo3_engine::chargen_menu::ChargenClickZone] {
        &self.click_zones
    }

    /// モデルとビューを遅延構築する。成功で true。
    fn ensure_loaded(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        vfs: &mut fo3_vfs::VfsManager,
        surface_format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> bool {
        let size_changed = self
            .view
            .as_ref()
            .map_or(false, |v| v.width != width || v.height != height);
        if size_changed {
            self.view = None;
            self.registered = false;
        }
        if self.view.is_none() {
            self.view = Some(RenderedView::new(
                device,
                context,
                surface_format,
                width,
                height,
                SPECIAL_BOOK_VIEW_KEY,
            ));
        }
        if self.scene.is_some() {
            return true;
        }
        let Ok(bytes) = vfs.read(BOOK_NIF_PATH) else {
            return false;
        };
        let mut cur = Cursor::new(&bytes[..]);
        let Ok(nif) = NifFile::read(&mut cur) else {
            return false;
        };
        let scene = RenderScene::from_nif(device, queue, context, &nif, vfs);
        self.base_centers = scene
            .meshes
            .iter()
            .map(|m| (m.name.clone(), m.world_center))
            .collect();
        self.pivots = compute_pivots(&nif);
        self.scene = Some(scene);
        self.nif = Some(nif);
        self.applied = None;
        true
    }

    /// 提示テクスチャ (検証・デバッグ用)。
    pub fn present_texture(&self) -> Option<&wgpu::Texture> {
        self.view.as_ref().map(|v| v.present_texture())
    }

    /// ブックを開いた状態で 1 フレーム提示する。モデルの読み込みに
    /// 失敗した場合は false。呼び出し側は手描きへフォールバック
    /// しない (モック禁止のオーナー規則 2026-12-17: 提示は本機構
    /// のみ。失敗時は無表示でログに残す)。
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        dist: &SpecialDistribution,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        vfs: &mut fo3_vfs::VfsManager,
        surface_format: wgpu::TextureFormat,
        ui_renderer: &mut UiRenderer,
        batch: &mut TextBatch,
        screen_w: f32,
        screen_h: f32,
    ) -> bool {
        let width = (screen_w as u32).max(1);
        let height = (screen_h as u32).max(1);
        if !self.ensure_loaded(device, queue, context, vfs, surface_format, width, height) {
            return false;
        }
        let state = AppliedState::of(dist);
        if self.applied.as_ref() != Some(&state) {
            self.apply_state(dist, device, queue, context, vfs);
            self.applied = Some(state);
        }
        // カメラ: 姿勢適用後の頂点 AABB (apply_state で算出) へ
        // 合わせ、本の表側 (-Y 側) から読書姿勢で見る。葉の山は
        // cover が最下層で、表紙 (cover:0 = BabyBook01 全面) と
        // 読み順は山の下側が表 — 実測で -Y 側からのみ見開きと
        // コントロールが正しく現れる。原典のメニューカメラは
        // クラス保持 (m_pMenuLightParameters) でモデル内に
        // NiCamera は無いため、構図は表示状態の実寸から導く。
        let (center, half) = (self.posed_center, self.posed_half);
        let mut camera = OrbitCamera::new(width as f32 / height as f32);
        camera.focus(center, 100.0);
        camera.yaw = -std::f32::consts::FRAC_PI_2;
        camera.pitch = 0.0;
        {
            let fov_y = camera.fov_y;
            let fov_x = 2.0 * ((fov_y * 0.5).tan() * (width as f32 / height as f32)).atan();
            let fit = (half.x / (fov_x * 0.5).tan()).max(half.z / (fov_y * 0.5).tan());
            camera.distance = fit * 1.12;
        }
        // ライティング: モデル内蔵の NiPointLight (収集済み
        // nif_lights) を使う。原典は CreateMenuLight でメニュー
        // ライトを作るが、本モデルは自前のライトノードと
        // shadow01/shadow02 プレーンを持つ (実測)。
        let lighting = {
            let scene = self.scene.as_ref().expect("loaded");
            LightingUniform::from_cell_lighting_with_focus(
                None,
                &scene.nif_lights,
                camera.eye_position(),
                Some(center),
            )
        };
        let post_params = fo3_render::ImageSpaceState::new().evaluate();
        {
            let scene = self.scene.as_ref().expect("loaded");
            let view = self.view.as_mut().expect("view");
            view.render(
                device,
                queue,
                context,
                scene,
                &camera,
                &lighting,
                &post_params,
                // FORenderedMenu::BackgroundColor 相当: メニュー背景は
                // 暗色 (ブック単体表示)。
                wgpu::Color {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.0,
                },
            );
        }
        if !self.registered {
            let view = self.view.as_ref().expect("view");
            view.register_into(device, ui_renderer);
            self.registered = true;
        }
        // 3D ブックの各操作メッシュ (-, +, 前ページ, 次ページ) を画面座標へ射影し、
        // マウスクリック用の当たり判定を登録する。
        self.click_zones.clear();
        {
            let page = dist.selected.min(6);
            let pnum = page + 1;
            let vp = camera.view_proj_matrix();
            let scene = self.scene.as_ref().expect("loaded");
            let specs = [
                (
                    format!("P{pnum}_Decrease_Btn:0"),
                    fo3_engine::chargen_menu::ChargenClickAction::Adjust(page, -1),
                ),
                (
                    format!("P{pnum}_Increase_Btn:0"),
                    fo3_engine::chargen_menu::ChargenClickAction::Adjust(page, 1),
                ),
                (
                    format!("P{pnum}_LT_Btn:0"),
                    fo3_engine::chargen_menu::ChargenClickAction::Back,
                ),
                (
                    format!("P{pnum}_RT_Btn:0"),
                    fo3_engine::chargen_menu::ChargenClickAction::Next,
                ),
            ];
            for (mesh_name, action) in specs {
                if let Some(m) = scene.meshes.iter().find(|m| m.name == mesh_name) {
                    let clip = vp * glam::Vec4::new(
                        m.world_center.x,
                        m.world_center.y,
                        m.world_center.z,
                        1.0,
                    );
                    if clip.w > 1e-4 {
                        let ndc_x = clip.x / clip.w;
                        let ndc_y = clip.y / clip.w;
                        let sx = (ndc_x * 0.5 + 0.5) * screen_w;
                        let sy = (0.5 - ndc_y * 0.5) * screen_h;
                        let half_w = (screen_w * 0.045).max(40.0);
                        let half_h = (screen_h * 0.045).max(32.0);
                        self.click_zones.push(fo3_engine::chargen_menu::ChargenClickZone {
                            rect: [sx - half_w, sy - half_h, half_w * 2.0, half_h * 2.0],
                            action,
                        });
                    }
                }
            }
        }

        batch.set_texture(UiTexture::Image(SPECIAL_BOOK_VIEW_KEY.to_string()));
        batch.add_textured_rect(0.0, 0.0, screen_w, screen_h, [0.0, 0.0, 1.0, 1.0], [1.0; 4]);
        true
    }

    /// 状態をモデルへ適用する (可視性・テクスチャ・葉姿勢)。
    fn apply_state(
        &mut self,
        dist: &SpecialDistribution,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        vfs: &mut fo3_vfs::VfsManager,
    ) {
        let page = dist.selected.min(6);
        let scene = self.scene.as_mut().expect("loaded");
        let nif = self.nif.as_ref().expect("nif");

        // コントロール群の出し分けは行わない: ページ姿勢 (§4) が
        // 正しければ、他ページのコントロールはめくれた葉の裏 /
        // 積層内部にあってモデル自身の遮蔽で見えない (モデルの
        // シーケンスにも可視性キー自体が無い)。


        // 値・ボタンのテクスチャ差し替え (book_model 側)。
        apply_book_values(scene, nif, dist, page, device, queue, context, vfs);

        // 4) ページ姿勢: モデル内蔵シーケンスの終端状態を静的に
        //    適用する。実測した終端状態 (NiControllerSequence 群の
        //    キー、§RENDERED-MENU-REPORT):
        //    - 開いた本では L01 が x = -69.1 → -0.2 へ移動する
        //      (Forward の移動キー 16 点) = 全体を +68.9 平行移動。
        //    - 表示ページの 1 つ前の葉だけがローカル Z 回転
        //      -2.79 rad を持ち、他は 0。深い葉は入れ子の親子で
        //      連れ回る (Backward / Left / Right / FastForward /
        //      FastBackward / FastLeft / FastRight の終端キー)。
        let shift = Mat4::from_translation(Vec3::new(OPEN_SHIFT_X, 0.0, 0.0));
        let pivot_name = if page == 0 {
            "cover"
        } else {
            LEAF_PIVOTS[page]
        };
        let flip_delta = self.pivots.iter().find(|p| p.name == pivot_name).map(|pivot| {
            let rotated = pivot.world * Mat4::from_axis_angle(Vec3::Z, PAGE_TURN_RAD);
            rotated * pivot.world.inverse()
        });
        let subtree: std::collections::HashSet<&str> = self
            .pivots
            .iter()
            .find(|p| p.name == pivot_name)
            .map(|p| p.subtree_meshes.iter().map(|s| s.as_str()).collect())
            .unwrap_or_default();
        // 姿勢後の頂点 AABB も同時に求める (構図用)。
        let mut lo = Vec3::splat(f32::MAX);
        let mut hi = Vec3::splat(f32::MIN);
        for m in scene.meshes.iter_mut() {
            // モデル行列: 静止行列へ世界空間の Δ (葉回転) と開き
            // 移動を合成する。中心点は点変換として Δ だけを
            // 静止中心へ適用する (モデル行列全体を中心へ掛けると
            // 静止変換が二重適用になり、カリング中心が壊れる)。
            let in_flip = flip_delta.is_some() && subtree.contains(m.name.as_str());
            let mut w = m.base_world;
            if in_flip {
                w = flip_delta.expect("in_flip") * w;
            }
            w = shift * w;
            queue.write_buffer(
                &m.model_uniform_buffer,
                0,
                bytemuck::cast_slice(&[w.to_cols_array_2d()]),
            );
            let mut pt = shift;
            if in_flip {
                pt = shift * flip_delta.expect("in_flip");
            }
            m.world_center = pt.transform_point3(self.base_centers[&m.name]);
            // この姿勢での頂点範囲 (ジオメトリ頂点へ最終行列を適用)。
            // shadow01/shadow02 は本の外まで広がる影受けプレーン
            // (実測 x[-111,120] / z[-124,114]) で本の実寸ではない
            // ため構図計算から除く。
            if m.name.starts_with("shadow") {
                continue;
            }
            if let Some(verts) = geometry_vertices(nif, &m.name) {
                for v in verts {
                    let p = w.transform_point3(v);
                    lo = lo.min(p);
                    hi = hi.max(p);
                }
            }
        }
        if lo.x <= hi.x {
            self.posed_center = (lo + hi) * 0.5;
            self.posed_half = (hi - lo) * 0.5;
        }
    }
}

