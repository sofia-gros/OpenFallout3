//! Step 19 第 1 スライスの実データ証拠テスト (エンジン側 API):
//! ローダーの解決 API が GOTY 全マスターの索引を使い、DLC 所有セルを
//! 所有プラグインのファイル名まで含めて解決できることを確認する。
//!
//! 実 ESM が無い環境ではスキップする (step17b と同じ方式)。

use std::path::PathBuf;

use fo3_engine::loader::{plugin_file_of, resolve_cell, resolve_exterior_cell, resolve_worldspace};
use fo3_esm::{CellIndexKind, EsmMasterContext, FormId, LoadOrder};

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const GOTY_FILES: [&str; 6] = [
    "Fallout3.esm",
    "Anchorage.esm",
    "ThePitt.esm",
    "BrokenSteel.esm",
    "PointLookout.esm",
    "Zeta.esm",
];

#[test]
fn engine_api_resolves_cells_across_masters() {
    let dir = PathBuf::from(ESM_DIR);
    if !dir.join("Fallout3.esm").exists() {
        eprintln!("実 ESM が無いためスキップします: {}", ESM_DIR);
        return;
    }
    let paths: Vec<PathBuf> = GOTY_FILES.iter().map(|f| dir.join(f)).collect();
    let order = LoadOrder::from_paths(&paths).expect("load order");
    let ctx = EsmMasterContext::load_from_load_order(&order).expect("load context");

    // DLC (Zeta) の室内セル → 所有プラグインは Zeta.esm。
    let zeta = resolve_cell(&ctx, FormId(0x0500_85FC)).expect("zeta cell");
    assert_eq!(zeta.kind, CellIndexKind::Interior);
    assert_eq!(plugin_file_of(&order, zeta.plugin), Some("Zeta.esm"));

    // ワールドスペース + グリッド → 屋外セル (PointLookout)。
    let cell = resolve_exterior_cell(&ctx, FormId(0x0400_0802), (0, 0)).expect("pl cell");
    assert_eq!(cell.form_id, FormId(0x0400_08D3)); // PointLookoutOrigin
    assert_eq!(cell.edid, "PointLookoutOrigin");
    assert_eq!(plugin_file_of(&order, cell.plugin), Some("PointLookout.esm"));

    // ワールドスペース自体の解決。
    let world = resolve_worldspace(&ctx, FormId(0x0000_003C)).expect("wasteland");
    assert_eq!(world.edid, "Wasteland");

    // 存在しない FormID は None。
    assert!(resolve_cell(&ctx, FormId(0x0F00_0001)).is_none());
    assert!(resolve_exterior_cell(&ctx, FormId(0x0000_003C), (999, 999)).is_none());
}
