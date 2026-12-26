//! シーン・アクター・コリジョン・ライティングのロードおよび GPU 初期化モジュール。
//!
//! 参照元: Gamebryo 2.6 セルグラフ構築, `knowledge/actor_and_skin_mesh.md`

mod actor;
mod cell;
mod cell_index;
mod finder;
mod interactable;
mod physics;
mod plugin_resolve;

pub use actor::{
    build_scene_actors, resolve_eye_texture_path, try_resolve_actor, try_resolve_creature,
    CellCreatureSpawn, CellNpcSpawn, DEFAULT_EYE_TEXTURE_PATH,
};
pub use cell::{finish_cell_physics, load_cell_targets, prepare_cell_targets, register_marker};
pub use cell_index::{plugin_file_of, resolve_cell, resolve_exterior_cell, resolve_worldspace};
pub use finder::find_cells_for_target;
pub use plugin_resolve::{localize_id, resolution_for, PluginResolution};

use std::collections::HashMap;
use std::io::Cursor;
use std::sync::Arc;
use fo3_esm::EsmMasterContext;
use fo3_esm::LandRecord;
use fo3_esm::CellLighting;
use fo3_nif::collision::extract_collision_data;
use fo3_nif::NifFile;
use fo3_physics::RapierPhysicsWorld;
use fo3_render::{GpuTexture, NifCache, PlacedPointLight, RenderContext, RenderScene};
use fo3_vfs::VfsManager;

use crate::interact::InteractableObject;
use crate::interactive_anim::RefrBinding;
use crate::physics_backend::PhysicsBackend;
use crate::types::{get_actor_part_paths, GameTarget};

