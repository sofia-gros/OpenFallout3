//! セル群（Interior / Exterior / Grids）の探索・静的メッシュ配置・光源収集モジュール。
//!
//! 参照元: Gamebryo 2.6 セルグラフ構築, `references/openmw/components/esm4/loadcell.hpp`

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

/// ロードフェーズ計測の有効化フラグ (環境変数 `FO3_LOAD_PERF` があれば有効)。
/// ストリーミングのフレームブロック内訳を測るための常設計測 (無効時はほぼ無コスト)。
fn load_perf_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("FO3_LOAD_PERF").is_some())
}

/// 配置マーカー (EDID 付き REFR) をスクリプト MoveTo の解決用
/// レジストリへ登録する。
///
/// 登録キーは2形式: EDID の小文字化 (テキスト経路の MoveTo が名前で
/// 渡す) と FormID の16進小文字 (SCDA 経路の MoveTo が移動先 Ref の
/// FormID を `"{:08X}"` 化して渡す。fo3_script の scda.rs idx 158)。
/// 原典の MoveTo は対象 Ref をそのまま解決するため、到達形式に
/// 依存しないよう両方を登録する (f3_decomp FUN_00528730)。
/// セルアンロード時の除去が対称になるよう、両キーを
/// `markers_by_cell` にも積む。
/// 理論上は「8桁16進文字列と一致する EDID」が他 REFR の FormID
/// キーと衝突しうるが、実データのマーカー EDID にそのような名前は
/// 存在しない。
pub fn register_marker(
    markers: &mut HashMap<String, (glam::Vec3, glam::Vec3)>,
    markers_by_cell: &mut HashMap<u32, Vec<String>>,
    cell_id: u32,
    form_id: u32,
    edid: &str,
    pos: glam::Vec3,
    rot: glam::Vec3,
) {
    let keys = [edid.to_ascii_lowercase(), format!("{:08x}", form_id)];
    for key in keys {
        markers_by_cell.entry(cell_id).or_default().push(key.clone());
        markers.insert(key, (pos, rot));
    }
}

use fo3_esm::{CellLighting, EsmMasterContext, LandRecord};
use fo3_gamebryo_core::NiTransform;
use fo3_nif::NifFile;
use fo3_physics::RapierPhysicsWorld;
use fo3_render::{GpuTexture, NifCache, PlacedPointLight, RenderContext, RenderScene};
use fo3_vfs::VfsManager;

use crate::interact::{InteractableKind, InteractableObject};
use crate::physics_backend::PhysicsBackend;
use crate::types::{is_editor_marker_or_effect, GameTarget};
use super::actor::{
    build_scene_actors, try_resolve_actor, try_resolve_creature, CellCreatureSpawn, CellNpcSpawn,
};

use super::CellItem;
use super::finder::find_cells_for_target;
use super::interactable::try_resolve_interactable;
use super::physics::{
    build_animated_static_physics, build_cell_physics, build_physics_only_colliders,
};
use super::{DisabledRefrBuild, LoadedSceneResult, ScriptRegistration};

