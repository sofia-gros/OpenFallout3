//! NPC ロコモーションのパス接頭辞回帰テスト (2026-12-17)。
//!
//! e16181c で `LocomotionState::kf_relative_path` の契約が
//! 「`meshes\` からの相対パス」へ変わり、プレイヤー側の状態
//! 機械は `meshes\` 前置へ追随したが、`npc_locomotion` は
//! 旧契約 (完全キーが返る前提の直接読み + `locomotion\male\`
//! 置換) のまま残り、NPC の全ロコモーションクリップが読み
//! 込み失敗になっていた (Dad が再びバインドポーズ固定に
//! なる回帰。step19_cg01_dad_anim_test が検出)。
//!
//! 本テストは本番の読み込み関数
//! `fo3_engine::npc_locomotion::load_npc_locomotion_clip`
//! そのものを実 BSA で駆動し、NPC が実際に要求する 2 状態
//! (Idle / WalkForward) に加えて全 20 状態のクリップが
//! 読み込めることを固定する。実データが無い環境では
//! スキップする。

use fo3_bsa::BsaArchive;
use fo3_engine::npc_locomotion::load_npc_locomotion_clip;
use fo3_engine::player::LocomotionState;
use fo3_vfs::VfsManager;
use std::path::Path;

const BSA_PATH: &str = "/home/hatch/workspace/openfallout3/game-data/Fallout - Meshes.bsa";

fn real_vfs() -> Option<VfsManager> {
    if !Path::new(BSA_PATH).exists() {
        return None;
    }
    let mut vfs = VfsManager::new();
    vfs.add_bsa(BsaArchive::open(BSA_PATH).ok()?);
    Some(vfs)
}

/// NPC ロコモーションが要求する Idle / WalkForward が本番
/// 経路で読み込め、実クリップ (正の長さ) になること。
#[test]
fn npc_locomotion_clips_load_through_production_path() {
    let Some(mut vfs) = real_vfs() else { return };
    for state in [LocomotionState::Idle, LocomotionState::WalkForward] {
        let loaded = load_npc_locomotion_clip(&mut vfs, state);
        assert!(
            loaded.is_some(),
            "NPC ロコモーション {state:?} が本番経路で読み込めること (キー: meshes\\{})",
            state.kf_relative_path()
        );
        let (_, clip) = loaded.unwrap();
        assert!(
            clip.duration > 0.0,
            "{state:?} のクリップ長が正であること (実測 {})",
            clip.duration
        );
    }
}

/// 経路表の全状態が同じ契約で読み込めること (将来 NPC 側が
/// 他状態を要求するようになっても接頭辞の再発が無いこと)。
#[test]
fn npc_locomotion_all_states_load() {
    let Some(mut vfs) = real_vfs() else { return };
    for state in LocomotionState::ALL {
        assert!(
            load_npc_locomotion_clip(&mut vfs, state).is_some(),
            "全状態センサス: {state:?} が読み込めること (キー: meshes\\{})",
            state.kf_relative_path()
        );
    }
}
