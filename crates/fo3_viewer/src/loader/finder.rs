//! ESM からのターゲットセル・近傍セル・ワールドスペースのセル探索モジュール。
//!
//! 参照元: Gamebryo 2.6 セルグラフ走査, `references/openmw/components/esm4/loadcell.hpp`

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use fo3_esm::{CellRecord, EsmReader, LandRecord, RefrRecord};

use crate::types::ViewerTarget;

/// ターゲット指定に基づき ESM から対象セル群および近傍セル・LAND を探索・抽出する。
///
/// 第 3 戻り値はグリッド帰属表 (グリッド座標 → セル FormID 一覧) で、
/// ワールド系ターゲットでのみ意味を持つ。グリッド座標を持たないセルは
/// 範囲内の全グリッドへ帰属させる (WorldStreamer の参照数管理と対)。
pub fn find_cells_for_target(
    data_dir: &str,
    target: &ViewerTarget,
) -> (
    EsmReader<BufReader<File>>,
    Vec<(CellRecord, Vec<RefrRecord>, Option<LandRecord>)>,
    Vec<((i32, i32), Vec<u32>)>,
) {
    let esm_path = Path::new(data_dir).join("Fallout3.esm");
    let mut esm_reader = EsmReader::open(&esm_path).expect("Failed to open Fallout3.esm");

    let mut cells_by_grid: Vec<((i32, i32), Vec<u32>)> = Vec::new();

    let cells: Vec<(CellRecord, Vec<RefrRecord>, Option<LandRecord>)> = match target {
        ViewerTarget::NewGame { .. } => {
            println!("ESM からニューゲーム初期セル \"Vault101d\" を検索中...");
            esm_reader
                .find_cell_and_neighbors("Vault101d", 0)
                .expect("find Vault101d")
                .unwrap_or_default()
        }
        ViewerTarget::Cell(cell_edid) => {
            println!("ESM からセル \"{}\" および近傍セルを検索中...", cell_edid);
            esm_reader
                .find_cell_and_neighbors(cell_edid, 1)
                .expect("Failed to find cell and neighbors")
                .unwrap_or_else(|| panic!("セル \"{}\" が見つかりませんでした", cell_edid))
        }
        ViewerTarget::World(world_edid, grid_opt) => {
            println!("ESM からワールド \"{}\" を検索中...", world_edid);
            let (world_rec, group_start, group_end) = esm_reader
                .find_world_by_edid(world_edid)
                .expect("Failed to search world")
                .unwrap_or_else(|| {
                    panic!("ワールドスペース \"{}\" が見つかりませんでした", world_edid)
                });
            println!(
                "ワールドスペース発見: \"{}\" (FormID: 0x{:08X}, 表示名: {:?})",
                world_rec.edid, world_rec.form_id.0, world_rec.full_name
            );
            let (resolved_center, cells) = esm_reader
                .read_cells_in_world_region(group_start, group_end, *grid_opt, 1)
                .expect("Failed to read world cells");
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
            cells
        }
        ViewerTarget::WorldGrids(world_edid, grids) => {
            let (_, group_start, group_end) = esm_reader
                .find_world_by_edid(world_edid)
                .expect("Failed to search world")
                .unwrap();
            let mut all_cells = Vec::new();
            for g in grids {
                if let Ok((_, mut cells)) = esm_reader.read_cells_in_world_region(
                    group_start,
                    group_end,
                    Some(*g),
                    0,
                ) {
                    let ids: Vec<u32> = cells.iter().map(|(c, _, _)| c.form_id.0).collect();
                    cells_by_grid.push((*g, ids));
                    all_cells.append(&mut cells);
                }
            }
            all_cells
        }
        _ => unreachable!(),
    };

    println!("ロード対象セル数: {}", cells.len());
    (esm_reader, cells, cells_by_grid)
}
