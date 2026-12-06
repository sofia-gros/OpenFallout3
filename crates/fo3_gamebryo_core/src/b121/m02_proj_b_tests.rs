    use super::*;
    use crate::b121::prelude::*;

    #[test]
    fn pick_weights() {
        // remaining=5, weights 3,4: 5>=3 で残量2、2<4 で2番目を選ぶ
        assert_eq!(va007c3540_pick(&[3, 4], &[10, 20], 5), 20);
        assert_eq!(va007c3540_pick(&[3, 4], &[10, 20], 2), 10);
        assert_eq!(va007c3540_pick(&[3, 4], &[10, 20], 100), 0);
    }

    #[test]
    fn state_row59() {
        let mut s = 3;
        va007c4a10_state(&mut s, false, false, false, false, false, false, false);
        assert_eq!(s, 4);
        let mut s = 9;
        va007c4a10_state(&mut s, false, false, false, false, false, false, false);
        assert_eq!(s, 9);
        let mut s = 9;
        va007c4a10_state(&mut s, true, false, false, true, false, false, false);
        assert_eq!(s, 0);
        let mut s = 9;
        va007c4a10_state(&mut s, true, false, true, false, false, false, false);
        assert_eq!(s, 3);
        let mut s = 9;
        va007c4a10_state(&mut s, true, false, false, false, false, true, false);
        assert_eq!(s, 2);
    }

    #[test]
    fn respond_row61() {
        let mut log = CallLog::new();
        assert!(!va007c4ea0_respond(false, false, 0, true, 0, true, &mut log));
        assert!(!va007c4ea0_respond(true, false, 5, true, 3, true, &mut log));
        assert!(va007c4ea0_respond(true, false, 1, true, 3, true, &mut log));
        assert!(va007c4ea0_respond(true, false, 5, true, 1, true, &mut log));
    }

    #[test]
    fn dispatch_rows() {
        let mut log = CallLog::new();
        va007c4300_dispatch(true, &mut log);
        va007c4300_dispatch(false, &mut log);
        assert_eq!(log.0, vec!["dispatch_with_proj", "dispatch_without_proj"]);
        let mut log = CallLog::new();
        va007c63d0_dispatch(4, false, true, &mut log);
        assert_eq!(log.0, vec!["process_impacts", "collide"]);
        let mut log = CallLog::new();
        va007c63d0_dispatch(3, false, true, &mut log);
        assert!(log.0.is_empty());
    }

    #[test]
    fn copy_row55() {
        assert_eq!(va007c45e0_copy(Some(8), None), (8, 0));
        assert_eq!(va007c45e0_copy(None, Some(3)), (0, 3));
    }

    #[test]
    fn reflect_math() {
        let v = reflect(Vec3::new(1.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        assert_eq!(v, Vec3::new(-1.0, -1.0, 0.0));
    }
