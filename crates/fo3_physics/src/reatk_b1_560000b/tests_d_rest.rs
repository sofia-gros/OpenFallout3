use crate::reatk_b1_560000b::band_d_rest::*;
#[test]
fn contact_gate_and_combined() {
    let table = [0.9f32; 4];
    let mut log = Vec::new();
    let out = contact_0056a790(0, -10.0, 0.5, 4.0, true, false, false, false, false, Some(2), &table, 3, 2, true, false, &mut log);
    assert!(out.impact); assert_eq!(out.scaled, 5.0); assert_eq!(out.combined, 12); assert_eq!(out.friction, 0.9);
    let mut log2 = Vec::new();
    let blocked = contact_0056a790(0, -10.0, 0.5, 4.0, true, true, false, false, false, None, &table, 0, 0, false, false, &mut log2);
    assert!(!blocked.impact);
    let idle = contact_0056a790(1, -10.0, 0.5, 4.0, true, false, false, false, false, None, &table, 0, 0, false, false, &mut Vec::new());
    assert_eq!(idle.scaled, 0.0);
}
