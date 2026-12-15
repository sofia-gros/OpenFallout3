//! Step 6 形式層の実データ証拠テスト: 自前クイックセーブの
//! タイプ 1 配置 ID が formID 配列 1 経由で往復し、DLC 出自の
//! 配置でも F9 (`GameState::quick_load`) の再構築対象として
//! 解決されることを固定する。
//!
//! 背景 (SAVE-DLC-GATE-REPORT の実測): タイプ 1 の
//! ワールドスペース/親セルは原典形式どおりセーブ名前空間の
//! 24 ビット格納値で、読込側はファイル自身の formID 配列 1
//! 経由で実 ID へ解決する。原典セーブでは配列が実 ID を持つ
//! ため往復するが、本エンジンの書き出しは配列が空で格納値も
//! 生 FormID 前提だったため、DLC 配置は往復でプラグイン byte
//! を失っていた (実測: 親セル 0x050085FC → 0x000085FC)。
//! 解決層 (S19-2 の到達判定) が DLC 対応済みでも、ファイル
//! 往復の段階で届かなかった。本テストは書き出し側の是正
//! (タイプ 1 の ID を配列 1 へ登録して index を書く) により、
//! 本番の保存経路 → ファイル → 本番の `quick_load` の実経路で
//! DLC 配置が再構築対象になることを固定する。
//!
//! 実 ESM が無い環境ではスキップする (step19b と同じ方式)。

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use fo3_engine::loader::resolve_cell;
use fo3_engine::save::{self, PlayerPlacement};
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;
use fo3_esm::{CellIndexKind, EsmMasterContext, FormId, LoadOrder};
use fo3_vfs::VfsManager;
use glam::Vec3;

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
/// Zeta 所有の室内セル (DLC05TestUtility、step19 で実測)。
const ZETA_CELL: u32 = 0x0500_85FC;
/// PointLookout のグリッド (0,0) の屋外セル (step19c で実測)。
const PL_ORIGIN_CELL: u32 = 0x0400_08D3;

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

/// 本番の保存経路でクイックセーブファイルを書き出す (step19b と同じ)。
fn write_quicksave(order: &LoadOrder, placement: PlayerPlacement) {
    let vm = fo3_script::ScriptVm::new();
    let plugins: Vec<String> = order
        .plugins()
        .iter()
        .map(|p| p.file_name.clone())
        .collect();
    let meta = save::build_meta(
        "Test",
        Some((Some("Mothership Zeta"), "DLC05TestUtility")),
        Duration::from_secs(38),
        plugins,
    );
    let bytes = save::save_game_with_placement(&vm, meta, Some(placement));
    let path = save::quicksave_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("create saves dir");
    }
    std::fs::write(&path, &bytes).expect("write quicksave");
}

#[test]
fn dlc_placements_survive_the_f5_f9_roundtrip() {
    let dir = PathBuf::from(ESM_DIR);
    if !dir.join("Fallout3.esm").exists() {
        eprintln!("実 ESM が無いためスキップします: {}", ESM_DIR);
        return;
    }
    let (order, master) = production_master(&dir);
    // PointLookout ワールドスペースの実 FormID をセル索引から引く
    // (屋外セーブの player_placement が書く値そのもの)。
    let pl_world = match &resolve_cell(&master, FormId(PL_ORIGIN_CELL))
        .expect("PointLookout 原点セルが索引で引けること")
        .kind
    {
        CellIndexKind::Exterior {
            worldspace: Some(world),
            ..
        } => world.0,
        other => panic!("屋外セルのはずが {:?}", other),
    };
    let mut game = build_game(master, ESM_DIR);

    // --- 局面 1: Zeta 室内セルの配置が往復して再構築対象になる ---
    let zeta = PlayerPlacement {
        position: [100.0, 200.0, 300.0],
        parent_cell: ZETA_CELL,
        worldspace: 0,
        grid_x: 0,
        grid_y: 0,
    };
    write_quicksave(&order, zeta);
    let request = game
        .quick_load()
        .expect("DLC 室内セルの配置でも再構築要求が返ること");
    assert_eq!(
        request.placement.parent_cell, ZETA_CELL,
        "親セルがプラグイン byte ごと往復すること (是正前は 0x000085FC に化けた)"
    );
    match &request.target {
        GameTarget::Cell(edid) => assert_eq!(edid, "DLC05TestUtility"),
        other => panic!("DLC 室内セル対象のはずが {:?}", other),
    }

    // --- 局面 2: PointLookout 屋外の配置も往復して World 対象になる ---
    let pl = PlayerPlacement {
        position: [0.0, 0.0, 100.0],
        parent_cell: PL_ORIGIN_CELL,
        worldspace: pl_world,
        grid_x: 0,
        grid_y: 0,
    };
    write_quicksave(&order, pl);
    let request = game
        .quick_load()
        .expect("DLC 屋外の配置でも再構築要求が返ること");
    assert_eq!(
        request.placement.worldspace, pl_world,
        "ワールドスペースがプラグイン byte ごと往復すること"
    );
    assert_eq!(request.placement.parent_cell, PL_ORIGIN_CELL);
    match &request.target {
        GameTarget::World(edid, grid) => {
            assert_eq!(edid, "DLC4Pointlookout");
            assert_eq!(*grid, Some((0, 0)));
        }
        other => panic!("DLC 屋外は World 対象のはずが {:?}", other),
    }

    let _ = std::fs::remove_file(save::quicksave_path());
}
