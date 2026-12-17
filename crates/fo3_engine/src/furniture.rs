//! 家具着席 (S-NPC-4): 椅子等の FURN 配置を目標とするパッケージで
//! 到着した NPC を、原典の家具アイドルグループ選択で着席させる。
//!
//! 正典 (出荷データ全数センサス、`npc-inventory-data-census.md` §3/§5):
//! 経路上の着席は CG03DadSit と Stanley の DEMO のみ UseItemAt(8)
//! で、残り全ては「椅子 REFR を PLDT に持つ Travel / Eat / type-0
//! パッケージ」であり、実際の着席ポーズは汎用家具 IDLE グループが
//! 選ぶ: SitDown グループ (0x00003BCC) の 4 子 (ChairLeftSit /
//! ChairRightSit / ChairBackSit / ChairFrontSit →
//! `Chair_*Enter.kf`)、StandUp グループ (0x00003BD2) の 4 子
//! (`Chair_*Exit.kf`)、着席中の ChairDynamicIdle (0x00003BCB
//! → `DynamicIdle_ChairSit.kf`)。従来のポートには家具機構そのものが
//! 無く、CG02 の客・Butch・Overseer・Dad、CG03 の Brotch は全員
//! 椅子の位置に立ったままだった。
//!
//! 本モジュールはグループを EDID / MODL 名からデータ駆動で解決し
//! (FormID のハードコードはしない。SitDown / StandUp は Sitting
//! 0x00003AF0 とは ANAM ツリーの別枝にあるため親子では引かない)、
//! 進入クリップを選び、着席中はパッケージ IDLA があればそれを、
//! 無ければ ChairDynamicIdle を再生し、パッケージが離れたら退出
//! クリップを再生して通常の所有権 (パッケージ Idle / ロコモーション)
//! へ戻す。着席位置と向きは椅子 REFR の配置そのもの (位置 + Rot.z
//! の heading) を使う。FURN の MNAM が指す NIF 内マーカーノードの
//! 精密オフセットは未接続 (シーム S-NPC-4 残件として台帳に残す:
//! マーカー名は FURN レコードの MNAM にあるが、マスターコンテキスト
//! が FURN レコードを保持していないため、公開が前提)。

use fo3_esm::{FormId, PackType};
use std::collections::HashMap;
use std::sync::Arc;

use crate::furniture_idles::{approach_side, load_idle_clip};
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
    /// 着席させたパッケージ。これと現在のパッケージが食い違ったら
    /// 退出を開始する。
    pub package: FormId,
    /// 進行フェーズ。
    pub phase: FurniturePhase,
    /// 進入方向 (退出クリップの選択に使う)。
    pub side: SitSide,
    /// 現在フェーズの経過秒数 (Clamp でないクリップの完了判定用)。
    pub phase_time: f32,
}

