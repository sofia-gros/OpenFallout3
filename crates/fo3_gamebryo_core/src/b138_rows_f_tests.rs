//! B138 行グループ F のテスト（400行上限対応で分離）。
//! 期待値は全て台帳トレースの定数と文順からのみ作る。

use crate::b138_rows_f::*;
use crate::b138_seams::Events;


    #[test]
    fn act206_branches() {
        // トレース: 全局あり且つ水準 >= 2 で act (1, 0.0)、それ以外は fallback。
        use std::cell::RefCell;
        use std::rc::Rc;
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = Rc::clone(&log);
        let l2 = Rc::clone(&log);
        s015_206_act(7, true, 2, &mut |_| {}, &mut move |t, a, b| l1.borrow_mut().push(format!("act{t},{a},{b}")), &mut move |t| l2.borrow_mut().push(format!("fb{t}")));
        assert_eq!(log.borrow().as_slice(), ["act7,1,0"]);
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = Rc::clone(&log);
        let l2 = Rc::clone(&log);
        s015_206_act(7, true, 1, &mut |_| {}, &mut move |t, a, b| l1.borrow_mut().push(format!("act{t},{a},{b}")), &mut move |t| l2.borrow_mut().push(format!("fb{t}")));
        assert_eq!(log.borrow().as_slice(), ["fb7"]);
    }

    #[test]
    fn cast23_requires_type1_and_target() {
        // トレース定数: (0.0, 0, immediate, 1.0, 偽)。
        use std::cell::RefCell;
        use std::rc::Rc;
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = Rc::clone(&log);
        let l2 = Rc::clone(&log);
        s015_23_cast(1, true, 9, true, &mut move |s| l1.borrow_mut().push(format!("sel{s}")), &mut move |a, b, c, d, e| l2.borrow_mut().push(format!("cast{a},{b},{c},{d},{e}")));
        assert_eq!(log.borrow().as_slice(), ["sel9", "cast0,0,true,1,false"]);
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = Rc::clone(&log);
        let l2 = Rc::clone(&log);
        s015_23_cast(2, true, 9, true, &mut move |s| l1.borrow_mut().push(format!("sel{s}")), &mut move |a, b, c, d, e| l2.borrow_mut().push(format!("cast{a},{b},{c},{d},{e}")));
        assert!(log.borrow().is_empty());
    }

    #[test]
    fn load6_sets_resolved_last() {
        // トレース順: 内部 → 解決で置換 → 更新 → フラグ。
        let mut o = S015x6 { ref58: 5, resolved5d: false };
        use std::cell::RefCell;
        use std::rc::Rc;
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = Rc::clone(&log);
        let l2 = Rc::clone(&log);
        s015_6_load(&mut o, 1, &mut move |_| l1.borrow_mut().push("inner"), &mut |_| 8, &mut |v| v, &mut move || l2.borrow_mut().push("upd"));
        let log = log.borrow();
        assert_eq!(o.ref58, 8);
        assert!(o.resolved5d);
        assert_eq!(log.as_slice(), ["inner", "upd"]);
    }
