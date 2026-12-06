// Group K5: 0x00732bf0. Derivations: MAPPING.md 2.5.
// Tags: 21=GetOneTimePackage 23=SetProcessTarget 36=GetCombatController 37=UnkD6
// 38=IsActor 39=PackageByte94 40=Field90 41=FieldA8 42=CellInterior 43=StartIdle
// 44=ProcessDialogueTopic 45=Unk81 46=BuildRequest 47=HasHealth 48=RefreshActorValues.
// Package-null behaviour in canon is UB (MAPPING section 6); the draft passes
// token 0 to the seams in that case instead of dereferencing anything.

use crate::process_model::{seam_call, Obj, Seam};
use crate::process_named_seams::tagged;

pub struct FollowInputs {
    pub has_base: bool,
    pub base_type: i64,
    pub actor_unk_d6: bool,
    pub field90: f32,
    pub special: bool,
    pub has_target_data: bool,
    pub fallback_present: bool,
    pub fallback_is_actor: bool,
    pub fallback_pred: bool, // fallback 0x00477ba0
    pub package_byte94: bool,
    pub package_detect_flag: bool, // package 0x007ecfd0
    pub detect_ok: bool,           // actor detect call result
    pub has_destination: bool,
    pub has_cell: bool,
    pub cell_interior: bool,
    pub range_interior: f32,
    pub range_exterior: f32,
    pub radius_interior: f32,
    pub radius_exterior: f32,
    pub target_data_radius: i64, // 0x004a0890 result (int in canon)
    pub has_goal: bool,
    pub has_target: bool,
    pub goal_distance: f32,
    pub package_radius: f32, // package 0x005a5690(actor)
    pub package_flag_ef: bool,
    pub package_flag_b1: bool,
    pub anim_present: bool,
    pub anim_ready: bool,
    pub second_dialogue_blocked_a: bool, // player predicate A
    pub second_dialogue_blocked_b: bool, // player predicate B
    pub random_roll: i64,
    pub random_threshold: i64,
    pub has_topic: bool,
    pub dialogue_value_a: f32,
    pub dialogue_value_b: f32,
    pub frame_delta: f32,
    pub actor_blocked_flag: bool, // actor 0x006f8d60
    pub request_succeeds: bool,   // actor request call result
    pub target_has_health: bool,
    pub target_dead_pred: bool,   // target 0x00440da0
    pub ref_present: bool,
    pub ref_has_health: bool,
    pub ref_dead_pred: bool,
    pub ref_is_actor: bool,
    pub creature_pred_a: bool, // creature 0x00493bb0
    pub creature_pred_b: bool, // creature 0x006fae90 (negated in canon)
    pub reach_distance: f32,   // actor distance call to the target
    pub blocked: bool,
    pub package_follow_flag: bool, // package 0x008df040
    pub has_follow: bool,
    pub follow_is_player: bool,
    pub actor_moving: bool,       // actor 0x006f8d70
    pub actor_mover_flag: bool,   // actor 0x006f8c60
    pub mover_far: f32,           // mover accessor A
    pub mover_near: f32,          // mover accessor B
    pub location_kind: i64,       // location kind accessor (0x005acce0)
    pub has_combat_target: bool,
    pub has_handle: bool,
    pub handle_distance: f32,     // squared-distance chain result
    pub destination_distance: f32,
    pub follow_distance: f32,
    pub move_succeeds: bool,      // actor 0x006f8a70 result
}

pub struct FollowState {
    pub value88: f32,
    pub second_dialogue: f32,
    pub blend: f32,
}

fn mover_gate(inp: &FollowInputs) -> bool {
    inp.actor_mover_flag && inp.mover_far > 128.0 && inp.mover_near < 128.0
}

