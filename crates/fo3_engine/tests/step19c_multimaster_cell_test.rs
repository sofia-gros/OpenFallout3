//! Step 19 第 3 スライスの実データ証拠テスト: セル本体の読み込みが
//! マルチマスター化され、DLC のセル／ワールドスペースへ本番経路
//! (`find_cells_for_target`) で到達できることを固定する (S19-1 解消)。
//!
//! 従来経路は `Fallout3.esm` 固定開封だったため、DLC セル EDID の
//! 検索は panic (セルが見つからない)、DLC ワールドも同様だった。
//! 本テストは:
//! 1. Zeta の室内セル DLC05TestUtility が本番経路で読み込め、
//!    FormID が全体空間 (0x050085FC) へ変換され、REFR 件数と ID 集合
//!    が Zeta.esm 直接読み＋全体化と一致すること。
//! 2. PointLookout のワールドが本番経路で読み込め、直接読み＋
//!    全体化と一致すること (PointLookoutOrigin 0x040008D3 を含む)。
//! 3. ベースゲームのセル／ワールドが従来経路 (Fallout3.esm 直接
//!    読み) と完全一致すること (全体化が恒等変換であることの裏付け)。
//! 4. ドア遷移の解決手順 (出自プラグイン特定→ローカル化→所有
//!    ファイル内検索) が DLC 内ドアの遷移先セルへ到達すること。
//!    旧手順の固定ファイル (Fallout3.esm) には遷移先自体が無い。
//!
//! 実 ESM が無い環境ではスキップする (step19 と同じ方式)。

use std::collections::HashSet;
use std::path::Path;

use fo3_engine::loader::{find_cells_for_target, localize_id};
use fo3_engine::types::GameTarget;
use fo3_esm::{EsmReader, FormId, LoadOrder};

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
/// Zeta 室内セル DLC05TestUtility の全体空間 FormID (STEP19A 実測)。
const ZETA_CELL: u32 = 0x0500_85FC;
/// PointLookout グリッド (0,0) のセル (STEP19A 実測)。
const PL_ORIGIN: u32 = 0x0400_08D3;
/// Wasteland グリッド (7,7) のセル (STEP19A 実測)。
const WASTELAND_7_7: u32 = 0x0000_17A0;

fn esm_available() -> bool {
    Path::new(ESM_DIR).join("Fallout3.esm").exists()
}

fn order() -> LoadOrder {
    LoadOrder::discover(Path::new(ESM_DIR)).expect("discover load order")
}

#[test]
fn dlc_interior_cell_loads_through_production_finder() {
    if !esm_available() {
        return;
    }
    let order = order();
    // 直接読み (Zeta.esm、ローカル空間) を期待値とする
    let mut direct_reader =
        EsmReader::open(Path::new(ESM_DIR).join("Zeta.esm")).expect("open Zeta");
    let (dcell, drefrs, _) = direct_reader
        .find_cell_by_edid("DLC05TestUtility")
        .expect("direct find")
        .expect("direct some");
    assert_eq!(dcell.form_id.0, 0x0100_85FC, "前提: ローカル ID");
    assert!(drefrs.len() > 100, "前提: 実データの配置数 {}", drefrs.len());

    let (_reader, cells, _grid) = find_cells_for_target(
        ESM_DIR,
        &GameTarget::Cell("DLC05TestUtility".to_string()),
    );
    assert_eq!(cells.len(), 1, "室内セルは単体で返る");
    let (cell, refrs, _) = &cells[0];
    assert_eq!(cell.form_id.0, ZETA_CELL, "セル ID は全体空間");
    assert_eq!(refrs.len(), drefrs.len(), "REFR 件数が直接読みと一致");

    let expected_refr: HashSet<u32> = drefrs
        .iter()
        .map(|r| order.globalize(5, r.form_id).unwrap().0)
        .collect();
    let actual_refr: HashSet<u32> = refrs.iter().map(|r| r.form_id.0).collect();
    assert_eq!(actual_refr, expected_refr, "REFR ID 集合が全体化と一致");
    let expected_base: HashSet<u32> = drefrs
        .iter()
        .map(|r| order.globalize(5, r.base_object).unwrap().0)
        .collect();
    let actual_base: HashSet<u32> = refrs.iter().map(|r| r.base_object.0).collect();
    assert_eq!(actual_base, expected_base, "ベース ID 集合が全体化と一致");
    // Zeta 自身の配置 (最上位 5) とベース参照 (最上位 0) が混在する
    assert!(actual_refr.iter().any(|id| id >> 24 == 5));
    assert!(actual_base.iter().any(|id| id >> 24 == 0));
}