/// ロード結果をまとめた構造体。
///
/// Step 8 S8-5 の切り分け: 本構造体は中核 (本クレート) が生成し、
/// 受け取った殻が各フィールドを振り分ける。フィールドの帰属は次の
/// とおりで、構造体自体は現行どおり一体のまま受け渡す (内部分割は
/// Step 10 の描画バックエンド化の担当)。
/// - ゲームデータ (中核 `GameState` 行き): `interactables` /
///   `refr_bindings` / `markers` / `markers_by_cell` / `refrs_by_cell` /
///   `cell_ids` / `cells_by_grid` / `creatures` / `script_attachments` /
///   `disabled_builds` (実体化の保持データ、殻の
///   `MaterializationState` 行き) /
///   `door_spawn_point` / `physics_world` (`game.player` へ) /
///   `physics_input` (中核が消費する保留入力)
/// - シーン提示 (殻所有): `scene` (RenderScene 本体) / `cell_lighting` /
///   `image_space` / `primary_cell` / `placed_lights` / `clear_color`
pub struct LoadedSceneResult {
    pub scene: RenderScene,
    pub cell_lighting: Option<CellLighting>,
    /// 主セルの基礎イメージスペースの FormID (Phase 10c)。
    /// セル自身の XCIM、無ければ原典の既定レコード (内装
    /// DefaultImageSpaceInterior / 屋外 DefaultImageSpaceExterior) へ
    /// 解決済みの値 (`crate::image_space::resolve_base_image_space`)。
    /// セルが 1 件もロードされなかった場合のみ None。
    pub image_space: Option<fo3_esm::FormId>,
    /// 主セルレコード自体 (Phase 11b: 音楽タイプ XCMO / 音響空間 XCAS の
    /// 実行時入力として保持する。主セルの選定は image_space と同じ
    /// 「最初に処理したセル」)
    pub primary_cell: Option<fo3_esm::CellRecord>,
    pub placed_lights: Vec<PlacedPointLight>,
    pub clear_color: wgpu::Color,
    /// 構築された物理ワールド。`load_scene` に外部の物理ワールド
    /// (`physics_target`) を渡した場合はそちらへ直接構築されるため、
    /// 本フィールドは空のワールドになる。
    pub physics_world: RapierPhysicsWorld,
    pub door_spawn_point: Option<(glam::Vec3, f32)>,
    pub interactables: Vec<InteractableObject>,
    pub refr_bindings: HashMap<u32, RefrBinding>,
    /// 物理構築の保留入力 (Phase 12-H)。`prepare_cell_targets` が返し、
    /// `finish_cell_physics` が消費する。同期ロード経由では常に `None`。
    pub physics_input: Option<PhysicsBuildInput>,
    pub markers: HashMap<String, (glam::Vec3, glam::Vec3)>,
    /// セル内で解決されたクリーチャー出現定義 (ACRE / CREA)
    pub creatures: Vec<CellCreatureSpawn>,
    /// ロードされた全セルの FormID 一覧 (セルターゲット以外では空)。
    pub cell_ids: Vec<u32>,
    /// グリッド座標 → そのグリッドに帰属するセル FormID 一覧。
    /// グリッドを持たないセルは範囲内の全グリッドへ帰属させる
    /// (WorldStreamer の参照数管理と対になる)。
    pub cells_by_grid: Vec<((i32, i32), Vec<u32>)>,
    /// セル FormID → そのセルが登録したマーカーキー一覧。
    /// セルアンロード時にマーカーを一緒に除去するために使う。
    pub markers_by_cell: HashMap<u32, Vec<String>>,
    /// REFR レコード自体に付いたスクリプトの接続一覧:
    /// (セル FormID, REFR FormID, スクリプト FormID)。
    /// 有効な配置のみ (描画対象と同時に記録される)。無効配置を含む
    /// 全配置分の登録は `script_registrations` が担う。
    pub script_attachments: Vec<(u32, u32, u32)>,
    /// 全配置分のスクリプト登録データ (初期無効を含む)。
    /// ストリーミングのマージ側が初期ロードと同じ登録規則を
    /// 適用するために使う (S19-5)。
    pub script_registrations: Vec<ScriptRegistration>,
    /// 初期無効な配置の構築保持データ (有効な配置は含まない)。
    /// ローダーは初期無効の配置を描画・物理・インタラクトから
    /// 除外して構築データを破棄していたため、実行時に Enable
    /// されても体が現れなかった (S19-9)。原典では Enable された
    /// 配置はその場に存在しパッケージで位置へ着く (CG01
    /// ステージ 5 Result Script の実文コメントが前提)。実行時の
    /// 実体化 (`crate::materialize`) が消費する。
    pub disabled_builds: Vec<DisabledRefrBuild>,
    /// 全配置分のマップマーカー (XMRK) 静的情報 (初期無効を含む)。
    /// ShowMap (S-TP-1) の表示先と Pip-Boy ワールドマップの行は
    /// VM 側の登録表が正本で、ローダーは配置の存在そのものに紐づく
    /// 静的情報をここへ記録し、マージ側
    /// (`GameState::apply_map_marker_builds`) が VM へ登録する。
    pub map_markers: Vec<crate::map_markers::MapMarkerBuild>,
    /// セル FormID → そのセルに属する全 REFR の FormID 一覧。
    /// セルアンロード時に、そのセルの RefrBinding を (メッシュを持たない
    /// バインディングも含めて) 確実に除去するために使う。
    pub refrs_by_cell: HashMap<u32, Vec<u32>>,
    /// ロードした全配置の静的位置 (配置 FormID, 位置)。初期無効を含む
    /// 全配置分。パッケージの移動目標はマーカー等の配置参照が普通で
    /// (実測: CG01 Dad の全 Travel 目標は XMarkerHeading 配置)、
    /// シーンアクターの位置だけでは目標位置が引けず経路が算出でき
    /// なかった。マージ側が `AiManager::refr_positions` へ吸収し、
    /// AI の目標解決に使う。
    pub refr_positions: Vec<(u32, [f32; 3])>,
    /// ロードした全配置の詳細 (配置 FormID, 位置, 回転 Euler, ベース
    /// FormID)。初期無効を含む全配置分。家具着席 (S-NPC-4) は椅子
    /// REFR の位置だけでなく向き (着席時の体の向き) とベース
    /// レコード (FURN 判定) を必要とするため、位置だけの
    /// `refr_positions` と対で保持する。マージ側が
    /// `AiManager::refr_details` へ吸収する。
    pub refr_placements: Vec<(u32, [f32; 3], [f32; 3], u32)>,
}

