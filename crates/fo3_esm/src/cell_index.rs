//! # マルチマスター セル／ワールドスペース索引 (Step 19 第 1 スライス)
//!
//! ロードオーダー全体を対象に、セル (CELL) とワールドスペース (WRLD) を
//! 全体空間 FormID で引くための索引。従来はマスターコンテキストにセルが
//! 一切登録されておらず、セル探索 (`fo3_engine::loader::finder`) は
//! `Fallout3.esm` 単独走査に限られていたため、DLC や他マスターのセルへ
//! 到達できなかった (SEAMS.md Step 15 節の持ち越し)。
//!
//! ## 原典での索引の形
//!
//! 本体のデータマネージャはプラグインごとに CELL / WRLD グループ階層を
//! 読み込み、レコードを全体空間 FormID (最上位バイト = ロードオーダー
//! 位置) で一元管理する。他種別レコードと同じ解決経路であり、セルだけが
//! 別扱いになることはない。本モジュールの [`LoadOrder::globalize`] に
//! よる全体化と後勝ち上書きは、その意味論を既存マップ群
//! ([`crate::master::EsmMasterContext`]) と揃えたものである。
//!
//! 屋外セルの所属ワールドスペースはサブレコードではなく、ファイル内の
//! グループ階層 (WRLD レコードに続く World Children グループ配下) で
//! 決まる (`knowledge/worldspace_cells.md`、
//! `references/openmw/components/esm4/loadwrld.hpp`)。走査はこの階層を
//! ヘッダー単位で辿り、CELL / WRLD レコード本体だけを読む
//! (子グループはサイズで読み飛ばす。Step 15 の NAVM ヘッダー走査と
//! 同じ方式)。
//!
//! グリッド引きは (ワールドスペース, X, Y) → セル FormID。本体データ
//! には同一グリッドを名乗るセルが複数実在する (実測: GOTY 全マスターで
//! 50,127 グリッド枠に対し衝突 30 件、大半はテストワールドと
//! パーシステントセルの (0,0))。本索引では登録順の後勝ちで決定的に
//! 1 件へ解決し、衝突自体はデータの性質として扱う。

use std::collections::HashMap;

use crate::load_order::LoadOrder;
use crate::types::FormId;

/// 1 プラグイン分の走査結果 (ローカル空間、ファイル出現順)。
///
/// [`EsmReader::scan_cell_index`] が生成し、
/// [`CellWorldIndex::absorb_local`] が全体空間へ変換しながら取り込む。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RawCellScan {
    /// 出現順のセル走査結果。
    pub cells: Vec<ScannedCell>,
    /// 出現順のワールドスペース走査結果。
    pub worldspaces: Vec<ScannedWorld>,
}

/// 走査で得た 1 セル分の最小情報 (ローカル空間)。
#[derive(Clone, Debug, PartialEq)]
pub struct ScannedCell {
    /// セルの FormID (保持ファイルのローカル空間)。
    pub form_id: FormId,
    /// EditorID (EDID、無い場合は空文字列)。
    pub edid: String,
    /// 室内セルか (DATA フラグ 0x0001)。
    pub interior: bool,
    /// 所属ワールドスペースの FormID (ローカル空間)。
    /// 室内セルおよび階層外の屋外セルでは `None`。
    pub worldspace: Option<FormId>,
    /// 屋外グリッド座標 (XCLC)。室内セルでは `None`。
    pub grid: Option<(i32, i32)>,
}

/// 走査で得た 1 ワールドスペース分の最小情報 (ローカル空間)。
#[derive(Clone, Debug, PartialEq)]
pub struct ScannedWorld {
    /// ワールドスペースの FormID (ローカル空間)。
    pub form_id: FormId,
    /// EditorID (EDID、無い場合は空文字列)。
    pub edid: String,
}

/// 索引内でのセルの種別 (全体空間)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellIndexKind {
    /// 室内セル。
    Interior,
    /// 屋外セル。所属ワールドスペースとグリッド座標 (いずれも
    /// データに存在する場合のみ)。
    Exterior {
        /// 所属ワールドスペースの全体空間 FormID。
        worldspace: Option<FormId>,
        /// グリッド座標 (XCLC)。
        grid: Option<(i32, i32)>,
    },
}

/// 索引内の 1 セル (全体空間 FormID キー)。
#[derive(Clone, Debug, PartialEq)]
pub struct CellIndexEntry {
    /// セルの全体空間 FormID。
    pub form_id: FormId,
    /// このセルの勝ちコピーを保持するプラグインのロードオーダー位置。
    pub plugin: usize,
    /// EditorID (勝ちコピー由来)。
    pub edid: String,
    /// セル種別。
    pub kind: CellIndexKind,
}

