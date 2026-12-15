//! Step 19 保存側の実データ証拠テスト: クイックセーブの配置
//! レコードが屋外で実ワールドスペース (全体空間 FormID) と実
//! グリッドを保持し、ロード時に直接経路で解決されることを固定
//! する。あわせて、ワールドスペース欄が 0 の旧形式記録が従来の
//! 索引フォールバックで解決されること (後方互換) と、室内セーブ
//! が従来どおりであることを固定する。
//!
//! 背景 (STEP19B-REPORT §6 の残件): 是正前の `player_placement()`
//! はワールドスペースを常に 0 とし、親セル欄には現在セル (屋外
//! ストリーミング中は更新されず、入口セルのまま古くなり得る) を
//! 使っていたため、屋外セーブの再構築は索引の屋外エントリ経由
//! でのみ解決されていた。是正後は屋外ではストリーマーのライブ
//! 追跡 (登録セル → セル索引の所属ワールドスペース、グリッドは
//! 追跡値) が正本になる。
//!
//! 実 ESM が無い環境ではスキップする (step19b と同じ方式)。

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use fo3_engine::loader::resolve_exterior_cell;
use fo3_engine::save::{self, PlayerPlacement};
use fo3_engine::streamer::WorldStreamer;
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;
use fo3_esm::{CellRecord, EsmMasterContext, FormId, LoadOrder};
use fo3_vfs::VfsManager;
use glam::Vec3;

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
/// Vault101d の FormID。
const VAULT101D: u32 = 0x00028138;
/// Wasteland ワールドスペースの FormID。
const WASTELAND: u32 = 0x0000_003C;
/// 検証に使う屋外グリッド (負の Y でビットパターン保存も確かめる)。
const GRID: (i32, i32) = (1, -1);

/// 本番初期化と同じ手順でマスター文脈を構築する (step19b と同じ)。
fn production_master(dir: &Path) -> (LoadOrder, EsmMasterContext) {
    let order = LoadOrder::discover(dir).expect("discover load order");
    let ctx = EsmMasterContext::load_from_load_order(&order).expect("load context");
    (order, ctx)
}