/// セル内配置 1 件分のスクリプト登録データ (有効状態によらない全配置分)。
///
/// ローダー (`prepare_cell_targets`) は描画・物理・インタラクトの
/// 対象から初期無効の配置を除外するが、スクリプト登録は原典では
/// 配置レコードの存在そのものに紐づき、初期無効でも Enable された
/// 瞬間から GameMode が走る (実測: CG01DadREF)。そのため登録に
/// 必要な情報は除外より前に全配置分を記録し、マージ側
/// (`GameState::apply_script_registrations`) が初期ロード経路
/// (`setup_scripts_for_cell` の 0.1 節) と同じ規則で適用する。
#[derive(Clone, Debug)]
pub struct ScriptRegistration {
    /// 配置の所属セル FormID。
    pub cell_id: u32,
    /// 配置 (REFR / ACHR / ACRE) の FormID。
    pub refr_id: u32,
    /// ベースオブジェクトの FormID。
    pub base_id: u32,
    /// 配置自身のスクリプト (SCRI、存在する場合)。
    pub script: Option<u32>,
    /// ローダーの静的評価 (D-A4: レコードフラグ 0x800 と XESP
    /// 親チェーン) による初期有効状態。
    pub enabled: bool,
    /// EditorID (VM の EDID 解決表への登録用、無ければ空文字列)。
    pub edid: String,
    /// 施錠情報 (XLOC、存在する場合)。
    pub lock: Option<fo3_esm::LockData>,
    /// XESP (有効化親): (親の FormID、反転連動か)。実行時の
    /// 有効状態の導出 (ScriptVm::sync_xesp_states) 用。
    pub enable_parent: Option<(u32, bool)>,
    /// XLKR (リンク先参照)。GetLinkedRef の解決用 (F-23)。
    pub linked_ref: Option<u32>,
    /// 所有者 (`XOWN` / `XRNK`: (所有者 FormID, 必要ファクションランク))。
    pub owner: Option<(u32, i32)>,
}

impl ScriptRegistration {
    /// 配置レコードと静的評価済みの有効状態から登録データを組み立てる。
    /// ローダーの記録と検証側の再構成で同じ組み立てを使う。
    pub fn from_refr(cell_id: u32, refr: &fo3_esm::RefrRecord, enabled: bool) -> Self {
        Self {
            cell_id,
            refr_id: refr.form_id.0,
            base_id: refr.base_object.0,
            script: refr.script.map(|s| s.0),
            enabled,
            edid: refr.edid.clone(),
            lock: refr.lock.clone(),
            enable_parent: refr
                .enable_parent
                .map(|x| (x.parent.0, x.flags & 0x01 != 0)),
            linked_ref: refr.linked_ref.map(|x| x.0),
            owner: refr
                .owner
                .map(|o| (o.0, refr.faction_rank.unwrap_or(0))),
        }
    }
}

/// 初期無効な配置 1 件分の構築保持データ (S19-9)。
///
/// スクリプト登録 (`ScriptRegistration`) が登録用の ID 類だけを
/// 抜き出すのに対し、こちらは実行時 Enable の実体化に必要な
/// 構築データそのものを保持する: 配置レコード全体 (位置・回転・
/// スケール・ベース・XTEL・XLOC を含む) と、ベースオブジェクトの
/// モデルパス (モデルマップ解決済み。NPC / CREA のベースは
/// モデルマップに無いため空になり、実体化側は種別ごとの解決器
/// (`try_resolve_actor` 等) がモデルを導く)。
#[derive(Clone, Debug)]
pub struct DisabledRefrBuild {
    /// 配置の所属セル FormID。
    pub cell_id: u32,
    /// 配置レコード全体 (構築の正本)。
    pub refr: fo3_esm::RefrRecord,
    /// ベースオブジェクトのモデルパス (モデルマップ由来、
    /// 無ければ空文字列)。
    pub model_path: String,
}