/// 索引内の 1 ワールドスペース (全体空間 FormID キー)。
#[derive(Clone, Debug, PartialEq)]
pub struct WorldspaceIndexEntry {
    /// ワールドスペースの全体空間 FormID。
    pub form_id: FormId,
    /// 勝ちコピーを保持するプラグインのロードオーダー位置。
    pub plugin: usize,
    /// EditorID (勝ちコピー由来)。
    pub edid: String,
}

/// ロードオーダー全体のセル／ワールドスペース索引 (全体空間)。
///
/// 構築は [`crate::master::EsmMasterContext::load_from_load_order`] が
/// マップ群のマージと並行して行い、結果は
/// [`crate::master::EsmMasterContext::cell_index`] に保持される。
/// 単一ファイル文脈 ([`crate::master::EsmMasterContext::load_from_reader`])
/// ではローカル空間のまま `plugin = 0` で登録される。
#[derive(Clone, Debug, Default)]
pub struct CellWorldIndex {
    cells: HashMap<FormId, CellIndexEntry>,
    worldspaces: HashMap<FormId, WorldspaceIndexEntry>,
    /// (ワールドスペース, グリッド X, グリッド Y) → セル FormID。
    /// 同一枠の衝突は登録順の後勝ち (モジュール冒頭の注記参照)。
    grid_index: HashMap<(FormId, i32, i32), FormId>,
}

impl CellWorldIndex {
    /// 空の索引。
    pub fn new() -> Self {
        Self::default()
    }

    /// 1 プラグイン分の走査結果をローカル空間のまま取り込む
    /// (単一ファイル文脈用、`plugin = 0`、FormID は変換しない)。
    pub fn from_local_scan(scan: &RawCellScan) -> Self {
        let mut index = Self::new();
        index.absorb_entries(scan, 0, |id| Some(id), |id| Some(id));
        index
    }

    /// 1 プラグイン分の走査結果を全体空間へ変換しながら取り込む
    /// (後勝ち)。`plugin` は走査元ファイルのロードオーダー位置。
    pub fn absorb_local(&mut self, scan: &RawCellScan, order: &LoadOrder, plugin: usize) {
        self.absorb_entries(
            scan,
            plugin,
            |id| order.globalize(plugin, id),
            |id| order.globalize(plugin, id),
        );
    }

    /// 走査結果の取り込み本体。`globalize` はセル自身の FormID、
    /// `globalize_world` は所属ワールドスペース参照の変換。
    fn absorb_entries(
        &mut self,
        scan: &RawCellScan,
        plugin: usize,
        globalize: impl Fn(FormId) -> Option<FormId>,
        globalize_world: impl Fn(FormId) -> Option<FormId>,
    ) {
        for world in &scan.worldspaces {
            if let Some(global) = globalize(world.form_id) {
                self.worldspaces.insert(
                    global,
                    WorldspaceIndexEntry {
                        form_id: global,
                        plugin,
                        edid: world.edid.clone(),
                    },
                );
            }
        }
        for cell in &scan.cells {
            let Some(global) = globalize(cell.form_id) else {
                continue;
            };
            let kind = if cell.interior {
                CellIndexKind::Interior
            } else {
                CellIndexKind::Exterior {
                    worldspace: cell.worldspace.and_then(&globalize_world),
                    grid: cell.grid,
                }
            };
            // 上書きで旧コピーがグリッド枠を占有していたら解放する
            // (枠が他セルのものに変わっていた場合は触らない)。
            if let Some(old) = self.cells.get(&global) {
                if let CellIndexKind::Exterior {
                    worldspace: Some(w),
                    grid: Some((gx, gy)),
                } = old.kind
                {
                    let key = (w, gx, gy);
                    if self.grid_index.get(&key) == Some(&global) {
                        self.grid_index.remove(&key);
                    }
                }
            }
            if let CellIndexKind::Exterior {
                worldspace: Some(w),
                grid: Some((gx, gy)),
            } = kind
            {
                self.grid_index.insert((w, gx, gy), global);
            }
            self.cells.insert(
                global,
                CellIndexEntry {
                    form_id: global,
                    plugin,
                    edid: cell.edid.clone(),
                    kind,
                },
            );
        }
    }

    /// セル FormID (全体空間) から索引エントリを引く。
    pub fn cell(&self, id: FormId) -> Option<&CellIndexEntry> {
        self.cells.get(&id)
    }

    /// ワールドスペース FormID (全体空間) から索引エントリを引く。
    pub fn worldspace(&self, id: FormId) -> Option<&WorldspaceIndexEntry> {
        self.worldspaces.get(&id)
    }

