//! Trace expectations for wave B-28 drafts, derived directly from the
//! canon bodies (independent literal expectations).

use wv_b28_draft::wv_b28::common::Vec3;
use wv_b28_draft::wv_b28::m01_save_load::{reset_actor, ResetEv};
use wv_b28_draft::wv_b28::m04_move_update::{compute_move_target, MoveTarget};
use wv_b28_draft::wv_b28::m05_combat_detect::{can_see_actor, detection_level, DetectionScore};
use wv_b28_draft::wv_b28::m06_items::{consume_ammo, damage_item, DamageItemEv};
use wv_b28_draft::wv_b28::m07_hit_damage::*;
use wv_b28_draft::wv_b28::m08_misc::{hit_impulse, movement_blocked, sever_part};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}

#[test]
fn see_close_range_always_visible() {
    let (vis, code, skip) = can_see_actor(
        false, false, false, true, true, false, false, true, 1.5, false, false, false, false,
        false, false, false, false, false, false, false, 0.0, 0.0, 0.0, 0.0, false,
        [false; 3], [0.0; 3],
    );
    assert!(vis);
    assert_eq!(code, None);
    assert!(skip);
}

#[test]
fn see_dead_other_hidden_without_permission() {
    let (vis, _, _) = can_see_actor(
        false, false, false, true, true, true, false, true, 10.0, true, true, true, false,
        false, false, false, false, false, false, false, 0.0, 0.0, 0.0, 0.0, false,
        [false; 3], [0.0; 3],
    );
    assert!(!vis);
}

#[test]
fn see_force_outside_cone_code3() {
    let (vis, code, _) = can_see_actor(
        true, false, false, true, true, false, false, true, 10.0, true, true, false, false,
        false, false, false, false, false, false, false, 0.0, 0.0, 0.0, 0.0, false,
        [false; 3], [0.0; 3],
    );
    assert!(!vis);
    assert_eq!(code, Some(3));
}

#[test]
fn detection_far_distance_is_minus_100() {
    let score = DetectionScore {
        perception: 0, sneak: 0, seen: 0, distance: 0.0, light: 0, invisible: false,
        weight: 0, moving: false, sneaking: false, noisy: false, in_water: false,
        observer_state: 0, target_state: 0, sound: 0, outdoors: false, other_target: false,
        package_type: 0,
    };
    let (level, detected, _) = detection_level(
        true, 9000.0, 0.0, None, false, false, true, true, false, false, 0, false, 0, true,
        false, true, score, 5, false, false, true, None,
    );
    assert_eq!(level, -100);
    assert!(!detected);
}

#[test]
fn move_target_blocked_by_field_bits() {
    let (ok, target) = compute_move_target(
        true, 3, false, false, false, false, false, true, false, v(0.0, 0.0, 0.0),
    );
    assert!(!ok);
    assert_eq!(target, MoveTarget::Zero);
}

#[test]
fn move_target_from_mover_flag4() {
    let (ok, target) = compute_move_target(
        true, 0, false, false, false, false, false, true, true, v(0.0, 0.0, 0.0),
    );
    assert!(ok);
    assert_eq!(target, MoveTarget::FromMover(true, false));
}

#[test]
fn reset_loading_skips_anim_stop() {
    let ev = reset_actor(0, false, true, false);
    assert_eq!(ev.first(), Some(&ResetEv::BaseReset(0)));
    assert!(!ev.contains(&ResetEv::StopAnimOther));
}

#[test]
fn damage_item_armor_condition() {
    let (ev, destroyed) = damage_item(
        true, 30.0, None, 24, false, false, false, false, 100.0, false, false,
    );
    assert!(!destroyed);
    assert_eq!(
        ev,
        vec![
            DamageItemEv::ApplyCondition(70.0),
            DamageItemEv::Call3c0,
            DamageItemEv::RefreshGroups
        ]
    );
}

#[test]
fn damage_item_weapon_breaks_for_player() {
    let (ev, destroyed) = damage_item(
        true, 150.0, None, 40, true, false, false, true, 100.0, false, false,
    );
    assert!(destroyed);
    assert!(ev.contains(&DamageItemEv::ApplyCondition(0.0)));
    assert!(ev.contains(&DamageItemEv::BreakSound));
    assert!(ev.contains(&DamageItemEv::UnequipBroken));
}

#[test]
fn consume_ammo_multiplier_and_clamp() {
    let (ev, remaining) = consume_ammo(
        5, true, true, true, 12, 30, 2, false, false, None, false, false, false, false,
    );
    // requested 5 * 2 = 10 <= 12; remaining 2
    assert_eq!(remaining, 2);
    assert_eq!(ev, vec!["set_ammo_count"]);
}

#[test]
fn trap_damage_level_and_resist() {
    let vars = TrapVars {
        damage: Some(10.0),
        level_mult: Some(2.0),
        push: None,
        min_speed: None,
        continuous: None,
        death_push: None,
        hit_var: false,
    };
    let r = trap_contact(
        false, false, 3, vars, false, true, 0.0, false, 0.0, 0x10, 50.0, 0.0, 1.0, true,
        false, 0, 200.0,
    );
    // (10 + 3*2) * (1 - 50/100) = 8
    assert_eq!(r.damage, 8.0);
    assert!(r.events.contains(&"damage_actor"));
    assert!(r.events.contains(&"trap_stop"));
}

