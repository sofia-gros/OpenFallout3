    use super::*;
    use crate::b121::prelude::*;

    #[test]
    fn drain_row168() {
        let mut log = CallLog::new();
        let mut items = vec![(false, false, 0.0), (true, false, 0.0), (false, true, 5.0), (false, false, 0.0)];
        va007cff00_drain(&mut items, 10.0, false, &mut log);
        // 先頭除去→次の先頭は条件Aで除去→次は条件不成立で停止
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn cmp_rows() {
        assert_eq!(va007d2b50_le(1.0, 1.0, 1e-9), 1);
        assert_eq!(va007d2b50_le(2.0, 1.0, 1e-9), 0);
        assert!(va007d2b80_ge(2.0, 1.0, 0.5));
        assert!(!va007d2b80_ge(1.2, 1.0, 0.5));
    }

    #[test]
    fn pred_row206() {
        assert!(!va007d2bb0_pred(0.0, 1.0, 0, 0x5c, [1; 5]));
        assert!(va007d2bb0_pred(2.0, 1.0, 0, 0x5c, [0; 5]));
        assert!(!va007d2bb0_pred(2.0, 1.0, 1, 0x5c, [0; 5]));
        assert!(va007d2bb0_pred(2.0, 1.0, 1, 0x5d, [0, 3, 0, 0, 0]));
    }

    #[test]
    fn selector_basic() {
        let s = SelectorSeams {
            busy: false, ready: true, special: false, scale: 1.0, actor_rate: 1.0,
            speed_factor: 0.0, weights: [0.5; 5], times: [0.0; 5], context_flags: 0,
            direction_ok: [true; 5], skill_mode: true, chances: [1; 5],
            random_pick: 0, weighted_pick: 0, input_threshold_const: 100.0,
            actor_flags: 0, table: [92, 93, 94, 95, 96],
        };
        // input=0, limit=10: threshold=max(0.5,10)=10, candidate=0 で全候補。
        // special でないため優先選択へ: weights[2] かつ input<100 → preference 2 → table[2]=94
        assert_eq!(va007d3460_select(0.0, 10.0, &s, &mut CallLog::new()), 94);
        let busy = SelectorSeams { busy: true, ..SelectorSeams {
            busy: false, ready: true, special: false, scale: 1.0, actor_rate: 1.0,
            speed_factor: 0.0, weights: [0.5; 5], times: [0.0; 5], context_flags: 0,
            direction_ok: [true; 5], skill_mode: true, chances: [1; 5],
            random_pick: 0, weighted_pick: 0, input_threshold_const: 100.0,
            actor_flags: 0, table: [92, 93, 94, 95, 96],
        } };
        assert_eq!(va007d3460_select(0.0, 10.0, &busy, &mut CallLog::new()), 255);
    }

    #[test]
    fn state_row217() {
        let (mut st, mut nx) = (2, 0);
        va007d3430_state(&mut st, &mut nx, 10.0, 1.0, 5.0);
        assert_eq!((st, nx), (3, 2));
    }