    /// ワールドスペースとグリッド座標から屋外セルを引く。
    pub fn exterior_cell(&self, worldspace: FormId, grid: (i32, i32)) -> Option<FormId> {
        self.grid_index
            .get(&(worldspace, grid.0, grid.1))
            .copied()
    }

    /// 登録セル総数。
    pub fn cell_count(&self) -> usize {
        self.cells.len()
    }

    /// 登録ワールドスペース総数。
    pub fn worldspace_count(&self) -> usize {
        self.worldspaces.len()
    }

    /// グリッド枠の総数。
    pub fn grid_slot_count(&self) -> usize {
        self.grid_index.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::load_order::PluginInfo;
    use std::path::PathBuf;

    fn info(name: &str, masters: &[&str]) -> PluginInfo {
        PluginInfo {
            file_name: name.to_string(),
            path: PathBuf::from(name),
            masters: masters.iter().map(|s| s.to_string()).collect(),
            is_master: true,
        }
    }

    fn cell(id: u32, interior: bool, world: Option<u32>, grid: Option<(i32, i32)>) -> ScannedCell {
        ScannedCell {
            form_id: FormId(id),
            edid: String::new(),
            interior,
            worldspace: world.map(FormId),
            grid,
        }
    }

    #[test]
    fn merge_globalizes_and_later_plugin_wins() {
        let order = LoadOrder::new(vec![
            info("Base.esm", &[]),
            info("Dlc.esm", &["Base.esm"]),
        ])
        .unwrap();

        // ベース: 室内 0x10、ワールド 0x3C とその屋外セル (1,2)。
        let mut base = RawCellScan::default();
        base.worldspaces.push(ScannedWorld {
            form_id: FormId(0x3C),
            edid: "BaseWorld".into(),
        });
        base.cells.push(cell(0x10, true, None, None));
        base.cells.push(cell(0x20, false, Some(0x3C), Some((1, 2))));

        // DLC (ローカル空間: 自ファイル = top 1): 室内 0x01000099、
        // ベース室内 0x10 の上書き、ワールド 0x3C 配下へ屋外セル追加。
        let mut dlc = RawCellScan::default();
        dlc.cells.push(cell(0x0100_0099, true, None, None));
        dlc.cells.push(cell(0x10, true, None, None));
        dlc.cells.push(cell(0x0100_0077, false, Some(0x3C), Some((5, 5))));

        let mut index = CellWorldIndex::new();
        index.absorb_local(&base, &order, 0);
        index.absorb_local(&dlc, &order, 1);

        // DLC 室内は全体空間 0x01000099 でプラグイン 1 所有。
        let e = index.cell(FormId(0x0100_0099)).unwrap();
        assert_eq!(e.plugin, 1);
        assert_eq!(e.kind, CellIndexKind::Interior);
        // 上書きされた室内はプラグイン 1 が勝ちコピー。
        assert_eq!(index.cell(FormId(0x10)).unwrap().plugin, 1);
        // ベース屋外セルはグリッドで引ける。
        assert_eq!(
            index.exterior_cell(FormId(0x3C), (1, 2)),
            Some(FormId(0x20))
        );
        // DLC がベースワールドへ足した屋外セルも同じ引き方ができる
        // (所属参照は DLC のローカル空間から全体化される)。
        assert_eq!(
            index.exterior_cell(FormId(0x3C), (5, 5)),
            Some(FormId(0x0100_0077))
        );
        assert_eq!(index.worldspace(FormId(0x3C)).unwrap().edid, "BaseWorld");
        assert_eq!(index.cell_count(), 4);
    }

    #[test]
    fn override_releases_old_grid_slot() {
        let order = LoadOrder::new(vec![
            info("Base.esm", &[]),
            info("Dlc.esm", &["Base.esm"]),
        ])
        .unwrap();
        let mut base = RawCellScan::default();
        base.cells.push(cell(0x20, false, Some(0x3C), Some((1, 2))));
        // DLC が同じセルを別グリッドへ移す上書き。
        let mut dlc = RawCellScan::default();
        dlc.cells.push(cell(0x20, false, Some(0x3C), Some((9, 9))));

        let mut index = CellWorldIndex::new();
        index.absorb_local(&base, &order, 0);
        index.absorb_local(&dlc, &order, 1);

        assert_eq!(index.exterior_cell(FormId(0x3C), (1, 2)), None);
        assert_eq!(
            index.exterior_cell(FormId(0x3C), (9, 9)),
            Some(FormId(0x20))
        );
        assert_eq!(index.grid_slot_count(), 1);
    }
}
