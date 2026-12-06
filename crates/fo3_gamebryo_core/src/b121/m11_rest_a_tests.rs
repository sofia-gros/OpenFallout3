    use super::*;
    use crate::b121::prelude::*;

    #[test]
    fn core_row29() {
        let (v, x) = va007c2990_core(150.0, 50.0, 10.0, 0.0, 7.0);
        assert_eq!(v, 0.5);
        assert_eq!(x, 7.0);
        let (_v2, x2) = va007c2990_core(10.0, 500.0, 10.0, 1.0, 7.0);
        assert_eq!(x2, 0.0);
    }

    #[test]
    fn roll_row30() {
        let mut log = CallLog::new();
        let mut unk14 = 0.0f64;
        let c = va007c2d10_roll(false, false, true, 95.0, 10.0, true, 5.0, 2.0, None, 5, 3.0, &mut unk14, &mut log);
        assert_eq!(c, 30.0);
        assert_eq!(unk14, 3.0);
        assert_eq!(va007c2d10_roll(true, false, false, 0.0, 42.0, false, 0.0, 1.0, None, 0, 0.0, &mut unk14, &mut log), 42.0);
    }

    #[test]
    fn advance_row161() {
        let mut log = CallLog::new();
        let (mut c58, mut h18) = (0, 0);
        assert!(va007cf4a0_advance(&[(5, 0), (7, 0)], 5, &mut c58, &mut h18, &mut log));
        assert_eq!((c58, h18), (7, 7));
        assert!(!va007cf4a0_advance(&[(5, 0)], 9, &mut c58, &mut h18, &mut log));
    }

    #[test]
    fn cam_row165() {
        let out = va007cf9b0_cam(Vec3::ZERO, true, Vec3::new(10.0, 0.0, 0.0), 1.0);
        assert!((out.x - 1.0).abs() < 0.001);
    }
