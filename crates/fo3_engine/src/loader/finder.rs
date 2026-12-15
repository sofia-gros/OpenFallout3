//! ESM からのターゲットセル・近傍セル・ワールドスペースのセル探索モジュール。
//!
//! Step 19 第 3 スライス (S19-1 解消): 探索は `Fallout3.esm` 固定では
//! なく、[`plugin_resolve`] の解決材料 (ロードオーダー＋全プラグイン
//! 走査) で EDID の所有プラグインを特定し、そのファイルから本体を
//! 読んで全体空間へ変換する。DLC のセル／ワールドスペースにも到達
//! できる。プラグイン 0 のみのデータでは従来と同一の結果になる
//! (全体化は恒等変換)。
//!
//! 戻り値の第 1 要素のリーダーは地形テクスチャ表 (LTEX) の読み元で、
//! 従来どおり `Fallout3.esm` のものを返す (LTEX はベースゲーム側に
//! 定義され、DLC の地形もそちらを参照する。DLC 自身の LTEX を含む
//! 全体空間の表への統合は S19-4 として残る)。
//!
//! 参照元: Gamebryo 2.6 セルグラフ走査, `references/openmw/components/esm4/loadcell.hpp`

use std::fs::File;
use std::io::{self, BufReader};
use std::path::Path;

use fo3_esm::{CellRecord, EsmReader, FormId, LandRecord, RefrRecord, WorldRecord};

use crate::types::GameTarget;

use super::plugin_resolve::{self, PluginResolution};

/// セル本体 1 件分 (セル・配置・地形)。
type CellBody = (CellRecord, Vec<RefrRecord>, Option<LandRecord>);

