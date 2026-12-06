// Group K3: 0x0072c840. Derivations: MAPPING.md 2.3.
// Tags: 21=GetOneTimePackage 22=OnceSetTarget 23=SetProcessTarget 24=GetRunOncePackage
// 25=StopActorMovement 26=Unk106 27=ProcessFurniture 28=NearOwner 29=WithinRadius
// 30=IsCombatTargetValid 31=AnimStateActive 32=SetAnimationState 33=GetActiveCombatTarget
// 34=GetAttackChance 35=SetActorDetectionState.

use crate::process_model::{seam_call, vdispatch, Obj, Seam};
use crate::process_named_seams::tagged;

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum OnceOutcome { Returned, FellThrough }

pub struct OnceInputs {
    pub has_package: bool,
    pub package_type: i64,
    pub anim_blocked: bool,
    pub patrol_has_point: bool,
    pub location: bool,
    pub data_present: bool,
    pub data_target_is_subject: bool,
    pub data_kind: i64,
    pub has_reference: bool,
    pub reference_is_furniture: bool,
    pub has_backup_ref: bool,
    pub run_once_present: bool,
    pub subject_moving: bool,   // subject 0x006f8d70
    pub subject_is_player: bool,
    pub subject_sit_sleep: i64, // subject sit/sleep state
    pub self_sit_sleep: i64,
    pub furniture_same: bool,   // stored furniture ref == reference
    pub marker_usable: bool,    // furniture ref marker predicate
    pub has_cell: bool,         // subject cell accessor present
    pub next_marker: i64,
    pub marker_close: bool,     // near enough to take the marker directly
    pub marker_angle_over: bool,
    pub reference_distance: f32,
    pub reference_distance_limit: f32,
    pub furniture_has_node: bool,
    pub path_succeeds: bool,    // subject path-request result
    pub radius_base: f32,       // package radius accessor result
    pub type5_radius_override: bool,
    pub type5_radius_value: f32,
    pub skip: bool,
    pub stopped: bool,          // global stopped predicate on the subject
    pub update: bool,
    pub force_in: bool,
    pub arrived_supplied: bool, // NearOwner / WithinRadius result
    pub has_action_item: bool,  // (int)subject item accessor != 0
    pub bound_flag: bool,
    pub same_cell: bool,
    pub reference_is_special_form: bool,
    pub combat_target_valid: bool,
    pub package_flag_b1: bool,  // package flag accessor A
    pub package_flag_ef: bool,  // package flag accessor B
    pub package_repeatable: bool,
    pub package_has_target_data: bool,
    pub package_has_list_head: bool,
    pub anim_state_active: bool,
    pub package_search_a: bool,
    pub package_search_b: bool,
    pub package_aim: bool,
    pub has_weapon: bool,
    pub has_ammo: bool,
    pub near_check: bool,       // repeated arrival check in the not-arrived branch
    pub marker_retry_node: bool,
    pub marker_retry_found: bool,
    pub moving_target_present: bool,
    pub moving_target_distance: f32,
    pub moving_threshold: f32,
    pub distance_a: f32,
    pub package_run_flag: bool, // package run-style flag selecting movement 513
    pub movement_in: i64,
    pub attack_chance: i64,
    pub subject_other_state: bool, // subject 0x006f8d80 negated at the tail
}

pub struct OnceState {
    pub marker_index: u8,
    pub has_furniture_ref: bool,
    pub has_backup_ref: bool,
    pub blend: f32,
    pub idle_timer: f32,
    pub first_index: i64,
    pub second_index: i64,
    pub bound_flag: bool,
    pub aim_flag: bool,
    pub anim_state_active: bool,
    pub force: bool,
}

