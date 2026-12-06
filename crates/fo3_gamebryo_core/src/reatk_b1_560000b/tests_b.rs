use crate::reatk_b1_560000b::band_b::*;
#[test]
fn sound_weights() {
    let (w, a) = sound_weight_0057cae0(1, true, 0.8, 0.6, 0.2);
    assert!((w - 0.5).abs() < 1e-6 && a == 0.0);
    let (w2, _) = sound_weight_0057cae0(0, false, 0.25, 0.0, 0.0);
    assert_eq!(w2, 0.75);
}
#[test]
fn load_flags_and_version() {
    let mut f = 0xff; let mut log = Vec::new();
    assert!(load_sky_0057e480(false, &mut f, 0, 17, &mut log));
    assert_eq!(f, 0xf7);
    assert!(log.iter().any(|s| s == "read_sun_12"));
    let mut f2 = 0xf7; let mut log2 = Vec::new();
    assert!(load_sky_0057e480(false, &mut f2, 8, 18, &mut log2));
    assert_eq!(f2, 0xff);
    assert!(!load_sky_0057e480(true, &mut f2, 0, 18, &mut Vec::new()));
}
#[test]
fn collect_pair_flags() {
    let items = vec![CollectItem { resolved: Some(true), check: true, body_ok: true, test_a: false, test_b: false, queued: true, notify: true }];
    let mut log = Vec::new();
    // b=true, a=false -> no notify for item; pair count 1 -> 0x20000000
    assert!(collect_00571650(true, 1, &items, Some((1, true, true)), &mut log));
    assert!(log.iter().any(|s| s == "pair_flags_20000000"));
    assert!(!collect_00571650(false, 1, &items, None, &mut Vec::new()));
}
