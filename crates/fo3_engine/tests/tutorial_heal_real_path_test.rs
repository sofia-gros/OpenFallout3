//! チュートリアル回復メッセージ (CGTutorialHeal) の誤発火を、
//! 実機のニューゲーム供給経路そのもので固定する回帰テスト。
//!
//! 背景: 2026-12-16 の実機撮影 (evidence/2026-12-16) で、ビルド
//! a2f2a95 のニューゲーム開始直後に「YOUR HEALTH IS LOW...」
//! (MESG CGTutorialHeal, 0x000ABC59) のモーダルが白画面の上に
//! 表示され保持されることを確認した。同一セッションのログには
//! CGTutorial のステージ変化も ShowMessage の記録も無い。
//!
//! 機構: CGTutorialSCRIPT (SCPT 0x00059C86) の GameMode には
//! ステージを介さず直接 ShowMessage する分岐があり、その唯一の
//! ガード `player.getHealthPercentage < .5` が、SCDA 未実装だった
//! GetHealthPercentage (fn 431) のシーム値 0.0 で常に成立して
//! いた。ShowMessage (fn 89) の SCDA アームは無言で
//! `vm.show_messages` へ積むため、ログに痕跡が残らない。
//!
//! 供給経路の再現方法は step16c_real_path_cgtutorial_test と同じ
//! (ロードオーダー全 ESM のマージ、セルスクリプトのアタッチ、
//! AI 登録、CG00 ステージ 0、AI 更新 -> GameMode ディスパッチ)。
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
const CG00: FormId = FormId(0x0001F388);
const PLAYER: FormId = FormId(0x00000014);
/// CGTutorialHeal (MESG) の FormID の 16 進文字列 (SCDA の
/// ShowMessage がキューへ積む形式)。
const CG_TUTORIAL_HEAL: &str = "000ABC59";
/// Health の AV インデックス (実データ AV 表で確定)。
const AV_HEALTH: u16 = 16;

/// 実機のニューゲーム初期化と同じ手順で GameState を構築する。
/// (step16c_real_path_cgtutorial_test の構築手順と同一。)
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
fn heal_tutorial_is_not_shown_on_the_real_new_game_path() {
    let Some(mut game) = build_new_game_state() else {
        return;
    };
    // 無傷の新生児 (どの AV も記録されていない) で実機経路を
    // 回しても、回復チュートリアルはキューに入らない。
    run_frames(&mut game, 30);
    assert!(
        !game
            .vm
            .show_messages
            .iter()
            .any(|m| m == CG_TUTORIAL_HEAL),
        "実機経路で CGTutorialHeal が表示されてはいけない (キュー: {:?})",
        game.vm.show_messages
    );
    // モーダルが開いていないこと (MenuMode 凍結にならないこと)。
    assert!(
        game.open_menu_type().is_none(),
        "メッセージモーダルが開いたままになってはいけない"
    );
}

#[test]
fn heal_tutorial_is_shown_on_the_real_path_when_health_is_low() {
    let Some(mut game) = build_new_game_state() else {
        return;
    };
    // 体力が実際に低下した状態では正典どおり表示される。
    game.vm
        .actor_values_by_index
        .entry(PLAYER)
        .or_default()
        .insert(AV_HEALTH, 40.0);
    run_frames(&mut game, 30);
    assert!(
        game.vm
            .show_messages
            .iter()
            .any(|m| m == CG_TUTORIAL_HEAL),
        "体力低下時は実機経路でも CGTutorialHeal が表示されること (キュー: {:?})",
        game.vm.show_messages
    );
}
