    use super::*;
    use crate::b121::prelude::*;

    #[test]
    fn cmp_row150() {
        assert_eq!(va007ceff0_cmp(true, false, 9.0, 1.0, 1.0), 0);
        assert_eq!(va007ceff0_cmp(false, false, 9.0, 1.0, 1.0), 1);
        assert_eq!(va007ceff0_cmp(false, true, 0.5, 1.0, 1.0), 0);
    }

    #[test]
    fn scale_rows() {
        assert_eq!(va007cf0c0_scale(3, false, false, 0.0, 9.0, 2.0, 1.0), 2.0);
        assert_eq!(va007cf0c0_scale(4, true, true, 3.0, 9.0, 2.0, 1.0), 6.0);
        assert_eq!(va007cf0c0_scale(4, true, false, 3.0, 9.0, 2.0, 1.0), 2.0);
        assert_eq!(va007cf0c0_scale(4, false, false, 0.0, 9.0, 2.0, 1.0), 18.0);
    }

    #[test]
    fn chain_row159() {
        assert_eq!(va007cf370_chain(&[(7, 0)], 0), 7);
        assert_eq!(va007cf370_chain(&[(0, 0)], 0), 0);
        assert_eq!(va007cf370_chain(&[(1, 1), (9, 0)], 0), 9);
    }

    #[test]
    fn check_row164() {
        assert_eq!(va007cf990_check(Some(2), 0), 1);
        assert_eq!(va007cf990_check(Some(3), 0), 0);
        assert_eq!(va007cf990_check(None, 1), 1);
    }

    #[test]
    fn get_row158() {
        assert_eq!(va007cf350_get(0, 5), 5);
        assert_eq!(va007cf350_get(0, 0), 0);
        assert_eq!(va007cf350_get(3, 0), 0);
    }
