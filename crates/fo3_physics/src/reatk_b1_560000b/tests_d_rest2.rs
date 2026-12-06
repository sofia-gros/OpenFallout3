use crate::reatk_b1_560000b::band_d_rest::*;
#[test]
fn world_sweep_branches() {
    let es = vec![
        SweepEnt { resolved: Some(1), has_model: false, flag8: false, flag128: false, disabled: false, needs_reset: true, needs_update: true, has_sub: true, type_match: true, filter: 0x14, geom_member: true, body_flag_bit3: false },
        SweepEnt { resolved: Some(2), has_model: true, flag8: false, flag128: false, disabled: false, needs_reset: false, needs_update: false, has_sub: false, type_match: false, filter: 0, geom_member: false, body_flag_bit3: false },
    ];
    let mut c = 9; let mut log = Vec::new();
    world_sweep_0056b0a0(&es, &mut c, &mut log);
    assert_eq!(c, 0);
    assert!(log.iter().any(|s| s == "manager_remove_1"));
    assert!(log.iter().any(|s| s == "body_transform_0"));
}