/// ターゲット指定に基づき ESM から対象セル群および近傍セル・LAND を探索・抽出する。
///
/// 第 3 戻り値はグリッド帰属表 (グリッド座標 → セル FormID 一覧) で、
/// ワールド系ターゲットでのみ意味を持つ。グリッド座標を持たないセルは
/// 範囲内の全グリッドへ帰属させる (WorldStreamer の参照数管理と対)。
/// 返される FormID はすべて全体空間 (プラグイン 0 では従来と同一)。
pub fn find_cells_for_target(
    data_dir: &str,
    target: &GameTarget,
) -> (
    EsmReader<BufReader<File>>,
    Vec<CellBody>,
    Vec<((i32, i32), Vec<u32>)>,
) {
    let res = plugin_resolve::resolution_for(Path::new(data_dir))
        .expect("プラグイン解決材料を構築できませんでした");

    let mut cells_by_grid: Vec<((i32, i32), Vec<u32>)> = Vec::new();

    let (used_plugin, reader, cells): (usize, EsmReader<BufReader<File>>, Vec<CellBody>) =
        match target {
            GameTarget::NewGame { .. } => {
                println!("ESM からニューゲーム初期セル \"Vault101d\" を検索中...");
                match load_cell_with_neighbors(&res, "Vault101d", 0).expect("find Vault101d") {
                    Some((plugin, reader, cells)) => (plugin, reader, cells),
                    None => (0, open_reader(&res, 0), Vec::new()),
                }
            }
            GameTarget::Cell(cell_edid) => {
                println!("ESM からセル \"{}\" および近傍セルを検索中...", cell_edid);
                load_cell_with_neighbors(&res, cell_edid, 1)
                    .expect("Failed to find cell and neighbors")
                    .unwrap_or_else(|| panic!("セル \"{}\" が見つかりませんでした", cell_edid))
            }
            GameTarget::World(world_edid, grid_opt) => {
                println!("ESM からワールド \"{}\" を検索中...", world_edid);
                let rw = res
                    .world_by_edid(world_edid)
                    .unwrap_or_else(|| {
                        panic!("ワールドスペース \"{}\" が見つかりませんでした", world_edid)
                    });
                // セル内容はコピーを持つ全プラグインのマージが実体
                // (単一ファイル読みでは他プラグインの追加・上書きを
                // 取りこぼす)。
                let (cells, win_world, resolved_center) =
                    load_world_region(&res, rw.form_id, *grid_opt, 1)
                        .unwrap_or_else(|| {
                            panic!("ワールドスペース \"{}\" が見つかりませんでした", world_edid)
                        });
                if let Some((win_plugin, world_rec)) = &win_world {
                    println!(
                        "ワールドスペース発見: \"{}\" (FormID: 0x{:08X}, 表示名: {:?})",
                        world_rec.edid,
                        res.order
                            .globalize(*win_plugin, world_rec.form_id)
                            .map(|f| f.0)
                            .unwrap_or(world_rec.form_id.0),
                        world_rec.full_name
                    );
                }
                println!(
                    "走査結果: 解決中心グリッド: {:?}, 取得セル数: {}",
                    resolved_center,
                    cells.len()
                );
                if cells.is_empty() {
                    panic!(
                        "ワールド \"{}\" 内に指定グリッドのセルが見つかりませんでした",
                        world_edid
                    );
                }
                let reader = open_reader(&res, rw.plugin);
                // グリッド帰属表: 座標を持つセルは自グリッドへ、持たないセル
                // (パーシステントセル等) は範囲内の全グリッドへ帰属させる。
                {
                    let mut gridless: Vec<u32> = Vec::new();
                    for (cell, _, _) in &cells {
                        match cell.grid {
                            Some(g) => {
                                let entry = cells_by_grid
                                    .iter_mut()
                                    .find(|(grid, _)| *grid == g);
                                match entry {
                                    Some((_, ids)) => ids.push(cell.form_id.0),
                                    None => cells_by_grid.push((g, vec![cell.form_id.0])),
                                }
                            }
                            None => gridless.push(cell.form_id.0),
                        }
                    }
                    if !gridless.is_empty() {
                        for (_, ids) in cells_by_grid.iter_mut() {
                            ids.extend(gridless.iter().copied());
                        }
                    }
                }
                (rw.plugin, reader, cells)
            }
            GameTarget::WorldGrids(world_edid, grids) => {
                let rw = res
                    .world_by_edid(world_edid)
                    .expect("Failed to search world");
                let reader = open_reader(&res, rw.plugin);
                let mut all_cells = Vec::new();
                for g in grids {
                    if let Some((mut cells, _, _)) =
                        load_world_region(&res, rw.form_id, Some(*g), 0)
                    {
                        let ids: Vec<u32> = cells.iter().map(|(c, _, _)| c.form_id.0).collect();
                        cells_by_grid.push((*g, ids));
                        all_cells.append(&mut cells);
                    }
                }
                (rw.plugin, reader, all_cells)
            }
            _ => unreachable!(),
        };

    println!("ロード対象セル数: {}", cells.len());
    (return_reader(&res, used_plugin, reader), cells, cells_by_grid)
}

/// 解決済みプラグインのファイルを開く (開封失敗は従来どおり panic)。
fn open_reader(res: &PluginResolution, plugin: usize) -> EsmReader<BufReader<File>> {
    plugin_resolve::open_plugin_reader(res, plugin)
        .unwrap_or_else(|| panic!("プラグイン {} を開けませんでした", plugin))
}

/// LTEX 表の読み元リーダー: ベースプラグインが対象プラグインと
/// 異なればそちらを開いて返す (モジュール冒頭の注記参照)。
fn return_reader(
    res: &PluginResolution,
    used_plugin: usize,
    used_reader: EsmReader<BufReader<File>>,
) -> EsmReader<BufReader<File>> {
    match res.base_plugin() {
        Some(base) if base != used_plugin => {
            plugin_resolve::open_plugin_reader(res, base).unwrap_or(used_reader)
        }
        _ => used_reader,
    }
}

/// セル列すべてを全体空間へ変換する。
fn globalize_all(res: &PluginResolution, plugin: usize, cells: &mut [CellBody]) {
    for (cell, refrs, land) in cells.iter_mut() {
        plugin_resolve::globalize_cell_body(&res.order, plugin, cell, refrs, land);
    }
}

