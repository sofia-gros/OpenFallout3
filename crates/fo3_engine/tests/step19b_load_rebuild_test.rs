//! Step 19 第 2 スライスの実データ証拠テスト: クイックロードが
//! 復元配置の所属セルを再構築対象として解決し、世界が常駐して
//! いない状態からでも「位置だけを現在の (無関係な) 世界へ適用
//! する」旧挙動に落ちないことを固定する。
//!
//! 実機証拠 (2026-12-15 オーナー実行 run5): F9 で位置
//! (-94.95801, -5232.012, 8060.935) が復元された直後、画面が
//! 青い背景だけになった。旧経路 (`GameState::quick_load`) は
//! `ScriptVm` の復元と位置適用だけで、シーン／ストリーマーへは
//! 一切触れなかった (シーム S19-2)。保存セルが常駐していない
//! 場合、復元座標は無関係な世界の座標として解釈され、周囲には
//! 何も描かれない。
//!
//! 本テストの流れ:
//! 1. 実データで、本番初期化と同じ手順 (LoadOrder::discover →
//!    load_from_load_order) でマスター文脈を構築する。
//! 2. Vault101d が常駐していない GameState (現在セルなし・
//!    登録簿は空) へ、run5 と同じ数値の配置を持つクイックセーブ
//!    を本番の保存経路で書き、本番の `quick_load` を実行する。
//!    再構築要求 (対象 = Vault101d) が返り、位置はまだ適用され
//!    ないこと (適用は再構築後の殻の責務) を確認する。
//! 3. 解決した対象を本番ローダ (`find_cells_for_target`) で
//!    読むと、主セルが Vault101d で配置物が実在することを確認
//!    する (再構築で常駐する中身の実在)。
//! 4. DLC 所有セル (Zeta 室内) の配置も再構築対象として解決され、
//!    本体が本番ローダで読めること (解決層で固定する理由は
//!    局面 3 のコメント参照: 自前セーブのタイプ 1 往復は
//!    fo3_save 書き出し側の別シームに縛られる)。旧ピンは「到達範囲外 (DLC
//!    所有セル) は再構築対象にならず位置のみ適用へ倒れる」と
//!    していたが、その境界はセル本体ローダが `Fallout3.esm`
//!    単独対象だった当時の制約 (旧シーム S19-1) であり、本体
//!    読みのマルチマスター化 (S19-1 解消) と到達判定の解除
//!    (索引＋本体読み側の材料で判定) により前提が消えたため、
//!    期待動作を反転させた。
//! 5. 屋外セル (Wasteland) の配置はワールドスペース対象として
//!    解決されること。DLC の屋外セル (PointLookout) も同様。
//! 6. 索引にも本体読み側の材料にも無い配置は再構築対象にならず、
//!    従来の位置のみ適用へ倒れること (フォールバックの固定)。
//!
//! 実 ESM が無い環境ではスキップする (step19 と同じ方式)。

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use fo3_engine::loader::{find_cells_for_target, resolve_exterior_cell};
use fo3_engine::save::{self, PlayerPlacement};
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;
use fo3_esm::{EsmMasterContext, FormId, LoadOrder};
use fo3_vfs::VfsManager;
use glam::Vec3;

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
/// Vault101d の FormID。
const VAULT101D: u32 = 0x00028138;
/// CG00 クエストの FormID (復元確認用)。
const CG00: u32 = 0x0001F388;
/// run5 で復元されたプレイヤー位置 (実機ログの実測値)。
const RESTORED_POS: [f32; 3] = [-94.95801, -5232.012, 8060.935];
/// Zeta 所有の室内セル (DLC05TestUtility、step19 で実測)。
const ZETA_CELL: u32 = 0x0500_85FC;
/// PointLookout のグリッド (0,0) の屋外セル (step19c で実測)。
const PL_ORIGIN_CELL: u32 = 0x0400_08D3;
/// 解決不能な FormID (タイプ 1 の 24 ビット往復を経ても
/// 0x00FFFFFF のまま索引に存在しない)。
const UNRESOLVABLE_CELL: u32 = 0x00FF_FFFF;

/// 本番初期化と同じ手順でマスター文脈を構築する。
fn production_master(dir: &Path) -> (LoadOrder, EsmMasterContext) {
    let order = LoadOrder::discover(dir).expect("discover load order");
    let ctx = EsmMasterContext::load_from_load_order(&order).expect("load context");
    (order, ctx)
}

/// Vault101d が常駐していない GameState を構築する
/// (現在セルなし、マーカー／配置登録簿は空、プレイヤーは原点)。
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

/// クエスト進行を持つ保存側 VM (復元確認用)。
fn progressed_vm(master: &EsmMasterContext) -> fo3_script::ScriptVm {
    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(master);
    let quest = FormId(CG00);
    vm.quest_manager.current_stages.insert(quest, 20);
    vm.quest_manager
        .stage_history
        .insert(quest, [10, 20].into_iter().collect());
    vm
}

