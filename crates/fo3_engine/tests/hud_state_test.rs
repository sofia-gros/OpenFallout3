//! HUD 状態配線 (S-HUD-1) の本番経路リグレッション (2026-12-16)。
//!
//! 実データ (Fallout3.esm) + 本番のクエスト進行経路
//! (`ScriptVm::set_stage` → `GameState::update_scripts`) で:
//! - クエストのステージ変化が、ログだけでなく殻向けの通知キュー
//!   (`HudNotificationQueue`) へ表示順で届くこと。
//! - 体力 / AP の HUD 供給値 (`player_vitals`) が、本番スクリプト
//!   経路 (DamageActorValue / RestoreActorValue / SetActorValue) で
//!   AV ストアを動かした結果と一致すること。
//!
//! 実データが無い環境では graceful skip する。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_vfs::VfsManager;
use glam::Vec3;

use fo3_engine::hud_state::{player_vitals, HudNotificationQueue};
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const PLAYER: FormId = FormId(0x14);

fn build_game() -> Option<GameState> {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ");
        return None;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let mut vfs = VfsManager::new();
    let anim =
        fo3_engine::anim::AnimState::new(&GameTarget::Cell("Vault101d".to_string()), &mut vfs);
    let player = fo3_engine::player::PlayerController::new(
        1.0,
        Vec3::new(-5275.8867, -7148.175, 7542.536 + 64.0),
        fo3_physics::RapierPhysicsWorld::new(),
    );
    Some(GameState {
        vm,
        dispatcher,
        master_context: Arc::new(master),
        vfs,
        data_dir: ESM_DIR.to_string(),
        nav_graph: fo3_navigation::NavGraph::new(),
        markers: HashMap::new(),
        markers_by_cell: HashMap::new(),
        refrs_by_cell: HashMap::new(),
        screen_fade_color: [0.0, 0.0, 0.0, 1.0],
        screen_fade_alpha: 0.0,
        frame_count: 0,
        ai: fo3_engine::ai::AiManager::new(),
        combat,
        inventory: fo3_engine::inventory::PlayerInventory::new(),
        interactables: Vec::new(),
        focused_interactable: None,
        refr_bindings: HashMap::new(),
        animators: HashMap::new(),
        player,
        anim,
        streamer: None,
        stream_loader: None,
        sound_engine: fo3_engine::sound::SoundEngine::new(),
        music_manager: fo3_engine::music::MusicManager::new(),
        radio_manager,
        chargen_menu: fo3_engine::chargen_menu::ChargenMenu::new(),
        current_cell: None,
    })
}

/// クエストのステージ変化が殻向け通知キューへ表示順で届く。
#[test]
fn quest_stage_change_produces_hud_notifications_in_order() {
    let Some(mut game) = build_game() else { return };
    let master = game.master_context.clone();

    // 目標表示 (SetObjectiveDisplayed) を結果スクリプトに持ち、
    // ShowMessage を含まないクエストを実データから決定的に選ぶ
    // (Pip-Boy 配線テストと同じ選定規則)。
    let mut candidates: Vec<(FormId, u16)> = Vec::new();
    for (fid, q) in &master.quest_map {
        if q.name.is_empty() || q.objectives.is_empty() {
            continue;
        }
        for stage in &q.stages {
            if let Some(src) = &stage.script_source {
                let lower = src.to_ascii_lowercase();
                if lower.contains("setobjectivedisplayed") && !lower.contains("showmessage") {
                    candidates.push((*fid, stage.index));
                }
            }
        }
    }
    candidates.sort();
    let (quest_id, stage_index) = candidates
        .first()
        .copied()
        .expect("SetObjectiveDisplayed を持つクエストが実データにあること");

    // 本番経路: VM のステージ設定 → スクリプトフレームで結果を進める。
    game.vm.set_stage(quest_id, stage_index as u32);
    for _ in 0..30 {
        game.update_scripts(0.1);
    }

    let mut queue = HudNotificationQueue::default();
    game.collect_hud_notifications(&mut queue);
    let news = queue.drain_new();
    assert!(
        !news.is_empty(),
        "ステージ変化で通知が 1 件以上キューへ届くこと"
    );
    assert!(
        news[0].text.starts_with("[Quest Started]"),
        "先頭はクエスト開始通知: {:?}",
        news[0].text
    );
    // 目標追加通知がある場合は開始通知より後ろ (表示順の保存)。
    if let Some(pos) = news
        .iter()
        .position(|n| n.text.starts_with("[Objective Added]"))
    {
        assert!(pos > 0, "目標追加は開始通知の後: {:?}", news);
    }
    // フレームスタンプは投入順に単調。
    assert!(
        news.windows(2)
            .all(|w| w[0].enqueued_frame <= w[1].enqueued_frame),
        "フレームスタンプが単調であること"
    );

    // 2 回目の回収は空 (drain 済み)。
    game.collect_hud_notifications(&mut queue);
    assert!(queue.is_empty(), "回収済みの通知は再送されないこと");

    // クエスト完了も同じキューへ届く。
    game.vm.quest_manager.complete_quest(quest_id);
    game.collect_hud_notifications(&mut queue);
    let news = queue.drain_new();
    assert!(
        news.iter()
            .any(|n| n.text.starts_with("[Quest Completed]")),
        "完了通知が届くこと: {:?}",
        news
    );
}

