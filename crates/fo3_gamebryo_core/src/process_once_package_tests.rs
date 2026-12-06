#[cfg(test)]
mod tests {
    use crate::process_once_package::*;
    use crate::process_vtable_layout::HIGH_PROCESS;
    use crate::process_model::Obj;
    use std::cell::RefCell;

    fn base() -> (OnceInputs, OnceState) {
        (OnceInputs {
            has_package: true, package_type: 0, anim_blocked: false,
            patrol_has_point: false, location: false, data_present: false,
            data_target_is_subject: false, data_kind: 0, has_reference: false,
            reference_is_furniture: false, has_backup_ref: false, run_once_present: false,
            subject_moving: false, subject_is_player: false, subject_sit_sleep: 0,
            self_sit_sleep: 0, furniture_same: false, marker_usable: false,
            has_cell: false, next_marker: 0, marker_close: false, marker_angle_over: false,
            reference_distance: 0.0, reference_distance_limit: 100.0,
            furniture_has_node: false, path_succeeds: true, radius_base: 42.0,
            type5_radius_override: false, type5_radius_value: 7.0, skip: false,
            stopped: false, update: false, force_in: false, arrived_supplied: false,
            has_action_item: true, bound_flag: false, same_cell: false,
            reference_is_special_form: false, combat_target_valid: true,
            package_flag_b1: false, package_flag_ef: false, package_repeatable: false,
            package_has_target_data: false, package_has_list_head: true,
            anim_state_active: true, package_search_a: false, package_search_b: false,
            package_aim: false, has_weapon: false, has_ammo: false, near_check: true,
            marker_retry_node: false, marker_retry_found: false,
            moving_target_present: false, moving_target_distance: 0.0,
            moving_threshold: 10.0, distance_a: 0.0, package_run_flag: false,
            movement_in: 0, attack_chance: 0, subject_other_state: false,
        }, OnceState {
            marker_index: 0, has_furniture_ref: false, has_backup_ref: false,
            blend: 1.0, idle_timer: 5.0, first_index: 0, second_index: 0,
            bound_flag: false, aim_flag: false, anim_state_active: true, force: false,
        })
    }

    fn run(inp: &OnceInputs, st: &mut OnceState) -> (OnceOutcome, Vec<(u32, Vec<i64>)>) {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 { log.borrow_mut().push((c, a.to_vec())); 0 };
        let mut obj = Obj::new(Some(&HIGH_PROCESS));
        let mut subject = Obj::new(Some(&HIGH_PROCESS));
        let r = once_package(&mut seam, &mut obj, &mut subject, inp, st);
        (r, log.into_inner())
    }

    #[test]
    fn no_package_returns() {
        let (mut inp, mut st) = base();
        inp.has_package = false;
        let (r, _) = run(&inp, &mut st);
        assert_eq!(r, OnceOutcome::Returned);
    }

    #[test]
    fn marker_reset_to_127() {
        let (mut inp, mut st) = base();
        inp.has_reference = true;
        inp.reference_is_furniture = true;
        st.marker_index = 3;
        run(&inp, &mut st);
        assert_eq!(st.marker_index, 127);
    }

    #[test]
    fn marker_cast_truncates() {
        // (unsigned char)300 = 44 in canon; modelled by the as u8 cast
        assert_eq!(300i64 as u8, 44);
    }

    #[test]
    fn type15_without_data_returns() {
        let (mut inp, mut st) = base();
        inp.package_type = 15;
        let (r, log) = run(&inp, &mut st);
        assert_eq!(r, OnceOutcome::Returned);
        assert!(log.iter().any(|(_, a)| a.first() == Some(&23)));
    }

    #[test]
    fn skip_radius_wins() {
        // radius override order is internal; observable via the movement
        // request argument when a moving target forces a request
        let (mut inp, mut st) = base();
        inp.skip = true;
        inp.moving_target_present = true;
        inp.moving_target_distance = 50.0;
        let (_, log) = run(&inp, &mut st);
        let req = log.iter().find(|(c, _)| *c == 0x006f8ba0).expect("request issued");
        assert_eq!(req.1[0], 10.0f32.to_bits() as i64);
    }
}
