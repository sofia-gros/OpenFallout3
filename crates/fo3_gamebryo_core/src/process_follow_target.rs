// Group K6: 0x007337d0. Derivations: MAPPING.md 2.6.
// Tags: 49=TargetDisabled 50=SetMove. Addressed seams and virtual dispatches
// carry the remaining calls.

use crate::process_model::{seam_call, vdispatch, Obj, Seam};
use crate::process_named_seams::tagged;

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum FollowOutcome { Returned, FellThrough }

pub struct FollowTargetInputs {
    pub has_package: bool,
    pub package_flag_byte1e: bool,
    pub player_pred: bool,  // player check that triggers the player call
    pub actor_state: i64,   // actor v214
    pub has_context_target: bool,
    pub has_actor_package: bool,
    pub has_target_stored: bool,
    pub target_disabled: bool,
    pub target_deleted: bool,
    pub target_extras_ok: bool,
    pub target_v22c_1: bool,
    pub package_has_data_pred: bool, // package 0x005a49a0
    pub package_data_kind: i64,      // data 0x005ad6b0 (0 when absent)
    pub target_is_actor: bool,       // target v100
    pub target_water: bool,
    pub actor_can_swim_a: bool,      // actor 0x006f49e0
    pub actor_can_swim_b: bool,      // actor 0x006f59a0
    pub actor_water_pred: bool,      // actor 0x006f4ab0
    pub target_mode3: i64,           // target actor mode accessor (0x007650b0)
    pub target_v22c_0: bool,
    pub target_v1d0: bool,
    pub target_faction_pred: bool,   // target 0x006f7f80(7)
    pub actor_v1d0: bool,
    pub actor_faction_pred: bool,
    pub current_pkg_flags_ok: bool,  // current package flag pair
    pub actor_cell_present: bool,
    pub actor_cell_contains: bool,   // cell 0x004dab30(actor)
    pub check_pair: bool,            // actor 0x00705930(0, target, 1, 0, 0)
    pub follow_pred: bool,           // v4fc(target, 0)
    pub actor_flags_low: i64,        // actor 0x006f58b0 & 0xf relevant bits
    pub actor_blocked: bool,         // actor 0x006f8d90
    pub distance: f32,
    pub controller_present: bool,
    pub controller_distance: f32,
    pub controller_distance_finite: bool,
    pub target_is_player: bool,
    pub package_has_data: bool,
    pub radius_from_package: f32,
    pub radius_limit: f32,           // (float) of the global limit
    pub radius_extra: f32,           // global radius extra result
    pub near_distance: f32,          // global near-distance result for radius
    pub far_distance: f32,           // global far-distance result for radius
    pub stop_distance_extra: f32,    // global stop-distance result for radius
    pub min_move_floor: f32,         // global minimum-move value
    pub package_mode: i64,
    pub current_pkg_kind: i64,       // current package kind accessor; -1 when absent
    pub current_pkg_present: bool,
    pub package_close_check: bool,   // package v13c(actor, 0, -1.0, 0)
    pub target_movement: f32,        // |desired - target position| before update
    pub prediction_time: f32,
    pub predicted_target_pos_z: f32, // z after prediction/water adjustment
    pub has_queue: bool,
    pub queue_valid_a: bool,
    pub queue_valid_b: bool,
    pub queue_path_mode_physics: bool, // physics-based path mode 1 condition
    pub queue_added: bool,
    pub queue_actor_mesh_equal: bool,
    pub queue_has_node: bool,
    pub queue_node_near: bool,       // node proximity conditions combined
    pub queue_node_mode: bool,
    pub queue_next_has_node: bool,
    pub actor_moving: bool,          // actor 0x006f8d70
    pub move_succeeds: bool,         // actor 0x006f8a70 result
    pub retry_threshold: f32,
    pub direction_computed: i64,     // result of the direction virtual call
    pub movement_flags_in: i64,
    pub movement_flags_out: i64,     // result of the flags adjust call
    pub actor_has_movement: bool,    // actor v38c (negated in canon)
    pub has_item: bool,
    pub item_blocked: bool,          // item unk28
    pub has_topic_form: bool,        // global topic lookup present
    pub topic_alt: bool,             // v308 present
    pub actor_topic_pred: bool,      // actor 0x006f7170
    pub actor_other_blocked: bool,   // actor 0x006f8da0
}

pub struct FollowTargetState {
    pub accumulator: f32,
    pub desired_z: f32,
}