/// セル群ロードの「準備」フェーズ (Phase 12-H バックグラウンドストリーミング用)。
///
/// 物理構築 (`build_cell_physics`) を除く全処理 — セル探索・REFR 解決・
/// NIF パース・シーン構築 (テクスチャ取得と GPU アップロードを含む)・
/// アニメーション静的物・アクター構築 — を行い、物理構築に必要な入力を
/// `LoadedSceneResult::physics_input` に所有形で保持して返す。物理ワールドは
/// メインスレッド所有の可変状態のため、構築はマージ時の
/// `finish_cell_physics` に分離する。本関数はワーカースレッドから呼べる
/// (キャッシュ類は呼び出し側スレッド所有のものを渡すこと)。
pub fn prepare_cell_targets(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    context: &RenderContext,
    data_dir: &str,
    target: &GameTarget,
    vfs: &mut VfsManager,
    master_context: &EsmMasterContext,
    nif_cache: &mut NifCache,
    texture_cache: &mut HashMap<String, GpuTexture>,
) -> LoadedSceneResult {
    let perf = load_perf_enabled();
    let t_start = Instant::now();
    let (mut esm_reader, cells, cells_by_grid) = find_cells_for_target(data_dir, target);
    let t_find = t_start.elapsed();

    let model_map = &master_context.model_map;
    let light_map = &master_context.light_map;

    let mut all_cell_items: Vec<
        Vec<(
            u32,
            u32,
            Arc<NifFile>,
            NiTransform,
            fo3_esm::types::FourCC,
            String,
            bool,
        )>,
    > = Vec::new();
    // 描画フィルタで除外された REFR の物理専用アイテム (セル別)。
    // 原典は NIF の bhk データから名前の例外なくコリジョンを構築するため、
    // 描画から外れた REFR でも物理だけは構築する (2026-12-04 全数調査:
    // フィルタ起因の欠落 797 件が根拠)。
    let mut all_cell_physics_only: Vec<
        Vec<(
            u32,
            u32,
            Arc<NifFile>,
            NiTransform,
            fo3_esm::types::FourCC,
            String,
            bool,
        )>,
    > = Vec::new();
    let mut placed_lights: Vec<PlacedPointLight> = Vec::new();
    let mut interactables: Vec<InteractableObject> = Vec::new();
    let mut cell_npcs: Vec<CellNpcSpawn> = Vec::new();
    let mut cell_creatures: Vec<CellCreatureSpawn> = Vec::new();
    let mut markers: HashMap<String, (glam::Vec3, glam::Vec3)> = HashMap::new();
    let mut markers_by_cell: HashMap<u32, Vec<String>> = HashMap::new();
    let mut script_attachments: Vec<(u32, u32, u32)> = Vec::new();
    let mut script_registrations: Vec<ScriptRegistration> = Vec::new();
    let mut disabled_builds: Vec<DisabledRefrBuild> = Vec::new();
    let mut map_marker_builds: Vec<crate::map_markers::MapMarkerBuild> = Vec::new();
    let mut refrs_by_cell: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut refr_positions: Vec<(u32, [f32; 3])> = Vec::new();
    let mut refr_placements: Vec<(u32, [f32; 3], [f32; 3], u32)> = Vec::new();
    let mut primary_lighting: Option<CellLighting> = None;
    let mut primary_image_space: Option<fo3_esm::FormId> = None;
    let mut primary_cell: Option<fo3_esm::CellRecord> = None;
    let mut door_spawn_point: Option<(glam::Vec3, f32)> = None;

    // 無効化状態の静的評価 (D-A4): レコードフラグ 0x800 (初期無効) と
    // XESP (有効化親) を、全ロード対象セル横断で解決する。XESP を持つ
    // 配置の有効状態は親に従い (XESP フラグ 0x01 で反転)、親がロード
    // 範囲に無い場合は有効として扱う (XESP を持たない配置の既定の
    // 有効状態と同じ)。無効な配置は原典では描画・衝突・作動の対象に
    // ならないため、後段の全処理から除外する。
    fn refr_enabled(
        form_id: u32,
        index: &HashMap<u32, &fo3_esm::RefrRecord>,
        cache: &mut HashMap<u32, bool>,
        depth: u32,
    ) -> bool {
        if let Some(&enabled) = cache.get(&form_id) {
            return enabled;
        }
        let Some(refr) = index.get(&form_id) else {
            return true;
        };
        let enabled = if let Some(xesp) = refr.enable_parent {
            if depth >= 16 {
                true
            } else {
                let parent_enabled = refr_enabled(xesp.parent.0, index, cache, depth + 1);
                if xesp.flags & 0x01 != 0 {
                    !parent_enabled
                } else {
                    parent_enabled
                }
            }
        } else {
            !refr.initially_disabled()
        };
        cache.insert(form_id, enabled);
        enabled
    }
    let refr_index: HashMap<u32, &fo3_esm::RefrRecord> = cells
        .iter()
        .flat_map(|(_, refrs, _)| refrs.iter().map(|r| (r.form_id.0, r)))
        .collect();
    let mut enable_cache: HashMap<u32, bool> = HashMap::new();

    for (cell, refrs, _) in &cells {
        if primary_lighting.is_none() && cell.lighting.is_some() {
            primary_lighting = cell.lighting.clone();
        }
        if primary_image_space.is_none() {
            primary_image_space = cell.image_space;
        }
        if primary_cell.is_none() {
            primary_cell = Some(cell.clone());
        }

        // セル所有 REFR の台帳 (アンロード時のバインディング除去用)
        refrs_by_cell.insert(
            cell.form_id.0,
            refrs.iter().map(|r| r.form_id.0).collect(),
        );

        // スクリプト登録データは、後段の有効フィルタ (無効配置の除外)
        // より前に全配置分を記録する。原典ではスクリプトは配置
        // レコードに存在し、初期無効でも Enable された瞬間から
        // GameMode が走るため、登録は描画・物理の除外と独立である
        // (S19-5: ストリーミング経路も初期ロードと同じ登録規則)。
        for refr in refrs {
            let enabled = refr_enabled(refr.form_id.0, &refr_index, &mut enable_cache, 0);
            // 配置の静的位置も同じ点で全配置分を記録する。パッケージの
            // 移動目標 (マーカー等) の位置解決に使う (AiManager の
            // refr_positions へマージ側が吸収する)。
            refr_positions.push((refr.form_id.0, refr.position));
            // 配置の詳細 (位置・回転・ベース) も同じ点で全配置分を
            // 記録する。家具着席 (S-NPC-4) が椅子 REFR の向きと
            // ベース (FURN 判定) を必要とするためであり、位置だけの
            // refr_positions では足りない。マージ側が
            // `AiManager::refr_details` へ吸収する。
            refr_placements.push((
                refr.form_id.0,
                refr.position,
                refr.rotation,
                refr.base_object.0,
            ));
            script_registrations.push(ScriptRegistration::from_refr(
                cell.form_id.0,
                refr,
                enabled,
            ));
            // マップマーカー (XMRK) の静的情報も同じ点で全配置分を
            // 記録する (S-TP-1)。ShowMap の表示先は配置の存在に
            // 紐づくため、有効フィルタより前に記録する。
            if refr.is_map_marker {
                map_marker_builds.push(crate::map_markers::MapMarkerBuild::from_refr(
                    cell, refr,
                ));
            }
            // 初期無効な配置は後段の構築から除外され、構築データが
            // 失われる。実行時 Enable の実体化 (S19-9) が使えるよう、
            // 除外より前に構築データを保持する (登録台帳と同じ点)。
            if !enabled {
                disabled_builds.push(DisabledRefrBuild::from_refr(
                    cell.form_id.0,
                    refr,
                    model_map,
                ));
            }
        }

        // 出入口ドア (XTEL) またはプレイヤー出現ポイントの検索
        if door_spawn_point.is_none() {
            let mut fallback_door = None;
            for refr in refrs {
                if !refr_enabled(refr.form_id.0, &refr_index, &mut enable_cache, 0) {
                    continue;
                }
                if refr.teleport.is_some() {
                    let is_exit = refr.edid.to_ascii_lowercase().contains("cave")
                        || refr.edid.to_ascii_lowercase().contains("exit");
                    let door_pos = glam::Vec3::new(
                        refr.position[0],
                        refr.position[1],
                        refr.position[2],
                    );
                    let yaw = refr.rotation[2];
                    if is_exit {
                        if fallback_door.is_none() {
                            fallback_door = Some((door_pos, yaw));
                        }
                    } else {
                        door_spawn_point = Some((door_pos, yaw));
                        break;
                    }
                }
            }
            if door_spawn_point.is_none() {
                door_spawn_point = fallback_door;
            }
        }

        let mut cell_items: Vec<(
            u32,
            u32,
            Arc<NifFile>,
            NiTransform,
            fo3_esm::types::FourCC,
            String,
            bool,
        )> = Vec::new();
        let mut cell_physics_only: Vec<(
            u32,
            u32,
            Arc<NifFile>,
            NiTransform,
            fo3_esm::types::FourCC,
            String,
            bool,
        )> = Vec::new();

        for refr in refrs {
            // 無効化された配置は描画・物理・インタラクトの対象にしない
            if !refr_enabled(refr.form_id.0, &refr_index, &mut enable_cache, 0) {
                continue;
            }

            let pos = glam::Vec3::new(refr.position[0], refr.position[1], refr.position[2]);
            let rot = glam::Vec3::new(refr.rotation[0], refr.rotation[1], refr.rotation[2]);
            let world_transform = NiTransform::from_euler_xyz(pos, rot, refr.scale);

            // マーカー (EDID 付き参照) の座標・回転をデータ駆動マップへ登録
            if !refr.edid.is_empty() {
                register_marker(
                    &mut markers,
                    &mut markers_by_cell,
                    cell.form_id.0,
                    refr.form_id.0,
                    &refr.edid,
                    pos,
                    rot,
                );
            }

            // REFR 自体に付いたスクリプト (SCRI) の接続を記録
            if let Some(script) = refr.script {
                script_attachments.push((cell.form_id.0, refr.form_id.0, script.0));
            }

            // アクター (ACHR / NPC_) の解決
            if let Some(npc) = try_resolve_actor(refr, master_context, world_transform, cell.form_id.0) {
                interactables.push(InteractableObject {
                    cell_id: Some(cell.form_id.0),
                    form_id: npc.form_id,
                    base_id: npc.base_form_id,
                    edid: refr.edid.clone(),
                    name: npc.name.clone(),
                    position: npc.transform.translation,
                    height: 125.0,
                    radius: 45.0,
                    kind: InteractableKind::Actor {
                        form_id: npc.form_id,
                        base_form_id: npc.base_form_id,
                        is_dead: false,
                    },
                });
                cell_npcs.push(npc);
                continue;
            }

            // クリーチャー (ACRE / CREA) の解決
            // 原典では CREA.MODL がスケルトン (メッシュ無し)、CREA.NIFZ (extra_models) が
            // 同ディレクトリのスキンメッシュ群 (例: CG02Andy = MisterGutsy\Skeleton.nif +
            // brainhandy.nif / gutsybuzzsaw.nif 等)。静的 cell_items ではなく後段で
            // scene.add_actor によりスケルトン+NIFZ パーツ+mtidle.kf として構築する。
            if refr.record_type == fo3_esm::types::FourCC(*b"ACRE")
                || master_context.creature_map.contains_key(&refr.base_object)
            {
                if let Some(creature) =
                    try_resolve_creature(refr, master_context, world_transform)
                {
                    let (height, radius) = master_context
                        .creature_map
                        .get(&fo3_esm::FormId(creature.base_form_id))
                        .map(|c| {
                            let h = ((c.bounds.max[2] - c.bounds.min[2]) as f32).clamp(24.0, 140.0);
                            let rx = (c.bounds.max[0] - c.bounds.min[0]).abs() as f32 * 0.5;
                            let ry = (c.bounds.max[1] - c.bounds.min[1]).abs() as f32 * 0.5;
                            (h, rx.max(ry).clamp(20.0, 60.0))
                        })
                        .unwrap_or((100.0, 45.0));
                    interactables.push(InteractableObject {
                        cell_id: Some(cell.form_id.0),
                        form_id: creature.form_id,
                        base_id: creature.base_form_id,
                        edid: refr.edid.clone(),
                        name: creature.name.clone(),
                        position: creature.transform.translation,
                        height,
                        radius,
                        kind: InteractableKind::Actor {
                            form_id: creature.form_id,
                            base_form_id: creature.base_form_id,
                            is_dead: false,
                        },
                    });
                    cell_creatures.push(creature);
                    continue;
                }
            }

            // 配置点光源の収集 (LIGHT レコード)
            if let Some(light_rec) = light_map.get(&refr.base_object) {
                let pos =
                    glam::Vec3::new(refr.position[0], refr.position[1], refr.position[2]);
                let r = light_rec.colour[0] as f32 / 255.0;
                let g = light_rec.colour[1] as f32 / 255.0;
                let b = light_rec.colour[2] as f32 / 255.0;
                let radius = if light_rec.radius > 0 {
                    light_rec.radius as f32
                } else {
                    500.0
                };
                let falloff = if light_rec.falloff > 0.01 {
                    light_rec.falloff
                } else {
                    1.0
                };
                placed_lights.push(PlacedPointLight {
                    position: pos,
                    radius,
                    color: [r, g, b],
                    falloff,
                    cell_id: Some(cell.form_id.0),
                    flags: light_rec.flags,
                });
            }

            // 3D モデルパスの決定 (通常オブジェクト)
            let mesh_file_path = if let Some(obj_info) = model_map.get(&refr.base_object) {
                if obj_info.model.is_empty() || is_editor_marker_or_effect(&obj_info.edid, &obj_info.model) {
                    None
                } else {
                    Some(obj_info.model.clone())
                }
            } else {
                None
            };

            if let Some(model_path) = mesh_file_path {
                let nif = match nif_cache.get_or_load(&model_path, vfs) {
                    Ok(n) => n,
                    Err(e) => {
                        eprintln!(
                            "警告: メッシュ \"{}\" のロード失敗（スキップ）: {}",
                            model_path, e
                        );
                        continue;
                    }
                };

                let record_type = model_map
                    .get(&refr.base_object)
                    .map(|o| o.record_type)
                    .unwrap_or(fo3_esm::types::FourCC(*b"    "));
                let model_path = model_map
                    .get(&refr.base_object)
                    .map(|o| o.model.clone())
                    .unwrap_or_default();
                cell_items.push((
                    refr.form_id.0,
                    refr.base_object.0,
                    nif,
                    world_transform,
                    record_type,
                    model_path,
                    refr.lod_data.is_some(),
                ));

                // インタラクト可能オブジェクト (アクティベーターやドアなど)
                if let Some(obj_info) = model_map.get(&refr.base_object) {
                    if let Some(interactable) =
                        try_resolve_interactable(refr, obj_info, pos, cell.form_id.0)
                    {
                        interactables.push(interactable);
                    }
                }
            } else if let Some(obj_info) = model_map.get(&refr.base_object) {
                // 描画フィルタで除外された REFR: 描画はしないが、物理は原典通り
                // NIF の bhk データから構築する (物理専用アイテムとして収集)。
                if !obj_info.model.is_empty() {
                    if let Ok(nif) = nif_cache.get_or_load(&obj_info.model, vfs) {
                        cell_physics_only.push((
                            refr.form_id.0,
                            refr.base_object.0,
                            nif,
                            world_transform,
                            obj_info.record_type,
                            obj_info.model.clone(),
                            refr.lod_data.is_some(),
                        ));
                    }
                }
            }
        }
        all_cell_items.push(cell_items);
        all_cell_physics_only.push(cell_physics_only);
    }
    let t_resolve = t_start.elapsed();

    let mut animated_statics: Vec<(
        u32,
        u32,
        u32,
        Arc<NifFile>,
        NiTransform,
        Option<Arc<fo3_render::animation::AnimationClip>>,
        String,
    )> = Vec::new();

    // cell_inputs の第 3 要素は物理バインディング用アイテム列。
    // `RenderScene::from_cells` が refr_mesh_ranges を作る対象 (非アニメーション
    // 配置物) と完全一致させる必要があるため、ここで同じ振り分けを行う。
    // 以前は全アイテムを渡していたため、アニメーション静的オブジェクトが
    // 含まれるセルでは後続全バインディングのメッシュ範囲がずれていた。
    // アニメーション静的物は第 6 要素に分けて保持し、物理構築では
    // animated statics が追加したメッシュ範囲と対にしてバインディングを
    // 作る (原典では TransformController を持つ配置物もコリジョンを持ち
    // アクティベート対象になるため、描画だけの振り分けにしない)。
    let cell_inputs: Vec<(
        u32,
        Vec<(&NifFile, NiTransform)>,
        Vec<CellItem>,
        Option<(&LandRecord, i32, i32)>,
        Vec<bool>,
        Vec<CellItem>,
    )> = cells
        .iter()
        .zip(all_cell_items.iter())
        .map(|((cell, _, land), items)| {
            let mut placed_refs = Vec::new();
            let mut placed_lods: Vec<bool> = Vec::new();
            let mut physics_items: Vec<CellItem> = Vec::new();
            let mut animated_items: Vec<CellItem> = Vec::new();
            for (form_id, base_id, n, t, record_type, model_path, has_lod) in items {
                // アニメーション可能な配置物の判定:
                // - ルーズな NiTransformController を持つ物 (従来経路。初期
                //   クリップとしてコントローラ群から合成したものを渡す)
                // - NiControllerSequence を内蔵する物 (例: 遺伝子プロジェクター
                //   VProjectorShow01)。こちらは初期クリップなしで登録し、
                //   PlayGroup が名前でシーケンスを起動するまでバインド
                //   ポーズのままにする (原典でもスクリプト駆動で起動される)。
                // 参照元: Gamebryo 2.6 `NiControllerManager`
                let transform_clip =
                    fo3_render::animation::AnimationClip::from_transform_controllers(n.as_ref());
                let has_embedded_sequence = n
                    .blocks
                    .iter()
                    .any(|b| matches!(b, fo3_nif::NifBlock::NiControllerSequence(_)));
                if transform_clip.is_some() || has_embedded_sequence {
                    animated_statics.push((
                        *form_id,
                        *base_id,
                        cell.form_id.0,
                        n.clone(),
                        *t,
                        if has_embedded_sequence {
                            None
                        } else {
                            transform_clip.map(Arc::new)
                        },
                        model_path.clone(),
                    ));
                    animated_items.push((
                        *form_id,
                        *base_id,
                        n.clone(),
                        *t,
                        *record_type,
                        model_path.clone(),
                        *has_lod,
                    ));
                } else {
                    placed_refs.push((n.as_ref(), *t));
                    placed_lods.push(*has_lod);
                    physics_items.push((
                        *form_id,
                        *base_id,
                        n.clone(),
                        *t,
                        *record_type,
                        model_path.clone(),
                        *has_lod,
                    ));
                }
            }
            let land_info = land
                .as_ref()
                .and_then(|l| cell.grid.map(|g| (l, g.0, g.1)));
            (
                cell.form_id.0,
                placed_refs,
                physics_items,
                land_info,
                placed_lods,
                animated_items,
            )
        })
        .collect();

    let cell_refs: Vec<(
        u32,
        &[(&NifFile, NiTransform)],
        Option<(&LandRecord, i32, i32)>,
    )> = cell_inputs
        .iter()
        .map(|(cell_id, refs, _, land_info, _, _)| (*cell_id, refs.as_slice(), *land_info))
        .collect();
    // 配置順の XLOD 参加フラグ (refr_mesh_ranges と同順)
    let placed_lods: Vec<bool> = cell_inputs
        .iter()
        .flat_map(|(_, _, _, _, lods, _)| lods.iter().copied())
        .collect();

    let landscape_texture_map = esm_reader.read_landscape_texture_map().ok();
    if let Some(ref tex_map) = landscape_texture_map {
        println!("地形テクスチャセット解決: {} 件", tex_map.len());
    }

    println!("[DEBUG:LOADER] RenderScene::from_cells 開始 (cell_refs count: {})", cell_refs.len());
    let mut scene = RenderScene::from_cells(
        device,
        queue,
        context,
        &cell_refs,
        landscape_texture_map.as_ref(),
        vfs,
        texture_cache,
    );
    println!("[DEBUG:LOADER] RenderScene::from_cells 完了 (meshes count: {})", scene.meshes.len());
    let t_from_cells = t_start.elapsed();

    // Phase 10c: XLOD を持つ REFR (原典が遠方 LOD 参加と印した静的物) に
    // 距離フェードを設定する。フェード帯はメッシュのバウンド半径から
    // 導く (大物ほど遠くでフェードする原典 LOD の近似。XLOD ベクトル
    // 自体の意味は未確定 = 名前付きシームとして保持のみ)。
    for (range, has_lod) in scene.refr_mesh_ranges.iter().zip(placed_lods.iter()) {
        if !has_lod {
            continue;
        }
        for mesh in &mut scene.meshes[range.clone()] {
            let r = mesh.world_bound.radius.max(16.0);
            mesh.lod_fade = Some(((r * 60.0).max(1500.0), (r * 90.0).max(3000.0)));
        }
    }

    println!("[DEBUG:LOADER] animated_statics 適用 (count: {})", animated_statics.len());
    // animated statics がシーンへ追加したメッシュ範囲を FormID ごとに
    // 記録する。物理構築 (`build_animated_static_physics`) がこの範囲を
    // 使って RefrBinding を作る。
    let mut animated_mesh_ranges: HashMap<u32, std::ops::Range<usize>> = HashMap::new();
    for (form_id, base_id, cell_id, nif, transform, clip, model_path) in animated_statics {
        let mesh_start = scene.meshes.len();
        scene.add_animated_static(
            device,
            queue,
            context,
            vfs,
            form_id,
            base_id,
            &model_path,
            &transform,
            nif,
            clip,
            texture_cache,
            Some(cell_id),
        );
        animated_mesh_ranges.insert(form_id, mesh_start..scene.meshes.len());
    }

    if !cell_npcs.is_empty() {
        println!("[DEBUG:LOADER] build_scene_actors 開始 (cell_npcs count: {})", cell_npcs.len());
        build_scene_actors(
            device,
            queue,
            context,
            &mut scene,
            &cell_npcs,
            vfs,
            master_context,
            nif_cache,
        );
        println!("[DEBUG:LOADER] build_scene_actors 完了");
    }

    // 初期有効なクリーチャー (例: 誕生日会の Andy / Mr. Handy) を
    // CREA.MODL (スケルトン) + CREA.NIFZ (extra_models パーツ群) + mtidle.kf で構築する。
    if !cell_creatures.is_empty() {
        let primary_cell_id = primary_cell.as_ref().map(|c| c.form_id.0);
        for creature in &cell_creatures {
            let Some(ref model_rel) = creature.model_path else {
                continue;
            };
            let norm_skel = model_rel.replace('/', "\\");
            let skel_path = if norm_skel.to_ascii_lowercase().starts_with("meshes\\") {
                norm_skel
            } else {
                format!("meshes\\{}", norm_skel)
            };
            let Ok(skel_nif) = nif_cache.get_or_load(&skel_path, vfs) else {
                continue;
            };
            let base_dir = skel_path
                .rsplit_once('\\')
                .map(|(d, _)| d)
                .unwrap_or("meshes");
            let mut extra_models: Vec<String> = Vec::new();
            let mut cur_id = Some(fo3_esm::FormId(creature.base_form_id));
            for _ in 0..8 {
                let Some(cid) = cur_id else { break };
                let Some(crea) = master_context.creature_map.get(&cid) else {
                    break;
                };
                if !crea.extra_models.is_empty() {
                    extra_models = crea.extra_models.clone();
                    break;
                }
                cur_id = crea.template;
            }
            let mut parts = Vec::new();
            for em in &extra_models {
                let em_norm = em.replace('/', "\\");
                let p = if em_norm.contains('\\') {
                    if em_norm.to_ascii_lowercase().starts_with("meshes\\") {
                        em_norm
                    } else {
                        format!("meshes\\{}", em_norm)
                    }
                } else {
                    format!("{}\\{}", base_dir, em_norm)
                };
                if let Ok(pnif) = nif_cache.get_or_load(&p, vfs) {
                    parts.push(pnif);
                }
            }
            if parts.is_empty() {
                parts.push(skel_nif.clone());
            }
            let idle_kf_path = format!("{}\\mtidle.kf", base_dir);
            let (kf_nif, anim_clip) = match vfs.read(&idle_kf_path) {
                Ok(bytes) => {
                    let mut cur = std::io::Cursor::new(bytes);
                    match fo3_nif::NifFile::read(&mut cur) {
                        Ok(kf) => {
                            let clip =
                                fo3_render::animation::AnimationClip::from_kf(&kf).map(Arc::new);
                            (Some(Arc::new(kf)), clip)
                        }
                        Err(_) => (None, None),
                    }
                }
                Err(_) => (None, None),
            };
            let part_tris = vec![None; parts.len()];
            let part_count = parts.len();
            let cell_id = interactables
                .iter()
                .find(|o| o.form_id == creature.form_id)
                .and_then(|o| o.cell_id)
                .or(primary_cell_id);
            scene.add_actor(
                device,
                queue,
                context,
                vfs,
                creature.form_id,
                creature.base_form_id,
                &creature.name,
                &creature.transform,
                skel_nif,
                parts,
                kf_nif,
                anim_clip,
                texture_cache,
                None,
                false,
                None,
                None,
                None,
                None,
                None,
                &part_tris,
                cell_id,
            );
            println!(
                "[DEBUG:LOADER] クリーチャー \"{}\" (0x{:08X}, base=0x{:08X}) 構築完了 (parts={})",
                creature.name, creature.form_id, creature.base_form_id, part_count
            );
        }
    }
    let t_actors = t_start.elapsed();

    // 物理構築はメインスレッド側の `finish_cell_physics` へ分離 (Phase 12-H)。
    // ここでは構築入力を所有形で保持するだけに留める。
    let cell_form_ids: Vec<u32> = cells.iter().map(|c| c.0.form_id.0).collect();
    let owned_land_inputs: Vec<(u32, Option<(LandRecord, i32, i32)>)> = cell_inputs
        .iter()
        .map(|(cell_id, _, _, land_info, _, _)| {
            (
                *cell_id,
                land_info.map(|(l, gx, gy)| (l.clone(), gx, gy)),
            )
        })
        .collect();
    let all_physics_items: Vec<Vec<CellItem>> = cell_inputs
        .iter()
        .map(|(_, _, physics_items, _, _, _)| physics_items.clone())
        .collect();
    let all_animated_items: Vec<Vec<CellItem>> = cell_inputs
        .iter()
        .map(|(_, _, _, _, _, animated_items)| animated_items.clone())
        .collect();
    let physics_input = super::PhysicsBuildInput {
        land_inputs: owned_land_inputs,
        cell_form_ids: cell_form_ids.clone(),
        all_cell_items: all_physics_items,
        all_cell_physics_only,
        all_cell_animated_items: all_animated_items,
        animated_mesh_ranges,
    };

    let clear_color = if let Some(ref cl) = primary_lighting {
        if cl.fog_color != [0, 0, 0, 0] {
            wgpu::Color {
                r: (cl.fog_color[0] as f64) / 255.0 * 0.25,
                g: (cl.fog_color[1] as f64) / 255.0 * 0.25,
                b: (cl.fog_color[2] as f64) / 255.0 * 0.25,
                a: 1.0,
            }
        } else {
            wgpu::Color {
                r: (cl.ambient[0] as f64) / 255.0 * 0.4,
                g: (cl.ambient[1] as f64) / 255.0 * 0.4,
                b: (cl.ambient[2] as f64) / 255.0 * 0.4,
                a: 1.0,
            }
        }
    } else {
        wgpu::Color {
            r: 0.12,
            g: 0.14,
            b: 0.18,
            a: 1.0,
        }
    };

    println!(
        "GPU シーン構築完了: {} メッシュノード描画準備完了",
        scene.meshes.len()
    );
    if perf {
        let total = t_start.elapsed();
        let refr_total: usize = cells.iter().map(|(_, r, _)| r.len()).sum();
        let ms = |d: std::time::Duration| d.as_secs_f64() * 1e3;
        eprintln!(
            "[LOADPERF] cells={} refrs={} find={:.1}ms resolve_parse={:.1}ms texmap_inputs_fromcells={:.1}ms xlod_anim_actors={:.1}ms tail_no_physics={:.1}ms total={:.1}ms",
            cells.len(),
            refr_total,
            ms(t_find),
            ms(t_resolve - t_find),
            ms(t_from_cells - t_resolve),
            ms(t_actors - t_from_cells),
            ms(total - t_actors),
            ms(total),
        );
    }

    // 基礎イメージスペースの解決: バッチ内のいずれのセルも XCIM を
    // 持たない場合、主セルの内装/屋外で原典の既定レコードへ落とす
    // (原典 Cell::FUN_004d5690 の解決順。crate::image_space 参照)。
    // 原典に「イメージスペース無し」の状態は無い。
    let primary_image_space = primary_cell.as_ref().map(|cell| {
        crate::image_space::resolve_base_image_space(primary_image_space, cell.is_interior())
    });

    LoadedSceneResult {
        scene,
        cell_lighting: primary_lighting,
        image_space: primary_image_space,
        primary_cell,
        placed_lights,
        clear_color,
        physics_world: RapierPhysicsWorld::new(),
        door_spawn_point,
        interactables,
        refr_bindings: HashMap::new(),
        physics_input: Some(physics_input),
        markers,
        creatures: cell_creatures,
        cell_ids: cell_form_ids,
        cells_by_grid,
        markers_by_cell,
        script_attachments,
        script_registrations,
        disabled_builds,
        map_markers: map_marker_builds,
        refrs_by_cell,
        refr_positions,
        refr_placements,
    }
}


