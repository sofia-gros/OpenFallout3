    use super::*;
    use crate::b121::prelude::*;

    #[test]
    fn pred_rows() {
        assert_eq!(va007ddc70_pred(0, -1, 0, 0), 0);
        assert_eq!(va007ddc70_pred(1, -1, 0, 0), 1);
        assert_eq!(va007ddc70_pred(1, 0, 0, 0), 0);
        assert!(va007dddb0_pred(1, true, 1, -1, 0, 0, true));
        assert!(va007dddb0_pred(0, true, 1, -1, 0, 0, false));
        assert!(!va007dde30_pred(false, 1, -1, 0, 0, true));
        assert!(va007dde30_pred(true, 1, -1, 0, 0, true));
    }

    #[test]
    fn ok_rows() {
        assert!(!va007dde60_ok(true, 6, false, false));
        assert!(va007dde60_ok(false, 6, true, true));
        assert!(!va007dde60_ok(false, 4, false, false));
        assert!(va007ddea0_ok(0, 4, 0, false, false, 0));
        assert!(!va007ddea0_ok(1, 4, 0, false, false, 0));
    }

    #[test]
    fn flags_row340() {
        let mut log = CallLog::new();
        let mut f = 0u32;
        va007de110_flags(&mut f, 0x1200, false, &mut log);
        assert_eq!(f, 0x1200);
        va007de110_flags(&mut f, 0x5, true, &mut log);
        assert_eq!(f, 0x1205);
    }

    #[test]
    fn save_ops_row350() {
        let ops = va007de880_save_ops(1000, 250, true, false, -1);
        assert!(ops.contains(&"write(elapsed=750,4,0)".to_string()));
        assert!(ops.contains(&"write(flags=5,1,0)".to_string()));
        assert!(ops.contains(&"save_request".to_string()));
        assert!(!ops.contains(&"save_path".to_string()));
    }

    #[test]
    fn load_ops_row351() {
        let v6 = va007dea70_load_ops(6, 0, false);
        assert!(!v6.iter().any(|s| s.contains("saved_time")));
        assert!(!v6.iter().any(|s| s.contains("load_location")));
        let v14 = va007dea70_load_ops(14, 0b1010, true);
        assert!(v14.contains(&"mark_pathing_failed(state=7)".to_string()));
        assert!(v14.contains(&"create_handler_b".to_string()));
    }

    #[test]
    fn refresh_row359() {
        let (mut st, mut dirty, mut active, mut flags) = (3, false, true, 0u32);
        va007df740_refresh(&mut st, true, false, &mut dirty, &mut active, &mut flags);
        assert_eq!(st, 6);
        assert!(dirty && !active && flags == 2);
    }
