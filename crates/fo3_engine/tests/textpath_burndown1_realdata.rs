//! テキスト経路シーム解消 (S-TP-1 / S-TP-2) の実データ回帰テスト。
//!
//! - Satcom 端末 (TERM 0x000CB4D7、Fallout3.esm) の ForceTerminalBack
//!   項目を本番のテキスト経路 (`TerminalState::confirm_selection_with_vm`
//!   → `ScriptVm::execute_result_script`) で実行し、結果テキストへ
//!   進まずメニューに留まることを固定する。
//! - 実データのマップマーカー REFR を、その所属セルから
//!   `MapMarkerBuild` 化し、`GameState::apply_map_marker_builds` で
//!   VM へ登録し、ShowMap → `visible_map_markers()` の行までを
//!   一気通貫で固定する。
//!
//! 実 ESM が無い環境ではスキップする (他テストと同じ方式)。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_engine::map_markers::MapMarkerBuild;
use fo3_engine::types::GameTarget;
use fo3_engine::ui::terminal::{TerminalScreen, TerminalState};
use fo3_engine::GameState;
use fo3_esm::reader::{EsmEntryHeader, EsmReader};
use fo3_esm::{EsmMasterContext, FormId, LoadOrder, TermRecord};
use fo3_script::{EventDispatcher, ScriptVm};

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const SATCOM_TERM: u32 = 0x000C_B4D7;

fn fallout3_path() -> Option<std::path::PathBuf> {
    let p = Path::new(ESM_DIR).join("Fallout3.esm");
    if p.exists() {
        Some(p)
    } else {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", p);
        None
    }
}

/// Fallout3.esm をレコード単位で走査し、TERM 0x000CB4D7 を返す。
fn load_satcom_term(path: &Path) -> TermRecord {
    let mut reader = EsmReader::open(path).expect("open esm");
    loop {
        match reader.read_next_entry_header().expect("entry header") {
            Some(EsmEntryHeader::Record(hdr)) => {
                if hdr.type_id.0 == *b"TERM" && hdr.form_id.0 == SATCOM_TERM {
                    let subs = reader.read_record_data(&hdr).expect("term data");
                    return TermRecord::parse(&hdr, &subs).expect("term parse");
                }
                reader.skip_record_data(&hdr).expect("skip");
            }
            Some(EsmEntryHeader::Group(_)) => {}
            None => panic!("TERM {SATCOM_TERM:08X} が見つからない"),
        }
    }
}

#[test]
fn satcom_force_terminal_back_through_production_text_path() {
    let Some(path) = fallout3_path() else { return };
    let term = load_satcom_term(&path);

    // ForceTerminalBack を含む項目が実データに存在すること。
    let idx = term
        .menu_items
        .iter()
        .position(|it| {
            it.result_script_source
                .as_deref()
                .map(|s| s.to_ascii_lowercase().contains("forceterminalback"))
                .unwrap_or(false)
        })
        .expect("Satcom 端末に ForceTerminalBack 項目があること");
    let item = &term.menu_items[idx];
    eprintln!(
        "Satcom FTB item: text={:?} source={:?} result_text={}",
        item.item_text,
        item.result_script_source,
        item.result_text.is_some()
    );

    let mut state = TerminalState::from_record(&term);
    state.selected_index = idx;
    // 本番と同じくマスター初期化済みの VM を使う (素の VM では
    // `player.removeNote SatComData01` の EDID 解決ができず、
    // execute_block が ForceTerminalBack の手前で中断する)。
    let dir = Path::new(ESM_DIR);
    let order = LoadOrder::discover(dir).expect("load order discover");
    let master = EsmMasterContext::load_from_load_order(&order).expect("load merged");
    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    state.confirm_selection_with_vm(&mut vm);

    assert!(
        vm.terminal_back_requests >= 1,
        "ForceTerminalBack が VM へ記録されること"
    );
    assert!(
        matches!(state.screen, TerminalScreen::Menu),
        "結果テキストへ進まずメニューに留まること: {:?}",
        state.screen
    );
    assert!(!state.is_closed, "ログアウト扱いにならないこと");
}

/// Fallout3.esm をレコード単位で走査し、最初の XMRK 付き REFR の
/// FormID を返す。
fn first_map_marker_refr(path: &Path) -> FormId {
    let mut reader = EsmReader::open(path).expect("open esm");
    loop {
        match reader.read_next_entry_header().expect("entry header") {
            Some(EsmEntryHeader::Record(hdr)) => {
                if hdr.type_id.0 == *b"REFR" {
                    let subs = reader.read_record_data(&hdr).expect("refr data");
                    if subs.iter().any(|s| s.type_id.0 == *b"XMRK") {
                        return hdr.form_id;
                    }
                } else {
                    reader.skip_record_data(&hdr).expect("skip");
                }
            }
            Some(EsmEntryHeader::Group(_)) => {}
            None => panic!("XMRK 付き REFR が見つからない"),
        }
    }
}

fn build_game_state() -> Option<GameState> {
    let dir = Path::new(ESM_DIR);
    if !dir.join("Fallout3.esm").exists() {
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
    })
}

#[test]
fn real_map_marker_refr_to_vm_rows_end_to_end() {
    let Some(path) = fallout3_path() else { return };
    let marker_id = first_map_marker_refr(&path);
    eprintln!("marker REFR: {:08X}", marker_id.0);

    // 所属セルと配置列を実データから引く (ローダーの入力と同じ形)。
    let mut reader = EsmReader::open(&path).expect("open esm");
    let (cell, refrs, _, _) = reader
        .find_cell_containing_refr(marker_id)
        .expect("cell scan")
        .expect("マーカーを含むセルが見つかること");
    let refr = refrs
        .iter()
        .find(|r| r.form_id == marker_id)
        .expect("セル内にマーカー REFR があること");
    assert!(refr.is_map_marker, "XMRK フラグが立つこと");

    // ローダーの記録点と同じ組み立て → マージ側の適用 → VM 行。
    let build = MapMarkerBuild::from_refr(&cell, refr);
    assert_eq!(build.refr_id, marker_id.0);
    assert_eq!(build.cell_id, cell.form_id.0);
    assert_eq!(build.is_interior, cell.is_interior());

    let Some(mut game) = build_game_state() else { return };
    game.apply_map_marker_builds(&[build]);
    assert!(
        game.vm.map_markers.contains_key(&marker_id),
        "VM 登録表へ入ること"
    );
    assert!(
        game.vm.visible_map_markers().is_empty(),
        "表示前は行が無いこと"
    );

    // ShowMap を本番のテキスト経路で実行する (ID は 16 進文字列)。
    game.vm
        .execute_result_script(&format!("ShowMap {:08X}", marker_id.0), None)
        .expect("ShowMap 実行");
    let rows = game.vm.visible_map_markers();
    assert_eq!(rows.len(), 1, "表示後は 1 行になること: {rows:?}");
    assert_eq!(rows[0].name, refr.edid);
    assert_eq!(rows[0].position, [refr.position[0], refr.position[1]]);
    assert!(!rows[0].discovered, "ShowMap では発見にならないこと");
    assert!(!rows[0].can_fast_travel, "未発見では移動不可");

    // 発見すると屋外マーカーだけファストトラベル可能になる。
    game.vm.discover_map_marker(marker_id);
    let rows = game.vm.visible_map_markers();
    assert_eq!(rows.len(), 1);
    assert!(rows[0].discovered);
    assert_eq!(rows[0].can_fast_travel, !cell.is_interior());
}