/// 現在セルなし・登録簿は空の GameState を構築する (step19b と同じ)。
fn build_game(master: EsmMasterContext, data_dir: &str) -> GameState {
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
        Vec3::ZERO,
        fo3_physics::RapierPhysicsWorld::new(),
    );
    GameState {
        vm,
        dispatcher,
        master_context: Arc::new(master),
        vfs,
        data_dir: data_dir.to_string(),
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

/// 実データから Vault101d のセルレコードを読む。
fn vault101d_record() -> CellRecord {
    let path = PathBuf::from(ESM_DIR).join("Fallout3.esm");
    let mut reader = fo3_esm::EsmReader::open(&path).expect("open Fallout3.esm");
    let cells = reader
        .find_cell_and_neighbors("Vault101d", 0)
        .expect("find Vault101d")
        .unwrap_or_default();
    cells[0].0.clone()
}

/// Wasteland の GRID 枠にいる状態 (ストリーマー稼働中) を game へ与える。
fn enter_wasteland_grid(game: &mut GameState) {
    let exterior = resolve_exterior_cell(&game.master_context, FormId(WASTELAND), GRID)
        .expect("Wasteland の屋外セル");
    let mut streamer = WorldStreamer::new("Wasteland".to_string(), 2);
    streamer.current_grid = Some(GRID);
    streamer.register_grid_cells(GRID, &[exterior.form_id.0]);
    game.streamer = Some(streamer);
}

#[test]
fn exterior_save_writes_live_worldspace_and_resolves_directly() {
    let dir = PathBuf::from(ESM_DIR);
    if !dir.join("Fallout3.esm").exists() {
        eprintln!("実 ESM が無いためスキップします: {}", ESM_DIR);
        return;
    }
    let (_order, master) = production_master(&dir);
    let mut game = build_game(master, ESM_DIR);
    enter_wasteland_grid(&mut game);

    // --- 書き出し: 現在セルが無くてもライブ追跡から実値が入る ---
    let placement = game.player_placement();
    assert_eq!(
        placement.worldspace, WASTELAND,
        "屋外セーブのワールドスペース欄は実 FormID になること"
    );
    assert_eq!(
        (placement.grid_x, placement.grid_y),
        (GRID.0 as u32, GRID.1 as u32),
        "グリッドはプレイヤーの実グリッド (負値はビットパターン) であること"
    );
    assert_eq!(placement.parent_cell, 0, "現在セルなしでは親セルは 0 のまま");

    // --- 往復: ファイル経由でもワールドスペースがそのまま戻る ---
    let meta = save::build_meta("Test", None, Duration::ZERO, Vec::new());
    let bytes = save::save_game_with_placement(&game.vm, meta, Some(placement));
    let mut vm2 = fo3_script::ScriptVm::new();
    let (_, restored) =
        save::load_game_with_placement(&bytes, &mut vm2).expect("load with placement");
    assert_eq!(restored, Some(placement), "配置が往復で一致すること");

    // --- 直接解決: 親セル欄が 0 でもワールドスペース欄から解ける ---
    // (親セル経由のフォールバックでは解決できない配置なので、
    //  ここで解ければ直接経路の証明になる)
    match game.resolve_load_target(&placement) {
        Some(GameTarget::World(edid, grid)) => {
            assert_eq!(edid, "Wasteland");
            assert_eq!(grid, Some(GRID), "直接経路のグリッドは保存値 (実グリッド)");
        }
        other => panic!("ワールドスペース直接解決のはずが {:?}", other),
    }

    // --- 親セルが古い室内セルでも、ワールドスペース欄が優先される ---
    game.current_cell = Some(vault101d_record());
    let stale_parent = game.player_placement();
    assert_eq!(stale_parent.parent_cell, VAULT101D);
    assert_eq!(stale_parent.worldspace, WASTELAND);
    match game.resolve_load_target(&stale_parent) {
        Some(GameTarget::World(edid, _)) => assert_eq!(edid, "Wasteland"),
        other => panic!(
            "古い室内親セルよりワールドスペース欄が優先されるはずが {:?}",
            other
        ),
    }
}

#[test]
fn legacy_and_interior_records_resolve_as_before() {
    let dir = PathBuf::from(ESM_DIR);
    if !dir.join("Fallout3.esm").exists() {
        eprintln!("実 ESM が無いためスキップします: {}", ESM_DIR);
        return;
    }
    let (_order, master) = production_master(&dir);
    let mut game = build_game(master, ESM_DIR);

    // --- 旧形式 (ワールドスペース 0) は索引フォールバックで解ける ---
    // 実機証拠の旧クイックセーブ (worldspace 0) が取り残されないこと。
    let exterior = resolve_exterior_cell(&game.master_context, FormId(WASTELAND), (0, 0))
        .expect("Wasteland (0,0) の屋外セル");
    let legacy = PlayerPlacement {
        position: [0.0, 0.0, 100.0],
        parent_cell: exterior.form_id.0,
        worldspace: 0,
        grid_x: 0,
        grid_y: 0,
    };
    match game.resolve_load_target(&legacy) {
        Some(GameTarget::World(edid, grid)) => {
            assert_eq!(edid, "Wasteland");
            assert_eq!(grid, Some((0, 0)), "フォールバックでは索引側のグリッドが優先");
        }
        other => panic!("旧形式は索引フォールバックで解けるはずが {:?}", other),
    }

    // --- 室内セーブは従来どおり (ワールドスペース 0・セル形式) ---
    game.current_cell = Some(vault101d_record());
    let placement = game.player_placement();
    assert_eq!(placement.worldspace, 0, "室内ではワールドスペースは 0");
    assert_eq!(placement.parent_cell, VAULT101D);
    match game.resolve_load_target(&placement) {
        Some(GameTarget::Cell(edid)) => assert_eq!(edid, "Vault101d"),
        other => panic!("室内配置はセル対象のはずが {:?}", other),
    }
}
