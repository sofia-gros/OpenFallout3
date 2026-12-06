//! B138 行グループ D のテスト（400行上限対応で分離）。
//! 期待値は全て台帳トレースの定数と文順からのみ作る。

use crate::b138_rows_d::*;
use crate::b138_seams::Events;


    #[test]
    fn update2_branches() {
        // トレース: result > 0 で (定数書き込み, 1)、それ以外で (0.0 書き込み, 0)。
        let mut ev = Events::new();
        s015_2_update(&mut ev, &mut || 3, &mut |e, v| e.record(format!("target:{v}")), 2.5);
        assert_eq!(ev.0, vec!["global_write:2.5", "target:1"]);
        let mut ev = Events::new();
        s015_2_update(&mut ev, &mut || 0, &mut |e, v| e.record(format!("target:{v}")), 2.5);
        assert_eq!(ev.0, vec!["global_write:0.0", "target:0"]);
    }

    #[test]
    fn walk21_early_return_on_empty_tail() {
        // トレース: 末尾ノードが空なら、その時点で return する。
        let mut calls = Vec::new();
        s015_21_walk(&[Some(1), Some(2), None], 9, &mut |item, arg| calls.push((item, arg)));
        assert_eq!(calls, vec![(1, 9), (2, 9)]);
        let mut calls = Vec::new();
        s015_21_walk(&[Some(1), None, Some(3)], 9, &mut |item, arg| calls.push((item, arg)));
        assert_eq!(calls, vec![(1, 9), (3, 9)]);
    }

    #[test]
    fn find12_stops_at_first_match() {
        // トレース: result が -1 の間だけ走査する。
        let mut compared = 0;
        let r = s015_12_find(&["a", "b", "b"], "b", &mut |x, y, _| {
            compared += 1;
            if x == y { 0 } else { 1 }
        });
        assert_eq!(r, 1);
        assert_eq!(compared, 2);
        assert_eq!(s015_12_find(&["a"], "z", &mut |_, _, _| 1), -1);
    }

    #[test]
    fn release61_sets_bit4_only_when_both_present() {
        let mut g = S015x61 { g_first: 1, g_second: 2, flags: 0 };
        let mut freed = Vec::new();
        s015_61_release(&mut g, &mut |v| freed.push(v));
        assert_eq!(freed, vec![2]);
        assert_eq!(g.flags, 4);
        let mut g = S015x61 { g_first: 0, g_second: 2, flags: 0 };
        s015_61_release(&mut g, &mut |_| panic!("must not free"));
        assert_eq!(g.flags, 0);
    }