impl DisabledRefrBuild {
    /// 配置レコードとモデルマップから保持データを組み立てる。
    pub fn from_refr(
        cell_id: u32,
        refr: &fo3_esm::RefrRecord,
        model_map: &HashMap<fo3_esm::FormId, fo3_esm::BaseObjectInfo>,
    ) -> Self {
        Self {
            cell_id,
            refr: refr.clone(),
            model_path: model_map
                .get(&refr.base_object)
                .map(|o| o.model.clone())
                .unwrap_or_default(),
        }
    }
}

/// セル内配置物の解決済みアイテム: (REFR FormID, ベース FormID, NIF, 変換,
/// レコード種別, モデルパス, XLOD 参加フラグ (Phase 10c))。
pub(crate) type CellItem = (
    u32,
    u32,
    Arc<NifFile>,
    fo3_gamebryo_core::NiTransform,
    fo3_esm::types::FourCC,
    String,
    bool,
);

/// 物理構築 (`build_cell_physics`) の入力一式。バックグラウンド準備
/// (ワーカースレッド) からメインスレッドのマージ処理へ受け渡すため、
/// 借用ではなく所有形で保持する (Phase 12-H)。
pub struct PhysicsBuildInput {
    /// セル FormID と (LAND レコード, グリッド X, グリッド Y)
    pub land_inputs: Vec<(u32, Option<(LandRecord, i32, i32)>)>,
    /// セル FormID 列 (`land_inputs` / `all_cell_items` と同順)
    pub cell_form_ids: Vec<u32>,
    /// セル毎の物理バインディング用アイテム列
    pub all_cell_items: Vec<Vec<CellItem>>,
    /// セル毎の物理専用アイテム列 (描画フィルタで除外された REFR 分)。
    /// `finish_cell_physics` が `build_physics_only_colliders` へ渡す。
    pub all_cell_physics_only: Vec<Vec<CellItem>>,
    /// セル毎のアニメーション静的物アイテム列 (NiTransformController を
    /// 持つ配置物)。描画は animated statics 経路が担うが、原典では
    /// これらもコリジョンとバインディングを持つため、`finish_cell_physics`
    /// が `build_animated_static_physics` へ渡す。
    pub all_cell_animated_items: Vec<Vec<CellItem>>,
    /// アニメーション静的物の FormID → シーン内メッシュ範囲
    /// (`RenderScene::add_animated_static` が追加した範囲)。
    pub animated_mesh_ranges: HashMap<u32, std::ops::Range<usize>>,
}

/// 指定ターゲットのシーン、光源、物理ワールドを一括ロード・構築する。
///
/// 参照元: Gamebryo 2.6 `NiStream`, `NiSourceTexture`, `knowledge/gamebryo_resource_management_and_caching.md`
pub fn load_scene(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    context: &RenderContext,
    data_dir: &str,
    target: &GameTarget,
    vfs: &mut VfsManager,
    master_context: &EsmMasterContext,
    nif_cache: &mut NifCache,
    texture_cache: &mut HashMap<String, GpuTexture>,
    physics_target: Option<&mut dyn PhysicsBackend>,
) -> LoadedSceneResult {
    match target {
        GameTarget::Mesh(nif_path) => load_mesh_target(device, queue, context, nif_path, vfs),
        GameTarget::Anim { nif_path, .. } => {
            load_anim_target(device, queue, context, nif_path, vfs)
        }
        GameTarget::Actor {
            outfit_or_naked,
            kf_path,
        } => load_actor_target(
            device,
            queue,
            context,
            outfit_or_naked,
            kf_path,
            vfs,
        ),
        GameTarget::Cell(..)
        | GameTarget::World(..)
        | GameTarget::WorldGrids(..)
        | GameTarget::NewGame { .. } => load_cell_targets(
            device,
            queue,
            context,
            data_dir,
            target,
            vfs,
            master_context,
            nif_cache,
            texture_cache,
            physics_target,
        ),
    }
}

