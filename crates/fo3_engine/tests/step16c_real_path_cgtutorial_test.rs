//! Step 16C 回帰テスト: CGTutorial ステージ 210 の発火判定を、
//! 裸の ScriptVm ではなく実機のニューゲーム供給経路そのもので固定する。
//!
//! 背景: Step 16B (d1c1f16) は SCDA の GetActorValue 読み取りで
//! 未記録の部位コンディション AV (25..=31) を 100 (無傷) と読むよう
//! 是正し、裸 VM のテストで固定した。実機ビルド 9831e2a の
//! セッションログ (evidence/2026-12-15/fo3_game-owner-run4.log、
//! 13:04:53 開始セッション) でも発火が消えていることを確認済みだが、
//! 本テストはその実機経路をヘッドレスで再現し、将来エンジン側の
//! AV 供給 (アクター初期化 / フレーム同期) が部位コンディションを
//! 0 で記録し始めた場合に即座に検出できるようにする。
//!
//! 再現する供給経路 (fo3_game/src/app/init.rs + fo3_engine/src/update.rs):
//!   1. ロードオーダー全 6 ESM のマージ済みコンテキスト
//!   2. ScriptVm 初期化 + 全スクリプト登録
//!   3. Vault101d の配置から interactables を構築し
//!      `setup_scripts_for_cell` でセルスクリプトをアタッチ
//!   4. アクターを AiManager へ登録
//!   5. ニューゲーム初期化 `set_stage(CG00, 0)` (テキスト経路)
//!   6. フレーム順: AiManager::update -> GameMode ディスパッチ
//!
//! 正典: CGTutorialSCRIPT (SCPT 0x00059C86) の GameMode 分岐は
//! 部位コンディション AV (BPTD 0x0000001C の BPND が割り当てる
//! 25..=30、百分率で 100 = 無傷) のいずれかが `<= 0` のときだけ
//! `setstage CGTutorial 210` する。ステージ 210 を設定できるのは
//! このスクリプトだけである (全スクリプト SCTX のセンサスで確認)。
//!
//! 実 ESM が無い環境ではスキップする (他テストと同じ方式)。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_engine::interact::{InteractableKind, InteractableObject};
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;
use fo3_esm::{EsmMasterContext, EsmReader, FormId, LoadOrder};
use fo3_script::{EventDispatcher, GameEvent, ScriptVm};

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const CG_TUTORIAL: FormId = FormId(0x00059C85);
const CG00: FormId = FormId(0x0001F388);
const PLAYER: FormId = FormId(0x00000014);
/// LeftMobilityCondition の AV インデックス (実データ AV 表で確定)。
const AV_LEFT_MOBILITY_CONDITION: u16 = 29;

/// 実機のニューゲーム初期化と同じ手順で GameState を構築する。
fn build_new_game_state() -> Option<GameState> {
    let dir = Path::new(ESM_DIR);
    if !dir.join("Fallout3.esm").exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", dir);
        return None;
    }
    let order = LoadOrder::discover(dir).expect("load order discover");
    let master = EsmMasterContext::load_from_load_order(&order).expect("load merged");

    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let mut vfs = fo3_vfs::VfsManager::new();
    let anim = fo3_engine::anim::AnimState::new(
        &GameTarget::Cell("Vault101d".to_string()),
        &mut vfs,
    );
    let player = fo3_engine::player::PlayerController::new(
        1.0,
        glam::Vec3::ZERO,
        fo3_physics::RapierPhysicsWorld::new(),
    );
    let mut game = GameState {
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
        screen_fade_alpha: 1.0,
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
    };

    // ローダーが Vault101d の配置 (REFR/ACHR) から作る interactables を
    // 同じセル走査で再現する (setup_scripts_for_cell のアタッチ対象)。
    {
        let esm_path = dir.join("Fallout3.esm");
        let mut reader = EsmReader::open(&esm_path).expect("open esm");
        let cells = reader
            .find_cell_and_neighbors("Vault101d", 0)
            .expect("cell scan")
            .expect("Vault101d が見つかること");
        let mut objs = Vec::new();
        for (_, refrs, _) in cells {
            for refr in refrs {
                let is_actor = game.master_context.npc_map.contains_key(&refr.base_object)
                    || game.master_context.creature_map.contains_key(&refr.base_object);
                let kind = if is_actor {
                    InteractableKind::Actor {
                        form_id: refr.form_id.0,
                        base_form_id: refr.base_object.0,
                        is_dead: false,
                    }
                } else {
                    InteractableKind::Item {
                        form_id: refr.form_id.0,
                    }
                };
                objs.push(InteractableObject {
                    cell_id: None,
                    form_id: refr.form_id.0,
                    base_id: refr.base_object.0,
                    edid: refr.edid.clone(),
                    name: String::new(),
                    position: glam::Vec3::ZERO,
                    height: 0.0,
                    radius: 0.0,
                    kind,
                });
            }
        }
        game.interactables = objs;
    }

    // セルスクリプト登録 -> アクターの AI 登録 -> CG00 ステージ 0。
    game.setup_scripts_for_cell("Vault101d", &[]);
    let actor_list: Vec<(u32, u32)> = game
        .interactables
        .iter()
        .filter_map(|o| match o.kind {
            InteractableKind::Actor {
                form_id,
                base_form_id,
                ..
            } => Some((form_id, base_form_id)),
            _ => None,
        })
        .collect();
    for (fid, base) in &actor_list {
        let master = game.master_context.clone();
        game.ai.register_actor(FormId(*fid), FormId(*base), &master);
    }
    game.vm.set_stage(CG00, 0);
    Some(game)
}

