
    use super::*;

    #[test]
    fn attach_gate_rules() {
        assert!(!attach_gate(false, true, false, false, false, true, false));
        assert!(!attach_gate(true, false, false, false, false, true, false));
        assert!(!attach_gate(true, true, true, true, false, true, false));
        assert!(attach_gate(true, true, true, false, false, true, false));
        assert!(!attach_gate(true, true, false, false, false, false, false));
        assert!(attach_gate(true, true, false, false, false, false, true));
    }

    #[test]
    fn weapon_out_gate_rules() {
        assert!(!weapon_out_gate(false, false, true, false, true, false, 10));
        assert!(!weapon_out_gate(true, false, false, true, true, false, 10));
        assert!(weapon_out_gate(true, false, true, true, true, false, 10));
        assert!(!weapon_out_gate(true, false, true, false, true, true, 1));
        assert!(weapon_out_gate(true, false, true, false, true, true, 2));
    }

    #[test]
    fn item_damage_amounts() {
        assert_eq!(item_damage_amount(10.0, 3.0, false), (3.0, 7.0));
        assert_eq!(item_damage_amount(10.0, 3.0, true), (10.0, 0.0));
        assert_eq!(item_damage_amount(2.0, 5.0, false), (5.0, 0.0));
    }

    #[test]
    fn speech_flags_and_delay() {
        assert_eq!(speech_flags(true, true, false), 0x105);
        assert_eq!(speech_flags(true, false, false), 0x106);
        assert_eq!(speech_flags(false, true, true), 0x80105);
        assert_eq!(speech_delay(Some((2.0, 0.5)), None, 10, 0.1), 2.5);
        assert_eq!(speech_delay(Some((0.0, 0.5)), Some(3000.0), 10, 0.1), 3.5);
        assert_eq!(speech_delay(Some((0.0, 0.5)), None, 10, 0.1), 1.5);
        assert_eq!(speech_delay(None, None, 10, 0.1), 1.0);
    }

    #[test]
    fn av_change_routes() {
        let mut ops = vec![];
        av_change_route(false, 31, -1.0, 1.0, 1.0, &mut ops);
        assert!(ops.is_empty());
        av_change_route(false, 31, -1.0, 0.0, 1.0, &mut ops);
        assert_eq!(ops, vec!["change_100", "tail"]);
        let mut ops2 = vec![];
        av_change_route(false, 10, -1.0, 0.0, 1.0, &mut ops2);
        assert_eq!(ops2, vec!["tail"]);
        let mut ops3 = vec![];
        av_change_route(true, 50, -1.0, 0.0, 1.0, &mut ops3);
        assert_eq!(ops3, vec!["on_depleted"]);
        let mut ops4 = vec![];
        av_change_route(true, 72, -1.0, 0.0, 1.0, &mut ops4);
        assert!(ops4.is_empty());
    }

    #[test]
    fn sever_decisions() {
        assert_eq!(sever_decision(true, 100, false, false, (false, false)), (true, false, true));
        assert_eq!(sever_decision(false, 50, true, false, (false, false)), (false, false, true));
        assert_eq!(sever_decision(false, 50, false, true, (false, false)), (false, true, false));
        assert_eq!(sever_decision(false, 50, false, false, (true, false)), (false, true, false));
    }

    #[test]
    fn attack_gates() {
        assert!(!attack_gate(9, true, true, true, true));
        assert!(!attack_gate(0, false, true, true, true));
        assert!(!attack_gate(0, true, false, true, true));
        assert!(attack_gate(0, true, true, true, true));
        assert!(!attack_gate_b(false, true, false, true, 0, true, true, true));
        assert!(!attack_gate_b(true, true, true, false, 0, true, true, true));
        assert!(attack_gate_b(true, true, true, true, 0, true, true, true));
        assert!(!attack_gate_b(true, false, false, true, 9, true, true, true));
    }

    #[test]
    fn sync_values() {
        let mut st = SyncState::default();
        let mut ops = vec![];
        sync_process_values(true, Some((42, true, true)), &mut st, &mut ops);
        assert_eq!(st.i11c, 42);
        assert!(st.b11b);
        assert_eq!(ops, vec!["fill_first", "fill_second"]);
        let mut ops2 = vec![];
        sync_process_values(false, None, &mut st, &mut ops2);
        assert_eq!(st.i11c, 0);
        assert!(!st.b11b);
        assert_eq!(ops2, vec!["delete_first", "delete_second"]);
    }

    #[test]
    fn flag_order_len() {
        assert_eq!(process_flag_order().len(), 18);
        assert_eq!(process_flag_order()[0], 0x20);
        assert_eq!(process_flag_order()[17], 0x10000);
    }
