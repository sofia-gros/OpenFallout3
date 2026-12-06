//! a06 テスト期待値（本体実装前にトレースだけから記述）。
use super::*;
use std::cell::RefCell;

#[test]
fn model_load_flag_set() {
    let mut state = ModelState { model: 0, flags: 0 };
    model_load(&mut state, "m.nif", &mut |_| 5, &mut |_, _| 0, &mut |_, _| false, &mut |_, _, _| 0, &mut |_, _| {});
    assert_eq!(state.flags, 8);
    // ファイルが開けて開通すれば生成、開けなければエラー。
    let mut state2 = ModelState { model: 0, flags: 0x10 };
    let log = RefCell::new(Vec::new());
    model_load(&mut state2, "m.nif", &mut |_| 0, &mut |_, _| 0, &mut |_, _| false, &mut |_, _, _| 42, &mut |found, _| log.borrow_mut().push(found));
    assert_eq!(state2.model, 42);
    let mut state3 = ModelState { model: 0, flags: 0 };
    model_load(&mut state3, "m.nif", &mut |_| 0, &mut |_, _| 0, &mut |_, _| false, &mut |_, _, _| 42, &mut |found, _| log.borrow_mut().push(found));
    assert_eq!(*log.borrow(), vec![false]);
}

#[test]
fn runner_flow() {
    let log = RefCell::new(Vec::new());
    runner(0, 0, &mut || Some(String::new()), &mut |_, _| 0, &mut |_| 0, &mut |_| None, &mut |_, _| {});
    assert!(log.borrow().is_empty());
    runner(11, 0, &mut || Some("text".to_string()), &mut |a, _| {
        log.borrow_mut().push(format!("c1:{a}"));
        0
    }, &mut |t| {
        log.borrow_mut().push(format!("c2:{t}"));
        3
    }, &mut |_| None, &mut |_, _| {});
    assert_eq!(*log.borrow(), vec!["c1:11", "c2:text"]);
}

#[test]
fn queued_check_branches() {
    let log = RefCell::new(Vec::new());
    queued_check(7, 50, 0x2_0000, &mut |_| Some(false), &mut |_, _| false, &mut |_| log.borrow_mut().push("create"), &mut |_| log.borrow_mut().push("apply"), &mut |_, _| log.borrow_mut().push("g1"), &mut |_, _| log.borrow_mut().push("g2"), &mut || log.borrow_mut().push("fin"));
    assert_eq!(*log.borrow(), vec!["create", "g1", "g2", "fin"]);
    log.borrow_mut().clear();
    queued_check(7, 50, 0, &mut |_| Some(true), &mut |_, _| true, &mut |_| log.borrow_mut().push("create"), &mut |f| log.borrow_mut().push(if f { "apply:T" } else { "apply:F" }), &mut |_, _| log.borrow_mut().push("g1"), &mut |_, _| log.borrow_mut().push("g2"), &mut || log.borrow_mut().push("fin"));
    assert_eq!(*log.borrow(), vec!["apply:F", "g1", "g2", "fin"]);
}

#[test]
fn world_unload_variants() {
    let log = RefCell::new(Vec::new());
    world_unload(0, Some(9), 1, &mut |_| 6, &mut |_, _| Some((9, 6)), &mut |c, a| log.borrow_mut().push((c, a)));
    assert!(log.borrow().is_empty());
    world_unload(1, Some(9), 1, &mut |_| 6, &mut |_, _| Some((9, 6)), &mut |c, a| log.borrow_mut().push((c, a)));
    assert_eq!(*log.borrow(), vec![(9, 0), (9, 0)]);
    let log2 = RefCell::new(Vec::new());
    world_unload2(1, None, 1, &mut |_| 6, &mut |_, _| Some((9, 6)), &mut |c| log2.borrow_mut().push(c));
    assert_eq!(*log2.borrow(), vec![9]);
}

#[test]
fn matrix_ptr_recompute() {
    let mut o = MatrixObj { base: [1.0, 2.0, 3.0, 4.0], mid: [10.0, 20.0, 30.0, 40.0], hi: [100.0, 200.0, 300.0, 400.0] };
    let r = matrix_ptr(&mut o, true);
    assert_eq!(r, [101.0, 202.0, 303.0, 404.0]);
    let r2 = matrix_ptr(&mut o, false);
    assert_eq!(r2, [101.0, 202.0, 303.0, 404.0]);
}

#[test]
fn cell_get_bounds_and_world() {
    let log = RefCell::new(Vec::new());
    let c = cell_get(0, 0, 0, 0, 10, Some(3), &mut |x, y| {
        log.borrow_mut().push((x, y));
        Some(44)
    }, &mut |_, _, _| 55);
    assert_eq!(c, 44);
    assert_eq!(*log.borrow(), vec![(5, 5)]);
    // 範囲外かつワールドなしは 0。
    assert_eq!(cell_get(100, 0, 0, 0, 10, None, &mut |_, _| None, &mut |_, _, _| 55), 0);
    // 範囲外でもワールドがあればハンドラへ。
    assert_eq!(cell_get(100, 0, 0, 0, 10, Some(3), &mut |_, _| None, &mut |_, _, _| 55), 55);
}

#[test]
fn manager_create_count_override() {
    let log = RefCell::new(Vec::new());
    manager_create(0, Some(7), 1, &mut |_, _| 100, &mut |_| 4, &mut |_| true, &mut |_| None, &mut |_| false, &mut |n, f, c| {
        log.borrow_mut().push((n, f, c));
        0
    }, &mut |_| {});
    assert_eq!(*log.borrow(), vec![(100, 1, 6)]);
}

#[test]
fn register_owner_flags() {
    let mut flags = 0u8;
    let log = RefCell::new(Vec::new());
    register_owner(&mut flags, Some(9), true, &mut |_| true, &mut || log.borrow_mut().push("add"));
    assert_eq!(flags, 6);
    assert_eq!(*log.borrow(), vec!["add"]);
    let mut flags2 = 4u8;
    register_owner(&mut flags2, Some(9), false, &mut |_| false, &mut || {});
    assert_eq!(flags2, 0);
}