/// パッケージの移動目標が家具 (FURN ベースの配置) かを判定し、
/// (家具 REFR, 到着半径) を返す。Dialogue パッケージは対象外
/// (PLDT の椅子は「その場で話す」ためのロケーションであり、
/// 着席は別パッケージ (UseItemAt 等) の役目 — 出荷データ実測:
/// CG03DadTalktoJonas の PLDT は Dad の椅子だが着席は
/// CG03DadSit が担う)。
fn furniture_goal(
    game: &GameState,
    state: &crate::ai::ActorAiState,
) -> Option<(FormId, f32)> {
    let pack_id = state.current_package?;
    let pack = game.master_context.pack_map.get(&pack_id)?;
    if pack.pack_type == PackType::Dialogue {
        return None;
    }
    // 目標候補: PLDT を正とし、UseItemAt の PTDT (特定参照) を次点
    // とする (CG03DadSit は PLDT r75 + PTDT 種別 2 のため PLDT が
    // 実目標。PLD2 は代替として最後に見る)。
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


/// 家具着席の毎フレーム駆動。`GameState::update` がパッケージ
/// Idle 適用とロコモーションの後に呼ぶ。
pub fn apply_furniture_use(game: &mut GameState, scene: &mut dyn RendererBackend, dt: f32) {
    // 家具アイドル集合は初回に解決して使い回す。
    if game.ai.furniture_idles.is_none() {
        game.ai.furniture_idles = Some(FurnitureIdleSet::resolve(&game.master_context));
    }
    let idles = game.ai.furniture_idles.clone().unwrap_or_default();
    if !idles.is_complete() {
        return;
    }

    // 占有表 (家具 REFR -> アクター) は現フレームの状態から作る。
    let occupied: HashMap<FormId, FormId> = game
        .ai
        .actors
        .values()
        .filter_map(|s| s.furniture.as_ref().map(|f| (f.chair, s.form_id)))
        .collect();

    // 作業収集: (アクター, 処理種別)。状態変更と描画適用は分離する
    // (借用の都合。既存の Idle 適用と同じ形)。進入/退出の完了遷移は
    // tick_furniture_phases が担う。
    #[derive(Clone, Copy, PartialEq)]
    enum Work {
        Engage(FormId, SitSide),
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
                if occupied.contains_key(&chair) {
                    continue;
                }
                let Some(detail) = game.ai.refr_details.get(&chair) else {
                    continue;
                };
                // 到着判定は AiManager の Travel 完了と同一式。
                // ただし経路歩き切り (path_exhausted) は完了判定の
                // 内側で即座に下ろされるため、完了済み
                // (package_completed) も到着の証拠として扱う
                // (path_goal_snap は完了後も残る。実測: Brotch の
                // 椅子は机の奥で NavMesh 終点が半径 10 に届かず、
                // 完了は snap 枝でのみ成立した)。
                let dist = pos.distance(detail.position);
                let arrived = dist <= radius
                    || ((state.path_exhausted || state.package_completed)
                        && dist <= radius + state.path_goal_snap + 10.0);
                if arrived {
                    let side = approach_side(detail.position, detail.rotation.z, pos);
                    work.push((state.form_id, Work::Engage(chair, side)));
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
            Work::Engage(chair, side) => {
                // 同一フレームで別のアクターが先に着席した場合は譲る
                // (占有表は収集時点のものであるため適用側でも確認)。
                let taken = game.ai.actors.values().any(|s| {
                    s.form_id != fid
                        && s.furniture.as_ref().map(|f| f.chair) == Some(chair)
                });
                if taken {
                    continue;
                }
                let Some(detail) = game.ai.refr_details.get(&chair).copied() else {
                    continue;
                };
                let Some(pack_id) = game.ai.actors.get(&fid).and_then(|s| s.current_package)
                else {
                    continue;
                };
                let Some(&enter_id) = idles.enter.get(&side).or_else(|| idles.enter.values().next())
                else {
                    continue;
                };
                let Some((kf, clip)) = load_idle_clip(game, enter_id) else {
                    continue;
                };
                if let Some(actor) = scene
                    .actors_mut()
                    .iter_mut()
                    .find(|a| a.form_id == fid.0)
                {
                    // 体を椅子の配置へ合わせる: 位置は REFR 位置、
                    // 向きは heading θ へ (モデル前方 +Y の回転規約は
                    // 経路追従と同じ yaw = -θ)。
                    actor.world_transform.translation = detail.position;
                    actor.world_transform.rotation =
                        glam::Mat3::from_rotation_z(-detail.rotation.z);
                    actor.set_animation(kf, clip);
                }
                if let Some(state) = game.ai.actors.get_mut(&fid) {
                    state.furniture = Some(FurnitureUse {
                        chair,
                        package: pack_id,
                        phase: FurniturePhase::Entering,
                        side,
                        phase_time: 0.0,
                    });
                    state.package_clip_applied = true;
                    state.package_completed = true;
                    state.current_path = None;
                    state.path_exhausted = false;
                    state.locomotion = None;
                }
                println!(
                    "[Furniture] アクター 0x{:08X} が家具 0x{:08X} へ着席開始 ({:?})",
                    fid.0, chair.0, side
                );
            }
            Work::ToExiting => {
                let side = game
                    .ai
                    .actors
                    .get(&fid)
                    .and_then(|s| s.furniture.as_ref().map(|f| f.side));
                let Some(side) = side else { continue };
                let Some(&exit_id) = idles.exit.get(&side).or_else(|| idles.exit.values().next())
                else {
                    continue;
                };
                let Some((kf, clip)) = load_idle_clip(game, exit_id) else {
                    continue;
                };
                if let Some(actor) = scene
                    .actors_mut()
                    .iter_mut()
                    .find(|a| a.form_id == fid.0)
                {
                    actor.set_animation(kf, clip);
                }
                if let Some(state) = game.ai.actors.get_mut(&fid) {
                    if let Some(f) = &mut state.furniture {
                        f.phase = FurniturePhase::Exiting;
                        f.phase_time = 0.0;
                    }
                }
                println!(
                    "[Furniture] アクター 0x{:08X} が家具から退出開始 ({:?})",
                    fid.0, side
                );
            }
        }
    }

    tick_furniture_phases(game, scene, &idles, dt);
}

/// 進入/退出フェーズの時間進行と完了遷移 (着席アイドルへの切替と
/// 所有権の返却)。完了判定は Clamp クリップの `is_finished` と、
/// フェーズ経過時間 >= クリップ長の併用 (Cycle クリップは
/// is_finished が立たないため)。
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
    // フェーズ時間を進める (完了判定は次フレームの冒頭で効く)。
    for state in game.ai.actors.values_mut() {
        if let Some(f) = &mut state.furniture {
            f.phase_time += dt;
            // 着席中は経路を毎フレーム消し、経路追従が体を椅子から
            // 引き剥がさないようにする (AiManager は未完了パッケージ
            // の経路を再算出しうるため)。
            if f.phase != FurniturePhase::Exiting {
                state.current_path = None;
            }
        }
    }

    for fid in to_seated {
        // 着席アイドル: パッケージ IDLA があればその先頭 (GOAT の
        // 試験アイドル等)、無ければ ChairDynamicIdle。
        let pid = game.ai.actors.get(&fid).and_then(|s| s.current_package);
        let pack_clip = pid.and_then(|pid| {
            let pack = game.master_context.pack_map.get(&pid)?;
            let paths =
                crate::action::resolve_idle_kf_from_pack(&game.master_context, pack);
            crate::action::load_first_clip(game, &paths).map(|(_, kf, clip)| (kf, clip))
        });
        let seated_clip = match pack_clip {
            Some(c) => Some(c),
            None => idles.seated.and_then(|sid| load_idle_clip(game, sid)),
        };
        if let Some((kf, clip)) = seated_clip {
            if let Some(actor) = scene
                .actors_mut()
                .iter_mut()
                .find(|a| a.form_id == fid.0)
            {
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
            // 体の所有権を通常層 (パッケージ Idle / ロコモーション)
            // へ戻す。locomotion を None に戻すことで次のフレームに
            // 現在の移動状態から再適用される。
            state.package_clip_applied = false;
            state.locomotion = None;
        }
        println!("[Furniture] アクター 0x{:08X} が家具を離れた", fid.0);
    }
}
