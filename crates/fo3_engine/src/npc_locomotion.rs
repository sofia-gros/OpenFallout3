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
    let clip = fo3_render::AnimationClip::from_kf(&kf)?;
    Some((kf, Arc::new(clip)))
}

/// パッケージクリップを持たない全 AI アクターへ、移動状態に応じた
/// ロコモーションクリップを適用する。`GameState::update` が
/// パッケージ Idle 適用の直後に呼ぶ。
pub fn apply_npc_locomotion(game: &mut GameState, scene: &mut dyn RendererBackend) {
    // (対象アクター, 望ましいステート) の作業収集。既にそのステートが
    // 適用済みのアクターと、パッケージクリップが体を所有している
    // アクターは含めない。
    let mut work: Vec<(fo3_esm::FormId, LocomotionState)> = Vec::new();
    for state in game.ai.actors.values() {
        if game.ai.is_dead(state.form_id) {
            continue;
        }
        if state.package_clip_applied {
            continue;
        }
        let desired = if state
            .current_path
            .as_ref()
            .is_some_and(|p| !p.points.is_empty())
        {
            LocomotionState::WalkForward
        } else {
            LocomotionState::Idle
        };
        if state.locomotion == Some(desired) {
            continue;
        }
        work.push((state.form_id, desired));
    }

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
