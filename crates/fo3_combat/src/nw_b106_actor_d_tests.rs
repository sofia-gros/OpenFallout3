
    use super::*;

    #[test]
    fn gates_basic() {
        assert!(!push_gate(false, false, false));
        assert!(!push_gate(true, true, false));
        assert!(push_gate(true, true, true));
        assert!(push_gate(true, false, false));
        assert_eq!(resolve_target_path(false, false), "vtable116");
        assert_eq!(resolve_target_path(true, true), "tls248");
        assert_eq!(resolve_target_path(true, false), "member5c");
        assert!(!guard_gate(true, true, false));
        assert!(!guard_gate(false, false, false));
        assert!(!guard_gate(false, true, true));
        assert!(guard_gate(false, true, false));
    }

    #[test]
    fn update_delta_rules() {
        assert_eq!(update_delta(1.5, false, 0, false, 2.0, 3.0), 1.5);
        assert_eq!(update_delta(0.0, false, 4, true, 2.0, 3.0), 6.0);
        assert_eq!(update_delta(0.0, false, 4, false, 2.0, 3.0), 2.0);
        assert_eq!(update_delta(0.0, true, 4, true, 2.0, 3.0), 0.0);
    }

    #[test]
    fn place_skip_rules() {
        assert!(place_skip(true, false, false, false, false, true));
        assert!(place_skip(false, false, false, false, false, false));
        assert!(!place_skip(false, false, false, false, false, true));
    }

    #[test]
    fn big_update_routes() {
        assert_eq!(big_update_gate(false, true, true, 0.0, 1.0), "return");
        assert_eq!(big_update_gate(true, true, true, 2.0, 1.0), "skip");
        assert_eq!(big_update_gate(true, true, true, 0.5, 1.0), "run");
        assert_eq!(hit_apply_route(false, true, false), "return");
        assert_eq!(hit_apply_route(true, true, true), "queue");
        assert_eq!(hit_apply_route(true, true, false), "apply");
        assert_eq!(anim_update_gate(true, false, false, false), "return");
        assert_eq!(anim_update_gate(false, false, true, false), "warn");
        assert_eq!(anim_update_gate(false, false, true, true), "run");
    }

    #[test]
    fn bone_apply_orders() {
        assert_eq!(bone_apply_order(true, 0), &["apply", "set_flag"]);
        assert_eq!(bone_apply_order(true, 1), &["apply"]);
        assert_eq!(bone_apply_order(false, 0), &["snapshot", "apply", "restore_notify"]);
    }

    #[test]
    fn misc_gates() {
        assert_eq!(process_state_early(Some(3), 3), Some(true));
        assert_eq!(process_state_early(Some(0), 3), None);
        assert_eq!(cleanup_early(Some(1)), Some(true));
        assert_eq!(cleanup_early(Some(0)), None);
        assert_eq!(drop_route(0x29), "ammo");
        assert_eq!(drop_route(0x28), "weapon");
        assert!(!drop_gate(true, 0, true));
        assert!(drop_gate(true, -1, true));
        assert!(drop_gate(false, 0, true));
        assert!(!limb_eval_gate(false, true, true, 5, 5));
        assert!(limb_eval_gate(false, true, true, 4, 5));
        assert!(blood_gate(true, 0.5));
        assert!(!blood_gate(true, 0.0));
        assert!(equipment_gate(true, true, true, true));
        assert!(!equipment_gate(true, false, true, true));
    }

    