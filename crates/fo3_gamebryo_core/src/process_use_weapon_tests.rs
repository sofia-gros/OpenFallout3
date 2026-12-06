// Tests for 0x00737460. Expectations written from MAPPING.md 2.1/4 only.
use crate::process_vtable_layout::HIGH_PROCESS;
use crate::process_use_weapon_pick::{pick_attack, total_weight};
use crate::process_use_weapon::{use_weapon_package, DetectNode, WeaponInputs, WeaponState};
use crate::process_model::Obj;
use std::cell::RefCell;

fn base() -> (WeaponInputs, WeaponState) {
    (WeaponInputs {
        player_distance: 0.0, distance_threshold: 100.0, location_ref: false,
        accepts_first: true, accepts_second: true, accepts_third: true,
        locref_special_form: false, actor_heading: 0.0, locref_rot_z: 0.0,
        angle_delta: 0.0, max_angle_factor: 0, actor_flags_low: false,
        has_procedure: false, procedure_has_target: false, has_target: true,
        target_kind: 2, p_target_present: false, action_of_p_target: 0,
        action_of_target_form: 0, action_kind2: 0xc, reference44_action: 0,
        equipped_present: true, equipped_is_weapon: true, weapon_clip_rounds: 7,
        weapon_ammo_per_shot: 1, weapon_type: 1, weapon_burst_pred: false,
        has_kdata: false, volley_fire: false, repeat_fire: false, burst_count: 3,
        volley_roll: 0, volley_wait: 0.0, crouch: false, has_ammo_entry: false,
        ammo_count: 5, actor_reloading: false, anim_present: false, reload_anim: 0,
        group4_type: 0, group0_idle: false, sequence_present: false, sequence_state: 0,
        has_combat_target: false, combat_is_procedure_target: false,
        use_ref_present: false, weapon_differs_use_ref: false,
        weapon_differs_target_form: false, weapon_matches_kind2: true,
        inventory_item_present: false, entry_present: false, entry_object_present: false,
        combat_differs_locref: false, face_target_result: true, can_use_pred: true,
        package_location_pred: false, combat_vfc: false, package_v140_result: false,
        hold_fire: false, combat_distance: 0.0, detect_nodes: Vec::new(),
        detect_angle_threshold: 0.5, alert_a: true, alert_b: false,
        actor_moving: false, combat_state: 0, combat_is_actor: false,
        opponent_state: 0, attack_available: [false; 6], power_ok: false,
        power_delta_y: 0.0, actor_pred_c200: false, pred_v1b0: false,
        swimming: false, actor_pred_cb00: false, attack_allowed: false,
        anim_ready: false, actor_state: 0, alert_timer_value: 3.25,
        frame_delta: 0.25, attack_roll_raw: 0, pick_raw: 0,
    }, WeaponState {
        package_state_flag: false, object_type: 0, first_index: 0, second_index: 0,
        third_index: 0, second_anim_value: 1.0, first_anim_value: 1.0,
        weapon_alert_drawn: false, force_sneak: false,
    })
}

fn run(inp: &WeaponInputs, st: &mut WeaponState) -> (bool, Vec<(u32, Vec<i64>)>) {
    let log = RefCell::new(Vec::new());
    let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 { log.borrow_mut().push((c, a.to_vec())); 0 };
    let mut obj = Obj::new(Some(&HIGH_PROCESS));
    let mut actor = Obj::new(Some(&HIGH_PROCESS));
    let r = use_weapon_package(&mut seam, &mut obj, &mut actor, inp, st);
    (r, log.into_inner())
}

fn has(log: &[(u32, Vec<i64>)], callee: u32) -> bool {
    log.iter().any(|(c, _)| *c == callee)
}

#[test]
fn distance_equal_passes() {
    let (mut inp, mut st) = base();
    inp.player_distance = 100.0;
    inp.distance_threshold = 100.0;
    let (r, _) = run(&inp, &mut st);
    assert!(!r);
    inp.player_distance = 100.5;
    let (r2, _) = run(&inp, &mut st);
    assert!(r2);
}

#[test]
fn angle_equal_passes_to_ready() {
    let (mut inp, mut st) = base();
    inp.location_ref = true;
    inp.locref_special_form = true;
    inp.max_angle_factor = 10;
    // max angle = 10 * 0.01745329238474369 = 0.1745329238474369 (f32)
    inp.angle_delta = (10.0f64 * 0.01745329238474369) as f32;
    let (_, log) = run(&inp, &mut st);
    assert!(has(&log, 0x006f8ce0));
    inp.angle_delta = 0.2;
    let (r, log2) = run(&inp, &mut st);
    assert!(!r);
    assert!(!has(&log2, 0x006f8ce0));
}

