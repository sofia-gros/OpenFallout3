use crate::b112_seams::Events;
    use super::*;

    #[test]
    fn row67_packing() {
        let (v, p) = row67_pack_globals(7, 0x1, 0x2, 0x3, &mut |_| {});
        assert_eq!(v, 7);
        assert_eq!(p, (((0x1 << 4) | 0x2) << 9) | 0x3);
    }

    #[test]
    fn row194_same_object_early_return() {
        let mut ev = Events::new();
        let mut h = Holder194 { object_1c0: Some(5), state_1c4: [9; 8] };
        row194_replace_object(&mut h, Some(5), &mut ev);
        assert_eq!(h.state_1c4, [9; 8]);
        assert!(ev.0.is_empty());
        row194_replace_object(&mut h, Some(6), &mut ev);
        assert_eq!(h.state_1c4, [0; 8]);
        assert_eq!(h.object_1c0, Some(6));
    }

    #[test]
    fn row42_flag220_only_when_false() {
        let mut ev = Events::new();
        row42_task_apply(Some(1), true, &mut ev);
        assert!(!ev.0.iter().any(|s| s.contains("SetFlag220")));
        let mut ev2 = Events::new();
        row42_task_apply(Some(1), false, &mut ev2);
        assert!(ev2.0.iter().any(|s| s.contains("SetFlag220(true)")));
    }

    #[test]
    fn row110_threshold() {
        let mut ev = Events::new();
        row110_time_delta_dispatch(10.0, 10.05, &mut ev);
        assert_eq!(ev.0, vec!["param.Notify".to_string()]);
        let mut ev2 = Events::new();
        row110_time_delta_dispatch(10.0, 10.2, &mut ev2);
        assert!(ev2.0.iter().any(|s| s.contains("0xa1")));
    }

    #[test]
    fn row88_hour_gate() {
        let mut ev = Events::new();
        row88_apply_after_hour(Some(1), Some(2), 3600.0, &mut ev);
        assert!(ev.0.is_empty());
        row88_apply_after_hour(Some(1), Some(2), 3600.5, &mut ev);
        assert_eq!(ev.0.len(), 2);
        let mut ev2 = Events::new();
        row88_apply_after_hour(None, None, 9999.0, &mut ev2);
        assert!(ev2.0.is_empty());
    }
