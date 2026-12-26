//! 家具着席 (S-NPC-4): 椅子等の FURN 配置を目標とするパッケージで
//! 到着した NPC を、原典の家具マーカー・GMST オフセット・アイドルグループで着席させる。
//!
//! 原典準拠リファレンス:
//! - `FUN_004add50` (`f3blk_004a0000_o2.cpp:278`): `FURN.MNAM` 有効マーカービットマスク
//! - `FUN_004add90` (`f3blk_004a0000_o2.cpp:5695`): 着席マーカー種別 (10..=20)
//! - `FUN_004ec140` / `FUN_004ec240` (`f3blk_004e0000_o2.cpp:4531`): 最寄り空きマーカー選択・ミリラジアン向き変換
//! - `FUN_004ae080` / `FUN_004ae130` (`f3blk_004a0000_o2.cpp:11133, 17103`):
//!   GMST `fFurnitureMarkerXXDelta{X,Y,Z}` / `HeadingDelta` による進入点→着席点変換

use fo3_esm::{FormId, PackType};
use std::collections::HashSet;

use crate::furniture_idles::{
    approach_side, load_furniture_markers, load_idle_clip, marker_delta, marker_heading_delta,
    select_best_marker, side_from_marker_kind,
};
use crate::renderer_backend::RendererBackend;
use crate::GameState;

pub use crate::furniture_idles::FurnitureIdleSet;

/// 着席の進入方向 (椅子の向きに対するアクターの進入側)。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SitSide {
    Left,
    Right,
    Back,
    Front,
}

/// 家具着席の進行フェーズ。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FurniturePhase {
    /// 進入クリップ再生中。
    Entering,
    /// 着席アイドル再生中。
    Seated,
    /// 退出クリップ再生中。
    Exiting,
}

/// アクター 1 体分の家具着席状態 (`ActorAiState::furniture`)。
#[derive(Clone, Debug)]
pub struct FurnitureUse {
    /// 着席中の家具配置 (REFR) FormID。
    pub chair: FormId,
    /// 使用中の BSFurnitureMarker インデックス (複数席ブースの占有管理用)。
    pub marker_index: usize,
    /// 着席させたパッケージ。これと現在のパッケージが食い違ったら退出を開始する。
    pub package: FormId,
    /// 進行フェーズ。
    pub phase: FurniturePhase,
    /// 進入方向 (退出クリップの選択に使う)。
    pub side: SitSide,
    /// 現在フェーズの経過秒数 (Clamp でないクリップの完了判定用)。
    pub phase_time: f32,
    /// 進入クリップ開始時 / 退出クリップ開始時のワールド位置・回転。
    pub entry_pos: glam::Vec3,
    pub entry_rot: glam::Mat3,
    /// 着席アイドル再生中のワールド位置・回転 (`FUN_004ae080` / `FUN_004ae130` 適用後)。
    pub seat_pos: glam::Vec3,
    pub seat_rot: glam::Mat3,
}

/// パッケージの移動目標が家具 (FURN ベースの配置) かを判定し、(家具 REFR, 到着半径) を返す。
fn furniture_goal(game: &GameState, state: &crate::ai::ActorAiState) -> Option<(FormId, f32)> {
    let pack_id = state.current_package?;
    let pack = game.master_context.pack_map.get(&pack_id)?;
    if pack.pack_type == PackType::Dialogue {
        return None;
    }
    // `PackType::Find` で `AiManager` が解決・予約した空き家具を優先する
    // (例: `CG03AmataSitInClass` 等の `PTDT type=2, object_type=0x0B (Furniture)`)。
    if let Some((reserved_pack, chair_id)) = state.find_furniture_target {
        if reserved_pack == pack_id && game.ai.refr_details.contains_key(&chair_id) {
            return Some((chair_id, 72.0));
        }
    }
    let mut candidates: Vec<(FormId, i32)> = Vec::new();
    if let Some(loc) = &pack.location {
        if let Some(fid) = loc.form_id {
            candidates.push((fid, loc.radius));
        }
    }
    if pack.pack_type == PackType::UseItemAt {
        if let Some(t) = &pack.target {
            if t.target_type == 0 {
                if let Some(fid) = t.form_id {
                    candidates.push((fid, 0));
                }
            }
        }
    }
    for loc in &pack.locations2 {
        if let Some(fid) = loc.form_id {
            candidates.push((fid, loc.radius));
        }
    }
    for (fid, radius) in candidates {
        let Some(detail) = game.ai.refr_details.get(&fid) else {
            continue;
        };
        let is_furn = game
            .master_context
            .model_map
            .get(&detail.base_object)
            .map(|info| &info.record_type.0 == b"FURN")
            .unwrap_or(false);
        if is_furn {
            let r = if radius > 0 { radius as f32 } else { 10.0 };
            return Some((fid, r));
        }
    }
    None
}

