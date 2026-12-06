use crate::reatk_b1_560000b::band_d::*;
#[test]
fn fog_apply_branches() {
    let mut log = Vec::new();
    assert_eq!(apply_fog_00575a30(true, 3, false, false, true, false, false, 10.0, 5.0, &mut log), "early_disabled");
    let mut log2 = Vec::new();
    assert_eq!(apply_fog_00575a30(true, 2, true, true, true, true, true, 10.0, 5.0, &mut log2), "primary_x3");
    assert_eq!(apply_fog_00575a30(false, 2, true, false, false, false, false, 0.0, 0.0, &mut Vec::new()), "none");
}