#[test]
fn dlc_world_loads_through_production_finder() {
    if !esm_available() {
        return;
    }
    let order = order();
    // 直接読み (PointLookout.esm のリージョン読み、ローカル空間)
    let mut direct_reader =
        EsmReader::open(Path::new(ESM_DIR).join("PointLookout.esm")).expect("open PL");
    let (_, gs, ge) = direct_reader
        .find_world_by_edid("DLC4Pointlookout")
        .expect("direct world")
        .expect("direct world some");
    let (_, dcells) = direct_reader
        .read_cells_in_world_region(gs, ge, Some((0, 0)), 1)
        .expect("direct region");
    let expected: HashSet<u32> = dcells
        .iter()
        .map(|(c, _, _)| order.globalize(4, c.form_id).unwrap().0)
        .collect();

    let (_reader, cells, _grid) = find_cells_for_target(
        ESM_DIR,
        &GameTarget::World("DLC4Pointlookout".to_string(), Some((0, 0))),
    );
    let actual: HashSet<u32> = cells.iter().map(|(c, _, _)| c.form_id.0).collect();
    assert_eq!(actual, expected, "セル ID 集合が直接読み＋全体化と一致");
    let origin = cells
        .iter()
        .find(|(c, _, _)| c.form_id.0 == PL_ORIGIN)
        .expect("PointLookoutOrigin が含まれる");
    assert!(!origin.1.is_empty(), "起点セルに配置物がある");
}

#[test]
fn base_game_cells_match_legacy_direct_read() {
    if !esm_available() {
        return;
    }
    // 室内セル 2 件: 本番経路 == Fallout3.esm 直接読み (恒等変換)
    for edid in ["MegatonWaterProcessingPlant", "Vault101d"] {
        let mut direct_reader =
            EsmReader::open(Path::new(ESM_DIR).join("Fallout3.esm")).expect("open base");
        let (dcell, drefrs, _) = direct_reader
            .find_cell_by_edid(edid)
            .expect("direct find")
            .expect("direct some");
        let (_r, cells, _g) = find_cells_for_target(ESM_DIR, &GameTarget::Cell(edid.to_string()));
        assert_eq!(cells.len(), 1);
        let (cell, refrs, _) = &cells[0];
        assert_eq!(cell.form_id, dcell.form_id, "{} のセル ID", edid);
        let d_ids: Vec<u32> = drefrs.iter().map(|r| r.form_id.0).collect();
        let a_ids: Vec<u32> = refrs.iter().map(|r| r.form_id.0).collect();
        assert_eq!(a_ids, d_ids, "{} の REFR 列が従来と同一", edid);
    }
    // ワールド: Wasteland (7,7) に STEP19A 実測セルを含む
    let (_r, cells, _g) = find_cells_for_target(
        ESM_DIR,
        &GameTarget::World("Wasteland".to_string(), Some((7, 7))),
    );
    assert!(
        cells.iter().any(|(c, _, _)| c.form_id.0 == WASTELAND_7_7),
        "Wasteland (7,7) の実測セルが含まれる"
    );
}

/// Wasteland は全 6 プラグインが WRLD コピーを持ち、DLC がセルを
/// 追加・上書きする (実測: Fallout3 38,464 件 + DLC 側 248 件)。
/// 本番経路の結果が「全ファイル直接読みを全体化してマージした
/// 期待値 (後勝ち + 大規模ワールドの半径保持規則)」とセル集合・
/// REFR 集合の両方で一致することを固定する。単一ファイル読み
/// (勝ちコピーの Zeta のみ等) では一致しない。
#[test]
fn wasteland_world_merges_all_plugin_copies() {
    if !esm_available() {
        return;
    }
    let order = order();
    const FILES: [&str; 6] = [
        "Fallout3.esm",
        "Anchorage.esm",
        "ThePitt.esm",
        "BrokenSteel.esm",
        "PointLookout.esm",
        "Zeta.esm",
    ];
    for center in [(7, 7), (0, 0)] {
        // 期待値: 全ファイルの直接リージョン読みを全体化してマージ
        let mut expected: std::collections::HashMap<
            u32,
            (Option<(i32, i32)>, HashSet<u32>),
        > = std::collections::HashMap::new();
        for (plugin, file) in FILES.iter().enumerate() {
            let mut reader =
                EsmReader::open(Path::new(ESM_DIR).join(file)).expect("open plugin");
            let Some((_, gs, ge)) = reader
                .find_world_by_edid("Wasteland")
                .expect("direct world")
            else {
                continue;
            };
            let (_, bodies) = reader
                .read_cells_in_world_region(gs, ge, Some(center), 1)
                .expect("direct region");
            for (cell, refrs, _) in bodies {
                let gcell = order.globalize(plugin, cell.form_id).expect("g cell");
                let grefrs: HashSet<u32> = refrs
                    .iter()
                    .map(|r| order.globalize(plugin, r.form_id).expect("g refr").0)
                    .collect();
                expected.insert(gcell.0, (cell.grid, grefrs));
            }
        }
        // 大規模ワールドの保持規則 (中心から半径 1、グリッド無しは保持)
        expected.retain(|_, (grid, _)| match *grid {
            Some((gx, gy)) => (gx - center.0).abs() <= 1 && (gy - center.1).abs() <= 1,
            None => true,
        });

        let (_r, cells, _g) = find_cells_for_target(
            ESM_DIR,
            &GameTarget::World("Wasteland".to_string(), Some(center)),
        );
        let actual: std::collections::HashMap<u32, HashSet<u32>> = cells
            .iter()
            .map(|(c, refrs, _)| {
                (
                    c.form_id.0,
                    refrs.iter().map(|r| r.form_id.0).collect::<HashSet<u32>>(),
                )
            })
            .collect();
        let expected_ids: HashSet<u32> = expected.keys().copied().collect();
        let actual_ids: HashSet<u32> = actual.keys().copied().collect();
        assert_eq!(
            actual_ids, expected_ids,
            "中心 {:?} のセル集合が全プラグインマージと一致",
            center
        );
        for (id, (_, refrs)) in &expected {
            assert_eq!(
                actual.get(id),
                Some(refrs),
                "中心 {:?} のセル 0x{:08X} の REFR 集合 (勝ちコピー) が一致",
                center,
                id
            );
        }
    }
}

