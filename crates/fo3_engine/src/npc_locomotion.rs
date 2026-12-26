//! NPC ロコモーション: パッケージ Idle (IDLA) を持たないアクターの体を、
//! 移動状態 (静止 / 歩行) から駆動する。
//!
//! 背景 (実測): CG01 Dad のパッケージは 7 件全て Travel / Escort で
//! IDLA を一切持たない (`PKID` の実データ調査)。従来のポートで NPC の
//! クリップ源はパッケージ IDLA・EVP/AddScriptPackage の即時クリップ・
//! セクション Idle マーカーだけだったため、Dad にはクリップが一度も
//! 適用されず、バインドポーズ (T ポーズ) のまま固定されていた。
//! 原典では IDLA は手続き (椅子に座る・本を読む等) 用の Idle 指定で
//! あり、通常の立位と歩行は移動状態から駆動される。本モジュールは
//! プレイヤー側に既にある同じ仕組み (`crate::player::LocomotionState`
//! が出荷 KF へ写像する) を NPC にも適用する: 経路を歩行中は
//! WalkForward、静止時は Idle。
//!
//! 所有権: パッケージ/スクリプトのクリップが体を所有している間
//! (`ActorAiState::package_clip_applied`、`action::package` が維持)
//! は一切触らない。所有権が無いアクターだけが対象で、クリップの
//! 切り替えは `set_animation` のクロスフェードに委ねる。
//!
//! 女性 NPC にも `_male` のロコモーション集合を使う: 本ポートの
//! ヒューマノイドは単一の `_male` スケルトンを共有する
//! (`player::skeleton` の前提と同じ) ため整合する。

use crate::player::LocomotionState;
use crate::renderer_backend::RendererBackend;
use crate::GameState;
use std::sync::Arc;

/// NPC ロコモーション用クリップを VFS から読み込む。
///
/// パス解決の契約はプレイヤー側の状態機械
/// (`player::locomotion::LocomotionStateMachine::resolve_path`)
/// と同一: `LocomotionState::kf_relative_path` は `meshes\`
/// からの相対パスを返し、VFS キーは消費側が `meshes\` を
/// 前置して作る (BSA の索引キーは完全パス。コードベースの
/// 他の KF 読み込み — `action::package` の IDLA 正規化、
/// `furniture_idles`、`loader::actor` の直書きキー — も全て
/// 完全キーで読む)。
///
/// 回帰の経緯: e16181c で経路表が相対形式へ変わり状態機械側は
/// 前置へ追随したが、本モジュールは旧契約 (完全キーが返る +
/// `locomotion\male\` への置換で方向系を補う) のまま残り、
/// 接頭辞無しの読み込みと二重化した置換で全クリップが失敗
/// していた (NPC-LOCOMOTION-PREFIX-FIX-REPORT.md)。
pub fn load_npc_locomotion_clip(
    vfs: &mut fo3_vfs::VfsManager,
    state: LocomotionState,
) -> Option<(Arc<fo3_nif::NifFile>, Arc<fo3_render::AnimationClip>)> {
    let key = format!("meshes\\{}", state.kf_relative_path());
    let bytes = vfs.read(&key).ok()?;
    let kf = Arc::new(fo3_nif::NifFile::read(&mut std::io::Cursor::new(bytes)).ok()?);
    let mut clip = fo3_render::AnimationClip::from_kf(&kf)?;
    if matches!(
        state,
        LocomotionState::WalkForward | LocomotionState::RunForward
    ) {
        clip.channels.remove("Bip01");
        clip.channels.remove("Bip01 NonAccum");
    }
    Some((kf, Arc::new(clip)))
}

