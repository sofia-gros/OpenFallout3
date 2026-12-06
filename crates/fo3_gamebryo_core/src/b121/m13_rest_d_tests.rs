    use super::*;
    use crate::b121::prelude::*;

    #[test]
    fn len_row210() {
        assert_eq!(va007d2e90_len(true, 1, Vec3::new(3.0, 4.0, 99.0)), 5.0);
        assert_eq!(va007d2e90_len(true, 0, Vec3::new(3.0, 4.0, 0.0)), 0.0);
        assert_eq!(va007d2e90_len(false, 1, Vec3::new(3.0, 4.0, 0.0)), 0.0);
    }

    #[test]
    fn search_row268() {
        let mut log = CallLog::new();
        assert!(!va007d8b20_search(4.0, true, true, true, &mut log));
        assert!(va007d8b20_search(5.0, true, true, true, &mut log));
        assert_eq!(log.0.last().unwrap(), "set_mode(3)");
    }

    #[test]
    fn create_row126() {
        let mut log = CallLog::new();
        assert!(va007c9d80_create(0x10000, true, true, &mut log));
        assert_eq!(log.0[0], "create_beam");
        assert!(!va007c9d80_create(0, false, false, &mut log));
    }

    #[test]
    fn debug_names() {
        let mut out = Vec::new();
        va007d8e30_debug(3, &mut out);
        assert_eq!(out, vec!["MOVING_OPTIMAL_CLOSE"]);
        let mut out = Vec::new();
        va007dc4d0_debug(7, &mut out);
        assert_eq!(out, vec!["SEARCH_STATE_LOOKING_AROUND_NEW_SPACE"]);
    }
