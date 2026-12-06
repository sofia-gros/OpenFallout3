    use super::*;
    use crate::b121::prelude::*;

    #[test]
    fn range_rows() {
        assert_eq!(va007d78b0_range(10.0, 20.0, 0), 10.0);
        let mid = va007d78b0_range(0.0, 1.0, 0x8000_0000);
        assert!((mid - 0.5).abs() < 0.001);
        assert_eq!(va007d7910_range(5.0, 5.0, 123), 5.0);
    }

    #[test]
    fn factor_and_valid() {
        assert_eq!(va007da8b0_factor(8, 9.0), 0.5);
        assert_eq!(va007da8b0_factor(6, 9.0), 9.0);
        assert_eq!(va007da8b0_factor(0, 9.0), 1.0);
        assert!(va007d79d0_valid(false, true, false));
        assert!(!va007d79d0_valid(false, false, false));
        assert!(va007d79d0_valid(true, false, false));
    }

    #[test]
    fn load_ops_versions() {
        assert!(va007d8a40_load_ops(13).contains(&"set(+0x1c,const_seam)".to_string()));
        assert!(va007d8a40_load_ops(14).contains(&"read(+0x1c,4)".to_string()));
        assert_eq!(va007da970_load_ops(7).len(), 13);
        assert_eq!(va007da970_load_ops(0xc).len(), 15);
    }

    #[test]
    fn bit_ctor() {
        let (tok, f, b1, b2, a1) = va007da220_ctor(42, 1.5f32.to_bits(), b'x', b'y');
        assert_eq!((tok, f, b1, b2, a1), (0x00e1e014, 1.5, b'x', b'y', 42));
    }

    #[test]
    fn debug_row262() {
        let mut out = Vec::new();
        va007d8570_debug(1, 10.0, [8.0, 0.0, 0.0, 0.0, 0.0], [3.0, 0.0, 0.0, 0.0, 0.0], (0.0, 0.0), [1.0, 2.0, 3.0], [4.0, 5.0, 6.0], &mut out);
        assert_eq!(out[0], "WAITING_BEHIND_COVER");
        assert_eq!(out[1], "Wait Timer: 2.00/3.00");
    }