#[test]
fn rounds_zero_and_seven() {
    let (mut inp, mut st) = base();
    inp.weapon_clip_rounds = 0;
    run(&inp, &mut st);
    assert_eq!(st.second_index, 1);
    let (mut inp2, mut st2) = base();
    inp2.weapon_clip_rounds = 7;
    run(&inp2, &mut st2);
    assert_eq!(st2.second_index, 7);
    let _ = &mut inp;
}

#[test]
fn burst_progression() {
    let (mut inp, mut st) = base();
    st.first_index = 3;
    st.second_index = 3;
    run(&inp, &mut st);
    assert_eq!(st.third_index, 1);
    assert_eq!(st.second_index, -1);
    assert_eq!(st.first_index, 0);
    let _ = &mut inp;
}

#[test]
fn burst_count_end_unloads() {
    let (mut inp, mut st) = base();
    st.first_index = 3;
    st.second_index = 3;
    st.third_index = 1;
    inp.burst_count = 2;
    inp.weapon_burst_pred = true;
    let (_, log) = run(&inp, &mut st);
    assert!(has(&log, 0x006fef60));
    assert_eq!(st.second_anim_value, 0.0);
}

#[test]
fn can_fire_at_zero_value_ends() {
    let (mut inp, mut st) = base();
    st.second_anim_value = 0.0;
    st.third_index = 3;
    inp.burst_count = 3;
    let (r, _) = run(&inp, &mut st);
    assert!(r);
}

#[test]
fn pick_overwrite_trace() {
    let all = [true; 6];
    assert_eq!(total_weight(&all), 100);
    assert_eq!(pick_attack(&all, 10), 0x60);
    assert_eq!(pick_attack(&all, 25), 0x5c);
    assert_eq!(pick_attack(&all, 0), 0x5e);
    let mut some = [false; 6];
    some[4] = true;
    some[5] = true;
    assert_eq!(total_weight(&some), 60);
    assert_eq!(pick_attack(&some, 30), 0x20);
}

#[test]
fn roll_40_boundary() {
    let (mut inp, mut st) = base();
    st.second_anim_value = 0.0;
    inp.actor_moving = true;
    inp.combat_state = -1;
    inp.has_combat_target = true;
    inp.combat_is_actor = true;
    inp.opponent_state = 2;
    inp.attack_roll_raw = 40;
    let (r, _) = run(&inp, &mut st);
    assert!(!r);
    assert_eq!(st.second_anim_value, 3.25);
    let (mut inp2, mut st2) = base();
    st2.second_anim_value = 0.0;
    inp2.actor_moving = true;
    inp2.combat_state = -1;
    inp2.has_combat_target = true;
    inp2.combat_is_actor = true;
    inp2.opponent_state = 2;
    inp2.attack_roll_raw = 39;
    run(&inp2, &mut st2);
    assert_ne!(st2.second_anim_value, 3.25);
}

#[test]
fn group_type_attacking_boundary() {
    let (mut inp, mut st) = base();
    inp.has_kdata = true;
    inp.crouch = true;
    inp.has_ammo_entry = true;
    inp.ammo_count = 1;
    inp.group4_type = 0x18;
    let (_, log) = run(&inp, &mut st);
    assert!(has(&log, 0x0045e4c0));
    assert!(!st.force_sneak);
    let (mut inp2, mut st2) = base();
    inp2.has_kdata = true;
    inp2.crouch = true;
    inp2.has_ammo_entry = true;
    inp2.ammo_count = 1;
    inp2.group4_type = 0x17;
    run(&inp2, &mut st2);
    assert!(st2.force_sneak);
}

#[test]
fn detect_angle_blocks_fire() {
    let (mut inp, mut st) = base();
    st.second_anim_value = 0.0;
    inp.hold_fire = true;
    inp.has_kdata = true;
    inp.combat_distance = 10.0;
    inp.detect_nodes = vec![DetectNode {
        is_target_actor: false, actor_hidden: false, in_los: true, state: 1,
        offset_len: 50.0, angle_abs: 0.25,
    }];
    let (_, log) = run(&inp, &mut st);
    assert!(!has(&log, 0x00456900));
    inp.detect_nodes[0].angle_abs = 0.5; // equal to threshold: not blocking
    let (_, log2) = run(&inp, &mut st);
    assert!(has(&log2, 0x00456900));
}
