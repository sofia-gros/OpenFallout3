//! B138 行グループ E のテスト（400行上限対応で分離）。
//! 期待値は全て台帳トレースの定数と文順からのみ作る。

use crate::b138_rows_e::*;
use crate::b138_seams::Events;


    #[test]
    fn ctor198_max_float() {
        // トレース定数: 3.402823466e+38（単精度最大値）。
        let o = s015_198_ctor(7, &mut |_, _| {});
        assert_eq!(o.value, 3.402823466e+38f32);
        assert_eq!(o.table, 7);
        assert!(!o.active);
    }

    #[test]
    fn ctor419_defaults() {
        // トレース: f0c = 1.0、その他 0 / 0.0 / 偽。
        let o = s015_419_ctor(1, 2, &mut |_, _| {});
        assert_eq!(o.f0c, 1.0);
        assert_eq!((o.f04, o.f08), (0, 0));
        assert!(!o.f18);
    }

    #[test]
    fn save312_order_and_sizes() {
        // トレース順: 内部 → a(4) → b(4) → c(12) → d(16)。
        let mut ev = Events::new();
        s015_312_save(&mut ev, &mut |e| e.record0("inner"), &mut |e, f, s| stream_event(e, "write", f, s));
        assert_eq!(ev.0, vec!["inner", "write:a:4", "write:b:4", "write:c:12", "write:d:16"]);
    }

    #[test]
    fn dtor69_frees_only_with_flag1() {
        let mut freed = Vec::new();
        s015_69_dtor(9, 1, 5, &mut |w| w, &mut || {}, &mut |t| freed.push(t));
        assert_eq!(freed, vec![9]);
        let mut freed = Vec::new();
        s015_69_dtor(9, 0, 5, &mut |w| w, &mut || {}, &mut |t| freed.push(t));
        assert!(freed.is_empty());
    }

