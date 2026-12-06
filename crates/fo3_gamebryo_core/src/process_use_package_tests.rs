#[cfg(test)]
mod tests {
    use crate::process_use_package::*;
    use crate::process_vtable_layout::HIGH_PROCESS;
    use crate::process_model::Obj;
    use std::cell::RefCell;

    fn base() -> (UseInputs, UseState) {
        (UseInputs {
            distance_to_player: 0.0, distance_threshold: 100.0, has_data: false,
            data_has_reference: false, data_kind: 0, has_target_flag: true,
            accepts: true, flag_e1: false, reference_is_special_form: false,
            reference_heading_z: 0.0, actor_heading: 0.0, angle_delta: 0.0,
            angle_abs: 0.0, threshold_int: 10, threshold_coeff: 0.01745329238474369,
            has_target_data: false, target_data_kind: 0, target_data_action: 0,
            target_data_form: 0, target_form: 0, action_from_form: 0,
            has_target: true, has_backup_target: false, can_use: true,
            package_wants_pending: false, actor_state: 0, has_pending: false,
            pending_form_add: false, pending_usable: false, pending_has_base: true,
            list_count: 0, list_head_usable_seq: true, random_roll: 0,
            stopped: false, activate_result: false, package_repeatable: false,
            package_has_list: false, anim_present: true, anim_ready: false,
            actor_check_neg1: 0, actor_moving: false, is_busy: false,
            use_form_kind_form: 0, parent_form: 0, use_form_type: 0,
            frame_delta: 0.5, timer_coeff_a: 0.001, timer_coeff_b: 1.0,
        }, UseState { count: 0, timer: 10.0, repetitions: 1, used_form: 0, action: 0, form: 0, has_pending: false })
    }

    fn run(inp: &UseInputs, st: &mut UseState) -> (bool, Vec<(u32, Vec<i64>)>) {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 { log.borrow_mut().push((c, a.to_vec())); 0 };
        let mut obj = Obj::new(Some(&HIGH_PROCESS));
        let mut actor = Obj::new(Some(&HIGH_PROCESS));
        let r = use_package(&mut seam, &mut obj, &mut actor, inp, st);
        (r, log.into_inner())
    }

    #[test]
    fn distance_equal_passes() {
        let (mut inp, mut st) = base();
        inp.distance_to_player = 100.0;
        inp.distance_threshold = 100.0;
        let (r, _) = run(&inp, &mut st);
        assert!(!r);
    }

    #[test]
    fn distance_over_returns_true() {
        let (mut inp, mut st) = base();
        inp.distance_to_player = 101.0;
        let (r, _) = run(&inp, &mut st);
        assert!(r);
    }

    #[test]
    fn message_actions_return_false() {
        let (mut inp, mut st) = base();
        inp.has_target_data = true;
        inp.target_data_kind = 2;
        inp.target_data_action = 12;
        inp.action_from_form = 12;
        let (r, log) = run(&inp, &mut st);
        assert!(!r);
        assert!(log.iter().any(|(c, _)| *c == 0x00887da0));
    }

    #[test]
    fn count_reaches_repetitions() {
        let (mut inp, mut st) = base();
        inp.has_target_data = true;
        inp.target_data_kind = 2;
        inp.target_data_action = 1;
        inp.action_from_form = 1;
        inp.anim_ready = true;
        inp.actor_check_neg1 = -1;
        st.count = 1;
        let (r, _) = run(&inp, &mut st);
        assert!(r);
    }

    #[test]
    fn random_mod_length() {
        // MAPPING: roll 7 % length 4 = 3 steps of the node-advance seam
        let (mut inp, mut st) = base();
        inp.package_wants_pending = true;
        inp.has_pending = true;
        inp.pending_has_base = false;
        inp.list_count = 4;
        inp.random_roll = 7;
        let (_, log) = run(&inp, &mut st);
        let steps = log.iter().filter(|(c, _)| *c == 0x00726070).count();
        assert_eq!(steps, 3);
    }
}
