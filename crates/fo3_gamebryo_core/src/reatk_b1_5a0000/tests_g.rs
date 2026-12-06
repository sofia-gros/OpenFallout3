//! Tests for module group G. Expectations derived from the canon traces
//! (see MAPPING.md derivation table) before any test run.
use crate::reatk_b1_5a0000::measured_g_005b60e0::*;


#[test]
fn simple_decal_ctor() {
    let mut props = DecalProperties::default();
    props.cell = 5;
    props.material = 11;
    props.texture = 12;
    props.angle = 90.0;
    props.width = 3.0;
    props.height = 4.0;
    props.color = [0.2, 0.4, 0.6];
    props.flag71 = 1;
    props.flag79 = 1;
    let mut globals = DecalGlobals { cache_value: -1, cache_source: 77, cos_cache: 0.0 };
    let o = construct_simple_decal(|_, _| {}, 99, 2.0, &props, &mut globals);
    assert_eq!(globals.cache_value, 77);
    // cos(90 * 0.017453292) = cos(~pi/2) ~ 0 -> clamped to 0.01
    assert_eq!(globals.cos_cache, 0.01);
    assert_eq!(o.material, 11);
    assert_eq!(o.context, 99);
    assert_eq!(o.texture, 12);
    assert_eq!(o.flag2c, 1);
    assert_eq!(o.flag141, 1);
    assert_eq!(o.width, 3.0);
    assert_eq!(o.height, 4.0);
    assert_eq!(o.color, [0.2, 0.4, 0.6]);
    // angle 0 -> cos = 1, cache already set -> source not recopied
    let mut props2 = DecalProperties::default();
    props2.angle = 0.0;
    let o2 = construct_simple_decal(|_, _| {}, 1, 1.0, &props2, &mut globals);
    assert_eq!(globals.cos_cache, 1.0);
    assert_eq!(globals.cache_value, 77);
    assert_eq!(o2.color, [0.0, 0.0, 0.0]);
}
