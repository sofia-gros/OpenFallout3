//! Tests for module group E. Expectations derived from the canon traces
//! (see MAPPING.md derivation table) before any test run.
use crate::reatk_b1_5a0000::measured_e_005ba540::*;


#[derive(Default)]
struct CellRec { coords: std::collections::HashMap<usize, (u32, u32)>, pass: Vec<u32> }
impl CellCollectSeams for CellRec {
    fn vertex(&mut self, _t: u16, i: u32) -> usize { i as usize }
    fn cell_coords(&mut self, v: usize) -> (u32, u32) { self.coords[&v] }
    fn grid_test(&mut self, _t: u16, cell: u32) -> bool { self.pass.contains(&cell) }
    fn grid_width(&mut self) -> u32 { 10 }
}

#[test]
fn collect_cells_cases() {
    // vertices at (r,c): (1,2), (3,2), (2,5) -> rows 1..=3, cols 2..=5, width 10
    let mut rec = CellRec {
        coords: [(0, (1, 2)), (1, (3, 2)), (2, (2, 5))].into_iter().collect(),
        pass: vec![12, 25, 35],
    };
    let cells = collect_triangle_cells(0, &mut rec);
    assert_eq!(cells, vec![12, 25, 35]);
}