/// `FURN.MNAM` の有効ビット数から家具の最大同時着席数を返す (0 なら 1 席扱い)。
fn seat_capacity_from_flags(game: &GameState, base_object: FormId) -> usize {
    let flags = game
        .master_context
        .furn_map
        .get(&base_object)
        .map(|f| f.marker_flags & 0x3FFF_FFFF)
        .unwrap_or(0);
    let count = flags.count_ones() as usize;
    if count > 0 { count } else { 1 }
}

/// 家具着席の毎フレーム駆動。`GameState::update` がパッケージ Idle 適用とロコモーションの後に呼ぶ。
pub fn apply_furniture_use(game: &mut GameState, scene: &mut dyn RendererBackend, dt: f32) {
    if game.ai.furniture_idles.is_none() {
        game.ai.furniture_idles = Some(FurnitureIdleSet::resolve(&game.master_context));
    }
    let idles = game.ai.furniture_idles.clone().unwrap_or_default();
    if !idles.is_complete() {
        return;
    }

    let occupied_seats: HashSet<(FormId, usize)> = game
        .ai
        .actors
        .values()
        .filter_map(|s| s.furniture.as_ref().map(|f| (f.chair, f.marker_index)))
        .collect();

    #[derive(Clone, Copy)]
    enum Work {
        Engage(FormId, glam::Vec3),
        ToExiting,
    }
    let mut work: Vec<(FormId, Work)> = Vec::new();
    for state in game.ai.actors.values() {
        if game.ai.is_dead(state.form_id) {
            continue;
        }
        let actor_pos = scene
            .actors()
            .iter()
            .find(|a| a.form_id == state.form_id.0)
            .map(|a| a.world_transform.translation);
        match &state.furniture {
            None => {
                let Some(pos) = actor_pos else { continue };
                let Some((chair, radius)) = furniture_goal(game, state) else {
                    continue;
                };
                let Some(detail) = game.ai.refr_details.get(&chair) else {
                    continue;
                };
                let occ_count = occupied_seats.iter().filter(|(c, _)| *c == chair).count();
                if occ_count >= seat_capacity_from_flags(game, detail.base_object) {
                    continue;
                }
                let dist = pos.distance(detail.position);
                let arrived = dist <= radius
                    || ((state.path_exhausted || state.package_completed)
                        && dist <= radius + state.path_goal_snap + 10.0);
                if arrived {
                    work.push((state.form_id, Work::Engage(chair, pos)));
                }
            }
            Some(f) => {
                if state.current_package != Some(f.package) && f.phase != FurniturePhase::Exiting {
                    work.push((state.form_id, Work::ToExiting));
                }
            }
        }
    }

    for (fid, w) in work {
        match w {
            Work::Engage(chair, actor_pos) => engage_furniture(game, scene, &idles, fid, chair, actor_pos),
            Work::ToExiting => begin_exit_furniture(game, scene, &idles, fid),
        }
    }

    tick_furniture_phases(game, scene, &idles, dt);
}