#[test]
fn door_resolution_reaches_dlc_dest_cell() {
    if !esm_available() {
        return;
    }
    let order = order();
    // PointLookout 内のテレポートドア対を実データから拾う:
    // PL の室内セルを走査し、遷移先が PL 自身 (ローカル最上位 1) の
    // ドアを持つセルを探す。
    let pl_path = Path::new(ESM_DIR).join("PointLookout.esm");
    let mut scan_reader = EsmReader::open(&pl_path).expect("open PL");
    let scan = scan_reader.scan_cell_index().expect("scan PL");
    let mut door_pair: Option<(FormId, String)> = None; // (全体 dest, 遷移元セル EDID)
    for scanned in scan.cells.iter().filter(|c| c.interior && !c.edid.is_empty()) {
        let Some((_, refrs, _)) = scan_reader
            .find_cell_by_edid(&scanned.edid)
            .expect("find interior")
        else {
            continue;
        };
        for refr in &refrs {
            if let Some(tp) = &refr.teleport {
                if tp.dest_door.0 >> 24 == 1 {
                    let global = order.globalize(4, tp.dest_door).expect("globalize dest");
                    door_pair = Some((global, scanned.edid.clone()));
                    break;
                }
            }
        }
        if door_pair.is_some() {
            break;
        }
    }
    let (dest_global, _from_edid) = door_pair.expect("PL 内ドア対が実データに存在する");
    assert_eq!(order.origin_of(dest_global), Some(4), "遷移先の出自は PL");

    // door.rs と同じ手順: 出自プラグイン特定 → ローカル化 → 所有
    // ファイル内で親セルを検索する。
    let local = localize_id(&order, 4, dest_global).expect("localize dest");
    assert_eq!(local.0 >> 24, 1, "ローカル ID は PL の自己位置を指す");
    let mut pl_reader = EsmReader::open(&pl_path).expect("open PL");
    let (found_cell, found_refrs, _, _) = pl_reader
        .find_cell_containing_refr(local)
        .expect("search containing")
        .expect("遷移先セルが見つかる");
    // 検索が返したセル本体に遷移先 REFR が実在することで裏付ける
    assert!(
        found_refrs.iter().any(|r| r.form_id == local),
        "解決したセル ({}) が遷移先ドアを実際に含む",
        found_cell.edid
    );

    // 旧手順 (Fallout3.esm 固定) では遷移先自体が存在しない
    let mut base_reader =
        EsmReader::open(Path::new(ESM_DIR).join("Fallout3.esm")).expect("open base");
    let in_base = base_reader
        .find_cell_containing_refr(dest_global)
        .expect("search base");
    assert!(in_base.is_none(), "旧固定ファイルには遷移先が無い");
}

#[test]
fn localize_globalize_round_trip_on_real_order() {
    if !esm_available() {
        return;
    }
    let order = order();
    // Zeta 自身のレコード: ローカル 0x01.. → 全体 0x05.. → 復元
    let global = order.globalize(5, FormId(0x0100_85FC)).expect("globalize");
    assert_eq!(global.0, ZETA_CELL);
    assert_eq!(
        localize_id(&order, 5, global).expect("localize").0,
        0x0100_85FC
    );
    // Zeta から見たベース参照: ローカル最上位 0 → 全体でも 0 → 復元
    let base_ref = order.globalize(5, FormId(0x0001_2345)).expect("globalize base");
    assert_eq!(base_ref.0, 0x0001_2345);
    assert_eq!(
        localize_id(&order, 5, base_ref).expect("localize base").0,
        0x0001_2345
    );
}
