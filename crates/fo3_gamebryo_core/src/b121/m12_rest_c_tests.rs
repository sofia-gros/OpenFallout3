    use super::*;
    use crate::b121::prelude::*;

    #[test]
    fn ops_rows() {
        assert_eq!(va007d1a20_load_ops().len(), 4);
        assert_eq!(va007d3040_load_ops(0x11).len(), 13);
        assert_eq!(va007d3040_load_ops(0x12).len(), 14);
        assert!(va007da310_load_ops(2).contains(&"value38_source=unkE0".to_string()));
        assert_eq!(va007da310_load_ops(0).len(), 9);
    }

    #[test]
    fn debug_rows() {
        let mut out = Vec::new();
        va007da7c0_debug(2, 1.0, 4.0, &mut out);
        assert_eq!(out, vec!["HIDING", "Hiding Timer: 1.00/4.00"]);
        let mut out = Vec::new();
        va007d2a50_debug(1, true, &mut out);
        assert_eq!(out.len(), 2);
    }

    #[test]
    fn start_row358() {
        let mut log = CallLog::new();
        let mut st = 0;
        assert!(va007df5a0_start(true, false, false, &mut st, &mut log));
        assert_eq!(st, 6);
        let mut st = 0;
        assert!(!va007df5a0_start(true, true, false, &mut st, &mut log));
        assert_eq!(st, 6);
    }
