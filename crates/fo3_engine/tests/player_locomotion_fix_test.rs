//! プレイヤーロコモーション修正 (S-PLR-1 / S-PLR-2 / S-PLR-3 /
//! S-PLR-10) の実データ回帰テスト (2026-12-17)。
//!
//! 実 BSA をマウントした VFS で状態機械を構築し、
//! - 全構成 (三人称 成人/子供/幼児、一人称 全武器クラス/幼児)
//!   で全 20 状態のクリップが読み込まれること (無言の読み
//!   飛ばしが無いこと)、
//! - 一人称腕の状態機械が体の状態へ追随して実際にポーズを
//!   サンプルすること、
//! を固定する。実データが無い環境ではスキップする。

use fo3_bsa::BsaArchive;
use fo3_engine::player::{LocomotionState, LocomotionStateMachine};
use fo3_render::animation::SkeletonPose;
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

/// 機械の全状態クリップが読み込まれていることを確認する。
fn assert_all_states_loaded(sm: &LocomotionStateMachine, label: &str) {
    assert_eq!(
        sm.players.len(),
        LocomotionState::ALL.len(),
        "{label}: 読み込まれたクリップ数が全状態数と一致すること"
    );
    for s in LocomotionState::ALL {
        assert!(
            sm.players.contains_key(&s),
            "{label}: {s:?} のクリップが読み込まれていること (パス: {})",
            sm.resolve_path(s)
        );
    }
}

/// S-PLR-1 / S-PLR-3: 三人称体の全構成で全クリップが解決する。
#[test]
fn third_person_machines_load_every_state() {
    let Some(mut vfs) = real_vfs() else { return };

    let mut sm = LocomotionStateMachine::new(&mut vfs);
    assert_all_states_loaded(&sm, "三人称・成人");
    // 旋回クリップも読み込み対象に含まれる (旧実装は読み込み
    // リスト自体から漏れていた)。
    assert!(sm.players.contains_key(&LocomotionState::TurnLeft));
    assert!(sm.players.contains_key(&LocomotionState::TurnRight));

    sm.set_young(true);
    sm.reload_clips(&mut vfs);
    assert_all_states_loaded(&sm, "三人称・子供");

    sm.set_young(false);
    sm.set_toddler(true);
    sm.reload_clips(&mut vfs);
    assert_all_states_loaded(&sm, "三人称・幼児");
}

/// S-PLR-2 / S-PLR-3: 一人称腕の全構成で全クリップが解決する。
#[test]
fn first_person_machines_load_every_state() {
    let Some(mut vfs) = real_vfs() else { return };

    let mut sm = LocomotionStateMachine::new_first_person(&mut vfs);
    for class in 0..=9u32 {
        sm.set_weapon_class(class);
        sm.reload_clips(&mut vfs);
        assert_all_states_loaded(&sm, "一人称・成人");
    }

    sm.set_weapon_class(0);
    sm.set_toddler(true);
    sm.reload_clips(&mut vfs);
    assert_all_states_loaded(&sm, "一人称・幼児");
}

/// S-PLR-2: 腕の状態機械が体の状態へ追随し、一人称クリップを
/// 実際にサンプルする (ポーズへ上書きが書かれる)。
#[test]
fn arms_machine_follows_body_and_samples() {
    let Some(mut vfs) = real_vfs() else { return };

    let mut body = LocomotionStateMachine::new(&mut vfs);
    let mut arms = LocomotionStateMachine::new_first_person(&mut vfs);

    // 体: 前進歩行へ遷移
    body.update_state(
        true, false, false, false, false, false, false, true, false, false,
    );
    assert_eq!(body.current_state, LocomotionState::WalkForward);

    // 腕: 追随して一人称の前進クリップをサンプルする
    arms.follow_state(body.current_state);
    assert_eq!(arms.current_state, LocomotionState::WalkForward);
    let mut pose = SkeletonPose::default();
    arms.sample_pose(0.05, &mut pose);
    assert!(
        !pose.overrides.is_empty(),
        "一人称前進クリップのサンプルでポーズ上書きが生成されること"
    );

    // 腕: 10mm ピストル (クラス 3) へ切り替えても追随・サンプルできる
    arms.set_weapon_class(3);
    arms.reload_clips(&mut vfs);
    arms.follow_state(LocomotionState::RunForward);
    let mut pose = SkeletonPose::default();
    arms.sample_pose(0.05, &mut pose);
    assert!(
        !pose.overrides.is_empty(),
        "1hp 系統の走行クリップでもポーズ上書きが生成されること"
    );
}

/// S-PLR-10: 旋回ステートは選択可能で、クリップも実在する。
#[test]
fn turn_states_selectable_and_loaded() {
    let Some(mut vfs) = real_vfs() else { return };
    let mut sm = LocomotionStateMachine::new(&mut vfs);

    sm.update_state(
        false, false, false, false, false, false, false, true, true, false,
    );
    assert_eq!(sm.current_state, LocomotionState::TurnLeft);
    let mut pose = SkeletonPose::default();
    sm.sample_pose(0.05, &mut pose);
    assert!(
        !pose.overrides.is_empty(),
        "旋回クリップのサンプルでポーズ上書きが生成されること"
    );
}
