use crate::reatk_b1_5a0000a::mod_a_005a6960::*;
use crate::reatk_b1_5a0000a::mod_a_005b4590::*;

#[test]
fn a6960_sizes() {
    assert_eq!(compute_record_size(false, Some(10), Some(20), false, None).size, 43);
    assert_eq!(compute_record_size(true, Some(10), Some(20), false, None).size, 49);
    assert_eq!(compute_record_size(false, None, None, false, None).size, 13);
    assert!(compute_record_size(false, None, None, true, Some((1, 2))).reported);
    assert!(!compute_record_size(false, None, None, true, None).reported);
}

#[test]
fn b4590_sounds() {
    let mut ev = Vec::new();
    let s = SoundSettings { first: Some(11), second: None };
    play_effect_sounds(true, Point3 { x: 1.0, y: 2.0, z: 3.0 }, Some(&s), &mut ev);
    assert_eq!(ev[0], "base");
    assert!(ev.contains(&"create:11:258".to_string()));
    let mut ev2 = Vec::new();
    play_effect_sounds(false, Point3 { x: 0.0, y: 0.0, z: 0.0 }, Some(&s), &mut ev2);
    assert_eq!(ev2, vec!["base".to_string()]);
}
