use crate::reatk_b1_560000a::band_b_00566d50::*;
use crate::reatk_b1_560000a::band_b_005698c0::*;
use crate::reatk_b1_560000a::band_b_005706d0::*;
use crate::reatk_b1_560000a::band_b_0057bac0::*;
use crate::reatk_b1_560000a::band_b_0057c080::*;
use crate::reatk_b1_560000a::band_b_0057ebc0::*;

#[test]
fn clip_first_provider_midday() {
    let inp = ClipInputs {
        water_flags: (false, false),
        has_water: false,
        player_z: 0.0,
        cell_height: 0.0,
        water_level_global: 0.0,
        water_rate: 0.0,
        water_samples: ([0; 4], [0.0; 4]),
        water_pair: (0.0, 0.0),
        first_present: true,
        mode: 3,
        time: 5.0,
        phase_times: (0.0, 10.0, 20.0, 30.0),
        first_vals: [100.0, 200.0, 300.0, 400.0, 0.5, 0.25],
        second_vals: None,
        amount: 0.0,
        provider: None,
        ratio_const: 0.0,
        tail_enabled: false,
        camera_height: 0.0,
        fog_q: 0.0,
        child_count: 0,
    };
    let out = compute_clip(&inp, &|_, _| [0.0; 3]);
    // f = 0.5, g = 0.5: near = 300*.5+100*.5 = 200; far = 400*.5+200*.5=300; fog=.25*.5+.5*.5=.375
    assert_eq!((out.near, out.far, out.fog), (200.0, 300.0, 0.375));
}

#[test]
fn clip_defaults() {
    let inp = ClipInputs {
        water_flags: (false, false),
        has_water: false,
        player_z: 0.0,
        cell_height: 0.0,
        water_level_global: 0.0,
        water_rate: 0.0,
        water_samples: ([0; 4], [0.0; 4]),
        water_pair: (0.0, 0.0),
        first_present: false,
        mode: 0,
        time: 0.0,
        phase_times: (0.0, 0.0, 0.0, 0.0),
        first_vals: [0.0; 6],
        second_vals: None,
        amount: 0.0,
        provider: None,
        ratio_const: 0.0,
        tail_enabled: false,
        camera_height: 0.0,
        fog_q: 0.0,
        child_count: 0,
    };
    let out = compute_clip(&inp, &|_, _| [0.0; 3]);
    assert_eq!((out.near, out.far, out.fog), (163840.0, 163840.0, 1.0));
}

#[test]
fn weather_sounds_register() {
    let items = [
        WeatherSoundItem { sound_id: 7, kind: 3 },
        WeatherSoundItem { sound_id: 7, kind: 3 },
        WeatherSoundItem { sound_id: 9, kind: 1 },
    ];
    let mut list = Vec::new();
    let mut counter = 0i32;
    let mut acquired = Vec::new();
    let mut released = Vec::new();
    register_weather_sounds(1, &items, false, &mut list, &mut counter, &mut |id, fl| acquired.push((id, fl)), &mut |id| released.push(id));
    assert_eq!(list.len(), 2);
    assert_eq!(counter, 1);
    // kind 3 flags 0x21; kind 1 no acquire without override; duplicate kind3 found -> release
    assert_eq!(acquired, vec![(7, 0x21), (7, 0x21)]);
    assert_eq!(released, vec![7]);
}

#[test]
fn build_items_guard() {
    let mut v = Vec::new();
    assert!(!build_items(1, Some(&[Some(5)]), 2.0, &mut v));
    assert!(v.is_empty());
    assert!(build_items(0, None, 2.0, &mut v));
    assert!(build_items(0, Some(&[None, Some(5)]), 2.0, &mut v));
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].input, 5);
    assert_eq!(v[0].orientation[0], 18.288221);
}

#[test]
fn fade_bands() {
    // start=10,end=20,low=4,high=0 -> begin=15, mid=2
    assert_eq!(celestial_fade(1.0, 10.0, 20.0, 4.0, 0.0), 0.5);
    assert_eq!(celestial_fade(3.0, 10.0, 20.0, 4.0, 0.0), 0.0);
    assert_eq!(celestial_fade(17.5, 10.0, 20.0, 4.0, 0.0), 0.5);
    assert_eq!(celestial_fade(25.0, 10.0, 20.0, 4.0, 0.0), 1.0);
}

#[test]
fn bound_point_pick() {
    let p = pick_bound_point([0.0; 3], [10.0; 3], 1.0, &|a, b| a.min(b));
    assert_eq!(p, [4.5, 4.5, 4.5]);
}

#[test]
fn notify_branches() {
    let mut st = NotifyState { unk22: 0, v48_arg: None, attached: false, applied: false };
    notify_record(false, true, Some(true), 0, 1, true, &mut st);
    assert_eq!(st.unk22, 0);
    notify_record(true, true, Some(true), 0, 1, true, &mut st);
    assert!(st.applied && st.attached);
    assert_eq!(st.v48_arg, Some(i32::MIN));
}