/// 0x00732bf0: follow package (MAPPING 2.5).
pub fn follow_package(seam: Seam, obj: &mut Obj, actor: &mut Obj, inp: &FollowInputs, st: &mut FollowState) {
    let mut has_package = false;
    if tagged(seam, obj, 21, &[]) != 0 || inp.has_base {
        if inp.base_type == 0x16 {
            has_package = true;
        }
    }
    if has_package {
        seam_call(seam, 0x007edb10, obj, &[]);
    }
    tagged(seam, actor, 36, &[]);
    if tagged(seam, actor, 37, &[]) != 0 || inp.actor_unk_d6 {
        seam_call(seam, 0x00810530, obj, &[0]);
        seam_call(seam, 0x00898250, obj, &[(-inp.field90).to_bits() as i64]);
        return;
    }
    let special = inp.special;
    let mut has_target = inp.has_target;
    if !special && !has_target {
        has_target = inp.fallback_present;
    }
    let cond_a = ((!inp.fallback_present || inp.fallback_is_actor) && !has_package)
        || (inp.package_detect_flag && !inp.detect_ok);
    // canon's isPlayer local is always true, so the first disjunct's
    // !isPlayer factor makes that part dead; kept structurally in MAPPING.
    let _ = cond_a;
    if inp.package_detect_flag && !inp.detect_ok {
        tagged(seam, obj, 23, &[1]);
        return;
    }
    if inp.fallback_present && !inp.fallback_is_actor && (inp.fallback_pred || inp.package_byte94) {
        tagged(seam, obj, 23, &[1]);
        return;
    }
    let timer = inp.field90;
    let range = if inp.has_cell && inp.cell_interior { inp.range_interior } else { inp.range_exterior };
    let mut radius = if inp.has_cell && inp.cell_interior { inp.radius_interior } else { inp.radius_exterior };
    if inp.has_target_data && inp.target_data_radius > 0 {
        radius = inp.target_data_radius as f32;
    }
    if (inp.has_goal || !has_target) && (inp.package_flag_ef || inp.package_flag_b1) {
        let arrived = if inp.has_goal {
            !(inp.goal_distance < inp.package_radius)
        } else {
            true
        };
        let arrived = !arrived; // canon 0/1 expression: distance < radius -> arrived
        let arrived = if inp.has_goal { arrived } else { true };
        if arrived {
            if inp.package_flag_b1 {
                st.blend = 0.0;
            }
            seam_call(seam, 0x006f8ce0, actor, &[]);
            seam_call(seam, 0x00810530, obj, &[1]);
            tagged(seam, obj, 25, &[]); // StopActorMovement (MAPPING tag table)
            if inp.anim_present && inp.anim_ready {
                tagged(seam, obj, 43, &[0, 2, 1, 0, 1]);
            }
            if st.second_dialogue <= 0.0 && !inp.second_dialogue_blocked_a && !inp.second_dialogue_blocked_b {
                let roll = seam_call(seam, 0x0086c4b0, obj, &[100]);
                let roll = if roll != 0 { roll } else { inp.random_roll };
                if roll <= inp.random_threshold {
                    let topic = seam_call(seam, 0x00563cf0, obj, &[2, 3]);
                    if topic != 0 || inp.has_topic {
                        tagged(seam, obj, 44, &[0, 0, 1, 0]);
                    }
                }
                st.second_dialogue = seam_call(seam, 0x005829d0, obj, &[(inp.dialogue_value_a.to_bits()) as i64, (inp.dialogue_value_b.to_bits()) as i64]) as f32;
                if st.second_dialogue == 0.0 {
                    st.second_dialogue = inp.dialogue_value_a;
                }
            } else {
                st.second_dialogue -= inp.frame_delta;
            }
            seam_call(seam, 0x00898250, obj, &[(inp.frame_delta.to_bits()) as i64]);
            if inp.field90 >= 5.0 {
                tagged(seam, obj, 23, &[1]);
            }
            return;
        }
        st.second_dialogue = 0.0;
    }
    if inp.actor_blocked_flag {
        tagged(seam, actor, 45, &[1]);
        seam_call(seam, 0x00994ef0, obj, &[0]);
        seam_call(seam, 0x00500a20, obj, &[0]);
        tagged(seam, actor, 46, &[]);
        seam_call(seam, 0x006f9650, actor, &[]);
        return;
    }
    if inp.has_cell {
        let mut reach = f32::MAX;
        if has_target && !inp.target_has_health && !inp.target_dead_pred {
            reach = inp.reach_distance;
        }
        let mut ref_present = inp.ref_present;
        if (ref_present && (inp.ref_has_health || inp.ref_dead_pred))
            || (inp.ref_is_actor && (inp.creature_pred_a || !inp.creature_pred_b)) {
            ref_present = false;
            seam_call(seam, 0x00994ef0, obj, &[0]);
        }
        let follow_branch = (reach < range && !inp.has_destination)
            || (!inp.blocked && timer == 0.0 && inp.package_follow_flag);
        if follow_branch {
            let mut retry = false;
            if st.value88 <= 0.0 {
                retry = true;
                st.value88 = 20.0;
            } else {
                st.value88 -= inp.frame_delta;
            }
            let mut cell_valid = inp.has_cell;
            if inp.package_follow_flag {
                if !inp.has_follow || inp.follow_is_player {
                    cell_valid = false;
                    if retry {
                        seam_call(seam, 0x007ecf20, obj, &[]);
                    } else {
                        seam_call(seam, 0x00500a20, obj, &[0]);
                    }
                }
            }
            let _ = cell_valid;
            if inp.actor_moving || mover_gate(inp) {
                tagged(seam, actor, 46, &[]);
                let ok = seam_call(seam, 0x006f9650, actor, &[]);
                if ok == 0 && !inp.request_succeeds {
                    return;
                }
            }
            seam_call(seam, 0x00810530, obj, &[0]);
            seam_call(seam, 0x00898250, obj, &[(-inp.field90).to_bits() as i64]);
        } else if !inp.package_follow_flag {
            if inp.location_kind == 1 {
                // cell taken from the location (supplied state)
            } else if inp.location_kind == 0 || inp.location_kind == 6 {
                let _ = inp.has_combat_target;
            }
        } else {
            let _ = ref_present;
        }
    }
    if inp.actor_moving || (!inp.has_destination && mover_gate(inp)) {
        if inp.follow_is_player {
            seam_call(seam, 0x00994ef0, obj, &[0]);
        }
        if inp.has_destination {
            let squared = if inp.has_handle { inp.handle_distance } else { 10000.0 };
            let distance = seam_call(seam, 0x0090d870, obj, &[(squared.to_bits()) as i64, (inp.destination_distance.to_bits()) as i64]);
            let distance = if distance != 0 { distance as f32 } else { squared.min(inp.destination_distance) };
            if distance < 160.0 {
                tagged(seam, obj, 48, &[]);
                seam_call(seam, 0x00500a20, obj, &[0]);
                seam_call(seam, 0x004ee000, obj, &[0, 0, 1]);
                st.value88 = 20.0;
            } else if inp.has_handle {
                tagged(seam, actor, 46, &[]);
                let ok = seam_call(seam, 0x006f9650, actor, &[]);
                if ok == 0 && !inp.request_succeeds {
                    return;
                }
            }
        } else if inp.has_follow && inp.follow_distance > 160.0 {
            let ok = seam_call(seam, 0x006f8a70, actor, &[0]);
            if ok == 0 && !inp.move_succeeds {
                seam_call(seam, 0x00994ef0, obj, &[0]);
            }
        } else {
            if inp.anim_present && inp.anim_ready {
                tagged(seam, obj, 43, &[0, 2, 1, 0, 1]);
            }
            seam_call(seam, 0x00810530, obj, &[1]);
            seam_call(seam, 0x00898250, obj, &[(inp.frame_delta.to_bits()) as i64]);
        }
    } else {
        if inp.anim_present && !inp.anim_ready {
            tagged(seam, obj, 48, &[]);
        }
        tagged(seam, obj, 35, &[0x201, 1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process_vtable_layout::HIGH_PROCESS;
    use std::cell::RefCell;

    fn base() -> (FollowInputs, FollowState) {
        (FollowInputs {
            has_base: true, base_type: 0x16, actor_unk_d6: false, field90: 0.0,
            special: false, has_target_data: false, fallback_present: false,
            fallback_is_actor: false, fallback_pred: false, package_byte94: false,
            package_detect_flag: false, detect_ok: true, has_destination: false,
            has_cell: false, cell_interior: false, range_interior: 100.0,
            range_exterior: 200.0, radius_interior: 50.0, radius_exterior: 60.0,
            target_data_radius: 0, has_goal: false, has_target: true,
            goal_distance: 100.0, package_radius: 120.0, package_flag_ef: false,
            package_flag_b1: false, anim_present: false, anim_ready: false,
            second_dialogue_blocked_a: false, second_dialogue_blocked_b: false,
            random_roll: 0, random_threshold: -1, has_topic: false,
            dialogue_value_a: 9.0, dialogue_value_b: 1.0, frame_delta: 0.5,
            actor_blocked_flag: false, request_succeeds: true,
            target_has_health: true, target_dead_pred: false, ref_present: false,
            ref_has_health: false, ref_dead_pred: false, ref_is_actor: false,
            creature_pred_a: false, creature_pred_b: true, reach_distance: 0.0,
            blocked: false, package_follow_flag: false, has_follow: false,
            follow_is_player: false, actor_moving: false, actor_mover_flag: false,
            mover_far: 0.0, mover_near: 0.0, location_kind: -1,
            has_combat_target: false, has_handle: false, handle_distance: 0.0,
            destination_distance: 0.0, follow_distance: 0.0, move_succeeds: true,
        }, FollowState { value88: 0.0, second_dialogue: 1.0, blend: 1.0 })
    }

    fn run(inp: &FollowInputs, st: &mut FollowState) -> Vec<(u32, Vec<i64>)> {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 { log.borrow_mut().push((c, a.to_vec())); 0 };
        let mut obj = Obj::new(Some(&HIGH_PROCESS));
        let mut actor = Obj::new(Some(&HIGH_PROCESS));
        follow_package(&mut seam, &mut obj, &mut actor, inp, st);
        log.into_inner()
    }

    #[test]
    fn arrived_at_equal_radius_is_false() {
        // distance == package radius: canon arrived expression yields false,
        // so the arrived branch (idle start) must not run
        let (mut inp, mut st) = base();
        inp.has_goal = true;
        inp.package_flag_ef = true;
        inp.goal_distance = 120.0;
        inp.package_radius = 120.0;
        inp.anim_present = true;
        inp.anim_ready = true;
        let log = run(&inp, &mut st);
        assert!(!log.iter().any(|(_, a)| a.first() == Some(&43)));
        assert_eq!(st.second_dialogue, 0.0);
    }

    #[test]
    fn arrived_inside_radius_runs() {
        let (mut inp, mut st) = base();
        inp.has_goal = true;
        inp.package_flag_ef = true;
        inp.goal_distance = 100.0;
        inp.package_radius = 120.0;
        inp.field90 = 5.0;
        let log = run(&inp, &mut st);
        assert!(log.iter().any(|(_, a)| a.first() == Some(&23)));
    }

    #[test]
    fn field90_negation() {
        let (mut inp, mut st) = base();
        inp.actor_unk_d6 = true;
        inp.field90 = 2.5;
        let log = run(&inp, &mut st);
        let call = log.iter().find(|(c, _)| *c == 0x00898250).expect("timer call");
        assert_eq!(call.1[0], (-2.5f32).to_bits() as i64);
    }

    #[test]
    fn mover_128_boundary() {
        let (mut inp, _) = base();
        inp.actor_mover_flag = true;
        inp.mover_far = 128.0;
        inp.mover_near = 100.0;
        assert!(!mover_gate(&inp));
        inp.mover_far = 129.0;
        assert!(mover_gate(&inp));
    }

    #[test]
    fn timer_zero_follow_branch_sets_retry() {
        let (mut inp, mut st) = base();
        inp.has_cell = true;
        inp.package_follow_flag = true;
        inp.field90 = 0.0;
        st.value88 = 0.0;
        run(&inp, &mut st);
        assert_eq!(st.value88, 20.0);
    }
}
