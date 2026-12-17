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
//! 頭部は NPC 描画と同じ部品解決 (種族レコードの頭部部位リスト
//! `fo3_engine::types::race_head_part_models` + 共用スケルトン) で
//! 構築し、メニューの現在選択 (性別・種族) を反映する。
//!
//! 範囲外 (シーム S-GUI-4 (d)): 髪型選択の反映と FaceGen モーフ
//! 形状の適用。髪は種族部位リスト由来の既定部品のみで、モーフは
//! 本メニューの状態モデル (fo3_engine::chargen_menu) に形状編集
//! 項目自体が無いため基礎頭部を表示する。

use std::collections::HashMap;
use std::io::Cursor;

use fo3_engine::chargen_menu::RACE_EDIDS;
use fo3_esm::EsmMasterContext;
use fo3_nif::NifFile;
use fo3_render::ui::font::UiTexture;
use fo3_render::{
    LightingUniform, OrbitCamera, RenderContext, RenderScene, RenderedView, TextBatch,
    UiRenderer, RACESEX_FACE_VIEW_KEY,
};
use fo3_script::ScriptVm;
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
    built_for: Option<(bool, usize)>,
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
            built_for: None,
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
        is_female: bool,
        race_index: usize,
        vm: &ScriptVm,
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
        if self.load_failed {
            return false;
        }
        if self.assets.is_none() {
            match load_tile_assets(vfs, RACESEX_XML_PATH, HashMap::new()) {
                Some(assets) => self.assets = Some(assets),
                None => {
                    self.load_failed = true;
                    return false;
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
            return false;
        };
        let (rx, ry, rw, rh) = (rect[0], rect[1], rect[2], rect[3]);
        if rw < 1.0 || rh < 1.0 {
            return false;
        }

        // 選択が変わったら頭部シーンを再構築する。
        if self.built_for != Some((is_female, race_index)) {
            self.scene = build_head_scene(
                is_female,
                race_index,
                vm,
                master_context,
                device,
                queue,
                context,
                vfs,
            );
            self.built_for = Some((is_female, race_index));
            if self.scene.is_none() {
                return false;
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
        let mut camera = OrbitCamera::new(rw / rh);
        camera.focus(center, 100.0);
        // 顔の向き: 人型スケルトンの正面 (+Y) 側から見る。
        camera.yaw = std::f32::consts::FRAC_PI_2;
        camera.pitch = 0.12;
        {
            // 球フィット (focus) は対角分だけ緩むため、AABB の
            // 実寸で合わせる (ブック提示と同じ方式)。視線は +Y
            // 方向なので画面水平 = X、垂直 = Z。
            let fov_y = camera.fov_y;
            let fov_x = 2.0 * ((fov_y * 0.5).tan() * (rw / rh)).atan();
            let fit = (half.x / (fov_x * 0.5).tan()).max(half.z / (fov_y * 0.5).tan());
            camera.distance = fit * 1.05;
        }
        let lighting = LightingUniform::from_cell_lighting_with_focus(
            None,
            &scene.nif_lights,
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
        batch.set_texture(UiTexture::Image(RACESEX_FACE_VIEW_KEY.to_string()));
        batch.add_textured_rect(rx, ry, rw, rh, [0.0, 0.0, 1.0, 1.0], [1.0; 4]);
        true
    }
}

/// 描画済みメッシュのワールドバウンド球合算の AABB
/// (中心と半寸法)。有効なメッシュが無い場合はシーン全体
/// バウンドへ寄せる。
fn mesh_bounds(scene: &RenderScene) -> (Vec3, Vec3) {
    let mut lo = Vec3::splat(f32::MAX);
    let mut hi = Vec3::splat(f32::MIN);
    let mut found = false;
    for m in &scene.meshes {
        let b = &m.world_bound;
        if !b.radius.is_finite() || b.radius <= 0.0 || !b.center.is_finite() {
            continue;
        }
        lo = lo.min(b.center - Vec3::splat(b.radius));
        hi = hi.max(b.center + Vec3::splat(b.radius));
        found = true;
    }
    if !found {
        let r = Vec3::splat(scene.bounds_radius);
        return (scene.bounds_center, r);
    }
    ((lo + hi) * 0.5, (hi - lo) * 0.5)
}

/// 選択中の種族・性別で頭部シーンを構築する。部品解決は世界の
/// NPC 構築と同じ経路 (種族レコードの頭部部位 + 共用スケルトン)。
fn build_head_scene(
    is_female: bool,
    race_index: usize,
    vm: &ScriptVm,
    master_context: &EsmMasterContext,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    context: &RenderContext,
    vfs: &mut VfsManager,
) -> Option<RenderScene> {
    let edid = RACE_EDIDS.get(race_index)?;
    let race_id = vm.resolve_form_id(edid).ok()?;
    let race = master_context.race_map.get(&race_id)?;
    let part_models = fo3_engine::types::race_head_part_models(race, is_female);
    // スケルトンは男女共用が原典の出荷データ: Meshes BSA の
    // 全数一覧で characters\_male\skeleton.nif のみ存在し、
    // _female\skeleton.nif は存在しない (実測)。世界の NPC
    // ローダ (fo3_engine::loader::actor) も女性は男性スケルトン
    // へフォールバックする同形。
    let skel_path = "meshes\\characters\\_male\\skeleton.nif";
    let load_nif = |vfs: &mut VfsManager, path: &str| -> Option<NifFile> {
        let bytes = vfs.read(path).ok()?;
        NifFile::read(&mut Cursor::new(&bytes[..])).ok()
    };
    let skeleton = load_nif(vfs, skel_path)?;
    let mut parts: Vec<NifFile> = Vec::new();
    for model in &part_models {
        if let Some(nif) = load_nif(vfs, model) {
            parts.push(nif);
        }
    }
    if parts.is_empty() {
        return None;
    }
    let part_refs: Vec<&NifFile> = parts.iter().collect();
    // from_actor_parts は parts の参照を取るため、所有権を保持した
    // ままシーン化する (parts はこの関数内で生存)。
    let scene = RenderScene::from_actor_parts(device, queue, context, &skeleton, &part_refs, vfs);
    Some(scene)
}
