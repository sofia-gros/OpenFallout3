//! ポーズメニュー (PauseMenu、S-GUI-24) のヘッドレス検証。
//!
//! 実データ (Fallout - Misc.bsa / Fallout - Textures.bsa /
//! Fallout3.esm) を使い、GPU を介さずに次を検証する:
//!
//! 1. 提示器が出荷 `menus/options/pause_menu.xml` を評価し、
//!    5 ボタンが XML の並び (間隔 60) で描かれ、各ボタンの
//!    `_string` が文字列テーブルの値へ解決すること。
//! 2. ゲームプレイ中にポーズを開くと `open_menu_type` が
//!    MenuMode を返し、`update_scripts` を回してもゲーム時計が
//!    進まないこと (閉じている間は進むこと)。
//! 3. メニューの Save 項目から辿る Step 6 のセーブ経路
//!    (`GameState::quick_save`) で書いたセーブが、同経路の
//!    ロード (`quick_load`) で復元できること。

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use fo3_engine::types::GameTarget;
use fo3_engine::GameState;
use fo3_esm::{EsmMasterContext, EsmReader};
use fo3_render::menu_tile::DrawItem;
use fo3_render::TextBatch;
use fo3_script::ScriptVm;
use fo3_vfs::VfsManager;
use winit::keyboard::KeyCode;

use crate::pause_menu::{handle_pause_key, PauseAction, PauseMenuState};
use crate::pause_presenter::PausePresenter;

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";
const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const W: f32 = 1280.0;
const H: f32 = 720.0;

fn load_vfs() -> Option<VfsManager> {
    let misc = format!("{DATA_DIR}/Fallout - Misc.bsa");
    let textures = format!("{DATA_DIR}/Fallout - Textures.bsa");
    if !std::path::Path::new(&misc).exists() || !std::path::Path::new(&textures).exists() {
        eprintln!("skip: game-data BSA not present");
        return None;
    }
    let mut vfs = VfsManager::new();
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&misc).expect("misc bsa"));
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&textures).expect("textures bsa"));
    Some(vfs)
}

fn load_ctx() -> Option<EsmMasterContext> {
    if !std::path::Path::new(ESM_PATH).exists() {
        eprintln!("skip: Fallout3.esm not present");
        return None;
    }
    let mut reader = EsmReader::open(ESM_PATH).expect("open esm");
    Some(EsmMasterContext::load_from_reader(&mut reader).expect("load master"))
}

/// 最小の実データ GameState (fo3_engine の interact テストの
/// build_game と同じ組み立て)。
fn build_game(master: EsmMasterContext) -> GameState {
    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let mut vfs = VfsManager::new();
    let anim = fo3_engine::anim::AnimState::new(&GameTarget::Cell("Megaton".into()), &mut vfs);
    let player = fo3_engine::player::PlayerController::new(
        1.0,
        glam::Vec3::ZERO,
        fo3_physics::RapierPhysicsWorld::new(),
    );
    GameState {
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
    }
}

/// 経過ゲーム日数 (時計の単調な読み)。
fn days_passed(game: &GameState) -> f32 {
    game.vm
        .globals
        .get("GameDaysPassed")
        .copied()
        .unwrap_or(0.0)
}

#[test]
fn pause_presenter_renders_shipped_menu() {
    let Some(mut vfs) = load_vfs() else { return };
    let mut presenter = PausePresenter::new();
    let mut batch = TextBatch::default();
    let ok = presenter.render(0, false, &mut batch, &mut vfs, W, H);
    assert!(ok, "pause_menu.xml のタイル提示が成功すること");

    // 5 ボタンの _string が文字列表の値へ解決していること。
    for (name, expect) in [
        ("pause_continue_button", "Continue"),
        ("pause_save_button", "Save"),
        ("pause_load_button", "Load"),
        ("pause_settings_button", "Settings"),
        ("pause_quit_button", "Quit"),
    ] {
        let s = presenter.tile_trait_string(name, "_string", W, H);
        assert_eq!(s.as_deref(), Some(expect), "{name} の _string");
    }

    // ボタン列: XML の _spacing 60 で上から順に並ぶこと。
    let names = [
        "pause_continue_button",
        "pause_save_button",
        "pause_load_button",
        "pause_settings_button",
        "pause_quit_button",
    ];
    let mut prev_y = f32::MIN;
    for name in names {
        let b = presenter
            .tile_box(name, W, H)
            .unwrap_or_else(|| panic!("{name} の矩形が引けること"));
        assert!(
            b.rect[1] > prev_y,
            "{name} は前のボタンより下にあること (y={} <= {})",
            b.rect[1],
            prev_y
        );
        prev_y = b.rect[1];
    }
    // 配置ホットレクトの高さ = _spacing 60 × 子 5 = 300。
    let layout_h = presenter
        .tile_trait_num("pause_button_layout", "height", W, H)
        .expect("pause_button_layout の height");
    assert!(
        (layout_h - 300.0).abs() < 0.5,
        "pause_button_layout の高さは 300 (実測 {layout_h})"
    );

    // 各ボタンの矩形内にテキスト描画 (グリフ列) があること。
    for name in names {
        let b = presenter.tile_box(name, W, H).expect("button box");
        let has_text = presenter.draw_items().iter().any(|item| match item {
            DrawItem::Text { glyphs, .. } => glyphs.first().is_some_and(|g| {
                g.rect[0] >= b.rect[0] - 1.0
                    && g.rect[0] < b.rect[0] + b.rect[2]
                    && g.rect[1] >= b.rect[1] - 1.0
                    && g.rect[1] < b.rect[1] + b.rect[3] + 20.0
            }),
            _ => false,
        });
        assert!(has_text, "{name} の矩形内にラベルが描かれること");
    }
}