/// パッケージクリップを持たない全 AI アクターへ、移動状態に応じた
/// ロコモーションクリップを適用する。`GameState::update` が
/// パッケージ Idle 適用の直後に呼ぶ。
pub fn apply_npc_locomotion(game: &mut GameState, scene: &mut dyn RendererBackend) {
    // (対象アクター, 望ましいステート) の作業収集。既にそのステートが
    // 適用済みのアクターと、パッケージクリップが体を所有している
    // アクターは含めない。
    // 単発 (CycleType::Clamp) アニメーションが完了したアクターを特定する
    // (例: 拍手 bdayclapcheera.kf、Pip-Boy 授与 GivePipBoy.kf 等)。
    // 完了後は通常 Idle へ自動復帰させ、最終フレーム硬直と無限ループの両方を防ぐ。
    let mut finished_one_shots: std::collections::HashSet<fo3_esm::FormId> =
        std::collections::HashSet::new();
    {
        let (actors, meshes) = scene.actors_and_meshes_mut();
        for actor in actors.iter_mut() {
            if let Some(player) = &actor.anim_player {
                let is_clamp = player.cycle_type == fo3_render::CycleType::Clamp;
                let lower = player.clip.name.to_ascii_lowercase();
                let edid_lower = game
                    .ai
                    .actors
                    .get(&fo3_esm::FormId(actor.form_id))
                    .and_then(|st| st.active_idle_edid.as_deref())
                    .map(|s| s.to_ascii_lowercase())
                    .unwrap_or_default();
                // しゃがみ・跪き・着席・読書・もたれ掛かり等の持続姿勢クリップは、
                // 終了後に立位 Idle へ戻すと台詞の合間に立ったりしゃがんだりを繰り返す
                // (CG01 父が母の聖句を読むシーン等)。
                // 実測: LooseCrouchTalkToBaby は KF 内部名が SpecialIdle_BeckoningToChildTalk
                // で crouch を含まないため EDID も併用し、逆に立ち上がりクリップ
                // (CrouchTalkB, Bip01 NonAccum Z: 34.3→66.3) は通常終了させる。
                let is_stand_up_clip = lower.contains("crouchtalkb");
                let has_sustained_key = |s: &str| {
                    s.contains("section")
                        || s.contains("kneel")
                        || s.contains("crouch")
                        || s.contains("beckoningtochild")
                        || s.contains("sit")
                        || s.contains("read")
                        || s.contains("lean")
                        || s.contains("sleep")
                        || s.contains("bed")
                };
                let is_sustained_pose =
                    !is_stand_up_clip && (has_sustained_key(&lower) || has_sustained_key(&edid_lower));
                let speaking = game
                    .sound_engine
                    .current_lip_frame(fo3_esm::FormId(actor.form_id))
                    .is_some();
                if is_clamp && player.finished && !is_sustained_pose && !speaking {
                    finished_one_shots.insert(fo3_esm::FormId(actor.form_id));
                    // 単発アイドル完了時に一時装着した ANIO (aoPipBoy.NIF / aoCamera.NIF 等) を外す
                    actor.anim_rigid_meshes.retain(|r| {
                        if r.is_anim_object || r.bone_name.eq_ignore_ascii_case("AnimObjectA") {
                            if let Some(m) = meshes.get_mut(r.mesh_index) {
                                m.is_visible = false;
                            }
                            false
                        } else {
                            true
                        }
                    });
                }
            }
        }
    }

    let mut work: Vec<(fo3_esm::FormId, LocomotionState)> = Vec::new();
    for state in game.ai.actors.values_mut() {
        if state.furniture.is_some() {
            continue;
        }
        let has_path = state
            .current_path
            .as_ref()
            .is_some_and(|p| !p.points.is_empty());
        // 単発 (Clamp) アイドルが終端まで再生完了した場合は、package_clip_applied の有無に
        // 関わらず (INFO.SNAM / PlayIdle 経由を含む) ロコモーションを解放して通常 Idle へ戻す。
        if finished_one_shots.contains(&state.form_id) {
            state.package_clip_applied = false;
            state.active_idle_edid = None;
            state.locomotion = None;
        } else if has_path && state.package_clip_applied {
            state.package_clip_applied = false;
            state.active_idle_edid = None;
            state.locomotion = None;
        }
        if state.package_clip_applied {
            continue;
        }
        let desired = if has_path {
            // 02節 D5 是正: パッケージの AlwaysRun フラグ (PKDT bit 9) が立っている場合は走行クリップを使う。
            let always_run = state
                .current_package
                .and_then(|pid| game.master_context.pack_map.get(&pid))
                .is_some_and(|p| (p.flags & fo3_esm::records::pack::FLAG_ALWAYS_RUN) != 0);
            if always_run {
                LocomotionState::RunForward
            } else {
                LocomotionState::WalkForward
            }
        } else {
            LocomotionState::Idle
        };
        if state.locomotion == Some(desired) {
            continue;
        }
        work.push((state.form_id, desired));
    }
    work.retain(|(fid, _)| !game.ai.is_dead(*fid));

    for (fid, desired) in work {
        // クリップは AiManager のキャッシュで共有する (ステートごとに
        // 一度だけ VFS から読む。失敗も記録して再試行しない)。
        let loaded = match game.ai.locomotion_clips.get(&desired) {
            Some(v) => v.clone(),
            None => {
                // KF の解決は `load_npc_locomotion_clip` の単一契約
                // (`meshes\` 前置の完全キー) に従う。経路表自体が
                // 出荷レイアウト (方向系は `locomotion\male\` 配下、
                // 静止は直下) を保持するため、消費側の補正は無い。
                let v = load_npc_locomotion_clip(&mut game.vfs, desired);
                if v.is_none() {
                    println!(
                        "[AI] ロコモーション \"meshes\\{}\" の読み込みに失敗しました",
                        desired.kf_relative_path()
                    );
                }
                game.ai.locomotion_clips.insert(desired, v.clone());
                v
            }
        };
        if let Some((kf, clip)) = loaded {
            if let Some(actor) = scene
                .actors_mut()
                .iter_mut()
                .find(|a| a.form_id == fid.0)
            {
                actor.set_animation(kf, clip);
                println!(
                    "[AI] アクター 0x{:08X} にロコモーション {:?} を適用",
                    fid.0, desired
                );
            }
        }
        // 読み込み失敗時も適用済みとして記録し、毎フレームの再試行と
        // ログの氾濫を避ける (パッケージ Idle 適用と同じ規則)。
        if let Some(state) = game.ai.actors.get_mut(&fid) {
            state.locomotion = Some(desired);
        }
    }
}
