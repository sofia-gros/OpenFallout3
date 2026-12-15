//! Step 19 第 1 スライスの実データ証拠テスト: GOTY 全マスター
//! (Fallout3.esm + DLC 5 本) をロードオーダーで読み、マルチマスター
//! セル／ワールドスペース索引が DLC 所有セルを所有プラグイン付きで
//! 解決できること、ベースゲームの引きが従来経路と一致すること、
//! マージ済みコンテキストの件数が独立計測 (ESM バイト列の直接集計)
//! と一致することを確認する。
//!
//! 実 ESM が無い環境ではスキップする (step15 / step17b と同じ方式)。

use std::path::PathBuf;

use fo3_esm::{CellIndexKind, EsmMasterContext, EsmReader, FormId, LoadOrder};

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const GOTY_FILES: [&str; 6] = [
    "Fallout3.esm",
    "Anchorage.esm",
    "ThePitt.esm",
    "BrokenSteel.esm",
    "PointLookout.esm",
    "Zeta.esm",
];

fn goty_order() -> Option<LoadOrder> {
    let dir = PathBuf::from(ESM_DIR);
    if !dir.join("Fallout3.esm").exists() {
        eprintln!("実 ESM が無いためスキップします: {}", ESM_DIR);
        return None;
    }
    let paths: Vec<PathBuf> = GOTY_FILES.iter().map(|f| dir.join(f)).collect();
    Some(LoadOrder::from_paths(&paths).expect("load order"))
}

#[test]
fn multi_master_index_resolves_dlc_cells() {
    let Some(order) = goty_order() else { return };
    let ctx = EsmMasterContext::load_from_load_order(&order).expect("load context");
    let index = &ctx.cell_index;

    // 独立計測 (ESM バイト列の直接集計) と一致する総数。
    assert_eq!(index.cell_count(), 50_755, "全マスターの相異なるセル数");
    assert_eq!(index.grid_slot_count(), 50_127, "グリッド枠数");

    // ベースゲームの室内セル。
    let base = index.cell(FormId(0x0000_3A34)).expect("MegatonWaterProcessingPlant");
    assert_eq!(base.plugin, 0);
    assert_eq!(base.edid, "MegatonWaterProcessingPlant");
    assert_eq!(base.kind, CellIndexKind::Interior);

    // DLC (Zeta) 所有の室内セル: ローカル 0x010085FC は全体空間で
    // プラグイン位置 5 を冠した 0x050085FC になる。
    let zeta = index.cell(FormId(0x0500_85FC)).expect("DLC05TestUtility");
    assert_eq!(zeta.plugin, 5);
    assert_eq!(zeta.edid, "DLC05TestUtility");
    assert_eq!(zeta.kind, CellIndexKind::Interior);

    // DLC ワールドスペースとその屋外セル (PointLookout)。
    let world = index.worldspace(FormId(0x0400_0802)).expect("DLC4Pointlookout");
    assert_eq!(world.plugin, 4);
    assert_eq!(world.edid, "DLC4Pointlookout");
    // (0,0) には無名セル 0x04003E25 と PointLookoutOrigin が同居し、
    // ファイル出現順の後勝ちで Origin が枠を取る (実データの衝突)。
    assert_eq!(
        index.exterior_cell(FormId(0x0400_0802), (0, 0)),
        Some(FormId(0x0400_08D3))
    );

    // ベースのワールドスペース。
    let wasteland = index.worldspace(FormId(0x0000_003C)).expect("Wasteland");
    assert_eq!(wasteland.edid, "Wasteland");
}

#[test]
fn base_game_lookups_match_current_path() {
    let Some(order) = goty_order() else { return };
    let ctx = EsmMasterContext::load_from_load_order(&order).expect("load context");
    let index = &ctx.cell_index;

    // 従来経路 (find_cell_by_edid) と同じセルへ行き着く。
    let esm_path = PathBuf::from(ESM_DIR).join("Fallout3.esm");
    let mut reader = EsmReader::open(&esm_path).expect("open Fallout3.esm");
    let (cell, _, _) = reader
        .find_cell_by_edid("MegatonWaterProcessingPlant")
        .expect("find cell")
        .expect("cell exists");
    assert_eq!(cell.form_id, FormId(0x0000_3A34));
    assert_eq!(
        index.cell(cell.form_id).map(|e| e.edid.as_str()),
        Some("MegatonWaterProcessingPlant")
    );

    // 従来経路 (ワールド領域走査) がグリッド (7,7) で返すセルと、
    // 索引のグリッド引きが一致する。
    let (_, group_start, group_end) = reader
        .find_world_by_edid("Wasteland")
        .expect("find world")
        .expect("world exists");
    let (_, cells) = reader
        .read_cells_in_world_region(group_start, group_end, Some((7, 7)), 0)
        .expect("read region");
    assert!(
        cells.iter().any(|(c, _, _)| c.form_id == FormId(0x0000_17A0)),
        "従来経路の (7,7) セルに 0x000017A0 が含まれる"
    );
    assert_eq!(
        index.exterior_cell(FormId(0x0000_003C), (7, 7)),
        Some(FormId(0x0000_17A0))
    );

    // Wasteland (0,0) はパーシステントセルと通常セルが同居する
    // 実在の衝突枠。索引はどちらか一方へ決定的に解決し、その
    // エントリは当該グリッドを名乗る。
    let slot = index
        .exterior_cell(FormId(0x0000_003C), (0, 0))
        .expect("(0,0) slot");
    assert!(slot == FormId(0x0000_2DB4) || slot == FormId(0x0000_1AF6));
    match index.cell(slot).map(|e| e.kind) {
        Some(CellIndexKind::Exterior {
            worldspace: Some(w),
            grid: Some((0, 0)),
        }) => assert_eq!(w, FormId(0x0000_003C)),
        other => panic!("(0,0) エントリの種別が不正: {:?}", other),
    }
}

#[test]
fn single_file_index_counts_match_independent_census() {
    let Some(order) = goty_order() else { return };
    let _ = &order;
    let esm_path = PathBuf::from(ESM_DIR).join("Fallout3.esm");
    let single = LoadOrder::from_paths(std::slice::from_ref(&esm_path)).expect("single order");
    let ctx = EsmMasterContext::load_from_load_order(&single).expect("load single");
    // Fallout3.esm 単体の独立集計: CELL 42,410 件 / WRLD 32 件。
    assert_eq!(ctx.cell_index.cell_count(), 42_410);
    assert_eq!(ctx.cell_index.worldspace_count(), 32);
}