/// 実機フレーム順 (AI 更新 -> GameMode ディスパッチ) で進める。
fn run_frames(game: &mut GameState, frames: u32) {
    for _ in 0..frames {
        game.vm.delta_time = 0.1;
        {
            let master = game.master_context.clone();
            let positions = HashMap::new();
            let nav = fo3_navigation::NavGraph::new();
            game.ai.update(&mut game.vm, &master, &nav, &positions);
        }
        game.dispatcher.push_event(GameEvent::GameMode);
        game.dispatcher
            .process_queue(&mut game.vm)
            .expect("process queue");
    }
}

#[test]
fn cgtutorial_does_not_jump_to_210_on_the_real_new_game_path() {
    let Some(mut game) = build_new_game_state() else {
        return;
    };
    assert!(
        game.vm.quest_manager.is_quest_running(CG_TUTORIAL),
        "CGTutorial は開始時有効 (QUST DATA bit0) であること"
    );
    run_frames(&mut game, 5);
    // 実機経路の供給では、部位コンディション AV (25..=31) が
    // 0 以下で記録されていてはならない (記録自体が無いのが現行の
    // 正しい状態。将来供給が追加されても値は正でなければならない)。
    if let Some(map) = game.vm.actor_values_by_index.get(&PLAYER) {
        for av in 25..=31u16 {
            if let Some(v) = map.get(&av) {
                assert!(
                    *v > 0.0,
                    "部位コンディション AV {} が実機経路で {} として記録されている",
                    av, v
                );
            }
        }
    }
    assert_ne!(
        game.vm.get_stage(CG_TUTORIAL),
        210,
        "無傷のプレイヤーでステージ 210 へ跳んではいけない"
    );
    assert!(
        !game.vm.quest_manager.get_stage_done(CG_TUTORIAL, 210),
        "ステージ 210 が到達済みになってはいけない"
    );
}

#[test]
fn cgtutorial_jumps_to_210_on_the_real_path_when_a_limb_is_crippled() {
    let Some(mut game) = build_new_game_state() else {
        return;
    };
    // 左脚が実際に負傷不能化した状態 (コンディション AV = 0 が
    // ストアに記録されている) では、正典どおりステージ 210 へ進む。
    // このケースが発火すること自体が、実機経路ハーネスの中で
    // CGTutorialSCRIPT の GameMode が実際に評価されている証拠になる。
    game.vm
        .actor_values_by_index
        .entry(PLAYER)
        .or_default()
        .insert(AV_LEFT_MOBILITY_CONDITION, 0.0);
    run_frames(&mut game, 5);
    assert!(
        game.vm.quest_manager.get_stage_done(CG_TUTORIAL, 210),
        "部位が実際に 0 ならステージ 210 へ進むこと (現在ステージ: {})",
        game.vm.get_stage(CG_TUTORIAL)
    );
}