/// 0x0072c840: one-time package movement (MAPPING 2.3).
pub fn once_package(seam: Seam, obj: &mut Obj, subject: &mut Obj, inp: &OnceInputs, st: &mut OnceState) -> OnceOutcome {
    if tagged(seam, obj, 21, &[]) == 0 && !inp.has_package {
        return OnceOutcome::Returned;
    }
    let ptype = inp.package_type;
    if inp.anim_blocked {
        return OnceOutcome::Returned;
    }
    let allow_marker = ptype != 12 && ptype != 5;
    let mut location = inp.location;
    if ptype == 1 {
        if inp.patrol_has_point {
            location = true;
            tagged(seam, obj, 22, &[]);
        } else {
            tagged(seam, obj, 23, &[1]);
        }
    } else if ptype == 15 || ptype == 28 {
        if !inp.data_present || (inp.data_target_is_subject && inp.data_kind != 3) {
            tagged(seam, obj, 23, &[1]);
            return OnceOutcome::Returned;
        }
    }
    // reference resolution (MAPPING 2.3 step 8)
    let has_reference = inp.has_reference;
    if !has_reference && inp.has_backup_ref && !inp.run_once_present {
        // backup reference is used; stored backup stays as supplied
    } else {
        st.has_backup_ref = false;
    }
    let furniture_kind = has_reference && inp.reference_is_furniture;
    if allow_marker && furniture_kind {
        if (st.has_furniture_ref && inp.furniture_same && inp.subject_sit_sleep == 4) || inp.subject_sit_sleep == 9 {
            if inp.package_flag_b1 && !inp.package_has_target_data {
                st.blend = 0.0;
            }
            if inp.update {
                tagged(seam, obj, 23, &[1]);
            }
            tagged(seam, obj, 25, &[]);
            return OnceOutcome::Returned;
        }
        if inp.subject_sit_sleep == 0 && inp.subject_moving && !inp.subject_is_player && st.has_furniture_ref && inp.marker_usable {
            if inp.update {
                tagged(seam, obj, 23, &[1]);
            }
            seam_call(seam, 0x00756470, obj, &[]);
            tagged(seam, obj, 25, &[]);
            return OnceOutcome::Returned;
        }
        if st.has_furniture_ref && !inp.furniture_same && (inp.subject_sit_sleep == 4 || st.marker_index != 0 && inp.self_sit_sleep == 9) {
            tagged(seam, subject, 26, &[]);
            return OnceOutcome::Returned;
        }
    }
    if furniture_kind && !inp.subject_moving && !st.has_furniture_ref && st.marker_index != 127 {
        st.marker_index = 127;
    }
    let mut arrived = false;
    let gate = inp.subject_moving || inp.subject_is_player || (furniture_kind && !inp.furniture_same);
    if gate {
        if furniture_kind {
            if !st.has_furniture_ref {
                st.has_furniture_ref = true;
                seam_call(seam, 0x00756470, obj, &[]);
            }
            if st.marker_index == 127 && inp.has_cell {
                if inp.marker_close {
                    // direct marker take (player-special calls modelled as seams)
                    seam_call(seam, 0x006f8ce0, subject, &[]);
                    st.marker_index = inp.next_marker as u8;
                } else if inp.marker_angle_over {
                    seam_call(seam, 0x006f8ba0, subject, &[]);
                    if seam_call(seam, 0x00702d60, subject, &[]) == 0 && !inp.path_succeeds {
                        return OnceOutcome::Returned;
                    }
                    st.marker_index = inp.next_marker as u8;
                } else if inp.reference_distance > inp.reference_distance_limit {
                    seam_call(seam, 0x006f8ba0, subject, &[]);
                    if seam_call(seam, 0x00702d60, subject, &[]) == 0 && !inp.path_succeeds {
                        return OnceOutcome::Returned;
                    }
                    if inp.furniture_has_node {
                        if inp.update {
                            tagged(seam, obj, 23, &[1]);
                        }
                        if inp.self_sit_sleep == 0 {
                            tagged(seam, obj, 27, &[]);
                        }
                        tagged(seam, obj, 25, &[]);
                    }
                    return OnceOutcome::Returned;
                } else {
                    if inp.update {
                        tagged(seam, obj, 23, &[1]);
                    }
                    if inp.self_sit_sleep == 0 {
                        tagged(seam, obj, 27, &[]);
                    }
                    tagged(seam, obj, 25, &[]);
                    return OnceOutcome::Returned;
                }
            }
            if inp.subject_sit_sleep != 0 {
                arrived = true;
            } else if st.marker_index != 127 && inp.marker_usable && !inp.subject_moving {
                tagged(seam, obj, 27, &[]);
                tagged(seam, obj, 25, &[]);
                tagged(seam, obj, 23, &[1]);
                return OnceOutcome::Returned;
            } else {
                arrived = if location { tagged(seam, obj, 28, &[]) != 0 } else { tagged(seam, obj, 29, &[]) != 0 } || inp.arrived_supplied;
            }
        } else {
            arrived = inp.arrived_supplied;
        }
    } else {
        arrived = inp.arrived_supplied;
    }
    let mut radius = inp.radius_base;
    if ptype == 5 && inp.type5_radius_override {
        radius = inp.type5_radius_value;
    }
    if inp.skip {
        radius = 10.0;
    }
    st.force = inp.force_in;
    if (arrived && inp.subject_moving) || inp.stopped {
        st.idle_timer = 0.0;
        if ptype == 3 && furniture_kind && arrived {
            if !inp.has_action_item {
                tagged(seam, obj, 23, &[1]);
                tagged(seam, obj, 25, &[]);
                return OnceOutcome::Returned;
            }
        }
        if st.first_index != 0 {
            seam_call(seam, 0x00726d90, obj, &[1]);
            st.first_index = 0;
            st.second_index = -1;
        }
        let mut handled = false;
        if allow_marker && furniture_kind && arrived {
            if !st.has_furniture_ref {
                st.has_furniture_ref = true;
                seam_call(seam, 0x00756470, obj, &[]);
            }
            if inp.same_cell {
                handled = true;
                if inp.subject_sit_sleep != 4 && inp.subject_sit_sleep != 9 {
                    if !st.bound_flag {
                        tagged(seam, obj, 23, &[1]);
                        st.has_backup_ref = false;
                        tagged(seam, obj, 25, &[]);
                        st.bound_flag = true;
                        return OnceOutcome::Returned;
                    }
                    seam_call(seam, 0x00754750, subject, &[]);
                } else {
                    if inp.package_flag_b1 && !inp.package_has_target_data {
                        st.blend = 0.0;
                    }
                    if inp.update {
                        tagged(seam, obj, 23, &[1]);
                    }
                    tagged(seam, obj, 25, &[]);
                }
            }
        }
        if !handled {
            let stopped = inp.stopped;
            tagged(seam, obj, 25, &[]);
            if !stopped && ((has_reference && inp.reference_is_special_form) || (inp.data_present && inp.data_kind == 3))
                && inp.subject_sit_sleep == 0 && !inp.combat_target_valid {
                seam_call(seam, 0x00703490, subject, &[0]);
            }
            if stopped && (inp.package_flag_b1 || (inp.package_flag_ef && ptype == 6)) {
                st.force = true;
            } else if inp.update {
                tagged(seam, obj, 23, &[1]);
            }
            if inp.package_flag_b1 && !inp.package_repeatable && !inp.package_has_target_data {
                st.blend = 0.0;
            }
            if inp.package_repeatable && (!inp.package_has_list_head) && ptype == 6 {
                vdispatch(seam, subject, 0x28c, &[]);
            }
            if !inp.anim_state_active {
                if inp.package_search_a {
                    seam_call(seam, 0x0043c140, obj, &[0x0074b090]);
                }
                st.anim_state_active = true;
            }
            if inp.package_search_b {
                seam_call(seam, 0x0043c140, obj, &[0x0074b130]);
            }
            if !st.aim_flag && inp.package_aim {
                st.aim_flag = true;
                if inp.has_weapon {
                    seam_call(seam, 0x007133e0, subject, &[1, 0, 0, 0, 1]);
                }
                if inp.has_ammo {
                    seam_call(seam, 0x007133e0, subject, &[0, 0, 0, 0, 1]);
                }
            }
        }
        if !inp.stopped || !st.force {
            return OnceOutcome::Returned;
        }
    }
    if arrived && inp.subject_moving {
        tagged(seam, obj, 23, &[1]);
        return OnceOutcome::Returned;
    }
    if !arrived && inp.subject_moving && inp.near_check && !inp.stopped {
        if inp.subject_sit_sleep == 4 || inp.self_sit_sleep == 9 {
            tagged(seam, subject, 26, &[]);
            return OnceOutcome::Returned;
        }
        if furniture_kind {
            if st.has_furniture_ref && !inp.furniture_has_node {
                seam_call(seam, 0x006f8ba0, subject, &[]);
                if seam_call(seam, 0x00702d60, subject, &[]) == 0 && !inp.path_succeeds {
                    return OnceOutcome::Returned;
                }
            } else if st.has_furniture_ref && inp.furniture_has_node && inp.marker_retry_found {
                seam_call(seam, 0x006f8ba0, subject, &[]);
                if seam_call(seam, 0x00702d60, subject, &[]) == 0 && !inp.path_succeeds {
                    return OnceOutcome::Returned;
                }
                st.marker_index = inp.next_marker as u8;
            } else {
                tagged(seam, obj, 25, &[]);
                tagged(seam, obj, 32, &[-1]);
                return OnceOutcome::Returned;
            }
        } else if inp.subject_sit_sleep == 0 {
            seam_call(seam, 0x006f8ba0, subject, &[(radius.to_bits()) as i64]);
            if seam_call(seam, 0x00702d60, subject, &[]) == 0 && !inp.path_succeeds {
                return OnceOutcome::Returned;
            }
        }
    }
    if inp.stopped && !inp.package_flag_b1 && !inp.package_flag_ef {
        tagged(seam, obj, 32, &[-1]);
        return OnceOutcome::Returned;
    }
    if !arrived && inp.subject_sit_sleep == 0 {
        if inp.moving_target_present
            && (inp.moving_target_distance > inp.moving_threshold || (inp.distance_a > radius && inp.subject_moving)) {
            seam_call(seam, 0x006f8ba0, subject, &[(radius.to_bits()) as i64]);
            if seam_call(seam, 0x00702d60, subject, &[]) == 0 && !inp.path_succeeds {
                return OnceOutcome::Returned;
            }
        }
        if !inp.subject_is_player {
            let mut movement = inp.movement_in;
            if inp.package_run_flag {
                movement = 513;
            } else if movement == -1 {
                movement = tagged(seam, obj, 34, &[(inp.distance_a.to_bits()) as i64, (radius.to_bits()) as i64, ((radius as f64 * 2.0) as f32).to_bits() as i64]);
                let _ = inp.attack_chance;
            }
            tagged(seam, obj, 35, &[movement, 1]);
        } else if !furniture_kind {
            tagged(seam, subject, 26, &[]);
        }
    }
    if arrived && inp.subject_other_state {
        tagged(seam, obj, 23, &[1]);
        return OnceOutcome::Returned;
    }
    if !arrived && (inp.subject_sit_sleep == 4 || inp.self_sit_sleep == 9) {
        tagged(seam, subject, 26, &[]);
    }
    OnceOutcome::FellThrough
}

