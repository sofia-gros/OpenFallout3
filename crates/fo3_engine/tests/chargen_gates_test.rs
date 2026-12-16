//! キャラメイク系ゲートの回帰テスト: 性別選択メッセージ・名前入力・
//! キャラメイク画面が「入力なしでは進まず、実入力でのみ確定する」
//! ことを、本番ループと同じ駆動経路 (`ChargenMenu::poll_events` →
//! `GameState::update_scripts`) で固定する。
//!
//! オーナー実機 (2026-12-15, build b0dd9f1) の不具合: 3 つのゲート
//! すべてでメニューが開いた直後にステージが進み、性別は自動で男性、
//! 名前は空、顔作成は未操作のまま通過した。
//!
//! 原因: 本番ループがメニュー表示中も GameMode を毎フレーム
//! ディスパッチしていた。原典ではメニュー表示中は MenuMode のみが
//! 走り GameMode とゲーム時計は止まる。CG00SCRIPT (SCPT
//! 0x0003A17C) のゲートはこの一時停止が契約:
//! - ステージ 20→22 はタイマー駆動。性別選択はタイマーと独立した
//!   `chooseSex` ポーリング (GetButtonPressed) でのみ確定する。
//! - 名前入力・キャラメイクもメニューが閉じるまで後段へ進まない。
//!   ShowRaceMenu 中の 60→61 は MenuMode ブロックが担う。
//!
//! なお実機では CGTutorial 等の無関係なポップアップも表示キューに
//! 入る (ボタンの無いメッセージは決定キーで閉じるのが本番入力
//! 経路)。ゲート対象以外のメッセージはプレイヤーが捌くものとして
//! テスト内でも閉じながら駆動する。
//!
//! 実 ESM が無い環境ではスキップする (既存テストと同じ方式)。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_vfs::VfsManager;
use glam::Vec3;

use fo3_engine::chargen_menu::ChargenMode;
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const CG00: FormId = FormId(0x0001F388);
const CG00_SCRIPT: FormId = FormId(0x0003A17C);
const CHOOSE_SEX_MESSAGE_HEX: &str = "0005AD5C";
const DT: f32 = 0.5;