/// 単体アニメーション対象 NIF のロード。
/// スキンパーツ単体の場合は外部 `skeleton.nif` と結合してスキニング初期化する。
fn load_anim_target(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    context: &RenderContext,
    nif_path: &str,
    vfs: &mut VfsManager,
) -> LoadedSceneResult {
    println!("VFS からアニメーション対象 NIF を取得中: {}", nif_path);
    let nif_bytes = vfs.read(nif_path).expect("Failed to read NIF from VFS");
    let mut cursor = Cursor::new(nif_bytes);
    let nif_file = NifFile::read(&mut cursor).expect("Failed to parse NIF");

    let skel_nif = if crate::anim::needs_external_skeleton(&nif_file) {
        crate::anim::find_external_skeleton_path(nif_path, vfs).and_then(|skel_path| {
            println!("外部スケルトンと結合構築中: {}", skel_path);
            let bytes = vfs.read(&skel_path).ok()?;
            NifFile::read(&mut Cursor::new(bytes)).ok()
        })
    } else {
        None
    };

    let (scene, physics_nif) = if let Some(ref skel) = skel_nif {
        (
            RenderScene::from_actor_parts(device, queue, context, skel, &[&nif_file], vfs),
            skel,
        )
    } else {
        (
            RenderScene::from_nif(device, queue, context, &nif_file, vfs),
            &nif_file,
        )
    };

    let mut physics_world = RapierPhysicsWorld::new();
    let col_data = extract_collision_data(physics_nif);
    if !col_data.bodies.is_empty() {
        physics_world.add_nif_collision(&col_data, glam::Vec3::ZERO, glam::Quat::IDENTITY);
    }

    LoadedSceneResult {
        scene,
        cell_lighting: None,
        image_space: None,
        primary_cell: None,
        placed_lights: Vec::new(),
        clear_color: wgpu::Color {
            r: 0.1,
            g: 0.12,
            b: 0.15,
            a: 1.0,
        },
        physics_world,
        door_spawn_point: None,
        interactables: Vec::new(),
        refr_bindings: HashMap::new(),
        physics_input: None,
        markers: HashMap::new(),
        creatures: Vec::new(),
        cell_ids: Vec::new(),
        cells_by_grid: Vec::new(),
        markers_by_cell: HashMap::new(),
        script_attachments: Vec::new(),
        script_registrations: Vec::new(),
        disabled_builds: Vec::new(),
        map_markers: Vec::new(),
        refrs_by_cell: HashMap::new(),
        refr_positions: Vec::new(),
        refr_placements: Vec::new(),
    }
}

/// 単体 NIF メッシュ・アニメーションターゲットのロード。
fn load_mesh_target(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    context: &RenderContext,
    nif_path: &str,
    vfs: &mut VfsManager,
) -> LoadedSceneResult {
    println!("VFS から NIF ファイルを取得中: {}", nif_path);
    let nif_bytes = vfs.read(nif_path).expect("Failed to read NIF from VFS");
    let mut cursor = Cursor::new(nif_bytes);
    let nif_file = NifFile::read(&mut cursor).expect("Failed to parse NIF");
    println!(
        "NIF パース成功 (ブロック数: {})。GPU シーンを構築中...",
        nif_file.blocks.len()
    );
    let scene = RenderScene::from_nif(device, queue, context, &nif_file, vfs);

    let mut physics_world = RapierPhysicsWorld::new();
    let col_data = extract_collision_data(&nif_file);
    if !col_data.bodies.is_empty() {
        physics_world.add_nif_collision(&col_data, glam::Vec3::ZERO, glam::Quat::IDENTITY);
        println!(
            "物理ワールド登録: 単体メッシュ コリジョン剛体数 {}",
            col_data.bodies.len()
        );
    }

    LoadedSceneResult {
        scene,
        cell_lighting: None,
        image_space: None,
        primary_cell: None,
        placed_lights: Vec::new(),
        clear_color: wgpu::Color {
            r: 0.1,
            g: 0.12,
            b: 0.15,
            a: 1.0,
        },
        physics_world,
        door_spawn_point: None,
        interactables: Vec::new(),
        refr_bindings: HashMap::new(),
        physics_input: None,
        markers: HashMap::new(),
        creatures: Vec::new(),
        cell_ids: Vec::new(),
        cells_by_grid: Vec::new(),
        markers_by_cell: HashMap::new(),
        script_attachments: Vec::new(),
        script_registrations: Vec::new(),
        disabled_builds: Vec::new(),
        map_markers: Vec::new(),
        refrs_by_cell: HashMap::new(),
        refr_positions: Vec::new(),
        refr_placements: Vec::new(),
    }
}

