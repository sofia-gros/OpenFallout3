use crate::reatk_b1_560000a::band_g_0056c580::*;
use crate::reatk_b1_560000a::band_g_0056f9b0::*;
use crate::reatk_b1_560000a::band_g_00572eb0::*;
use crate::reatk_b1_560000a::band_g_00576bf0::*;

#[test]
fn packed_write() {
    let mut stored = 0;
    let mut ev = Vec::new();
    assert_eq!(write_packed(0xAABBCCDD, 0x1234, &mut stored, &mut ev), 0x1234CCDD);
    assert_eq!(stored, 0x1234);
}

#[test]
fn leaving_entry_paths() {
    let mut ev = Vec::new();
    assert_eq!(process_leaving_entry(true, true, true, &[5, 9], 9, false, &mut ev), "kept");
    let mut ev2 = Vec::new();
    assert_eq!(process_leaving_entry(false, false, false, &[], 0, true, &mut ev2), "a");
}

#[test]
fn scene_actor_filter() {
    let actors = [
        ActorFilter { active: true, flag: true, actor_type: 61, owner_matches: true, state: 4 },
        ActorFilter { active: true, flag: true, actor_type: 60, owner_matches: true, state: 4 },
        ActorFilter { active: false, flag: true, actor_type: 61, owner_matches: true, state: 4 },
    ];
    let mut done = Vec::new();
    process_scene_actors(true, Some(0x100), &actors, &mut |i| done.push(i));
    assert_eq!(done, vec![0]);
    let mut done2 = Vec::new();
    process_scene_actors(true, Some(0), &actors, &mut |i| done2.push(i));
    assert!(done2.is_empty());
}

#[test]
fn phase_wrap() {
    let mut st = CelestialState { last: 0.0, phase: 350.0, state: 0 };
    integrate_phase(&mut st, 1.0, 1.0 / 3.0, None);
    // delta 1 * (60/3=20) -> 370 -> 10
    assert_eq!(st.phase, 10.0);
    assert_eq!(st.last, 1.0);
    let mut st2 = CelestialState { last: f32::MAX, phase: 0.0, state: 0 };
    integrate_phase(&mut st2, 0.0, 0.0, None);
    assert_eq!(st2.phase, 90.0);
}

#[test]
fn limit_clamp() {
    assert_eq!(clamp_limit(5.0, 3.0), 3.0);
    assert_eq!(clamp_limit(2.0, 3.0), 2.0);
}
