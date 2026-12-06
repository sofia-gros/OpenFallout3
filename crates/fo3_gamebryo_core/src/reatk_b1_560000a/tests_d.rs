use crate::reatk_b1_560000a::band_d_00579b40::*;
use crate::reatk_b1_560000a::band_d_0057a6a0::*;

#[test]
fn preview_replace() {
    let mut ev = Vec::new();
    let mut rate = 9.0f32;
    replace_preview_model(true, Some("snowpath"), true, "snowpath", &[true, false, true], &[true, true, false], &mut ev, &mut rate);
    assert_eq!(rate, 0.0);
    assert!(ev.contains(&"update_model:snow=true".to_string()));
    assert!(ev.contains(&"attach_shape:0".to_string()));
    assert!(!ev.contains(&"attach_shape:2".to_string()));
}

#[test]
fn phase_weights_sunrise() {
    let pw = sky_phase_weights(2.5, 0.0, 10.0, 20.0, 30.0, 1.0);
    assert_eq!((pw.phase, pw.next_phase), (0, 3));
    assert_eq!(pw.weights, [0.5, 0.5, 0.0, 0.0]);
    let night = sky_phase_weights(35.0, 0.0, 10.0, 20.0, 30.0, 0.25);
    assert_eq!((night.phase, night.next_phase), (3, 3));
    assert_eq!(night.weights, [0.25, 0.0, 0.75, 0.0]);
}
