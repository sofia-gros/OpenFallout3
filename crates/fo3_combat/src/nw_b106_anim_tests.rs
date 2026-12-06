
    use super::*;

    #[test]
    fn mode_switches() {
        let mut log = vec![];
        mode_switch_a(0, true, &mut |m| log.push(m));
        mode_switch_a(3, false, &mut |m| log.push(m));
        mode_switch_a(2, false, &mut |m| log.push(m));
        assert_eq!(log, vec![3, 0]);
        let log2 = std::cell::RefCell::new(vec![]);
        mode_switch_b(0, true, &mut |m| log2.borrow_mut().push(m), &mut || log2.borrow_mut().push(99));
        mode_switch_b(5, false, &mut |m| log2.borrow_mut().push(m), &mut || log2.borrow_mut().push(99));
        assert_eq!(*log2.borrow(), vec![5, 99, 0]);
    }

    #[test]
    fn set_active_paths() {
        let mut ops = vec![];
        assert!(!set_active(false, true, 7, true, false, &mut ops));
        assert_eq!(ops, vec!["notify_value_true"]);
        let mut ops2 = vec![];
        assert!(set_active(true, false, 0, true, true, &mut ops2));
        assert_eq!(ops2, vec!["call_707450"]);
        let mut ops3 = vec![];
        assert!(set_active(true, false, 0, true, false, &mut ops3));
        assert_eq!(ops3, vec!["notify_8000"]);
    }

    #[test]
    fn play_actions_gate() {
        let mut ops = vec![];
        play_action_708d(10, true, true, false, 1, &|_| 0x8c, &mut ops);
        assert!(ops.is_empty());
        play_action_708d(1, true, true, false, 1, &|_| 0x8c, &mut ops);
        assert_eq!(ops, vec!["play_group", "notify7", "set_animation"]);
        let mut ops2 = vec![];
        play_action_7af0(0, true, true, false, 1, &|_| 0x8e, true, &mut ops2);
        assert_eq!(ops2, vec!["stop_track4", "stop_track4_firstperson"]);
    }

    #[test]
    fn weapon_code_flag_priority() {
        // flags は 1,2,4,8 の順に優先される。
        let input = WeaponActionInput { has_m60: true, has_obj: true, flags: 0b1110, weapon: None, busy_or_moving: false, is_player_busy: false, lookup_code: 0xff };
        let mut played = vec![];
        let r = weapon_action_code(&input, &|_| 0, &mut |c| played.push(c));
        assert_eq!(r, 0xff);
        assert!(played.is_empty());
        let input2 = WeaponActionInput { weapon: Some(WeaponInfo { flags: 0, ammo_kind: None, flag: false }), lookup_code: 0xc, ..WeaponActionInput { has_m60: true, has_obj: true, flags: 2, weapon: None, busy_or_moving: false, is_player_busy: false, lookup_code: 0 } };
        let r2 = weapon_action_code(&input2, &|_| 0, &mut |c| played.push(c));
        assert_eq!(r2, 0xc);
        assert_eq!(played, vec![0xc]);
        let input3 = WeaponActionInput { has_m60: false, has_obj: true, flags: 1, weapon: None, busy_or_moving: false, is_player_busy: false, lookup_code: 0xb };
        assert_eq!(weapon_action_code(&input3, &|_| 0, &mut |_| {}), 0xff);
    }

    #[test]
    fn forward_checks() {
        assert!(forward_check_a(false, false, 1, false, false));
        assert!(forward_check_a(true, true, 0, true, false));
        assert!(!forward_check_a(true, true, 1, true, false));
        assert!(forward_check_b(false, false, false, false, false));
        assert!(forward_check_b(true, true, false, true, false));
        assert!(!forward_check_b(true, true, true, true, false));
    }

    #[test]
    fn ready_check_paths() {
        let mut ops = vec![];
        assert!(!ready_check(true, None, false, None, &mut ops));
        assert!(!ready_check(false, Some((3, false)), false, None, &mut ops));
        assert!(ready_check(false, Some((5, true)), false, Some(false), &mut ops));
        let mut ops2 = vec![];
        assert!(!ready_check(false, None, true, None, &mut ops2));
        assert_eq!(ops2, vec!["set_flag0"]);
    }

    #[test]
    fn model_update_compare() {
        // 全て同じなら更新なし。hurt が変われば更新あり。
        assert!(!model_update_needed((false, false, false, false), false, false, false, false));
        assert!(model_update_needed((false, false, false, false), true, false, false, false));
        // 比較は female と baseFemale の間で行われる (原典トレース):
        // child でなく female=旧値 true、base_female=false なら不一致で更新。
        assert!(model_update_needed((false, false, false, true), false, false, false, false));
        // child=true で old_child も true、female=base_female となり
        // 全て一致するので更新なし。
        assert!(!model_update_needed((false, false, true, false), false, false, true, true));
        // child の有無自体が変われば更新。
        assert!(model_update_needed((false, false, false, false), false, false, true, false));
    }

    #[test]
    fn limb_propagate_gates() {
        let mut ops = vec![];
        let mut notes = vec![];
        limb_value_propagate(true, 10, 1.0, false, 0.0, 0.0, &mut ops, &mut |a, b, c| notes.push((a, b, c)));
        assert_eq!(ops, vec!["propagate"]);
        assert!(notes.is_empty());
        limb_value_propagate(true, 29, -1.0, false, 4.0, 3.0, &mut ops, &mut |a, b, c| notes.push((a, b, c)));
        assert_eq!(notes, vec![(0.0, 3.0, 4.0)]);
        let mut ops2 = vec![];
        limb_value_propagate(true, 30, 1.0, true, 0.0, 0.0, &mut ops2, &mut |_, _, _| panic!());
        assert_eq!(ops2, vec!["propagate"]);
    }

    #[test]
    fn hostile_delegate() {
        assert!(hostile_check(true, false, false, &|| false));
        assert!(!hostile_check(true, false, true, &|| false));
        assert!(hostile_check(false, false, false, &|| true));
    }