/// 人型アクター全身パーツ合成ターゲットのロード。
fn load_actor_target(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    context: &RenderContext,
    outfit_or_naked: &str,
    kf_path: &str,
    vfs: &mut VfsManager,
) -> LoadedSceneResult {
    println!(
        "人型アクター全身パーツ合成モード (outfit: {}, anim: {})",
        outfit_or_naked, kf_path
    );
    let body_path = if outfit_or_naked.eq_ignore_ascii_case("naked") {
        "meshes\\characters\\_male\\upperbody.nif".to_string()
    } else {
        outfit_or_naked.to_string()
    };

    let is_female = outfit_or_naked.to_ascii_lowercase().contains("female")
        || outfit_or_naked.to_ascii_lowercase().contains("outfitf");
    let part_paths = get_actor_part_paths(
        is_female,
        fo3_esm::FormId(0),
        None,
        &body_path,
        None,
        None,
        None,
        None,
        None,
        false,
    );

    let mut parts = Vec::new();
    for path in &part_paths {
        println!("VFS からアクターパーツ NIF を取得中: {}", path);
        match vfs.read(path) {
            Ok(bytes) => {
                let mut cursor = Cursor::new(bytes);
                match NifFile::read(&mut cursor) {
                    Ok(nif) => {
                        println!(
                            "  パーツロード成功: {} (ブロック数: {})",
                            path,
                            nif.blocks.len()
                        );
                        parts.push(nif);
                    }
                    Err(e) => eprintln!("  パーツパースエラー {}: {}", path, e),
                }
            }
            Err(e) => eprintln!("  パーツ読み込みエラー {}: {}", path, e),
        }
    }

    let skel_path = "meshes\\characters\\_male\\skeleton.nif";
    println!("スケルトン NIF をロード中: {}", skel_path);
    let skel_bytes = vfs
        .read(skel_path)
        .expect("スケルトン NIF の読み込みに失敗しました");
    let mut skel_cursor = Cursor::new(skel_bytes);
    let skel_nif =
        NifFile::read(&mut skel_cursor).expect("スケルトン NIF のパースに失敗しました");

    let part_refs: Vec<&NifFile> = parts.iter().collect();
    let scene = RenderScene::from_actor_parts(
        device, queue, context, &skel_nif, &part_refs, vfs,
    );

    let mut physics_world = RapierPhysicsWorld::new();
    let col_data = extract_collision_data(&skel_nif);
    if !col_data.bodies.is_empty() {
        physics_world.add_nif_collision(&col_data, glam::Vec3::ZERO, glam::Quat::IDENTITY);
    }

    LoadedSceneResult {
        scene,
        cell_lighting: None,
        image_space: None,
        primary_cell: None,
        placed_lights: Vec::new(),
        clear_color: wgpu::Color {
            r: 0.1,
            g: 0.12,
            b: 0.15,
            a: 1.0,
        },
        physics_world,
        door_spawn_point: None,
        interactables: Vec::new(),
        refr_bindings: HashMap::new(),
        physics_input: None,
        markers: HashMap::new(),
        creatures: Vec::new(),
        cell_ids: Vec::new(),
        cells_by_grid: Vec::new(),
        markers_by_cell: HashMap::new(),
        script_attachments: Vec::new(),
        script_registrations: Vec::new(),
        disabled_builds: Vec::new(),
        map_markers: Vec::new(),
        refrs_by_cell: HashMap::new(),
        refr_positions: Vec::new(),
        refr_placements: Vec::new(),
    }
}
