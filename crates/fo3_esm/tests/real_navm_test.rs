//! 実 ESM (Fallout3.esm) の NAVM マップ検証。
//!
//! Phase 0 census の Fallout3.esm 単体 NAVM 件数と一致することを固定する。
//! ゲームデータが無い環境ではスキップする (real_esm_test.rs と同方式)。

use fo3_esm::EsmReader;
use std::path::Path;

#[test]
fn real_fallout3_navm_map_matches_census() {
    let esm_path = Path::new(r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data\Fallout3.esm");
    if !esm_path.exists() {
        eprintln!(
            "Fallout3.esm が見つからないためスキップします: {:?}",
            esm_path
        );
        return;
    }

    let mut reader = EsmReader::open(esm_path).expect("Failed to open Fallout3.esm");
    let map = reader.read_all_navmeshes_map().expect("NAVM walk");

    let total_triangles: usize = map.values().map(|n| n.triangles.len()).sum();
    let with_vertices = map.values().filter(|n| !n.vertices.is_empty()).count();
    let with_edid = map.values().filter(|n| !n.editor_id.is_empty()).count();
    println!(
        "NAVM map: {} records, {} triangles, {} with vertices, {} with EDID",
        map.len(),
        total_triangles,
        with_vertices,
        with_edid
    );

    // Phase 0 census (partA-data.md): Fallout3.esm 単体で 7,198 件。
    assert_eq!(map.len(), 7198, "NAVM census count for Fallout3.esm");
    assert!(total_triangles > 0, "三角形が 1 件も無いのは異常");
    assert!(
        with_vertices > 7000,
        "頂点を持つ NAVM がほぼ全件であること (実際: {})",
        with_vertices
    );
}

#[test]
fn real_all_masters_navm_map_matches_census() {
    // Phase 0 census: 全 6 マスター合計 8,750 件。
    // (diff-harness esm --type NAVM の walk 件数と一致すること)
    const MASTERS: [&str; 6] = [
        "Fallout3.esm",
        "Anchorage.esm",
        "ThePitt.esm",
        "BrokenSteel.esm",
        "PointLookout.esm",
        "Zeta.esm",
    ];
    let data_dir = Path::new(r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data");
    if !data_dir.join("Fallout3.esm").exists() {
        eprintln!("ゲームデータが見つからないためスキップします: {:?}", data_dir);
        return;
    }

    let mut total = 0usize;
    for name in MASTERS {
        let path = data_dir.join(name);
        let mut reader = EsmReader::open(&path).expect("Failed to open master");
        let map = reader.read_all_navmeshes_map().expect("NAVM walk");
        println!("NAVM map {}: {} records", name, map.len());
        total += map.len();
    }
    assert_eq!(total, 8750, "NAVM census count over all 6 masters");
}
