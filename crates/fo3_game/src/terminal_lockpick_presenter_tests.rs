//! ターミナル / ロックピック タイル提示の実データ検証。
//!
//! 出荷 BSA (Misc / Textures) と実 ESM を使い、本番の提示器
//! (`TerminalPresenter` / `LockpickPresenter`) へ実データを流して
//! 次を固定する:
//! - ターミナル: 実 TERM から構築した状態で描画が成立し、
//!   ヘッダー 2 行とサーバー行が文字列テーブルの正規値、
//!   ウェルカム文が TERM の DESC、項目行が項目数だけ複製され
//!   user0 へ項目文字列が供給される。本文画面では表示ゾーンへ
//!   本文が供給され、一覧側が隠れる。
//! - ロックピック: LPM_DetectMeter の幅評価が供給した画面幅に
//!   一致する (親 LPM_MainRect の幅 = 画面幅 - cropx*4、移植側
//!   ScreenEnv は cropx = 0)。情報表示 3 件の _Value と
//!   Force Lock ボタンの書式が原典の供給値どおりで、区間タイル
//!   実体がセッションの区間と同数そろい幅・開始位置が一致する。
//!
//! 実データが無い環境では graceful skip する。

use fo3_engine::ui::lockpick::LockpickUiState;
use fo3_engine::ui::terminal::{TerminalScreen, TerminalState};
use fo3_esm::reader::EsmEntry;
use fo3_esm::{EsmMasterContext, EsmReader, TermRecord};
use fo3_render::menu_tile::{DrawItem, StringTable};
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::lockpick_presenter::LockpickPresenter;
use crate::terminal_presenter::TerminalPresenter;

const W: f32 = 1280.0;
const H: f32 = 720.0;

fn load_vfs() -> Option<VfsManager> {
    let data_dir = crate::test_data_paths::data_dir();
    let misc = format!("{data_dir}/Fallout - Misc.bsa");
    let textures = format!("{data_dir}/Fallout - Textures.bsa");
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
    let esm_path = crate::test_data_paths::esm_path();
    if !std::path::Path::new(&esm_path).exists() {
        eprintln!("skip: Fallout3.esm not present");
        return None;
    }
    let mut reader = EsmReader::open(&esm_path).expect("open esm");
    Some(EsmMasterContext::load_from_reader(&mut reader).expect("load master"))
}

/// 実 ESM を走査し、項目を 2 件以上持つ最初の TERM を返す。
fn first_terminal() -> Option<TermRecord> {
    let esm_path = crate::test_data_paths::esm_path();
    let mut reader = EsmReader::open(&esm_path).ok()?;
    while let Some(entry) = reader.read_next_entry().expect("read entry") {
        if let EsmEntry::Record(record, subs) = entry {
            if record.type_id == fo3_esm::types::REC_TERM {
                if let Ok(term) = TermRecord::parse(&record, &subs) {
                    if term.menu_items.len() >= 2 {
                        return Some(term);
                    }
                }
            }
        }
    }
    None
}

fn text_items<'a>(items: &'a [DrawItem], tile: &str) -> Vec<&'a DrawItem> {
    items
        .iter()
        .filter(|it| matches!(it, DrawItem::Text { tile: t, .. } if t == tile))
        .collect()
}

