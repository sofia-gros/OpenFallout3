//! Tests for module group C. Expectations derived from the canon traces
//! (see MAPPING.md derivation table) before any test run.
use crate::reatk_b1_5a0000::measured_c_005becd0::*;
use crate::reatk_b1_5a0000::measured_c_005b8bc0::*;


#[derive(Default)]
struct NearRec {
    list: Option<Vec<u16>>,
    flagged: Vec<u16>,
    heights: std::collections::HashMap<u16, Option<f32>>,
    points: std::collections::HashMap<u16, Vec3>,
    count: u32,
}
impl NearestSeams for NearRec {
    fn fetch_list(&mut self, _p: &Vec3) -> Option<Vec<u16>> { self.list.clone() }
    fn entry_flagged(&mut self, id: u16) -> bool { self.flagged.contains(&id) }
    fn height_probe(&mut self, id: u16, _p: &Vec3) -> Option<f32> { self.heights.get(&id).copied().flatten() }
    fn entry_point(&mut self, id: u16) -> Vec3 { self.points[&id] }
    fn fallback_count(&mut self) -> u32 { self.count }
}

#[test]
fn nearest_immediate_below_threshold() {
    let mut rec = NearRec { list: Some(vec![1, 2]), heights: [(1, Some(0.5)), (2, Some(9.0))].into_iter().collect(), ..Default::default() };
    assert_eq!(nearest_entry(&Vec3::default(), 1.0, &mut rec), (1, true));
}

#[test]
fn nearest_best_near_wins_over_distance() {
    let mut rec = NearRec {
        list: Some(vec![1, 2]),
        heights: [(1, None), (2, Some(3.0))].into_iter().collect(),
        points: [(1, Vec3 { x: 1.0, y: 0.0, z: 0.0 })].into_iter().collect(),
        ..Default::default()
    };
    assert_eq!(nearest_entry(&Vec3::default(), 1.0, &mut rec), (2, true));
}

#[test]
fn nearest_distance_fallback_and_none() {
    let mut rec = NearRec {
        list: Some(vec![1, 2]),
        heights: [(1, None), (2, None)].into_iter().collect(),
        points: [(1, Vec3 { x: 3.0, y: 0.0, z: 0.0 }), (2, Vec3 { x: 1.0, y: 0.0, z: 0.0 })].into_iter().collect(),
        ..Default::default()
    };
    assert_eq!(nearest_entry(&Vec3::default(), 1.0, &mut rec), (2, false));
    let mut rec2 = NearRec { list: Some(vec![]), ..Default::default() };
    assert_eq!(nearest_entry(&Vec3::default(), 1.0, &mut rec2), (0xffff, false));
}

#[test]
fn nearest_flagged_skipped_and_fallback_branch() {
    let mut rec = NearRec {
        list: Some(vec![1, 2]),
        flagged: vec![1],
        heights: [(1, Some(0.1)), (2, Some(0.2))].into_iter().collect(),
        ..Default::default()
    };
    assert_eq!(nearest_entry(&Vec3::default(), 1.0, &mut rec), (2, true));
    // no list: ids are the loop indices, no flag check
    let mut rec2 = NearRec {
        list: None,
        count: 3,
        heights: [(0, Some(5.0)), (1, Some(4.0)), (2, Some(6.0))].into_iter().collect(),
        ..Default::default()
    };
    assert_eq!(nearest_entry(&Vec3::default(), 1.0, &mut rec2), (1, true));
}

#[derive(Default)]
struct NbrRec { touched: Vec<(i32, i32)> }
impl NeighborSeams for NbrRec {
    fn cell_coords(&mut self) -> (i32, i32) { (10, 20) }
    fn grid_cell(&mut self, x: i32, y: i32) -> usize { (x * 1000 + y) as usize }
    fn touch(&mut self, cell: usize) { self.touched.push(((cell / 1000) as i32, (cell % 1000) as i32)); }
}

#[test]
fn touch_neighbors_order() {
    let mut rec = NbrRec::default();
    assert!(touch_neighbors(0, &mut rec));
    assert_eq!(rec.touched, vec![(9, 20), (11, 20), (10, 19), (10, 21)]);
    let mut rec2 = NbrRec::default();
    assert!(touch_neighbors(1, &mut rec2));
    assert!(rec2.touched.is_empty());
}
