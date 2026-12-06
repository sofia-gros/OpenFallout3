//! Tests for module group F. Expectations derived from the canon traces
//! (see MAPPING.md derivation table) before any test run.
use crate::reatk_b1_5a0000::measured_f_005b5b50::*;


#[derive(Default)]
struct GeoRec { freed: Vec<u32> }
impl GeometrySeams for GeoRec {
    fn alloc_f32s(&mut self, n: usize) -> Vec<f32> { vec![0.0; n] }
    fn free_source(&mut self, w: u32) { self.freed.push(w); }
    fn alloc_bytes(&mut self, n: usize) -> Vec<u8> { vec![0; n] }
}

#[test]
fn finalize_geometry_cases() {
    let mut g = GeometryArrays {
        vertex_count: 2,
        triangle_count: 3,
        source_positions: vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
        source_normals: vec![7.0, 8.0, 9.0, 10.0, 11.0, 12.0],
        source_texcoords: vec![0.1, 0.2, 0.3, 0.4],
        source_colors: vec![1.0; 8],
        source_triangles: vec![9u8; 18],
        positions: vec![], normals: vec![], texcoords: vec![], colors: vec![], triangles: vec![],
    };
    let mut rec = GeoRec::default();
    finalize_geometry(&mut g, 6, &mut rec);
    assert_eq!(g.positions, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    assert_eq!(g.texcoords.len(), 4);
    assert_eq!(g.colors.len(), 8);
    assert_eq!(g.triangles.len(), 18);
    assert!(g.source_positions.is_empty() && g.source_triangles.is_empty());
    assert_eq!(rec.freed, vec![0, 1, 2, 3, 4]);
}
