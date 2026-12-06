    use super::*;
    use crate::b121::prelude::*;

    #[test]
    fn set_state_row219() {
        let mut log = CallLog::new();
        let (mut st, mut fl) = (4, 0);
        va007d3910_set_state(&mut st, 0, true, true, &mut fl, &mut log);
        assert_eq!(st, 4); // 早期帰還で状態は変わらない
        va007d3910_set_state(&mut st, 0, false, false, &mut fl, &mut log);
        assert_eq!(st, 0);
        assert_eq!(fl, 1);
    }

    #[test]
    fn choose_row224() {
        let (mut sw, mut dp) = (true, false);
        assert_eq!(va007d4220_choose(false, true, false, 0, true, 0x1a, false, 0, false, 0x5c, &mut sw, &mut dp), 0xff);
        assert!(!sw);
        let (mut sw, mut dp) = (false, false);
        assert_eq!(va007d4220_choose(true, false, false, 0, true, 0xff, false, 'l' as u32, false, 0xff, &mut sw, &mut dp), 0x1a);
        let (mut sw, mut dp) = (false, false);
        assert_eq!(va007d4220_choose(true, false, false, 0, true, 0xff, true, 0x33, true, 0xff, &mut sw, &mut dp), 0x26);
        assert!(sw);
    }

    #[test]
    fn fov_row247() {
        let mut log = CallLog::new();
        assert!(!va007d6710_fov(true, 30.0, 0.0, &mut log));
        assert!(va007d6710_fov(false, 30.0, 0.0, &mut log));
        assert!(log.0[0].contains("0.5235987"));
    }

    #[test]
    fn get_row245() {
        let mut out = Vec3::ZERO;
        assert!(va007d6670_get(3, Vec3::new(1.0, 0.0, 0.0), Vec3::ZERO, &mut out));
        assert_eq!(out.x, 1.0);
        assert!(!va007d6670_get(9, Vec3::ZERO, Vec3::ZERO, &mut out));
    }

    #[test]
    fn load_ops_row249() {
        assert_eq!(va007d6820_load_ops(9).len(), 7);
        assert_eq!(va007d6820_load_ops(10).len(), 8);
    }
