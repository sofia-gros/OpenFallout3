//! S17-3 回帰テスト: プレイヤーの年齢状態 (SetPCYoung / SetPCToddler /
//! AgeRace / SetScale) のエンジン側消費者 (状態適用)。
//!
//! 欠陥 (修正前): SetPCYoung / SetPCToddler は VM がログを出すだけで
//! 誰も適用せず、`player.setscale .4` は VM ローカルへ書かれるだけで
//! アクターへ届かなかった。そのため CG01 の幼児区間でもプレイヤーは
//! 成人モデルのまま、スケール 1.0、目線の高さ 118.0 (成人実測) だった。
//!
//! 本テストは実 Fallout3.esm の CG01 ステージ 0 / 5 と CG02 ステージ
//! 100 の Result Script 実文を本番の VM 実行経路で流し、消費者が
//! (1) 幼児・若年フラグと実効種族 (CaucasianChild) を適用すること、
//! (2) 実効スケールが原典の導管 (Ref::FUN_004e6d80: REFR スケール ×
//! ベースフォーム係数 = SetScale 0.4 × 子供種族の身長係数 0.8 = 0.32)
//! になり、目線の高さが バインド Z × 0.32 ≒ 37.76 になること、
//! CG02 区間 (若年・SetScale 1) では バインド Z × 0.8 ≒ 94.4 に
//! なること、(3) AgeRace 1 で成人種族へ戻ること、(4) 解決される
//! モデルパーツが実 BSA 内の子供種族パーツであり全て実在すること、
//! を固定する。
//! モデルの実再構築 (GPU) を伴う本番経路の検証は
//! player_age_rebuild_tests.rs。実データの無い環境ではスキップする。

use fo3_esm::FormId;
use glam::Vec3;

use crate::player::{LocomotionState, PlayerActor};

use super::test_support::{
    basenames, load_master, make_game, measure_camera_bind, stage_script, CAUCASIAN,
    CAUCASIAN_CHILD, CG01, CG02,
};
use super::{resolve_player_third_person_parts, walk_age_chain};

#[test]
fn cg01_toddler_segment_applies_young_toddler_scale_and_eye_height() {
    let Some(master) = load_master() else { return };
    let mut game = make_game(master);

    // プレイヤーアクター (シーン未登録の状態オブジェクトとして用意し、
    // カメラバインドは実スケルトンの実測で確定させる)。
    let bind = measure_camera_bind(&mut game.vfs);
    assert!(
        (bind - 118.0).abs() < 0.5,
        "Camera1st バインド Z の成人実測は約 118.0: {bind}"
    );
    let mut actor = PlayerActor::new(
        Vec3::ZERO,
        0.0,
        &mut game.vfs,
        0,
        Some(1),
        Vec::new(),
        Vec::new(),
    );
    actor.camera_bind_height = bind;
    actor.set_scale(1.0);
    game.player.player_actor = Some(actor);

    // CG01 ステージ 0 (player.setscale .4) とステージ 5
    // (SetPCToddler 1 / SetPCYoung 1) の Result Script 実文を流す。
    for stage in [0u16, 5] {
        let src = stage_script(&game.master_context, CG01, stage);
        assert!(!src.is_empty(), "CG01 ステージ {stage} の実文が無い");
        let _ = game.vm.execute_result_script(&src, None);
    }
    let changed = game.apply_player_age_state();
    assert_eq!(changed, Some(CAUCASIAN_CHILD));
    {
        let actor = game.player.player_actor.as_ref().unwrap();
        assert!(actor.toddler, "SetPCToddler 1 が適用される");
        assert!(actor.young, "SetPCYoung 1 が適用される");
        assert!(actor.state_machine.toddler);
        assert_eq!(actor.base_race, Some(CAUCASIAN));
        assert_eq!(actor.effective_race, Some(CAUCASIAN_CHILD));
        // 実効スケールは原典の導管 (Ref::FUN_004e6d80: REFR スケール ×
        // ベースフォーム係数) で SetScale 0.4 × 子供種族の身長係数 0.8。
        assert!(
            (actor.script_scale - 0.4).abs() < 1e-6,
            "player.setscale .4 が REFR 係数へ届く: {}",
            actor.script_scale
        );
        assert!(
            (actor.race_scale - 0.8).abs() < 1e-6,
            "実効種族 (子供種族) の身長係数 0.8: {}",
            actor.race_scale
        );
        assert!(
            (actor.scale - 0.32).abs() < 1e-6,
            "実効スケールは 0.4 × 0.8 = 0.32: {}",
            actor.scale
        );
        assert!(
            (actor.camera_height - bind * 0.32).abs() < 0.05,
            "目線の高さは バインド Z × 0.32 ≒ 37.76: {}",
            actor.camera_height
        );
    }

    // 子供種族で解決されるパーツ: 実 BSA の子供パーツであり全て実在する。
    let parts = resolve_player_third_person_parts(
        &game.master_context,
        CAUCASIAN_CHILD,
        false,
        Some(CAUCASIAN),
    )
    .expect("child parts");
    let names = basenames(&parts);
    // 胴体は子供種族の体部部位 (ChildUpperBody.NIF) であり、成人の
    // ジャンプスーツにはならない (TODDLER-CONTROLLER-REPORT)。
    assert!(
        names.iter().any(|n| n == "childupperbody.nif"),
        "子供の胴体が解決される: {names:?}"
    );
    assert!(
        !names.iter().any(|n| n == "outfit.nif"),
        "幼児の胴体に成人の衣装を使わない: {names:?}"
    );
    for expected in [
        "headchild.nif",
        "mouthhumanchild.nif",
        "teethlowerhumanchild.nif",
        "teethupperhumanchild.nif",
        "tonguehumanchild.nif",
        "eyelefthumanchild.nif",
        "eyerighthumanchild.nif",
    ] {
        assert!(names.iter().any(|n| n == expected), "子供パーツ {expected} が解決される: {names:?}");
    }
    assert!(!names.iter().any(|n| n == "headhuman.nif"));
    for part in &parts {
        assert!(game.vfs.exists(part), "解決先が実 BSA に存在する: {part}");
    }

    // 幼児用 KF の解決先も全て実 BSA に存在する。
    for state in [
        LocomotionState::WalkForward,
        LocomotionState::RunForward,
        LocomotionState::WalkBackward,
        LocomotionState::RunBackward,
        LocomotionState::WalkLeft,
        LocomotionState::RunLeft,
        LocomotionState::WalkRight,
        LocomotionState::RunRight,
    ] {
        let path = state
            .kf_relative_path_toddler()
            .expect("幼児 KF が存在するステート");
        // VFS の BSA 索引キーは meshes\ 接頭辞付きのため、解決は
        // フルパスで行う (接頭辞なしでは索引に一致しない)。
        assert!(
            game.vfs.exists(&format!("meshes\\{path}")),
            "幼児 KF が実在する: {path}"
        );
    }
    assert_eq!(LocomotionState::Idle.kf_relative_path_toddler(), None);

    // CG02 ステージ 100 (player.AgeRace 1): 実効種族 (子供) から
    // 年長リンクを 1 段辿って成人へ戻る。
    // 注: 同スクリプト前段の `player.additem vaultsuit101 1 1` は
    // VM の EDID 解決が失敗してブロック実行がそこで中断する
    // (player_age の管轄外の既存事象。STEP17E-REPORT に記録)。
    // そのため AgeRace の行だけを実文から取り出して実行する
    // (当該行は独立文であり、行単位の実行が原典の文単位実行と一致する)。
    let src = stage_script(&game.master_context, CG02, 100);
    assert!(!src.is_empty());
    let agerace_line = src
        .lines()
        .find(|l| l.trim().to_lowercase().starts_with("player.agerace"))
        .expect("CG02 ステージ 100 の実文に player.AgeRace 行がある")
        .to_string();
    let _ = game.vm.execute_result_script(&agerace_line, None);
    let changed = game.apply_player_age_state();
    assert_eq!(changed, Some(CAUCASIAN));
    let actor = game.player.player_actor.as_ref().unwrap();
    assert!(!actor.young);
    assert_eq!(actor.base_race, Some(CAUCASIAN));
    assert_eq!(actor.effective_race, Some(CAUCASIAN));

    // 連鎖の終端クランプ: 成人から年長方向は CaucasianOld
    // (0x000042C3) で止まり、子供から年少方向は動かない (実測)。
    assert_eq!(
        walk_age_chain(&game.master_context, CAUCASIAN, 3),
        FormId(0x000042C3)
    );
    assert_eq!(
        walk_age_chain(&game.master_context, CAUCASIAN, -1),
        CAUCASIAN_CHILD
    );
    assert_eq!(
        walk_age_chain(&game.master_context, CAUCASIAN_CHILD, -1),
        CAUCASIAN_CHILD
    );
}

