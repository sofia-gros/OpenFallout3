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
