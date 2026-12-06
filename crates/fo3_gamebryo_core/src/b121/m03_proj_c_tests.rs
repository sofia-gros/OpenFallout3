    use super::*;
    use crate::b121::prelude::*;

    #[test]
    fn lerp_and_scale() {
        assert_eq!(va007c7960_lerp(10.0, 0.5, 2.0, 4.0), (0.5 * 4.0 + 10.0 * 0.5) * 2.0);
        let r = va007c8020_scale(Vec3::new(1.0, 0.0, -1.0));
        assert!((r.x - 6.99904).abs() < 0.001);
        assert_eq!(r.y, 0.0);
    }

    #[test]
    fn ring_points() {
        let mut out = [Vec3::ZERO; 4];
        va007c7990_ring(&mut out, Vec3::ZERO, 0.0, 0.0, 0.0, 2.0, 0.0, 6.2831855);
        // a8=0 のとき方向は (sin0*cos0, cos0*cos0, 0) = (0,1,0) 系で半径2
        assert!((out[0].length() - 2.0).abs() < 0.001);
    }

    #[test]
    fn swap_ref() {
        let mut log = CallLog::new();
        let mut f = 5;
        va007c8050_swap(&mut f, 5, &mut log);
        assert!(log.0.is_empty());
        va007c8050_swap(&mut f, 7, &mut log);
        assert_eq!(log.0, vec!["dec_ref", "inc_ref"]);
        assert_eq!(f, 7);
    }

    #[test]
    fn check_row110() {
        assert!(va007c8ac0_check(false, false, false, 0, false, false, false, 0, 0, false, false));
        assert!(!va007c8ac0_check(true, true, true, 0x1e, false, false, false, 0, 0, false, false));
        assert!(va007c8ac0_check(true, true, false, 0x1e, false, false, false, 0, 0, false, false));
        assert!(!va007c8ac0_check(false, false, false, 0, false, true, true, 0x1a, 0x10000, true, false));
        assert!(va007c8ac0_check(false, false, false, 0, false, true, true, 0x1a, 0x20000, true, true));
    }

    #[test]
    fn lookup_row116() {
        assert_eq!(va007c9260_lookup(&[(1, 10), (2, 20)], 2), 20);
        assert_eq!(va007c9260_lookup(&[(1, 10), (2, 0), (3, 30)], 3), 0);
        assert_eq!(va007c9260_lookup(&[(1, 10)], 9), 0);
    }

    #[test]
    fn faction_row89() {
        assert!(va007c78e0_faction(0, 1, 2, false, false, 0, false, 0));
        assert!(!va007c78e0_faction(0, 1, 1, false, false, 0, false, 0));
        assert!(!va007c78e0_faction(1, 1, 1, false, false, 0, true, 5));
        assert!(va007c78e0_faction(1, 1, 1, false, false, 0, true, 1));
    }