#[test]
fn cg02_young_segment_eye_height_is_race_derived() {
    let Some(master) = load_master() else { return };
    let mut game = make_game(master);
    let bind = measure_camera_bind(&mut game.vfs);
    let mut actor = PlayerActor::new(
        Vec3::ZERO,
        0.0,
        &mut game.vfs,
        0,
        Some(1),
        Vec::new(),
        Vec::new(),
    );
    actor.camera_bind_height = bind;
    actor.set_scale(1.0);
    game.player.player_actor = Some(actor);

    // CG01 ステージ 0 / 5 で若年状態へ入る (幼児区間の確立)。
    for stage in [0u16, 5] {
        let src = stage_script(&game.master_context, CG01, stage);
        let _ = game.vm.execute_result_script(&src, None);
    }
    let _ = game.apply_player_age_state();

    // CG01 ステージ 100 の実文から SetScale 1 と SetPCToddler 0 の行を
    // 実行する (CG02 開始時点の状態: 若年のまま、幼児解除、等倍)。
    // 行単位の実行が原典の文単位実行と一致する点は同ファイルの
    // AgeRace 行の扱いと同じ。
    let src = stage_script(&game.master_context, CG01, 100);
    assert!(!src.is_empty(), "CG01 ステージ 100 の実文が無い");
    for line in src.lines() {
        let t = line.trim().to_lowercase();
        if t.starts_with("player.setscale") || t.starts_with("setpctoddler") {
            let _ = game.vm.execute_result_script(line, None);
        }
    }
    let _ = game.apply_player_age_state();
    let actor = game.player.player_actor.as_ref().unwrap();
    assert!(actor.young && !actor.toddler);
    assert_eq!(actor.effective_race, Some(CAUCASIAN_CHILD));
    assert!(
        (actor.script_scale - 1.0).abs() < 1e-6,
        "CG02 では SetScale は等倍: {}",
        actor.script_scale
    );
    assert!(
        (actor.race_scale - 0.8).abs() < 1e-6,
        "種族係数は子供種族 DATA の身長 0.8: {}",
        actor.race_scale
    );
    assert!(
        (actor.camera_height - bind * 0.8).abs() < 0.05,
        "CG02 の目線の高さは バインド Z × 0.8 ≒ 94.4: {}",
        actor.camera_height
    );
}