#[test]
fn limb_collect_first_part() {
    let part = LimbPart {
        ref_id: 77, part_type: 5, severable: false, flag40: false, chance: 0, av_index: 5,
    };
    let out = collect_limb_damage(
        false, true, true, 0, 10, true, 1.0, 42, Some(&part), false,
        &|_| 50.0, &[-1; 7], &|_| None, &[], 50, 33, 22, 10, 11, &[],
    )
    .unwrap();
    assert_eq!(out.count, 1);
    assert_eq!(out.refs[0], 42);
    assert_eq!(out.part_types[0], 5);
    assert_eq!(out.damages[0], 33);
    assert_eq!(out.dismember_calls.len(), 1);
}

#[test]
fn strike_count_and_scalar_scaling() {
    let fields = StrikeFields {
        unk14: 100.0, unk18: 0.0, unk20: 0.0, unk24: 0.0, unk2c: 0.0, unk0c: 0.0,
        unk44: 0.0, unk38: 0.0, bit71_1: false, bit71_2: false,
    };
    let (out, _) = strike_target(
        true, false, 0, false, true, false, false, false, false, false, fields, true, false,
        2, Some(10.0), false, 0.0, 0.0, false, false,
    );
    // 100/2 = 50; b = 50-10 = 40; c = 1 - 40/50 = 0.2; 50*0.2 = 10
    assert!((out.unk14 - 10.0).abs() < 1e-5);
}

#[test]
fn collision_weight_from_length() {
    let out = collision_hit_weights(
        true,
        &[(3.0, 4.0, 0.0, Some(2.0))],
        &[false],
        &[false],
        &|bw, len| bw * len,
    );
    assert_eq!(out, vec![10.0]);
}

#[test]
fn blood_decal_part_mask() {
    let (ev, parts) = blood_decals(
        5.0, true, 0, false, false, true, false, 0, true, 0.0, true, true, true, true,
        &[0, 2], false, true, false, 1.0, 0.5, false,
    );
    assert_eq!(parts, 0b1010);
    assert!(ev.contains(&BloodDecalEv::DecalSet(0b1010)));
}

#[test]
fn dismember_strong_part_severs() {
    let parts = [DismemberPart {
        index: 0, part_type: 25, severable: true, flags: 9, object_flags: Some(0),
    }];
    let calls = dismember(
        false, 25, true, 0, false, false, 0, false, true, true, true, 100, (false, false),
        false, false, false, &parts,
    );
    assert_eq!(calls, vec![(0, true)]);
}

#[test]
fn kill_dispatch_queued() {
    let ev = kill_dispatch(false, 0.5, false, false, false, 0, true, 3.0);
    assert_eq!(ev, vec!["queue_death"]);
}

#[test]
fn body_part_damage_doubles() {
    assert_eq!(apply_body_part_damage(true, Some(3), 7.5, 9), Some((15.0, 3)));
}

#[test]
fn hit_impulse_clamped_and_normalised() {
    let imp = hit_impulse(
        true, 1.0, true, 10.0, v(3.0, 0.0, 0.0), v(0.0, 0.0, 0.0), 5.0, 0.5, true,
    )
    .unwrap();
    assert!((imp.x - 5.0).abs() < 1e-5 && imp.y == 0.0 && imp.z == 0.0);
}

#[test]
fn movement_blocked_cases() {
    assert!(movement_blocked(true, false, false, 0.0, false, 0.0, 0.0));
    assert!(!movement_blocked(false, false, false, 0.0, true, 0.0, 0.0));
    assert!(!movement_blocked(false, false, false, 0.0, false, 0.0, 0.0));
    assert!(movement_blocked(false, false, false, 0.0, false, 1.0, 0.0));
}

#[test]
fn sever_levels() {
    assert_eq!(sever_part(false, true, true, true, true), Some(2));
    assert_eq!(sever_part(false, true, true, true, false), Some(1));
    assert_eq!(sever_part(false, true, true, false, false), Some(0));
    assert_eq!(sever_part(false, true, false, true, true), None);
}

#[test]
fn emit_blood_npc_normal_and_color() {
    let inp = BloodInput {
        global_blocked: false,
        hit_present: true,
        hit_actor_av37: 0.0,
        hit_type: 0,
        target_present: true,
        target_mode_a: false,
        target_mode_b: false,
        target_mode: 0,
        effect_present: true,
        process_blocked: false,
        node_present: true,
        weapon_present: true,
        weapon_ranged: false,
        damage_threshold: 1.0,
        is_player: false,
        first_person: false,
        parts_present: false,
        parts_count: 0,
        group_index: 0,
        choice: 0,
        sample_point: v(0.0, 0.0, 0.0),
        sample_normal: v(0.0, 0.0, 0.0),
        npc_point: v(1.0, 2.0, 3.0),
        random_index_value: 2.7,
        probability: 0.25,
        proj_min: 0.0,
        proj_max: 0.0,
        size_roll: 2.5,
        proj_speed: 3.0,
        proj_weight: 4.0,
        proj_lifetime: 5.0,
        proj_flags: 0b110,
        proj_color: 0x00ff_8040,
        radius_const: 6.0,
        color_divisor: 255.0,
        boost_const: 2.0,
        hit_direction: v(0.0, 0.0, 1.0),
    };
    let (a, b) = emit_blood(5.0, &inp).unwrap();
    assert_eq!(a.position, v(1.0, 2.0, 3.0));
    assert_eq!(a.direction, v(0.0, 0.0, -1.0));
    assert_eq!(a.unk70, 2);
    assert_eq!(a.size_a, 2.5);
    assert_eq!(a.unk74, 1);
    assert_eq!(a.unk75, 1);
    assert!((a.color.0 - 64.0 / 255.0).abs() < 1e-6);
    assert!((a.color.2 - 1.0).abs() < 1e-6);
    assert!(!a.source_is_other);
    assert!(b.source_is_other);
}
