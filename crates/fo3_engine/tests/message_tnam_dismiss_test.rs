//! ボタン無しメッセージの TNAM 自動消去 (S16-TUTORIAL-HEAL
//! 残存 (2)) を、本番フレーム経路で固定する回帰テスト。
//!
//! 経路: 実機のニューゲーム供給 (tutorial_heal_real_path_test と
//! 同じ構築) で体力を落とし、実スクリプト CGTutorialSCRIPT の
//! GameMode ブロックが ShowMessage する CGTutorialHeal
//! (MESG 0x000ABC59、TNAM = 10 秒・ボタン無し) を実際に開く。
//! その後、本番の毎フレーム節 (AI 更新 → `update_scripts` →
//! `update_message_timer`、殻の GameSession::update が組む順序)
//! を回し、次を検証する:
//!
//! - 表示中は MenuMode (open_menu_type = Some(0)) でゲーム時計が
//!   止まる。
//! - 入力なしで MenuMode 経過 10 秒 (TNAM) に達すると自動消去
//!   され、GetButtonPressed は未押下 (None) のまま。
//! - キューの後続に積んだボタン付きメッセージ
//!   (CG00ChooseSexMessage 0x0005AD5C、TNAM 無し) は繰り上がって
//!   先頭になってもタイマーでは消えない。
//!
//! 実 ESM が無い環境ではスキップする (他テストと同じ方式)。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_engine::interact::{InteractableKind, InteractableObject};
use fo3_engine::message_timer::MessageTimer;
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;
use fo3_esm::{EsmMasterContext, EsmReader, FormId, LoadOrder};
use fo3_script::{EventDispatcher, ScriptVm};

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const CG00: FormId = FormId(0x0001F388);
const PLAYER: FormId = FormId(0x00000014);
/// CGTutorialHeal (MESG) の 16 進文字列 (SCDA の ShowMessage が
/// キューへ積む形式)。
const CG_TUTORIAL_HEAL: &str = "000ABC59";
/// CG00ChooseSexMessage (MESG) の 16 進文字列 (同上)。
const CG_CHOOSE_SEX: &str = "0005AD5C";
/// Health の AV インデックス (実データ AV 表で確定)。
const AV_HEALTH: u16 = 16;
/// 1 フレームの経過時間。0.25 は f32 で厳密に表せるため、
/// TNAM = 10 秒の境界 (40 フレーム) が誤差なく判定できる。
const DT: f32 = 0.25;

/// 実機のニューゲーム初期化と同じ手順で GameState を構築する。
/// (tutorial_heal_real_path_test の構築手順と同一。)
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

/// 本番フレーム節の順序 (AI 更新 → スクリプト節 → メッセージ
/// タイマー) で 1 フレーム進める。殻の GameSession::update が
/// GameState::update の後に update_message_timer を呼ぶ構成と
/// 同じ並び。
fn run_frame(game: &mut GameState, timer: &mut MessageTimer) {
    {
        let master = game.master_context.clone();
        let positions = HashMap::new();
        let nav = fo3_navigation::NavGraph::new();
        game.ai.update(&mut game.vm, &master, &nav, &positions);
    }
    game.update_scripts(DT);
    game.update_message_timer(timer, DT);
}

fn game_hour(game: &GameState) -> f32 {
    game.vm.globals.get("GameHour").copied().unwrap_or(0.0)
}

#[test]
fn tnam_message_auto_dismisses_and_buttoned_message_does_not() {
    let Some(mut game) = build_new_game_state() else {
        return;
    };
    let mut timer = MessageTimer::default();

    // 体力を落とした状態で実スクリプトが CGTutorialHeal を開く
    // まで本番フレームを回す。
    game.vm
        .actor_values_by_index
        .entry(PLAYER)
        .or_default()
        .insert(AV_HEALTH, 40.0);
    let mut opened = false;
    for _ in 0..200 {
        run_frame(&mut game, &mut timer);
        if game.vm.show_messages.first().map(|s| s.as_str()) == Some(CG_TUTORIAL_HEAL) {
            opened = true;
            break;
        }
    }
    assert!(
        opened,
        "実経路で CGTutorialHeal が先頭に開くこと (キュー: {:?})",
        game.vm.show_messages
    );

    // 表示中は MenuMode で、後続にボタン付きメッセージを積む
    // (ShowMessage が表示中に発行された場合のキュー意味論)。
    assert_eq!(game.open_menu_type(), Some(1001), "表示中は MessageMenu (1001)");
    game.vm.show_messages.push(CG_CHOOSE_SEX.to_string());
    let hour_at_open = game_hour(&game);

    // TNAM = 10 秒: 39 フレーム (出現フレームの 0.25 秒を含む
    // 蓄積で 9.75 秒相当) ではまだ開いている。
    for _ in 0..38 {
        run_frame(&mut game, &mut timer);
    }
    assert_eq!(
        game.vm.show_messages.first().map(|s| s.as_str()),
        Some(CG_TUTORIAL_HEAL),
        "TNAM 到達前は自動消去されない (キュー: {:?})",
        game.vm.show_messages
    );

    // 40 フレーム目で 10 秒に到達し、入力なしで自動消去される。
    run_frame(&mut game, &mut timer);
    run_frame(&mut game, &mut timer);
    assert_eq!(
        game.vm.show_messages.first().map(|s| s.as_str()),
        Some(CG_CHOOSE_SEX),
        "TNAM 到達で CGTutorialHeal が消え、後続が繰り上がる (キュー: {:?})",
        game.vm.show_messages
    );
    assert!(
        game.vm.last_button_pressed.get().is_none(),
        "自動消去はボタン押下として数えない (GetButtonPressed は未押下)"
    );

    // ボタン付きメッセージはタイマーでは消えない (30 秒回す)。
    for _ in 0..120 {
        run_frame(&mut game, &mut timer);
    }
    assert_eq!(
        game.vm.show_messages.first().map(|s| s.as_str()),
        Some(CG_CHOOSE_SEX),
        "ボタン付きメッセージは TNAM タイマーで消えない"
    );
    assert_eq!(game.open_menu_type(), Some(1001), "引き続き MessageMenu (1001)");

    // メッセージ表示中ずっとゲーム時計は止まったまま。
    assert_eq!(
        game_hour(&game),
        hour_at_open,
        "MenuMode 中はゲーム時計が進まない"
    );
}