/// 本番の保存経路でクイックセーブファイルを書き出す。
/// 戻り値は書き出し先 (後始末用)。
fn write_quicksave(
    master: &EsmMasterContext,
    order: &LoadOrder,
    placement: PlayerPlacement,
) -> PathBuf {
    let vm = progressed_vm(master);
    let plugins: Vec<String> = order
        .plugins()
        .iter()
        .map(|p| p.file_name.clone())
        .collect();
    let meta = save::build_meta(
        "Test",
        Some((Some("Vault 101"), "Vault101d")),
        Duration::from_secs(38),
        plugins,
    );
    let bytes = save::save_game_with_placement(&vm, meta, Some(placement));
    let path = save::quicksave_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("create saves dir");
    }
    std::fs::write(&path, &bytes).expect("write quicksave");
    path
}

#[test]
fn quickload_requests_rebuild_of_the_saved_cell() {
    let dir = PathBuf::from(ESM_DIR);
    if !dir.join("Fallout3.esm").exists() {
        eprintln!("実 ESM が無いためスキップします: {}", ESM_DIR);
        return;
    }
    let (order, master) = production_master(&dir);
    let mut game = build_game(master, ESM_DIR);

    // 前提: Vault101d は常駐していない (現在セルなし)。
    assert!(game.current_cell.is_none());
    let feet_before = game.player.character_controller.feet_position();

    // --- 局面 1: run5 と同じ配置のセーブをロードする ---
    let placement = PlayerPlacement {
        position: RESTORED_POS,
        parent_cell: VAULT101D,
        worldspace: 0,
        grid_x: 0,
        grid_y: 0,
    };
    let save_path = write_quicksave(&game.master_context, &order, placement);
    let request = game
        .quick_load()
        .expect("保存セルが解決できる配置では再構築要求が返ること");
    assert_eq!(request.placement.position, RESTORED_POS);
    assert_eq!(request.placement.parent_cell, VAULT101D);
    match &request.target {
        GameTarget::Cell(edid) => assert_eq!(edid, "Vault101d"),
        other => panic!("室内セル対象のはずが {:?}", other),
    }
    // VM 状態は保存時点へ復元されている。
    assert_eq!(
        game.vm.quest_manager.current_stages.get(&FormId(CG00)),
        Some(&20)
    );
    // 位置はまだ適用されていない (適用は再構築後の殻の責務)。
    // 旧挙動ではこの時点で位置だけが未常駐の世界へ適用されていた。
    assert_eq!(
        game.player.character_controller.feet_position(),
        feet_before
    );

    // --- 局面 2: 解決した対象には再構築の中身が実在する ---
    let (_reader, cells, _by_grid) = find_cells_for_target(ESM_DIR, &request.target);
    assert!(
        cells.iter().any(|(c, _, _)| c.form_id.0 == VAULT101D),
        "対象の主セルとして Vault101d が読めること"
    );
    let total_refrs: usize = cells.iter().map(|(_, r, _)| r.len()).sum();
    assert!(
        total_refrs > 1000,
        "再構築で常駐する配置物が実在すること (実測 {} 件)",
        total_refrs
    );

    // --- 局面 3: DLC 所有セル (Zeta 室内) も再構築対象になる ---
    // 旧ピンは S19-1 の境界 (本体ローダが Fallout3.esm 単独対象)
    // で位置のみ適用へ倒れることを固定していた。S19-1 解消と
    // 到達判定の解除により、DLC 出自セルも対象として解決される。
    // ここでは解決層 (`resolve_load_target`) を直接固定する:
    // 自前クイックセーブのファイル往復では、タイプ 1 の formID が
    // セーブ名前空間の 24 ビット格納値であり、書き出し側が
    // formID 配列 1 を出さないため、DLC 出自の親セルは往復で
    // プラグイン byte を失う (実測: 0x050085FC → 0x000085FC)。
    // それは fo3_save 書き出し側の別シーム (SEAMS.md の Step 6
    // 節) であり、到達判定そのものはこの層で固定する (局面 4 の
    // 屋外セルと同じ方式)。
    let dlc_placement = PlayerPlacement {
        position: [100.0, 200.0, 300.0],
        parent_cell: ZETA_CELL,
        worldspace: 0,
        grid_x: 0,
        grid_y: 0,
    };
    let dlc_target = match game.resolve_load_target(&dlc_placement) {
        Some(target) => target,
        None => panic!("DLC 所有セルでも再構築対象として解決されること"),
    };
    match &dlc_target {
        GameTarget::Cell(edid) => assert_eq!(edid, "DLC05TestUtility"),
        other => panic!("DLC 室内セル対象のはずが {:?}", other),
    }
    // 解決した対象の本体が本番ローダで読める (step19c 実測:
    // DLC05TestUtility の REFR は 477 件)。
    let (_reader, dlc_cells, _by_grid) = find_cells_for_target(ESM_DIR, &dlc_target);
    let (zeta, zeta_refrs, _) = dlc_cells
        .iter()
        .find(|(c, _, _)| c.form_id.0 == ZETA_CELL)
        .expect("対象の主セルとして DLC05TestUtility が読めること");
    assert_eq!(zeta.form_id.0, ZETA_CELL);
    assert_eq!(zeta_refrs.len(), 477, "Zeta セルの配置物が実在すること");

    // --- 局面 3b: DLC の屋外セル (PointLookout) も World 対象になる ---
    let pl_placement = PlayerPlacement {
        position: [0.0, 0.0, 100.0],
        parent_cell: PL_ORIGIN_CELL,
        worldspace: 0,
        grid_x: 0,
        grid_y: 0,
    };
    match game.resolve_load_target(&pl_placement) {
        Some(GameTarget::World(edid, grid)) => {
            assert_eq!(edid, "DLC4Pointlookout");
            assert_eq!(grid, Some((0, 0)));
        }
        other => panic!("DLC 屋外セルは World 対象のはずが {:?}", other),
    }

    // --- 局面 3c: 解決不能な配置は従来の位置のみ適用へ倒れる ---
    let lost_placement = PlayerPlacement {
        position: [100.0, 200.0, 300.0],
        parent_cell: UNRESOLVABLE_CELL,
        worldspace: 0,
        grid_x: 0,
        grid_y: 0,
    };
    let _ = write_quicksave(&game.master_context, &order, lost_placement);
    assert!(
        game.quick_load().is_none(),
        "索引にも本体読み側の材料にも無い配置では再構築要求は返らないこと"
    );
    assert_eq!(
        game.player.character_controller.feet_position(),
        Vec3::new(100.0, 200.0, 300.0),
        "フォールバックでは従来どおり位置のみが適用されること"
    );

    // --- 局面 4: 屋外セルはワールドスペース対象として解決される ---
    let exterior = resolve_exterior_cell(&game.master_context, FormId(0x0000_003C), (0, 0))
        .expect("Wasteland (0,0) の屋外セル");
    let exterior_placement = PlayerPlacement {
        position: [0.0, 0.0, 100.0],
        parent_cell: exterior.form_id.0,
        worldspace: 0,
        grid_x: 0,
        grid_y: 0,
    };
    match game.resolve_load_target(&exterior_placement) {
        Some(GameTarget::World(edid, grid)) => {
            assert_eq!(edid, "Wasteland");
            assert_eq!(grid, Some((0, 0)));
        }
        other => panic!("屋外セルは World 対象のはずが {:?}", other),
    }

    let _ = std::fs::remove_file(&save_path);
}

