use crate::reatk_b1_560000a::band_f_00568be0::*;
use crate::reatk_b1_560000a::band_f_0056d2d0::*;
use crate::reatk_b1_560000a::band_f_0056ff70::*;

#[test]
fn material_scaling() {
    let v = material_value(Some(&[10.0, 20.0]), 0, 8, &|t| t as f32, 2.0, 3.0);
    assert_eq!(v, 15.0); // subtype 0 -> scale 1
    let v2 = material_value(None, 0x25, (8) | (17 << 8), &|t| (t + 1) as f32, 2.0, 3.0);
    assert_eq!(v2, 0.0); // subtype 17 -> scale 0; shape type 0x25&0x1f=5 -> value 6
    let v3 = material_value(None, 4, 8 | (1 << 8), &|t| t as f32, 2.0, 3.0);
    assert_eq!(v3, 8.0); // value 4 * scale_a 2
}

#[test]
fn ray_acceptance() {
    let hits = [
        RayHit { form_type: 5, ref_state: None, skip_via_item: false, point: [1.0; 3] },
        RayHit { form_type: 0x11, ref_state: None, skip_via_item: false, point: [2.0; 3] },
    ];
    let mut out = [0.0; 3];
    // first hit: type 5 but ref null and type != 0x11 -> skipped; second accepted
    assert!(ray_accept(true, true, &hits, false, &mut out));
    assert_eq!(out, [2.0; 3]);
    assert!(!ray_accept(false, true, &hits, false, &mut out));
}

#[test]
fn bounds_accumulation() {
    let mut out = ([0.0; 4], [0.0; 4]);
    let found = accumulate_bounds(true, true, &[([1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0])], -1e30, 1e30, -1e30, 1e30, &mut out);
    assert!(found);
    assert_eq!(out, ([1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0]));
    let mut out2 = ([0.0; 4], [0.0; 4]);
    assert!(!accumulate_bounds(false, true, &[], -1e30, 1e30, -1e30, 1e30, &mut out2));
}