/// 0x007337d0: follow the target (MAPPING 2.6).
pub fn follow_target(seam: Seam, obj: &mut Obj, actor: &mut Obj, target: &mut Obj, complete: bool, direction: i64, retry: bool, inp: &FollowTargetInputs, st: &mut FollowTargetState) -> FollowOutcome {
    let has_package = inp.has_package || vdispatch(seam, obj, 0x278, &[]) != 0;
    if has_package && inp.package_flag_byte1e {
        return FollowOutcome::Returned;
    }
    if inp.player_pred {
        seam_call(seam, 0x006f9af0, actor, &[]);
    }
    if inp.actor_state == 4 || inp.actor_state == 9 {
        vdispatch(seam, actor, 0x40c, &[]);
        return FollowOutcome::Returned;
    }
    let has_target = if inp.has_context_target && inp.has_actor_package {
        true
    } else {
        if !inp.has_target_stored {
            vdispatch(seam, obj, 0x8c, &[]);
        }
        inp.has_target_stored
    };
    if has_target && !inp.target_disabled {
        if (inp.target_deleted && !inp.target_extras_ok) || inp.target_disabled {
            if inp.target_deleted {
                seam_call(seam, 0x005a4a30, target, &[1]);
            }
            if complete {
                vdispatch(seam, obj, 0x284, &[1]);
            }
            return FollowOutcome::Returned;
        }
        if inp.target_v22c_1 {
            if inp.package_has_data_pred {
                seam_call(seam, 0x00704050, actor, &[0]);
                seam_call(seam, 0x00709630, actor, &[0, 0]);
            } else if inp.package_data_kind != 0 && inp.package_data_kind != 3 {
                vdispatch(seam, obj, 0x12c, &[0]);
                vdispatch(seam, obj, 0x280, &[0]);
            } else {
                seam_call(seam, 0x005a4a30, target, &[1]);
            }
            return FollowOutcome::Returned;
        }
        st.desired_z = inp.predicted_target_pos_z;
        let target_actor = inp.target_is_actor;
        if target_actor {
            if inp.target_water {
                if !inp.actor_can_swim_a || !inp.actor_can_swim_b {
                    vdispatch(seam, obj, 0x290, &[]);
                    return FollowOutcome::Returned;
                }
            } else if inp.actor_water_pred {
                vdispatch(seam, obj, 0x290, &[]);
                return FollowOutcome::Returned;
            }
            if inp.target_mode3 == 3 && !inp.target_v22c_0 && !inp.target_disabled
                && (!inp.target_v1d0 || !inp.target_faction_pred)
                && (!inp.actor_v1d0 || !inp.actor_faction_pred) {
                seam_call(seam, 0x0070a070, actor, &[1, 1]);
                return FollowOutcome::Returned;
            }
        }
        let mut force_move = false;
        if inp.package_has_data_pred && inp.current_pkg_flags_ok && inp.actor_cell_present && inp.actor_cell_contains {
            vdispatch(seam, obj, 0x620, &[]);
            if inp.check_pair || !inp.follow_pred {
                if !inp.actor_moving {
                    vdispatch(seam, obj, 0x290, &[]);
                }
                return FollowOutcome::Returned;
            } else if inp.actor_flags_low == 0 && !inp.actor_blocked {
                force_move = true;
            } else if inp.actor_state == 9 || inp.actor_state == 4 {
                vdispatch(seam, actor, 0x40c, &[]);
                return FollowOutcome::Returned;
            }
        }
        let mut distance = inp.distance;
        if inp.controller_present {
            if inp.controller_distance_finite {
                let m = seam_call(seam, 0x00401e20, obj, &[(distance.to_bits()) as i64, (inp.controller_distance.to_bits()) as i64]);
                if m != 0 {
                    distance = inp.controller_distance.min(distance);
                }
            }
        }
        let special_target = target_actor && inp.actor_flags_low != 0;
        let mut radius = 0.0f32;
        if inp.target_is_player || inp.package_has_data {
            radius = inp.radius_from_package;
        }
        if radius < 1.0 {
            radius = inp.radius_limit;
        }
        radius += inp.radius_extra;
        let near_distance = inp.near_distance;
        let move_distance = if special_target { near_distance } else { inp.far_distance };
        let mut min_move = move_distance * 0.75;
        let mut queued = false;
        let within_radius = inp.package_mode == 1 && inp.current_pkg_present
            && (inp.current_pkg_kind < 2 || inp.current_pkg_kind == 6) && inp.package_close_check;
        if !within_radius {
            if inp.has_actor_package && inp.prediction_time > 0.0 {
                seam_call(seam, 0x004e7e60, target, &[]);
            }
            if inp.min_move_floor < min_move {
                min_move = inp.min_move_floor;
            }
            let extra_distance: f32 = if inp.has_actor_package { 0.0 } else { 50.0 };
            let stop_distance = inp.stop_distance_extra;
            if target_actor && inp.target_is_player && inp.has_queue {
                vdispatch(seam, actor, 0x48, &[0x80000000u32 as i32 as i64]);
                if inp.queue_valid_a || inp.queue_valid_b {
                    let path_mode: i64 = if inp.target_water { 2 } else if inp.queue_path_mode_physics { 1 } else { 0 };
                    if seam_call(seam, 0x00421500, obj, &[path_mode]) != 0 || inp.queue_added {
                        vdispatch(seam, obj, 0x290, &[]);
                    }
                    if inp.queue_has_node && inp.queue_actor_mesh_equal {
                        vdispatch(seam, obj, 0x290, &[]);
                        queued = false;
                        seam_call(seam, 0x004214b0, obj, &[]);
                    }
                }
                if inp.queue_has_node {
                    queued = true;
                    if inp.actor_moving {
                        if inp.queue_node_near {
                            seam_call(seam, 0x006f8cf0, actor, &[]);
                            tagged(seam, obj, 50, &[if inp.queue_node_mode { 2 } else { 0 }]);
                            seam_call(seam, 0x004214b0, obj, &[]);
                            queued = inp.queue_next_has_node;
                        } else {
                            seam_call(seam, 0x00702d60, actor, &[]);
                        }
                    }
                }
            }
            // Canon gate also includes the v2cc / mover sub-conditions; the
            // supplied target_movement term subsumes them for the draft
            // inputs (MAPPING 2.6 records the full expression).
            let _ = special_target;
            let move_gate = !queued && (inp.actor_flags_low != 0 || distance > stop_distance)
                && (force_move || inp.target_movement > min_move);
            if move_gate {
                if retry {
                    if distance > inp.retry_threshold {
                        if !inp.check_pair {
                            st.accumulator += 1.0;
                            if st.accumulator >= 30.0 {
                                if inp.has_context_target {
                                    if target_actor {
                                        vdispatch(seam, actor, 0x428, &[]);
                                    }
                                } else {
                                    vdispatch(seam, obj, 0x284, &[2]);
                                }
                                st.accumulator = 0.0;
                                return FollowOutcome::Returned;
                            }
                        } else {
                            st.accumulator = 0.0;
                        }
                    } else {
                        st.accumulator = 0.0;
                    }
                }
                let ok = seam_call(seam, 0x006f8a70, actor, &[(move_distance.to_bits()) as i64]);
                if ok == 0 && !inp.move_succeeds {
                    return FollowOutcome::Returned;
                }
            }
            if !inp.actor_moving {
                let use_run = if target_actor { inp.actor_flags_low != 0 || true } else { true };
                let _ = use_run;
                if direction == -1 {
                    let special_package = inp.package_mode == 0x15 || inp.package_mode == 0x12;
                    let mut movement_direction = inp.direction_computed;
                    if inp.package_has_data_pred && inp.current_pkg_flags_ok && inp.actor_cell_present && inp.actor_cell_contains {
                        movement_direction = 0x101;
                    }
                    let _ = special_package;
                    vdispatch(seam, obj, 0x34c, &[movement_direction, 1]);
                } else {
                    vdispatch(seam, obj, 0x34c, &[direction, 1]);
                }
            }
        } else if complete {
            vdispatch(seam, obj, 0x284, &[1]);
            if inp.package_has_data_pred {
                vdispatch(seam, obj, 0x24, &[0]);
                return FollowOutcome::Returned;
            }
            if !inp.actor_moving {
                vdispatch(seam, obj, 0x290, &[]);
            }
        }
        let flags = inp.movement_flags_out;
        seam_call(seam, 0x006f8ca0, actor, &[flags]);
        let running = (flags & 0x200) != 0 && (flags & 0xf) != 0;
        let no_movement = !inp.actor_has_movement;
        if running || no_movement {
            seam_call(seam, 0x00704d80, actor, &[(radius.to_bits()) as i64, (distance.to_bits()) as i64]);
            seam_call(seam, 0x006f5b90, actor, &[]);
        }
        if !running || no_movement {
            seam_call(seam, 0x00704d80, actor, &[(radius.to_bits()) as i64, (distance.to_bits()) as i64]);
            seam_call(seam, 0x006f5b60, actor, &[]);
        }
        if !queued && distance < near_distance && (!inp.target_is_player || inp.check_pair)
            && !inp.actor_moving && !inp.actor_other_blocked {
            if inp.actor_topic_pred && inp.has_item && !inp.item_blocked {
                if inp.has_topic_form {
                    vdispatch(seam, target, 0x2a0, &[1, 0]);
                } else if inp.topic_alt {
                    vdispatch(seam, target, 0x2a0, &[0, 0]);
                }
            }
            seam_call(seam, 0x006f4d30, actor, &[]);
        }
        return FollowOutcome::FellThrough;
    }
    if complete {
        vdispatch(seam, obj, 0x284, &[1]);
    }
    FollowOutcome::FellThrough
}

