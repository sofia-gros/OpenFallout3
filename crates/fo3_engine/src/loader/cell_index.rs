//! マルチマスター セル／ワールドスペース解決 API (Step 19 第 1 スライス)。
//!
//! [`EsmMasterContext::cell_index`] へのローダー側の窓口。従来、セルを
//! FormID で引く手段が無く、セル探索は `Fallout3.esm` 単独走査
//! (`finder::find_cells_for_target`) に限られていた。本モジュールは
//! 「どのプラグインの・どのセル／ワールドスペースか」を全体空間
//! FormID から即座に返す。セル本体の読み込み経路 (finder / ドア遷移 /
//! セーブロード時のセル切替) への接続は Step 19 本体の担当で、
//! 接続点は STEP19A-REPORT に明記した。
//!
//! 参照元: `fo3_esm::cell_index` (索引の構築と原典根拠)

use fo3_esm::{CellIndexEntry, EsmMasterContext, FormId, LoadOrder, WorldspaceIndexEntry};

/// セル FormID (全体空間) を索引で解決する。
/// 戻り値のエントリは種別 (室内／屋外・所属ワールドスペース・
/// グリッド) と所有プラグイン位置を持つ。
pub fn resolve_cell<'a>(context: &'a EsmMasterContext, id: FormId) -> Option<&'a CellIndexEntry> {
    context.cell_index.cell(id)
}

/// ワールドスペース FormID (全体空間) を索引で解決する。
pub fn resolve_worldspace<'a>(
    context: &'a EsmMasterContext,
    id: FormId,
) -> Option<&'a WorldspaceIndexEntry> {
    context.cell_index.worldspace(id)
}

/// ワールドスペースとグリッド座標から屋外セルを解決する。
/// セーブロード時の常駐セル特定や、ドア遷移先が屋外セルの場合の
/// 逆引きに使う。
pub fn resolve_exterior_cell<'a>(
    context: &'a EsmMasterContext,
    worldspace: FormId,
    grid: (i32, i32),
) -> Option<&'a CellIndexEntry> {
    let id = context.cell_index.exterior_cell(worldspace, grid)?;
    context.cell_index.cell(id)
}

/// 索引エントリの所有プラグインのファイル名をロードオーダーから引く。
/// セル本体を読み込む際に開くべきプラグインファイルの特定に使う。
pub fn plugin_file_of<'a>(order: &'a LoadOrder, plugin: usize) -> Option<&'a str> {
    order.plugins().get(plugin).map(|p| p.file_name.as_str())
}
