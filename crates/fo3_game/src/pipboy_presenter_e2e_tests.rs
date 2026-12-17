//! Pip-Boy タイル提示の実 GameState E2E 検証。
//!
//! 実 ESM で GameState を組み、配線 (`toggle_pipboy`) で開いて
//! 実データのスナップショットを作り、`build_feed` の供給値と
//! 合わせて本番の提示器へ流す。実武器名・スキル名・ラジオ局名が
//! タイルの供給文字列へ届くことを固定する。GameState の組み立ては
//! pipboy_wiring の検証と同じ手順。
//!
//! 実データが無い環境では graceful skip する。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;
use glam::Vec3;

use fo3_engine::types::GameTarget;
use fo3_engine::GameState;

use crate::pipboy::{DataTab, PipBoyState, PipPage, StatsTab};
use crate::pipboy_presenter::{build_feed, PipBoyPresenter};
use crate::pipboy_wiring::toggle_pipboy;

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";
const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const W: f32 = 1024.0;
const H: f32 = 768.0;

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

fn load_vfs() -> Option<VfsManager> {
    let misc = format!("{DATA_DIR}/Fallout - Misc.bsa");
    let textures = format!("{DATA_DIR}/Fallout - Textures.bsa");
    if !Path::new(&misc).exists() || !Path::new(&textures).exists() {
        eprintln!("skip: game-data BSA not present");
        return None;
    }
    let mut vfs = VfsManager::new();
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&misc).expect("misc bsa"));
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&textures).expect("textures bsa"));
    Some(vfs)
}

#[test]
fn pipboy_tiles_end_to_end_with_real_game() {
    let (Some(mut game), Some(mut vfs)) = (build_game(), load_vfs()) else {
        return;
    };
    // 実武器 1 件とキャップを所持品へ。
    let (weapon_id, weapon_name) = game
        .master_context
        .weapon_map
        .iter()
        .min_by_key(|(fid, _)| fid.0)
        .map(|(fid, w)| (*fid, w.full_name.clone().unwrap_or_default()))
        .expect("実データに武器があること");
    game.inventory.add_item(weapon_id, 1, &weapon_name);
    game.inventory.add_item(FormId(0x0000_000F), 25, "Caps");

    let mut pipboy = PipBoyState::new();
    assert!(toggle_pipboy(&mut pipboy, &mut game));
    let feed = build_feed(&pipboy, &game);
    assert_eq!(feed.dr, 0.0); // 防具なしでは DR 0

    let mut presenter = PipBoyPresenter::new();
    let mut batch = TextBatch::default();

    // Items 面: 実武器名が一覧の供給文字列へ届く。
    pipboy.page = PipPage::Items;
    pipboy.items_tab = crate::pipboy::ItemCategory::Weapons;
    pipboy.selection = pipboy
        .item_rows
        .iter()
        .filter(|r| r.category == pipboy.items_tab)
        .position(|r| r.form_id == weapon_id)
        .expect("所持武器が行にあること");
    assert!(presenter.render(&pipboy, &feed, &mut batch, &mut vfs, W, H));
    let root = presenter
        .instance_root(PipPage::Items, "IM_InventoryList", pipboy.selection)
        .expect("weapon row");
    assert_eq!(
        presenter
            .tile_trait_string_at(PipPage::Items, root, "string", W, H)
            .as_deref(),
        Some(weapon_name.as_str())
    );

    // Stats 面: スキル名は AVIF FULL (先頭は Barter)。
    pipboy.page = PipPage::Stats;
    pipboy.stats_tab = StatsTab::Skills;
    pipboy.selection = 0;
    assert!(presenter.render(&pipboy, &feed, &mut batch, &mut vfs, W, H));
    let s0 = presenter
        .instance_root(PipPage::Stats, "stats_skills_container", 0)
        .expect("skill row 0");
    assert_eq!(
        presenter
            .tile_trait_string_at(PipPage::Stats, s0, "string", W, H)
            .as_deref(),
        Some("Barter")
    );

    // Data 面: 実ラジオ局名が一覧へ届く。
    pipboy.page = PipPage::Data;
    pipboy.data_tab = DataTab::Radio;
    pipboy.selection = 0;
    assert!(presenter.render(&pipboy, &feed, &mut batch, &mut vfs, W, H));
    let names: Vec<String> = (0..pipboy.radio_stations.len())
        .filter_map(|i| {
            presenter
                .instance_root(PipPage::Data, "MM_RadioStationList", i)
                .and_then(|root| {
                    presenter.tile_trait_string_at(PipPage::Data, root, "string", W, H)
                })
        })
        .collect();
    assert!(
        names.iter().any(|n| n == "Galaxy News Radio"),
        "Galaxy News Radio がタイルへ届くこと: {names:?}"
    );
}