/// 体力 / AP の HUD 供給値が、本番スクリプト経路で動かした
/// AV ストアの現在値と一致する。
#[test]
fn vitals_follow_av_store_after_damage_and_heal() {
    let Some(mut game) = build_game() else { return };

    // 初期状態: 体力は満タン規約 (未記録 = 100/100)、部位は全て 100。
    let v = player_vitals(&game);
    assert_eq!(v.hp_current, 100.0);
    assert_eq!(v.hp_max, 100.0);
    assert!(v.limb_condition.iter().all(|c| *c == 100.0));

    // AP 最大値は GMST 式 (敏捷未記録 = 0 なら基礎値そのまま)。
    let k = fo3_esm::actor_values::AvFormulaConstants::from_gmst(
        &game.master_context.gmst_map,
    );
    assert!(
        (v.ap_max - k.action_points_base).abs() < 0.01,
        "AP 最大値の基礎: {} vs {}",
        v.ap_max,
        k.action_points_base
    );
    assert_eq!(v.ap_current, v.ap_max, "AP 未記録 = 最大値");

    // 本番スクリプト経路で被ダメージ (テキスト経路は locals
    // ミラーへ書く。汎用既定 50 から 30 引かれて 20 になる)。
    let dmg = vec!["DamageActorValue Health 30".to_string()];
    game.vm.execute_block(&dmg, Some(PLAYER)).expect("damage");
    let v = player_vitals(&game);
    assert_eq!(v.hp_current, 20.0, "被ダメージが HUD 供給値へ届く");

    // 回復 (RestoreActorValue は base まで。base 未記録 = 50)。
    let heal = vec!["RestoreActorValue Health 10".to_string()];
    game.vm.execute_block(&heal, Some(PLAYER)).expect("heal");
    let v = player_vitals(&game);
    assert_eq!(v.hp_current, 30.0, "回復が HUD 供給値へ届く");

    // SCDA 経路のストア (actor_values_by_index) が優先される。
    game.vm
        .actor_values_by_index
        .entry(PLAYER)
        .or_default()
        .insert(16, 77.0);
    let v = player_vitals(&game);
    assert_eq!(v.hp_current, 77.0, "index ストア側の値が優先される");

    // 敏捷を本番経路で立てると AP 最大値が GMST 式どおり動く。
    let set_agi = vec!["SetActorValue Agility 7".to_string()];
    game.vm.execute_block(&set_agi, Some(PLAYER)).expect("set agi");
    let v = player_vitals(&game);
    let expected_ap_max = k.action_points_base + k.action_points_mult * 7.0;
    assert!(
        (v.ap_max - expected_ap_max).abs() < 0.01,
        "AP 最大値の GMST 式: {} vs {}",
        v.ap_max,
        expected_ap_max
    );
    assert_eq!(v.ap_current, v.ap_max, "AP 未記録の間は最大値に追随");

    // AP 現在値を index ストアへ書けばその値になる。
    game.vm
        .actor_values_by_index
        .entry(PLAYER)
        .or_default()
        .insert(12, 5.0);
    let v = player_vitals(&game);
    assert_eq!(v.ap_current, 5.0);

    // 部位状態 (左移動 = AV 29) も index ストアから届く。
    game.vm
        .actor_values_by_index
        .entry(PLAYER)
        .or_default()
        .insert(29, 40.0);
    let v = player_vitals(&game);
    assert_eq!(v.limb_condition[4], 40.0, "左移動の状態");
    assert_eq!(v.limb_condition[0], 100.0, "他部位は未記録 = 100");
}
