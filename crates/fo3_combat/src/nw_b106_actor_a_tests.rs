
    use super::*;

    #[test]
    fn busy_modes() {
        let base = BusyInput { has_context: true, flags: 0x400, mode: 2, effects: vec![], controller_state: None };
        assert!(is_busy_actor(&base));
        let m4 = BusyInput { mode: 4, effects: vec![Some(40), Some(20)], ..BusyInput { has_context: true, flags: 0x400, mode: 4, effects: vec![], controller_state: None } };
        assert!(is_busy_actor(&m4));
        let m4b = BusyInput { effects: vec![Some(40)], ..m4 };
        assert!(!is_busy_actor(&BusyInput { effects: vec![Some(40)], ..BusyInput { has_context: true, flags: 0x400, mode: 4, effects: vec![], controller_state: None } }));
        let _ = m4b;
        assert!(!is_busy_actor(&BusyInput { has_context: false, flags: 0x400, mode: 2, effects: vec![], controller_state: Some(1) }));
        assert!(is_busy_actor(&BusyInput { has_context: true, flags: 0, mode: 0, effects: vec![], controller_state: Some(5) }));
        assert!(!is_busy_actor(&BusyInput { has_context: true, flags: 0, mode: 0, effects: vec![], controller_state: Some(7) }));
    }

    #[test]
    fn apply_dispatch_player() {
        let mut log = vec![];
        apply_value_dispatch(true, [true, false], None, &mut |w, _| log.push(w), 5);
        assert_eq!(log, vec!["first"]);
        let mut log2 = vec![];
        apply_value_dispatch(false, [true, true], Some(true), &mut |w, _| log2.push(w), 5);
        assert_eq!(log2, vec!["controller"]);
        let mut log3 = vec![];
        apply_value_dispatch(false, [true, true], Some(false), &mut |w, _| log3.push(w), 5);
        assert!(log3.is_empty());
    }

    #[test]
    fn anim_assign_single() {
        // 特殊でなければ count=1。group_of(nid)==g なら play。
        let s = AnimAssignSeams {
            special: false, iron_sights: false,
            resolve_special: &|g, _| g,
            group_of: &|n| n,
            is_normal_group: &|_| false,
            select: &|g| g,
            anim_get: &|id| id,
            is_player_anim: false,
        };
        let mut played = vec![];
        let mut cleared = vec![];
        assign_anim_groups(10, &s, &mut |i, n| played.push((i, n)), &mut |i| cleared.push(i), &mut |_, _| {});
        assert_eq!(played, vec![(0, Some(10))]);
        assert!(cleared.is_empty());
    }

    #[test]
    fn anim_assign_mismatch_clears() {
        let s = AnimAssignSeams {
            special: false, iron_sights: false,
            resolve_special: &|g, _| g,
            group_of: &|n| n + 1,
            is_normal_group: &|_| false,
            select: &|g| g,
            anim_get: &|id| id,
            is_player_anim: true,
        };
        let mut cleared = vec![];
        assign_anim_groups(10, &s, &mut |_, _| panic!(), &mut |i| cleared.push(i), &mut |_, _| panic!());
        assert_eq!(cleared, vec![0]);
    }

    #[test]
    fn clear_target_paths() {
        let mut ops = vec![];
        clear_target(&ClearTargetInput { has_process: false, keep: false, target_is_player_target: false, item: None, target: None, flag_f8: false, can_ready: false }, &mut ops);
        assert!(ops.is_empty());
        let mut ops2 = vec![];
        clear_target(&ClearTargetInput {
            has_process: true, keep: true, target_is_player_target: false,
            item: Some((0x1c, false)), target: None, flag_f8: false, can_ready: false,
        }, &mut ops2);
        // keep かつ種別 0x1c のアイテムはクリアしない。
        assert!(ops2.is_empty());
        let mut ops3 = vec![];
        clear_target(&ClearTargetInput {
            has_process: true, keep: false, target_is_player_target: false,
            item: Some((0x10, false)),
            target: Some(TargetState { has_target_fn: true, form_type: 0x17, count: 3 }),
            flag_f8: true, can_ready: true,
        }, &mut ops3);
        assert_eq!(ops3, vec!["v288", "clear210", "dec_target_count", "fun_6f6a80", "v04c0", "clear230", "set708", "maybe_set24", "set290"]);
    }

    
    
    