/// 実 ESM のマスター文脈で GameState を構築する (17C テストと同じ形)。
fn build_game() -> Option<GameState> {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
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
    let anim = fo3_engine::anim::AnimState::new(
        &GameTarget::Cell("Vault101d".to_string()),
        &mut vfs,
    );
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
        data_dir: String::new(),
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

/// 本番ループのスクリプト関連の順序 (0.4 ポーリング → スクリプト節)
/// でフレームを回す。
fn run_frames(game: &mut GameState, frames: u32) {
    for _ in 0..frames {
        game.chargen_menu.poll_events(&mut game.vm);
        game.update_scripts(DT);
    }
}

/// ゲート対象 (性別選択メッセージ) 以外のポップアップを、プレイヤーが
/// 閉じる操作 (window_input のボタなしメッセージ閉じと同じく先頭を
/// 取り除く。ボタン押下の通知はしない) で捌きながらフレームを回す。
fn run_frames_click_through(game: &mut GameState, frames: u32) {
    for _ in 0..frames {
        if let Some(front) = game.vm.show_messages.first() {
            if front != CHOOSE_SEX_MESSAGE_HEX {
                game.vm.show_messages.remove(0);
            }
        }
        run_frames(game, 1);
    }
}

fn quest_var(game: &GameState, name: &str) -> f64 {
    let slot = game.vm.scripts[&CG00_SCRIPT]
        .local_vars
        .iter()
        .find(|v| v.name.eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("変数 {} が CG00SCRIPT に無い", name))
        .index as u16;
    game.vm
        .scda_instances
        .get(&(CG00_SCRIPT, CG00))
        .map(|inst| inst.get(slot).as_num())
        .unwrap_or(f64::NAN)
}

fn stage(game: &GameState) -> u32 {
    game.vm.get_stage(CG00)
}

#[test]
fn sex_choice_message_holds_until_a_real_button_press() {
    let Some(mut game) = build_game() else { return };

    // ステージ 18 (Result Script がタイマーを再装填する) から開始。
    // 無関係なポップアップ (CGTutorialHeal 等) は捌きながら進める。
    game.vm.set_stage(CG00, 18);
    run_frames_click_through(&mut game, 30);
    assert_eq!(stage(&game), 20, "タイマー満了でステージ 20 へ進むこと");
    assert_eq!(quest_var(&game, "chooseSex"), 1.0);
    assert_eq!(
        game.vm.show_messages.first().map(|s| s.as_str()),
        Some(CHOOSE_SEX_MESSAGE_HEX),
        "性別選択メッセージが先頭に表示されていること: {:?}",
        game.vm.show_messages
    );
    assert_eq!(game.open_menu_type(), Some(0), "メッセージ表示中は MenuMode");

    // 入力なしで回しても、ステージも選択も一切進まない。
    run_frames(&mut game, 40);
    assert_eq!(stage(&game), 20, "メッセージ表示中はステージが進まないこと");
    assert_eq!(quest_var(&game, "chooseSex"), 1.0, "未選択のまま保持されること");
    assert!(!game.vm.player_is_female, "勝手に性別が確定しないこと");
    assert_eq!(
        game.vm.show_messages.first().map(|s| s.as_str()),
        Some(CHOOSE_SEX_MESSAGE_HEX),
        "メッセージが勝手に閉じないこと"
    );

    // 本番入力経路 (window_input) と同じ操作: 先頭メッセージを取り除き、
    // ボタン 1 (Girl) の押下を VM へ通知する。
    let front = game.vm.show_messages.remove(0);
    assert_eq!(front, CHOOSE_SEX_MESSAGE_HEX);
    game.vm.set_button_pressed(1);
    run_frames(&mut game, 4);
    assert_eq!(quest_var(&game, "chooseSex"), 2.0, "実入力で選択が確定すること");
    assert!(game.vm.player_is_female, "ボタン 1 で女性になること");

    // メニューが閉じた後はタイマーが再開し、ステージ 22 へ進む。
    run_frames_click_through(&mut game, 40);
    assert_eq!(stage(&game), 22, "確定後は通常のタイマー連鎖が再開すること");
}

#[test]
fn name_input_holds_until_confirmed() {
    let Some(mut game) = build_game() else { return };

    game.vm.set_stage(CG00, 38);
    run_frames_click_through(&mut game, 40);
    assert_eq!(stage(&game), 40, "タイマー満了でステージ 40 へ進むこと");
    assert!(
        matches!(game.chargen_menu.mode, ChargenMode::NameInput { .. }),
        "名前入力ダイアログが開いていること: {:?}",
        game.chargen_menu.mode
    );
    // メニュー種別は fo3_ui TextEditMenuState の実証定数 1051
    // (旧値 1011 は未同定の仮値だった。2026-12-16 GUI レーン是正)。
    assert_eq!(game.open_menu_type(), Some(1051));

    // 入力なしではステージも名前も一切進まない。
    run_frames(&mut game, 40);
    assert_eq!(stage(&game), 40, "名前入力中はステージが進まないこと");
    assert_eq!(game.chargen_menu.player_name, "", "名前が勝手に確定しないこと");
    assert!(game.chargen_menu.is_active(), "ダイアログが開いたままであること");

    // 本番入力経路 (handle_chargen_char / handle_chargen_key) が呼ぶ
    // メニュー操作そのもので入力する: 既定名を消し、"Ava" と打って
    // Enter で確定する。
    for _ in 0..5 {
        game.chargen_menu.input_backspace();
    }
    for c in "Ava".chars() {
        assert!(game.chargen_menu.push_input_char(c));
    }
    game.chargen_menu.input_confirm_name();
    assert_eq!(game.chargen_menu.player_name, "Ava");
    assert!(!game.chargen_menu.is_active(), "確定でダイアログが閉じること");

    // 閉じた後はタイマーが再開し、ステージ 42 へ進む。
    run_frames_click_through(&mut game, 40);
    assert_eq!(stage(&game), 42, "確定後は通常のタイマー連鎖が再開すること");
}

#[test]
fn race_sex_menu_holds_until_done() {
    let Some(mut game) = build_game() else { return };

    game.vm.set_stage(CG00, 60);
    run_frames(&mut game, 12);
    assert!(
        matches!(game.chargen_menu.mode, ChargenMode::RaceSex { .. }),
        "キャラメイク画面が開いていること: {:?}",
        game.chargen_menu.mode
    );
    // メニュー種別は fo3_ui RaceSexMenuState の実証定数 1036
    // (旧値 1007 は LoadingMenu の定数だった。2026-12-16 GUI
    // レーン是正。Vault101ExitScript の `Begin MenuMode 1036` が
    // 実データ側の裏付け)。
    assert_eq!(game.open_menu_type(), Some(1036));
    // メニュー表示中の進行は MenuMode ブロック (60→61) が担う。
    assert_eq!(stage(&game), 61, "MenuMode ブロックでステージ 61 へ進むこと");

    // 入力なしでは GameMode のタイマー連鎖 (61→62) は発火しない。
    run_frames(&mut game, 40);
    assert_eq!(stage(&game), 61, "キャラメイク中はステージが進まないこと");
    assert!(game.chargen_menu.is_active(), "画面が開いたままであること");
    assert!(!game.vm.player_is_female, "未確定の性別が VM へ出ないこと");

    // 本番入力経路が呼ぶメニュー操作: Sex 項目で値を切り替え (女性)、
    // カーソルを [DONE] へ送って Enter で確定する。
    game.chargen_menu.value_right();
    game.chargen_menu.cursor_down();
    game.chargen_menu.cursor_down();
    game.chargen_menu.cursor_down();
    game.chargen_menu.activate(&mut game.vm);
    assert!(!game.chargen_menu.is_active(), "確定で画面が閉じること");
    assert!(game.vm.player_is_female, "確定した性別が VM へ反映されること");

    // 閉じた後はタイマー連鎖が再開し、61 から先へ進む。
    run_frames_click_through(&mut game, 40);
    assert!(
        stage(&game) >= 62,
        "確定後はステージが先へ進むこと (現在 {})",
        stage(&game)
    );
}
