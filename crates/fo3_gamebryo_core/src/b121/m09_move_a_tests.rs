    use super::*;
    use crate::b121::prelude::*;

    #[test]
    fn store_row296() {
        let mut out = [0; 4];
        va007dc240_store(Vec3::new(3.0, -4.0, 1.5), &mut out);
        assert_eq!(out[0], 3);
        assert_eq!(out[1], -4);
        assert_eq!(out[2], 0);
        assert_eq!(out[3], 0x3ff8_0000u32 as i32);
    }

    #[test]
    fn small_rows() {
        let mut v = 5;
        va007dc330_clear(&mut v, 5);
        assert_eq!(v, 0);
        va007dc330_clear(&mut v, 5);
        assert_eq!(v, 0);
        assert_eq!(va007ddad0_get(1, 0x1234, 7), 0x1200);
        assert_eq!(va007ddad0_get(0, 0x1234, 7), 7);
        assert!(va007ddac0_pred(4));
        assert!(!va007ddac0_pred(3));
    }

    #[test]
    fn assign_row303() {
        let mut log = CallLog::new();
        let mut obj = 5;
        va007dc450_assign(&mut obj, 5, &mut log);
        assert!(log.0.is_empty());
        va007dc450_assign(&mut obj, 0, &mut log);
        assert_eq!(log.0, vec!["dec_ref_maybe_release"]);
        assert_eq!(obj, 0);
    }

    #[test]
    fn take_rows() {
        let mut has = true;
        let mut d = Vec3::ZERO;
        assert!(va007ddaf0_take(&mut has, Vec3::new(1.0, 2.0, 3.0), &mut d));
        assert!(!has);
        assert_eq!(d, Vec3::new(1.0, 2.0, 3.0));
        assert!(!va007ddaf0_take(&mut has, Vec3::ZERO, &mut d));
        let mut out = Vec3::ZERO;
        assert_eq!(va007ddb50_take(true, Vec3::new(9.0, 0.0, 0.0), &mut out), 1);
        assert_eq!(va007ddb50_take(false, Vec3::ZERO, &mut out), 0);
    }

    #[test]
    fn update_row314() {
        let mut m = 5;
        va007dd990_update(0, &mut m, 0);
        assert_eq!(m, 5);
        va007dd990_update(1, &mut m, 0);
        assert_eq!(m, 0);
        va007dd990_update(1, &mut m, 3);
        assert_eq!(m, 1);
    }
