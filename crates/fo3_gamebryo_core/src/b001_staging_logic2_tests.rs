use super::*;

    #[test]
    fn codex_selection() {
        assert_eq!(codex_resolve_selection(12, 5, None), Some(5));
        assert_eq!(codex_resolve_selection(2, 5, Some((9, 7))), Some(5));
        assert_eq!(codex_resolve_selection(2, 5, Some((9, 3))), Some(9));
        assert_eq!(codex_resolve_selection(2, 5, None), None);
        assert_eq!(codex_resolve_selection(99, 5, None), None);
    }

    #[test]
    fn package_copy() {
        let mut e = Vec::new();
        copy_package_location(Some(-1), false, &mut e);
        assert!(e.is_empty());
        copy_package_location(Some(0), false, &mut e);
        assert_eq!(e, vec![PackageCopyEvent::SetType(0), PackageCopyEvent::SetValue, PackageCopyEvent::SetRef(0)]);
        let mut e2 = Vec::new();
        copy_package_location(Some(1), false, &mut e2);
        assert_eq!(e2, vec![PackageCopyEvent::SetType(1), PackageCopyEvent::SetRef(1)]);
    }

    #[test]
    fn select_context_rules() {
        assert_eq!(select_context(2, None, Some(7), None, None), Some(7));
        assert_eq!(select_context(0, Some(3), None, None, None), Some(3));
        assert_eq!(select_context(4, None, Some(7), None, None), Some(7));
        assert_eq!(select_context(4, None, Some(7), None, Some(9)), Some(9));
        assert_eq!(select_context(8, None, Some(7), None, None), None);
    }

    #[test]
    fn factory_kinds() {
        assert_eq!(create_object_by_type(39), (CreatedObjectKind::None, None));
        assert_eq!(create_object_by_type(18), (CreatedObjectKind::KindB, Some(18)));
        assert_eq!(create_object_by_type(1234), (CreatedObjectKind::Default, Some(1234)));
    }

    #[test]
    fn group_dispatch_limits() {
        let mut e = Vec::new();
        dispatch_by_group(1, 14, 1, 2, 0.5, [true; 4], |_| true, &mut e);
        assert_eq!(e, vec![GroupDispatchEvent::CallEntry(1, 14, 1, 2, 0.5)]);
        dispatch_by_group(1, 15, 1, 2, 0.5, [true; 4], |_| true, &mut e);
        assert_eq!(e.len(), 1);
        dispatch_by_group(3, 1, 1, 2, 0.5, [true; 4], |_| true, &mut e);
        assert_eq!(e.len(), 1);
    }

    #[test]
    fn mood_flow() {
        let mut e = Vec::new();
        apply_mood(false, false, 3, false, &mut e);
        assert_eq!(
            e,
            vec![MoodEvent::CreateTarget, MoodEvent::InitCreated, MoodEvent::ApplyMood(8), MoodEvent::SwitchTarget]
        );
        let mut e2 = Vec::new();
        apply_mood(false, true, 3, false, &mut e2);
        assert_eq!(e2, vec![MoodEvent::CreateTarget, MoodEvent::InitCreated]);
        let mut e3 = Vec::new();
        apply_mood(true, false, 3, false, &mut e3);
        assert_eq!(e3, vec![MoodEvent::ActivateExisting]);
    }

    #[test]
    fn menu_transition_modes() {
        let mut e = Vec::new();
        menu_transition(true, 0, &mut e);
        assert_eq!(e, vec![MenuTransitionEvent::QueryMode, MenuTransitionEvent::DefaultTransition, MenuTransitionEvent::TransitionC]);
        let mut e2 = Vec::new();
        menu_transition(false, 1023, &mut e2);
        assert!(e2.is_empty());
    }

    #[test]
    fn owner_check_branch_structure() {
        // 一致 + 0x42: 自身の述語そのもの
        assert!(owner_check(0x42, 7, Some(7), false, true, true, false, false));
        assert!(!owner_check(0x42, 7, Some(7), true, false, false, true, true));
        // 一致 + 0x3a..0x40: 述語 && 参照あり && 参照述語でない場合のみ true
        assert!(owner_check(0x3a, 7, Some(7), true, true, false, false, false));
        assert!(!owner_check(0x3d, 7, Some(7), true, true, true, false, false));
        assert!(!owner_check(0x40, 7, Some(7), false, true, false, false, false));
        assert!(!owner_check(0x3f, 7, Some(7), true, false, false, false, false));
        // 不一致: Matches(helperValue) へ (述語の組合せではない)
        assert!(owner_check(0x42, 7, Some(9), true, true, false, true, false));
        assert!(!owner_check(0x3a, 7, Some(9), true, true, false, false, true));
        // 集合外: Matches(tag)
        assert!(owner_check(0x10, 7, Some(7), true, true, false, false, true));
        assert!(!owner_check(0x10, 7, Some(7), true, true, false, true, false));
    }

    #[test]
    fn anim_weight_scan() {
        // トレースではディスパッチは IF(!loaded) ブロック内: 最初の該当重みだけが送られる
        let mut e = Vec::new();
        scan_animation_weights((0.5, 2.0), (0.0, 1.0), |i| if i == 3 { Some(0.25) } else { None }, &mut e);
        assert_eq!(e, vec![AnimWeightEvent::LoadContext, AnimWeightEvent::Dispatch(3, 0.25)]);
    }