/// 実機インシデントの形状証拠: 復元位置の周囲には描画物が無い。
///
/// run5 の復元位置は Vault101d の部屋群から遠く離れた空所で、
/// 半径 1500 以内に配置物が 1 件も無い (実測)。原典でも同位置の
/// セーブは同じ空所へ戻るが、本不具合の本質は「ロードが常駐を
/// 再構築する機構自体が無かった」点にあることを切り分けるため、
/// 形状の実測をここに固定する。
#[test]
fn restored_position_sits_in_an_empty_pocket_of_vault101d() {
    let path = PathBuf::from(ESM_DIR).join("Fallout3.esm");
    if !path.exists() {
        eprintln!("実 ESM が無いためスキップします: {}", ESM_DIR);
        return;
    }
    let mut reader = fo3_esm::EsmReader::open(&path).expect("open Fallout3.esm");
    let cells = reader
        .find_cell_and_neighbors("Vault101d", 0)
        .expect("find Vault101d")
        .unwrap_or_default();
    let (cell, refrs, _) = &cells[0];
    assert_eq!(cell.form_id.0, VAULT101D);
    assert!(refrs.len() > 1500, "セル自体は配置物を持つ (実測 {} 件)", refrs.len());

    let dist = |p: [f32; 3], c: [f32; 3]| {
        ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) + (p[2] - c[2]).powi(2)).sqrt()
    };
    let near_restored = refrs
        .iter()
        .filter(|r| dist(r.position, RESTORED_POS) < 1500.0)
        .count();
    assert_eq!(
        near_restored, 0,
        "復元位置の半径 1500 以内には配置物が無い (実測の空所)"
    );
    let marker = [-5275.8867f32, -7148.175, 7542.536];
    let near_marker = refrs
        .iter()
        .filter(|r| dist(r.position, marker) < 500.0)
        .count();
    assert!(
        near_marker >= 50,
        "開始マーカー周囲には配置物が密集する (実測 {} 件)",
        near_marker
    );
}