fn engage_furniture(
    game: &mut GameState,
    scene: &mut dyn RendererBackend,
    idles: &FurnitureIdleSet,
    fid: FormId,
    chair: FormId,
    actor_pos: glam::Vec3,
) {
    let Some(detail) = game.ai.refr_details.get(&chair).copied() else {
        return;
    };
    let Some(pack_id) = game.ai.actors.get(&fid).and_then(|s| s.current_package) else {
        return;
    };
    let used_markers: HashSet<usize> = game
        .ai
        .actors
        .values()
        .filter_map(|s| s.furniture.as_ref().filter(|f| f.chair == chair).map(|f| f.marker_index))
        .collect();
    let marker_flags = game
        .master_context
        .furn_map
        .get(&detail.base_object)
        .map(|f| f.marker_flags)
        .unwrap_or(0);
    let actor_scale = scene
        .actors()
        .iter()
        .find(|a| a.form_id == fid.0)
        .map(|a| a.world_transform.scale)
        .unwrap_or(1.0);
    let furn_xform =
        fo3_gamebryo_core::NiTransform::from_euler_xyz(detail.position, detail.rotation, 1.0);
    let base_rot = furn_xform.rotation;

    let markers_opt = load_furniture_markers(game, detail.base_object);
    let selected = markers_opt
        .as_deref()
        .and_then(|markers| select_best_marker(markers, marker_flags, &used_markers, &detail, actor_pos));

    let (marker_index, side, entry_pos, entry_rot, seat_pos, seat_rot) = match selected {
        Some((idx, m)) => {
            let off = glam::Vec3::new(m.offset.x, m.offset.y, m.offset.z);
            let heading = m.orientation_radians();
            let entry_pos = detail.position + base_rot * off;
            let entry_rot = base_rot * glam::Mat3::from_rotation_z(-heading);
            let delta = marker_delta(&game.master_context, m.position_ref_1, actor_scale);
            let heading_delta = marker_heading_delta(&game.master_context, m.position_ref_1);
            let seat_pos = entry_pos + entry_rot * delta;
            let seat_rot = entry_rot * glam::Mat3::from_rotation_z(-heading_delta);
            let side = side_from_marker_kind(m.position_ref_1)
                .unwrap_or_else(|| approach_side(detail.position, detail.rotation.z, actor_pos));
            (idx, side, entry_pos, entry_rot, seat_pos, seat_rot)
        }
        None => {
            // NIF に BSFurnitureMarker があるのに椅子着席マーカーが見つからない場合
            // (例: `WallMarker.NIF` ref1=19 壁もたれ、ベッド、立ち作業マーカー、全席占有) は
            // 椅子着席クリップ (`Chair_*Enter` / `DynamicIdle_ChairSit`) を再生しない。
            if markers_opt.as_ref().is_some_and(|m| !m.is_empty()) || !used_markers.is_empty() {
                return;
            }
            let side = approach_side(detail.position, detail.rotation.z, actor_pos);
            (0, side, detail.position, base_rot, detail.position, base_rot)
        }
    };

    let Some(&enter_id) = idles.enter.get(&side).or_else(|| idles.enter.values().next()) else {
        return;
    };
    let Some((kf, clip)) = load_idle_clip(game, enter_id) else {
        return;
    };
    if let Some(actor) = scene.actors_mut().iter_mut().find(|a| a.form_id == fid.0) {
        actor.world_transform.translation = entry_pos;
        actor.world_transform.rotation = entry_rot;
        actor.set_animation(kf, clip);
    }
    if let Some(state) = game.ai.actors.get_mut(&fid) {
        state.furniture = Some(FurnitureUse {
            chair,
            marker_index,
            package: pack_id,
            phase: FurniturePhase::Entering,
            side,
            phase_time: 0.0,
            entry_pos,
            entry_rot,
            seat_pos,
            seat_rot,
        });
        state.package_clip_applied = true;
        state.current_path = None;
        state.path_exhausted = false;
        state.locomotion = None;
    }
    println!(
        "[Furniture] アクター 0x{:08X} が家具 0x{:08X} m[{}] へ着席開始 ({:?})",
        fid.0, chair.0, marker_index, side
    );
}