/// ワールドのリージョン読みを、コピーを持つ全プラグインから行い
/// 全体空間 FormID でマージした結果 (セル列, 勝ちコピーのワールド
/// レコード, 解決中心) を返す。コピーが無い場合は None。
///
/// ワールドのセル内容は単一ファイルではなく全コピーの合算が実体
/// である (plugin_resolve::world_copies の実測参照)。同 ID セルは
/// 後のプラグインのコピーが置き換える (ロードオーダーの上書き
/// 規則)。中心未指定時は最初に読めたコピーの解決中心を以降の
/// コピーにも使い、全コピーが同じ近傍を読むようにする。
/// 大規模ワールド (索引上の屋外セル総数 > 25) では、各ファイル
/// 読みの小規模一括返却が持ち込んだ半径外セルをマージ後に落とす
/// (`read_cells_in_world_region` の保持規則と同じ条件)。
fn load_world_region(
    res: &PluginResolution,
    world_global: FormId,
    center: Option<(i32, i32)>,
    radius: i32,
) -> Option<(Vec<CellBody>, Option<(usize, WorldRecord)>, Option<(i32, i32)>)> {
    let copies = res.world_copies(world_global);
    if copies.is_empty() {
        return None;
    }
    let mut merged: Vec<CellBody> = Vec::new();
    let mut positions: std::collections::HashMap<FormId, usize> = std::collections::HashMap::new();
    let mut win_world: Option<(usize, WorldRecord)> = None;
    let mut effective_center = center;
    for (plugin, edid) in &copies {
        let mut reader = open_reader(res, *plugin);
        let Some((world_rec, group_start, group_end)) =
            reader.find_world_by_edid(edid).ok().flatten()
        else {
            continue;
        };
        let Ok((resolved, mut bodies)) =
            reader.read_cells_in_world_region(group_start, group_end, effective_center, radius)
        else {
            continue;
        };
        if effective_center.is_none() {
            effective_center = resolved;
        }
        win_world = Some((*plugin, world_rec));
        globalize_all(res, *plugin, &mut bodies);
        for body in bodies {
            match positions.get(&body.0.form_id) {
                Some(&i) => merged[i] = body,
                None => {
                    positions.insert(body.0.form_id, merged.len());
                    merged.push(body);
                }
            }
        }
    }
    if let Some(c) = center {
        if res.world_exterior_cell_count(world_global) > 25 {
            merged.retain(|(cell, _, _)| match cell.grid {
                Some((gx, gy)) => (gx - c.0).abs() <= radius && (gy - c.1).abs() <= radius,
                None => true,
            });
        }
    }
    Some((merged, win_world, effective_center))
}

/// セル EDID の勝ちコピーを所有プラグインから読み、室内なら単体、
/// 屋外なら所属ワールド内の近傍 (半径 `radius` マス) を返す。
///
/// 従来の `EsmReader::find_cell_and_neighbors` と同じ構成だが、近傍の
/// ワールドは固定名 ("Wasteland") ではなくセル自身の所属ワールドを
/// 使う (DLC の屋外セルや他ワールドのセルでも正しく近傍が取れる)。
fn load_cell_with_neighbors(
    res: &PluginResolution,
    edid: &str,
    radius: i32,
) -> io::Result<Option<(usize, EsmReader<BufReader<File>>, Vec<CellBody>)>> {
    let Some(rc) = res.cell_by_edid(edid) else {
        return Ok(None);
    };
    let mut reader = open_reader(res, rc.plugin);
    let Some((cell, refrs, land)) = reader.find_cell_by_edid(edid)? else {
        return Ok(None);
    };
    if rc.interior {
        let mut body = (cell, refrs, land);
        globalize_all(res, rc.plugin, std::slice::from_mut(&mut body));
        return Ok(Some((rc.plugin, reader, vec![body])));
    }
    // 屋外: 所属ワールドが引ける場合のみ近傍を読む (引けない場合は
    // 従来のフォールバックと同じくセル単体を返す)。近傍はセル自身の
    // ファイルではなく、ワールドのコピーを持つ全プラグインの
    // マージから取る (World 本体読みと同じ実体)。
    if let (Some(world_global), Some(grid)) = (rc.worldspace, rc.grid) {
        if let Some((cells, _, _)) = load_world_region(res, world_global, Some(grid), radius) {
            if !cells.is_empty() {
                return Ok(Some((rc.plugin, reader, cells)));
            }
        }
    }
    let mut body = (cell, refrs, land);
    globalize_all(res, rc.plugin, std::slice::from_mut(&mut body));
    Ok(Some((rc.plugin, reader, vec![body])))
}
