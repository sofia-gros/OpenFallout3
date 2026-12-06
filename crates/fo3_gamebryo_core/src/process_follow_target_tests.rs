#[cfg(test)]
mod tests {
    use crate::process_follow_target::*;
    use crate::process_vtable_layout::HIGH_PROCESS;
    use crate::process_model::Obj;
    use std::cell::RefCell;

    fn base() -> (FollowTargetInputs, FollowTargetState) {
        (FollowTargetInputs {
            has_package: true, package_flag_byte1e: false, player_pred: false,
            actor_state: 0, has_context_target: false, has_actor_package: false,
            has_target_stored: true, target_disabled: false, target_deleted: false,
            target_extras_ok: false, target_v22c_1: false, package_has_data_pred: false,
            package_data_kind: 0, target_is_actor: false, target_water: false,
            actor_can_swim_a: true, actor_can_swim_b: true, actor_water_pred: false,
            target_mode3: 0, target_v22c_0: false, target_v1d0: false,
            target_faction_pred: false, actor_v1d0: false, actor_faction_pred: false,
            current_pkg_flags_ok: false, actor_cell_present: false,
            actor_cell_contains: false, check_pair: false, follow_pred: true,
            actor_flags_low: 0, actor_blocked: false, distance: 10.0,
            controller_present: false, controller_distance: 0.0,
            controller_distance_finite: false, target_is_player: false,
            package_has_data: false, radius_from_package: 0.0, radius_limit: 70.0,
            radius_extra: 0.0, near_distance: 30.0, far_distance: 80.0,
            stop_distance_extra: 90.0, min_move_floor: 1000.0, package_mode: 0,
            current_pkg_kind: -1, current_pkg_present: false,
            package_close_check: false, target_movement: 0.0, prediction_time: 0.0,
            predicted_target_pos_z: 0.0, has_queue: false, queue_valid_a: false,
            queue_valid_b: false, queue_path_mode_physics: false, queue_added: false,
            queue_actor_mesh_equal: false, queue_has_node: false,
            queue_node_near: false, queue_node_mode: false, queue_next_has_node: false,
            actor_moving: true, move_succeeds: true, retry_threshold: 500.0,
            direction_computed: 0x101, movement_flags_in: 0, movement_flags_out: 0,
            actor_has_movement: true, has_item: false, item_blocked: false,
            has_topic_form: false, topic_alt: false, actor_topic_pred: false,
            actor_other_blocked: false,
        }, FollowTargetState { accumulator: 0.0, desired_z: 0.0 })
    }

    fn run(inp: &FollowTargetInputs, st: &mut FollowTargetState) -> (FollowOutcome, Vec<(u32, Vec<i64>)>) {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 { log.borrow_mut().push((c, a.to_vec())); 1 };
        let mut obj = Obj::new(Some(&HIGH_PROCESS));
        let mut actor = Obj::new(Some(&HIGH_PROCESS));
        let mut target = Obj::new(Some(&HIGH_PROCESS));
        let r = follow_target(&mut seam, &mut obj, &mut actor, &mut target, false, 0, false, inp, st);
        (r, log.into_inner())
    }

    #[test]
    fn state_4_returns() {
        let (mut inp, mut st) = base();
        inp.actor_state = 4;
        let (r, _) = run(&inp, &mut st);
        assert_eq!(r, FollowOutcome::Returned);
    }

    #[test]
    fn accumulator_fires_at_30() {
        let (mut inp, mut st) = base();
        inp.distance = 600.0;
        inp.target_movement = 100.0;
        inp.actor_flags_low = 1;
        st.accumulator = 29.0;
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 { log.borrow_mut().push((c, a.to_vec())); 1 };
        let mut obj = Obj::new(Some(&HIGH_PROCESS));
        let mut actor = Obj::new(Some(&HIGH_PROCESS));
        let mut target = Obj::new(Some(&HIGH_PROCESS));
        let r = follow_target(&mut seam, &mut obj, &mut actor, &mut target, false, 0, true, &inp, &mut st);
        assert_eq!(r, FollowOutcome::Returned);
        assert_eq!(st.accumulator, 0.0);
    }

    #[test]
    fn stop_equal_does_not_move() {
        // distance == stop distance: the move gate stays closed, so the
        // path seam is never called
        let (mut inp, mut st) = base();
        inp.distance = 90.0;
        inp.stop_distance_extra = 90.0;
        inp.target_movement = 100.0;
        let (_, log) = run(&inp, &mut st);
        assert!(!log.iter().any(|(c, _)| *c == 0x006f8a70));
    }

    #[test]
    fn radius_below_one_replaced() {
        // radius 0.5 from package is replaced by the limit; observable only
        // through the angle-adjust calls carrying the radius bits
        let (mut inp, mut st) = base();
        inp.target_is_player = true;
        inp.radius_from_package = 0.5;
        inp.radius_limit = 70.0;
        let (_, log) = run(&inp, &mut st);
        let adj = log.iter().find(|(c, _)| *c == 0x00704d80).expect("adjust call");
        assert_eq!(adj.1[0], 70.0f32.to_bits() as i64);
    }
}