fn begin_exit_furniture(
    game: &mut GameState,
    scene: &mut dyn RendererBackend,
    idles: &FurnitureIdleSet,
    fid: FormId,
) {
    let Some((side, entry_pos, entry_rot)) = game
        .ai
        .actors
        .get(&fid)
        .and_then(|s| s.furniture.as_ref().map(|f| (f.side, f.entry_pos, f.entry_rot)))
    else {
        return;
    };
    let Some(&exit_id) = idles.exit.get(&side).or_else(|| idles.exit.values().next()) else {
        return;
    };
    let Some((kf, clip)) = load_idle_clip(game, exit_id) else {
        return;
    };
    if let Some(actor) = scene.actors_mut().iter_mut().find(|a| a.form_id == fid.0) {
        // Chair_*Exit.kf は Bip01 が座席オフセットから開始し (0,0,0) へ戻るため進入基準へ戻す。
        actor.world_transform.translation = entry_pos;
        actor.world_transform.rotation = entry_rot;
        actor.set_animation(kf, clip);
    }
    if let Some(state) = game.ai.actors.get_mut(&fid) {
        if let Some(f) = &mut state.furniture {
            f.phase = FurniturePhase::Exiting;
            f.phase_time = 0.0;
        }
    }
    println!("[Furniture] アクター 0x{:08X} が家具から退出開始 ({:?})", fid.0, side);
}

/// 進入/退出フェーズの時間進行と完了遷移。
fn tick_furniture_phases(
    game: &mut GameState,
    scene: &mut dyn RendererBackend,
    idles: &FurnitureIdleSet,
    dt: f32,
) {
    let mut to_seated: Vec<FormId> = Vec::new();
    let mut to_release: Vec<FormId> = Vec::new();
    for state in game.ai.actors.values() {
        let Some(f) = &state.furniture else { continue };
        if f.phase == FurniturePhase::Seated {
            continue;
        }
        let finished = scene
            .actors()
            .iter()
            .find(|a| a.form_id == state.form_id.0)
            .and_then(|a| a.anim_player.as_ref())
            .map(|p| p.is_finished() || f.phase_time >= p.clip.duration)
            .unwrap_or(false);
        if finished {
            match f.phase {
                FurniturePhase::Entering => to_seated.push(state.form_id),
                FurniturePhase::Exiting => to_release.push(state.form_id),
                FurniturePhase::Seated => {}
            }
        }
    }
    for state in game.ai.actors.values_mut() {
        if let Some(f) = &mut state.furniture {
            f.phase_time += dt;
            if f.phase != FurniturePhase::Exiting {
                state.current_path = None;
            }
        }
    }

    for fid in to_seated {
        let (pid, seat_pose) = match game.ai.actors.get(&fid) {
            Some(s) => (
                s.current_package,
                s.furniture.as_ref().map(|f| (f.seat_pos, f.seat_rot)),
            ),
            None => (None, None),
        };
        let pack_clip = pid.and_then(|pid| {
            let pack = game.master_context.pack_map.get(&pid)?;
            let paths: Vec<String> =
                crate::action::resolve_idle_kf_from_pack(&game.master_context, pack)
                    .into_iter()
                    .filter(|p| {
                        let l = p.to_ascii_lowercase();
                        l.contains("chair") || l.contains("sit")
                    })
                    .collect();
            if paths.is_empty() {
                return None;
            }
            crate::action::load_first_clip(game, &paths).map(|(_, kf, clip)| (kf, clip))
        });
        let seated_clip = match pack_clip {
            Some(c) => Some(c),
            None => idles.seated.and_then(|sid| load_idle_clip(game, sid)),
        };
        if let Some(actor) = scene.actors_mut().iter_mut().find(|a| a.form_id == fid.0) {
            // DynamicIdle_ChairSit.kf は Bip01 チャンネルを持たないため、
            // GMST オフセット適用後の座席座標・向きへ配置してから再生する。
            if let Some((seat_pos, seat_rot)) = seat_pose {
                actor.world_transform.translation = seat_pos;
                actor.world_transform.rotation = seat_rot;
            }
            if let Some((kf, clip)) = seated_clip {
                actor.set_animation(kf, clip);
            }
        }
        if let Some(state) = game.ai.actors.get_mut(&fid) {
            if let Some(f) = &mut state.furniture {
                f.phase = FurniturePhase::Seated;
                f.phase_time = 0.0;
            }
        }
        println!("[Furniture] アクター 0x{:08X} が着席完了", fid.0);
    }

    for fid in to_release {
        if let Some(state) = game.ai.actors.get_mut(&fid) {
            state.furniture = None;
            state.package_clip_applied = false;
            state.locomotion = None;
        }
        println!("[Furniture] アクター 0x{:08X} が家具を離れた", fid.0);
    }
}
