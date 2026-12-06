//! Tests for module group D. Expectations derived from the canon traces
//! (see MAPPING.md derivation table) before any test run.
use crate::reatk_b1_5a0000::measured_d_005beb00::*;


#[derive(Default)]
struct BestRec {
    list: Option<Vec<u16>>,
    flagged: Vec<u16>,
    probes: std::collections::HashMap<u16, Option<f32>>,
    region: Option<f32>,
}
impl BestHeightSeams for BestRec {
    fn fetch_list(&mut self, _p: &[f32; 3]) -> Option<Vec<u16>> { self.list.clone() }
    fn entry_flagged(&mut self, id: u16) -> bool { self.flagged.contains(&id) }
    fn probe(&mut self, id: u16, _p: &[f32; 3], _a: i32) -> Option<f32> { self.probes.get(&id).copied().flatten() }
    fn region_limit(&mut self, _p: &[f32; 3]) -> Option<f32> { self.region }
}

#[test]
fn best_height_cases() {
    // no list -> -1
    let mut rec = BestRec::default();
    assert_eq!(best_height_entry(&[0.0, 0.0, 0.0], 0, 0.0, 100.0, 1.0, &mut rec), -1);
    // immediate return below threshold: id 7 with |v|=0.5 < 1.0
    let mut rec2 = BestRec {
        list: Some(vec![7, 8]),
        probes: [(7, Some(-0.5)), (8, Some(0.1))].into_iter().collect(),
        ..Default::default()
    };
    assert_eq!(best_height_entry(&[0.0, 0.0, 0.0], 0, -10.0, 100.0, 1.0, &mut rec2), 7);
    // best fold: 3.0 then 2.0 -> id of 2.0
    let mut rec3 = BestRec {
        list: Some(vec![7, 8]),
        probes: [(7, Some(3.0)), (8, Some(-2.0))].into_iter().collect(),
        ..Default::default()
    };
    assert_eq!(best_height_entry(&[0.0, 0.0, 0.0], 0, -10.0, 100.0, 1.0, &mut rec3), 8);
    // high gate skips: v=200 > 100 -> no candidate
    let mut rec4 = BestRec {
        list: Some(vec![7]),
        probes: [(7, Some(200.0))].into_iter().collect(),
        ..Default::default()
    };
    assert_eq!(best_height_entry(&[0.0, 0.0, 0.0], 0, -10.0, 100.0, 1.0, &mut rec4), -1);
    // flag false (z=1000, limit=-FLT_MAX -> flag = 1000 < -MAX+50 = false):
    // v=-5 < low_gate 0 -> skipped
    let mut rec5 = BestRec {
        list: Some(vec![7]),
        probes: [(7, Some(-5.0))].into_iter().collect(),
        ..Default::default()
    };
    assert_eq!(best_height_entry(&[0.0, 0.0, 1000.0], 0, 0.0, 100.0, 1.0, &mut rec5), -1);
    // region limit 2000 -> flag = 1000 < 2050 = true: low gate not applied
    let mut rec6 = BestRec {
        list: Some(vec![7]),
        probes: [(7, Some(-5.0))].into_iter().collect(),
        region: Some(2000.0),
        ..Default::default()
    };
    assert_eq!(best_height_entry(&[0.0, 0.0, 1000.0], 0, 0.0, 100.0, 1.0, &mut rec6), 7);
    // flagged entry skipped
    let mut rec7 = BestRec {
        list: Some(vec![7, 8]),
        flagged: vec![7],
        probes: [(7, Some(0.1)), (8, Some(0.2))].into_iter().collect(),
        ..Default::default()
    };
    assert_eq!(best_height_entry(&[0.0, 0.0, 0.0], 0, -10.0, 100.0, 1.0, &mut rec7), 8);
}
