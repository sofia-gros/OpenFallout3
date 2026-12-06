use crate::reatk_b1_560000a::band_d_00571d90::*;
use crate::reatk_b1_560000a::band_d_00572480::*;

#[test]
fn splash_tiers() {
    let out = splash_sound(5.0, [1.0, 3.0, 10.0], [2.0, 3.0, 4.0], [false, true, true], (true, true, false), false);
    assert_eq!(out.sound_stage, Some(1));
    assert_eq!(out.scale, 3.0);
    assert!(out.positioned && out.ripple_spawned);
    assert_eq!(out.tail, 'a');
    let dry = splash_sound(0.5, [1.0, 3.0, 10.0], [2.0, 3.0, 4.0], [true; 3], (true, true, false), true);
    assert_eq!(dry.sound_stage, None);
    assert_eq!(dry.scale, 1.0);
    assert_eq!(dry.tail, 'b');
}

#[test]
fn buoyancy_amount_zero() {
    let inp = BuoyancyInputs {
        present: true, lo_z: 0.0, hi_z: 100.0, kind: 0, world_present: true,
        mass: 1.0, vel_z: 0.0, strength_base: 5.0,
        tier_thresholds: [0.9, 0.6, 0.3, 0.1], tier_strengths: [4.0, 3.0, 2.0],
        damp_vel_threshold: 0.5, flags: 0, alt: false,
    };
    let mut ev = Vec::new();
    let out = buoyancy_step(&inp, 25.0, 0.1, &mut ev);
    assert_eq!(out.result, 0);
    assert!(ev.is_empty());
}

#[test]
fn buoyancy_submerged_sets_flag() {
    let inp = BuoyancyInputs {
        present: true, lo_z: 0.0, hi_z: 100.0, kind: 0, world_present: true,
        mass: 1.0, vel_z: 0.0, strength_base: 5.0,
        tier_thresholds: [0.9, 0.6, 0.3, 0.1], tier_strengths: [4.0, 3.0, 2.0],
        damp_vel_threshold: 0.5, flags: 0, alt: false,
    };
    let mut ev = Vec::new();
    let out = buoyancy_step(&inp, 55.0, 0.1, &mut ev);
    // amount = (55-25)/(85-25) = 0.5 -> tier: >0.3 -> strength 3.0; |vel|<0.5 -> damp false
    assert_eq!(out.force_strength, Some(-3.0));
    assert!(!out.damp);
    assert_eq!(out.result, 1);
    assert_eq!(out.flags, 8);
}

#[test]
fn buoyancy_emerged_clears_flag() {
    let inp = BuoyancyInputs {
        present: true, lo_z: 10.0, hi_z: 100.0, kind: 0, world_present: true,
        mass: 1.0, vel_z: 0.0, strength_base: 5.0,
        tier_thresholds: [0.9, 0.6, 0.3, 0.1], tier_strengths: [4.0, 3.0, 2.0],
        damp_vel_threshold: 0.5, flags: 8, alt: false,
    };
    let mut ev = Vec::new();
    let out = buoyancy_step(&inp, 5.0, 0.1, &mut ev);
    assert_eq!(out.result, 2);
    assert_eq!(out.flags, 0);
}
