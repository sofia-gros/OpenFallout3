use crate::reatk_b1_560000b::band_d::*;
#[test]
fn impulse_math() {
    let mut table = [1.0f32; 32]; table[18] = 2.0;
    let (idx, f) = impulse_factor_005700f0(0x1200, &table, -1);
    assert_eq!((idx, f), (18, 2.0));
    let (_, f2) = impulse_factor_005700f0(0x0100, &table, 1);
    assert_eq!(f2, 1.5);
    let out = impulse_apply_005700f0([3.0, 4.0, 0.0, 9.0], [0.0; 4], 2.0, 3.0, [0.0; 4]);
    assert!((out[0] - 3.6).abs() < 1e-5 && (out[1] - 4.8).abs() < 1e-5 && out[2] == 0.0);
    // w component: v[3]=9, inv from xyz only (0.2): 9*0.2*6=10.8
    assert!((out[3] - 10.8).abs() < 1e-4);
    let zero = impulse_apply_005700f0([0.0; 4], [0.0; 4], 2.0, 3.0, [1.0, 0.0, 0.0, 0.0]);
    assert_eq!(zero, [1.0, 0.0, 0.0, 0.0]);
}