/// セル群ロード (従来の同期版)。`prepare_cell_targets` + `finish_cell_physics`
/// の合成であり、挙動は従来と同一。
///
/// `physics_target` に既存の物理ワールドを渡すと、コライダーはそちらへ
/// セル単位で直接登録される (Worldstreaming の差分ロード用)。
/// `None` の場合は結果に新しい物理ワールドを構築して返す。
pub fn load_cell_targets(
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
    let mut result = prepare_cell_targets(
        device,
        queue,
        context,
        data_dir,
        target,
        vfs,
        master_context,
        nif_cache,
        texture_cache,
    );
    finish_cell_physics(&mut result, physics_target);
    result
}

/// 準備済み結果に対して物理構築を行い、`refr_bindings` を埋める。
/// `physics_target` が `Some` ならそちらへ、無ければ結果自身の
/// `physics_world` へ登録する。`physics_input` が無い場合は何もしない。
pub fn finish_cell_physics(
    result: &mut LoadedSceneResult,
    physics_target: Option<&mut dyn PhysicsBackend>,
) {
    let Some(input) = result.physics_input.take() else {
        return;
    };
    let perf = load_perf_enabled();
    let t_phys = Instant::now();
    let land_refs: Vec<(u32, Option<(&LandRecord, i32, i32)>)> = input
        .land_inputs
        .iter()
        .map(|(cell_id, land)| (*cell_id, land.as_ref().map(|(l, gx, gy)| (l, *gx, *gy))))
        .collect();
    let physics_world: &mut dyn PhysicsBackend = match physics_target {
        Some(world) => world,
        None => &mut result.physics_world,
    };
    let (mut refr_bindings, total_colliders) = build_cell_physics(
        physics_world,
        &land_refs,
        &result.scene,
        &input.cell_form_ids,
        &input.all_cell_items,
    );
    let physics_only_colliders = build_physics_only_colliders(
        physics_world,
        &input.cell_form_ids,
        &input.all_cell_physics_only,
    );
    let (animated_bindings, animated_colliders) = build_animated_static_physics(
        physics_world,
        &input.cell_form_ids,
        &input.all_cell_animated_items,
        &input.animated_mesh_ranges,
    );
    println!(
        "物理ワールド構築完了: 登録剛体数 {} (うち物理専用 {}, アニメーション静的物 {})",
        total_colliders + physics_only_colliders + animated_colliders,
        physics_only_colliders,
        animated_colliders
    );
    for (form_id, binding) in animated_bindings {
        refr_bindings.entry(form_id).or_insert(binding);
    }
    result.refr_bindings = refr_bindings;
    if perf {
        eprintln!(
            "[LOADPERF-PHYS] build_cell_physics={:.1}ms colliders={}",
            t_phys.elapsed().as_secs_f64() * 1e3,
            total_colliders,
        );
    }
}