#[test]
fn pause_open_freezes_game_clock() {
    let Some(ctx) = load_ctx() else { return };
    let mut game = build_game(ctx);
    let mut state = PauseMenuState::new();

    // 閉じている間は時計が進む (前提の確認)。
    assert_eq!(game.open_menu_type(), None);
    let d0 = days_passed(&game);
    game.update_scripts(240.0);
    let d1 = days_passed(&game);
    assert!(
        d1 > d0 + 0.01,
        "ポーズ外ではゲーム時計が進むこと (実測 {d0} -> {d1})"
    );

    // ゲームプレイ中にポーズを開く (殻の開閉関数そのものを使う)。
    state.set_open(&mut game, true);
    assert!(state.open);
    assert!(game.vm.pause_open);
    assert_eq!(
        game.open_menu_type(),
        Some(fo3_engine::update_scripts::PAUSE_MENU_TYPE),
        "ポーズ中は MenuMode が返ること"
    );
    let frozen = days_passed(&game);
    for _ in 0..10 {
        game.update_scripts(240.0);
    }
    assert_eq!(
        days_passed(&game),
        frozen,
        "ポーズ中はゲーム時計が止まること"
    );

    // ESC (再開) で閉じると時計が再び進む。
    let action = handle_pause_key(&mut state, &mut game, KeyCode::Escape, false);
    assert_eq!(action, PauseAction::Resumed);
    assert!(!state.open);
    assert!(!game.vm.pause_open);
    assert_eq!(game.open_menu_type(), None);
    game.update_scripts(240.0);
    assert!(
        days_passed(&game) > frozen + 0.01,
        "再開後はゲーム時計が進むこと"
    );
}

#[test]
fn pause_save_entry_produces_loadable_save() {
    let Some(ctx) = load_ctx() else { return };
    let mut game = build_game(ctx);
    let mut state = PauseMenuState::new();
    state.set_open(&mut game, true);

    // 選択を Save へ移して決定する (メニューの実キー処理)。
    let down = handle_pause_key(&mut state, &mut game, KeyCode::ArrowDown, false);
    assert_eq!(down, PauseAction::None);
    assert_eq!(state.selected_entry(), crate::pause_menu::PauseEntry::Save);
    let action = handle_pause_key(&mut state, &mut game, KeyCode::Enter, false);
    assert_eq!(action, PauseAction::Save);
    // 原典ではセーブ後にポーズへ戻るため、開いたままであること。
    assert!(state.open);

    // 殻の Save 実行は GameSession::quick_save が担い、その中身は
    // GameState::quick_save (Step 6 のセーブ経路) そのものである。
    let saved_days = days_passed(&game);
    game.quick_save(Duration::ZERO);
    let path = fo3_engine::save::quicksave_path();
    assert!(path.exists(), "クイックセーブが {} に書かれること", path.display());

    // 状態を進めてからロードすると保存時点へ戻ること。
    state.set_open(&mut game, false);
    game.update_scripts(240.0);
    assert!(days_passed(&game) > saved_days + 0.01);
    let _ = game.quick_load();
    assert!(
        (days_passed(&game) - saved_days).abs() < 1e-4,
        "ロードで保存時点の時計へ復元すること (保存 {saved_days}, 復元 {})",
        days_passed(&game)
    );
}