#[test]
fn terminal_presenter_renders_real_term() {
    let Some(mut vfs) = load_vfs() else {
        return;
    };
    let Some(term) = first_terminal() else {
        eprintln!("skip: no TERM with >= 2 items");
        return;
    };
    let mut state = TerminalState::from_record(&term);
    let item_count = state.menu_items.len();

    let mut presenter = TerminalPresenter::new();
    let mut batch = TextBatch::default();
    assert!(
        presenter.render(&state, &mut batch, &mut vfs, W, H),
        "実 TERM でタイル提示が成立すること"
    );
    assert!(!batch.vertices.is_empty(), "描画項目がバッチへ出る");

    // ヘッダー 2 行とサーバー行は文字列テーブルの正規値。
    let table = StringTable::canonical();
    assert_eq!(
        presenter.tile_trait_string("computers_header1", "string", W, H),
        table.get("sComputersHeader1").map(|s| s.to_string())
    );
    assert_eq!(
        presenter.tile_trait_string("computers_header2", "string", W, H),
        table.get("sComputersHeader2").map(|s| s.to_string())
    );
    let server_key = format!("sTerminalServerText{}", state.server + 1);
    assert_eq!(
        presenter.tile_trait_string("computers_server", "string", W, H),
        table.get(&server_key).map(|s| s.to_string())
    );
    // ウェルカム文は TERM の DESC (状態の welcome_text) そのもの。
    assert_eq!(
        presenter.tile_trait_string("computers_welcome", "string", W, H),
        Some(state.welcome_text.clone())
    );
    // 項目行: 状態の項目数だけ複製され、user0 へ項目文字列が入る。
    assert_eq!(presenter.item_roots().len(), item_count);
    for (i, item) in state.menu_items.iter().enumerate() {
        let root = presenter.item_roots()[i];
        assert_eq!(
            presenter.tile_trait_string_at(root, "user0", W, H),
            Some(item.item_text.clone()),
            "項目 {i} の user0"
        );
    }
    let rows = text_items(presenter.draw_items(), "computers_file_template_text");
    assert_eq!(rows.len(), item_count, "項目テキスト行が項目数だけ描かれる");

    // 本文画面: 表示ゾーンへ本文が供給され、一覧側が隠れる。
    state.screen = TerminalScreen::TextView {
        title: "log".to_string(),
        body: "BODY-TEXT".to_string(),
    };
    let mut batch = TextBatch::default();
    assert!(presenter.render(&state, &mut batch, &mut vfs, W, H));
    assert_eq!(
        presenter.tile_trait_string("computers_display_zone_text", "string", W, H),
        Some("BODY-TEXT".to_string())
    );
    assert_eq!(
        presenter.tile_trait_num("computers_file_directory", "visible", W, H),
        Some(0.0)
    );
}

#[test]
fn lockpick_presenter_detect_meter_matches_screen_width() {
    let (Some(mut vfs), Some(ctx)) = (load_vfs(), load_ctx()) else {
        return;
    };
    let settings = fo3_ui::UiSettings::from_gmst_map(&ctx.gmst_map);
    let mut rng = fo3_ui::XorShiftRng::new(0x2545_F491);
    let mut state = LockpickUiState::new(
        0x0003_C676,
        "door".to_string(),
        50,
        50,
        settings,
        7,
        &mut rng,
    );
    // 本番の供給 (app/state.rs の OpenLockpick 遷移と同じ)。
    state.setup_pick_drive(W, 42);
    assert!(!state.session.segments.is_empty(), "区間タイルが確定する");

    let mut presenter = LockpickPresenter::new();
    let mut batch = TextBatch::default();
    assert!(
        presenter.render(&state, &mut batch, &mut vfs, W, H),
        "タイル提示が成立すること"
    );
    assert!(!batch.vertices.is_empty(), "描画項目がバッチへ出る");

    // DetectMeter の幅 = 親 MainRect の幅 = 画面幅 - cropx*4。
    // 移植側 ScreenEnv の cropx は 0 のため、供給した画面幅に一致する。
    assert_eq!(
        presenter.tile_trait_num("LPM_DetectMeter", "width", W, H),
        Some(W),
        "DetectMeter 幅が画面幅で評価されること"
    );
    // 情報表示 3 件の _Value (原典 FUN_0065be50 の供給値)。
    assert_eq!(
        presenter.tile_trait_string("LPM_SkillDisplay", "_Value", W, H),
        Some("50".to_string())
    );
    assert_eq!(
        presenter.tile_trait_string("LPM_PickCountDisplay", "_Value", W, H),
        Some("7".to_string())
    );
    let table = StringTable::canonical();
    assert_eq!(
        presenter.tile_trait_string("LPM_LevelDisplay", "_Value", W, H),
        table.get("sLockLevelNameAverage").map(|s| s.to_string())
    );
    // Force Lock ボタンの書式 "%s [%d%%]"。
    assert_eq!(
        presenter.tile_trait_string("LPM_ForceLockButton", "string", W, H),
        Some(format!(
            "Lockpick [{}%]",
            state.force_lock_chance_percent()
        ))
    );
    // 区間タイル実体: セッションの区間と同数で、幅・開始位置が一致。
    assert_eq!(presenter.segment_roots().len(), state.session.segments.len());
    for (i, seg) in state.session.segments.iter().enumerate() {
        let root = presenter.segment_roots()[i];
        assert_eq!(
            presenter.tile_trait_num_at(root, "width", W, H),
            Some(seg.width),
            "区間 {i} の幅"
        );
        assert_eq!(
            presenter.tile_trait_num_at(root, "x", W, H),
            Some(seg.start_pos),
            "区間 {i} の開始位置"
        );
    }
}
