//! a03 テスト期待値（本体実装前にトレースだけから記述）。
use super::*;
use std::cell::RefCell;

#[test]
fn ctor_init_from_globals() {
    let o = ctor_init((1, 2, 3));
    assert_eq!(o.f, [0, 0, 1, 2, 3, 1, 2, 3, 0, 0, 0, 0, 0]);
}

#[test]
fn process_dispatch_branches() {
    let log = RefCell::new(Vec::new());
    process_dispatch(Some(7), 0, Some(9), &mut |_| 55, &mut |p| log.borrow_mut().push(format!("proc{p}")), &mut |r| log.borrow_mut().push(format!("dir{r}")));
    assert_eq!(*log.borrow(), vec!["proc55"]);
    log.borrow_mut().clear();
    process_dispatch(Some(7), 1, Some(9), &mut |_| 55, &mut |p| log.borrow_mut().push(format!("proc{p}")), &mut |r| log.borrow_mut().push(format!("dir{r}")));
    assert_eq!(*log.borrow(), vec!["dir7"]);
    process_dispatch(None, 0, Some(9), &mut |_| 55, &mut |_| {}, &mut |_| log.borrow_mut().push("x".into()));
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn listener_ctor_registers() {
    let mut reg = 0u32;
    let log = RefCell::new(Vec::new());
    let l = listener_ctor(3, 1.5, &mut reg, &mut || 77, &mut |r, id| log.borrow_mut().push((r, id)));
    assert_eq!((l.id, l.value), (3, 1.5));
    assert_eq!(reg, 77);
    assert_eq!(*log.borrow(), vec![(77, 0)]);
}

#[test]
fn form_process_order() {
    let log = RefCell::new(Vec::new());
    let r = form_process(0, &mut || {
        log.borrow_mut().push("v20");
        true
    }, &mut || 9u8, &mut |v| log.borrow_mut().push(if v == 9 { "set9" } else { "set1" }), &mut || false, &mut |_| log.borrow_mut().push("c8:1"));
    assert!(r);
    assert_eq!(*log.borrow(), vec!["v20", "set9"]);
    let r2 = form_process(1, &mut || true, &mut || 9u8, &mut |v| log.borrow_mut().push(if v == 9 { "set9" } else { "set1" }), &mut || true, &mut |_| log.borrow_mut().push("c8:1"));
    assert!(r2);
    assert_eq!(log.borrow()[2..], ["set1", "c8:1"]);
}

#[test]
fn work_check_conditions() {
    let log = RefCell::new(Vec::new());
    work_check(3, None, &mut |_| true, &mut || log.borrow_mut().push("mgr"));
    work_check(4, None, &mut |_| true, &mut || log.borrow_mut().push("mgr"));
    work_check(4, Some(5), &mut |_| false, &mut || log.borrow_mut().push("mgr"));
    work_check(4, Some(5), &mut |_| true, &mut || log.borrow_mut().push("mgr"));
    assert_eq!(*log.borrow(), vec!["mgr", "mgr"]);
}

#[test]
fn lazy_dispatch_always_calls_slot() {
    let log = RefCell::new(Vec::new());
    let r = lazy_dispatch(0, 6, &mut || log.borrow_mut().push("reg"), &mut || 12);
    assert_eq!(r, 12);
    assert!(log.borrow().is_empty());
    let r2 = lazy_dispatch(0, 5, &mut || log.borrow_mut().push("reg"), &mut || 12);
    assert_eq!(r2, 12);
    assert_eq!(*log.borrow(), vec!["reg"]);
    lazy_dispatch(9, 5, &mut || log.borrow_mut().push("reg"), &mut || 12);
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn spiral_search_center_first() {
    let log = RefCell::new(Vec::new());
    let r = spiral_search(4, &mut |x, y| {
        log.borrow_mut().push((x, y));
        if (x, y) == (2, 2) {
            55
        } else {
            0
        }
    }, &mut |s| s != 0);
    assert_eq!(r, 55);
    assert_eq!(*log.borrow(), vec![(2, 2)]);
}

#[test]
fn grid_compact_moves() {
    // セル 3 が範囲内に入れば last 位置へ詰める。
    let mut cells = vec![0u32, 11, 22, 33];
    let mut coords = |id: u32| match id {
        11 => (0, 0),
        22 => (100, 100),
        33 => (1, 1),
        _ => (0, 0),
    };
    grid_compact(&mut cells, 4, 2, 0, 1, 1, &mut coords);
    // 開始セル (i=4) は範囲外で GetCell が None のため変化なし。
    assert_eq!(cells, vec![0, 11, 22, 33]);
    // 寸法1: i=3 のセルが範囲内で last=2 の位置へ詰められる。
    let mut cells2 = vec![0u32, 11, 22, 33];
    grid_compact(&mut cells2, 5, 1, 0, 1, 1, &mut coords);
    assert_eq!(cells2, vec![0, 11, 33, 22]);
}

#[test]
fn listener_ctor2_registers() {
    let mut mgr = 0u32;
    let log = RefCell::new(Vec::new());
    let l = listener_ctor2(8, 2, &mut mgr, &mut || 66, &mut |m, id| log.borrow_mut().push((m, id)));
    assert_eq!((l.kind, l.value), (2, 8));
    assert_eq!(mgr, 66);
    assert_eq!(*log.borrow(), vec![(66, 0)]);
}
