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
                // KF の解決: 出荷データ (Fallout - Meshes.bsa) の実測
                // では、移動系 KF は `locomotion\male\` サブフォルダに
                // あり (例: male\mtforward.kf、クリップ 1.2 秒)、
                // 静止 KF は直下にある (mtidle.kf、4.0 秒)。
                // LocomotionState のパスは直下形式のため、サブフォルダ
                // 形式を先に試し、無ければ直下へ落とす。
                let bare = desired.kf_relative_path();
                let sub = bare.replace("locomotion\\", "locomotion\\male\\");
                let mut v = None;
                let mut used_path = bare;
                for candidate in [sub.as_str(), bare] {
                    let loaded = game.vfs.read(candidate).ok().and_then(|bytes| {
                        let mut cursor = std::io::Cursor::new(bytes);
                        let kf = Arc::new(fo3_nif::NifFile::read(&mut cursor).ok()?);
                        let clip = fo3_render::AnimationClip::from_kf(&kf)?;
                        Some((kf, Arc::new(clip)))
                    });
                    if loaded.is_some() {
                        v = loaded;
                        used_path = candidate;
                        break;
                    }
                }
                if v.is_none() {
                    println!(
                        "[AI] ロコモーション \"{}\" の読み込みに失敗しました",
                        used_path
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
