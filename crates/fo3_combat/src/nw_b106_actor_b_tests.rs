
    use super::*;

    #[test]
    fn effect_msg_fields() {
        let mut ops = vec![];
        let msg = build_effect_msg(0, 3, Some((55, 0x3f)), Some(7), false, 100, &mut ops);
        assert_eq!(msg.scale, 0.5);
        assert_eq!(msg.form, 55);
        assert_eq!(msg.kind, 0x1f);
        assert_eq!(msg.msg_type, 0x20);
        assert_eq!(msg.range, 100.0);
        assert_eq!(msg.key, 155);
        assert_eq!(ops, vec!["notify_self", "post_msg"]);
        let mut ops2 = vec![];
        let _ = build_effect_msg(9, 6, None, None, true, 0, &mut ops2);
        assert_eq!(ops2, vec!["notify_actor"]);
    }

    #[test]
    fn tick_delta_rules() {
        assert_eq!(tick_delta(true, true, 1.0, false, 0, false, 2.0, 3.0), None);
        assert_eq!(tick_delta(false, false, 1.0, false, 0, false, 2.0, 3.0), None);
        assert_eq!(tick_delta(false, true, 0.5, false, 0, false, 2.0, 3.0), Some(0.5));
        assert_eq!(tick_delta(false, true, 0.0, false, 4, true, 2.0, 3.0), Some(6.0));
        assert_eq!(tick_delta(false, true, 0.0, false, 4, false, 2.0, 3.0), Some(2.0));
        assert_eq!(tick_delta(false, true, 0.0, true, 4, true, 2.0, 3.0), Some(0.0));
    }

    #[test]
    fn visibility_early_rules() {
        assert_eq!(visibility_early(false, false, false, false, 100.0), Some(false));
        assert_eq!(visibility_early(true, true, false, false, 100.0), Some(false));
        assert_eq!(visibility_early(true, true, false, true, 100.0), None);
        assert_eq!(visibility_early(true, false, false, false, 2.0), Some(true));
        assert_eq!(visibility_early(true, false, false, false, 2.5), None);
    }

    #[test]
    fn fall_damage_formula() {
        // 超過分 2.0 の 2 乗 * 3 = 12。
        assert_eq!(fall_damage(12.0, 10.0, 2.0, 3.0), 12.0);
        assert_eq!(fall_damage(9.0, 10.0, 2.0, 3.0), 0.0);
    }

    #[test]
    fn locomotion_path_build() {
        let p = build_locomotion_path("actors\\char\\anim", false, false).unwrap();
        assert_eq!(p, "actors\\char\\Locomotion\\IdleAnims");
        let p2 = build_locomotion_path("a\\b", true, false).unwrap();
        assert_eq!(p2, "a\\Locomotion\\Hurt\\IdleAnims");
        let p3 = build_locomotion_path("a\\b", false, true).unwrap();
        assert_eq!(p3, "a\\Locomotion\\Toddler\\IdleAnims");
        assert_eq!(build_locomotion_path("noslash", false, false), None);
    }

    #[test]
    fn transfer_loop_counts() {
        let mut calls = 0;
        let mut entry_iter = [true, true, false].into_iter();
        let r = transfer_loop(5, true, &mut || entry_iter.next().unwrap_or(false), &mut |_| calls += 1);
        assert!(!r);
        assert_eq!(calls, 2);
        // 件数 0 は 1 として扱う。
        let mut calls2 = 0;
        let r2 = transfer_loop(0, true, &mut || true, &mut |_| calls2 += 1);
        assert!(!r2);
        assert_eq!(calls2, 1);
    }

    #[test]
    fn action_eligible_kinds() {
        assert_eq!(action_eligible(true, 1, false, -1, false, false, 0), Some(true));
        assert_eq!(action_eligible(false, 0, true, 4, true, true, 5), Some(false));
        assert_eq!(action_eligible(false, 0, true, 4, true, false, 2), Some(false));
        assert_eq!(action_eligible(false, 0, true, 4, true, false, 5), Some(true));
        assert_eq!(action_eligible(true, 2, true, 0, false, false, 0), None);
    }

    #[test]
    fn detection_early_rules() {
        assert_eq!(detection_early(false, 0.0, 0.0), Some(0));
        assert_eq!(detection_early(true, 8192.0, 0.0), Some(-100));
        assert_eq!(detection_early(true, 0.0, 9000.0), Some(-100));
        assert_eq!(detection_early(true, 100.0, 100.0), None);
    }
