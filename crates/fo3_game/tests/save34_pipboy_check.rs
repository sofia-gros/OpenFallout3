//! Save 34 (オーナーの実セーブ) に対する Pip-Boy データ組み立ての
//! 突き合わせ (Step 16 の実データ回帰)。
//!
//! ground truth の出所: `crates/fo3_save/tests/save34_real_save.rs` が
//! 実ファイル `~/workspace/openfallout3/real-saves/save34.fos` から
//! パーサで実測した値 (2026-12-15)。本テストは fo3_game の依存に
//! fo3_save が無いため、実測済みの完了クエスト集合を定数として持ち、
//! 実 ESM (6 マスター) から作った QuestManager へ供給して
//! `PipBoyState::refresh_quests` の行組み立てを検証する。
//! セーブ実ファイルか ESM のどちらかが無い環境ではスキップする。
//!
//! 突き合わせ範囲の境界 (正直な切り分け、詳細は
//! ~/workspace/openfallout3/SAVE34-PIPBOY-REPORT.md):
//! - クエスト: セーブの quest_flags 完了ビット (TESQuest +0x3C bit1)
//!   から導ける完了集合は全件検証する。目標の表示/完了/失敗状態は
//!   セーブ側モデルの対象外 (ステージログエントリの未解釈バイトに
//!   ある) ため、行は完了集合だけで決まる形で検証する。
//! - ステータス: セーブヘッダから実測できるのはレベル 5 のみ。
//!   SPECIAL/スキル等の AV スナップショットはプレイヤー ACHR
//!   payload (未モデル化) の中にあるため供給できない。
//! - 所持品: 同じく ACHR payload 未モデル化のため供給経路が無く、
//!   ここでは「空インベントリでは行が生成されない」境界だけを固定する。

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use fo3_engine::inventory::PlayerInventory;
use fo3_esm::{EsmMasterContext, FormId, LoadOrder};
use fo3_script::QuestManager;

// pipboy はバイナリクレート側モジュールのため、統合テストからは
// パス指定で取り込む (Step 16 の実データテストと同じ事情)。
#[path = "../src/pipboy.rs"]
mod pipboy;
use pipboy::{DataTab, PipBoyState, PipPage, PipStatsData};

const SAVE_PATH: &str = "/home/hatch/workspace/openfallout3/real-saves/save34.fos";
const PLUGINS: [&str; 6] = [
    "Fallout3.esm",
    "Anchorage.esm",
    "ThePitt.esm",
    "BrokenSteel.esm",
    "PointLookout.esm",
    "Zeta.esm",
];

/// セーブの quest_flags 完了ビットが立っていた 8 件 (実測)。
/// 全件バニラクエストで、内訳は本編序盤 4 件 + Anchorage 完走 4 件。
const EXPECTED_COMPLETED: [u32; 8] = [
    0x0001_4E83, // Baby Steps
    0x0001_4E84, // Growing Up Fast
    0x0001_4E85, // Future Imperfect
    0x0001_4E86, // Escape!
    0x0100_14F6, // Operation: Anchorage!
    0x0100_09BE, // Aiding the Outcasts
    0x0100_09BF, // The Guns of Anchorage
    0x0100_09C0, // Paving the Way
];

fn load_ctx() -> Option<EsmMasterContext> {
    if !Path::new(SAVE_PATH).exists() {
        eprintln!("実セーブが無いためスキップ: {SAVE_PATH}");
        return None;
    }
    let dir = std::env::var("FO3_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/home/hatch/workspace/openfallout3/p12-6-scratch/esm"));
    let paths: Vec<PathBuf> = PLUGINS.iter().map(|p| dir.join(p)).collect();
    if paths.iter().any(|p| !p.exists()) {
        eprintln!("ESM が無いためスキップ: {}", dir.display());
        return None;
    }
    let order = LoadOrder::from_paths(&paths).expect("load order");
    Some(EsmMasterContext::load_from_load_order(&order).expect("context load"))
}

#[test]
fn pipboy_rows_match_save34_ground_truth() {
    let Some(ctx) = load_ctx() else { return };

    // 名前表は実 ESM のクエスト名 (本編が渡すのと同じ面)。
    let names: HashMap<FormId, String> = ctx
        .quest_map
        .iter()
        .map(|(fid, rec)| (*fid, rec.name.clone()))
        .collect();

    // QuestManager へセーブ状態を供給する: 完了 8 件 + 対照として
    // 「ステージ到達のみ (未完了・目標未表示)」のメインクエスト 1 件。
    // セーブ側の供給形そのものは save34_real_save.rs が全 176 件で
    // 検証済み (フラグバイト・到達ステージの往復)。
    let mut qm = QuestManager::new();
    qm.register_all_quests(ctx.quest_map.clone(), ctx.quest_edid_map.clone());
    for fid in EXPECTED_COMPLETED {
        qm.complete_quest(FormId(fid));
    }
    let in_progress = FormId(0x0001_4E87); // Following in His Footsteps
    qm.current_stages.insert(in_progress, 250);
    qm.stage_history
        .insert(in_progress, (0..=250u16).step_by(10).collect());

    let mut state = PipBoyState::new();
    state.refresh_quests(&qm, &names);

    // 行は完了 8 件ちょうど。全行 completed で、FormID 集合と名前が
    // セーブ/ESM の実測と一致すること。
    assert_eq!(state.quest_rows.len(), EXPECTED_COMPLETED.len());
    let row_ids: HashSet<u32> = state.quest_rows.iter().map(|q| q.form_id.0).collect();
    assert_eq!(row_ids, EXPECTED_COMPLETED.iter().copied().collect());
    for row in &state.quest_rows {
        assert!(row.completed, "{:08X} は完了行であること", row.form_id.0);
        let expected_name = &ctx.quest_map[&row.form_id].name;
        assert!(!expected_name.is_empty());
        assert_eq!(&row.name, expected_name);
    }
    // 対照クエスト (ステージ到達のみ) は行に出ない: Step 16 で是正した
    // 「表示中/完了/失敗の目標があるか、完了済みのときだけ行にする」
    // 規則が実データ規模でも保たれること。
    assert!(!state.quest_rows.iter().any(|q| q.form_id == in_progress));

    // Data ページ Quests タブの行数と選択も同じ集合を指す。
    state.page = PipPage::Data;
    state.data_tab = DataTab::Quests;
    assert_eq!(state.row_count(), EXPECTED_COMPLETED.len());
    let selected = &state.quest_rows[state.selection];
    assert!(EXPECTED_COMPLETED.contains(&selected.form_id.0));

    // ステータス: セーブヘッダの実測レベル 5 がそのまま保持される。
    // (AV スナップショットの残りは未モデル化 payload 内のため対象外。)
    let mut stats = PipStatsData::default();
    stats.level = 5;
    state.refresh_stats(stats);
    assert_eq!(state.stats.level, 5);

    // 所持品の境界: セーブの所持品は供給経路が無い (ACHR payload
    // 未モデル化) ため、空インベントリで行が生成されないことだけを
    // 固定する。実インベントリとの突き合わせは parser 側の
    // ACHR payload モデル化が前提で、レポートに follow-up として明記。
    let inv = PlayerInventory::default();
    state.refresh_items(&inv, |_| None);
    assert!(state.item_rows.is_empty());
    assert_eq!(state.total_carried_weight(), 0.0);
}
