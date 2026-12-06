//! a03 テスト期待値（本体実装前にトレースだけから記述）。
use super::*;
use std::cell::RefCell;

#[test]
fn land_data_state_gate() {
    assert_eq!(land_data([0.0, 0.0, 0.0], &mut |_, _| Some(3), &mut |_| 42), 42);
    assert_eq!(land_data([0.0, 0.0, 0.0], &mut |_, _| Some(1), &mut |_| 42), 0);
    assert_eq!(land_data([0.0, 0.0, 0.0], &mut |_, _| None, &mut |_| 42), 0);
}

#[test]
fn count_list_add_or_prepend() {
    let mut list: Vec<(u32, i16)> = vec![(7, 1)];
    count_list_add(&mut list, 7, 2);
    assert_eq!(list, vec![(7, 3)]);
    count_list_add(&mut list, 9, 5);
    assert_eq!(list, vec![(9, 5), (7, 3)]);
}

#[test]
fn scan_file_detects_marker() {
    let data = b"0123456789abcdefNiRawImageData tail".to_vec();
    let log = RefCell::new(Vec::new());
    scan_file("p", &mut |_| Some(data.clone()), &mut |p| log.borrow_mut().push(p.to_string()));
    assert_eq!(*log.borrow(), vec!["p".to_string()]);
    let log2 = RefCell::new(Vec::new());
    scan_file("p", &mut |_| Some(b"short".to_vec()), &mut |p| log2.borrow_mut().push(p.to_string()));
    assert!(log2.borrow().is_empty());
    scan_file("p", &mut |_| None, &mut |p| log2.borrow_mut().push(p.to_string()));
    assert!(log2.borrow().is_empty());
}

#[test]
fn list_for_each_breaks_on_null() {
    let log = RefCell::new(Vec::new());
    list_for_each(&[5, 0, 7], 3, &mut |_| true, &mut |i, a| log.borrow_mut().push((i, a)));
    assert_eq!(*log.borrow(), vec![(5, 3)]);
    list_for_each(&[5, 7], 3, &mut |i| i == 5, &mut |i, a| log.borrow_mut().push((i, a)));
    assert_eq!(log.borrow().len(), 2);
}

#[test]
fn tls_call_returns_result() {
    let r = tls_call(&mut || 0, &mut || 40, &mut |ctx, a, b, c, d| (ctx as i32) + a + b + c + d, (1, 2, 3, 4));
    assert_eq!(r, 50);
}

#[test]
fn slot_reorder_shifts_type6() {
    // slots の型はシーム経由。apItem が見つかれば type6 の後続を詰める。
    let mut slots = vec![10u32, 20, 30, 40];
    let mut types = |id: u32| if id == 30 || id == 40 { 6u8 } else { 1u8 };
    slot_reorder(&mut slots, 4, 20, &mut types);
    assert_eq!(slots, vec![10, 30, 40, 20]);
    // 見つからなければ変化なし。
    let mut slots2 = vec![10u32, 20];
    slot_reorder(&mut slots2, 2, 99, &mut |_| 6u8);
    assert_eq!(slots2, vec![10, 20]);
}

#[test]
fn grid_pattern_values() {
    let log = RefCell::new(Vec::new());
    let table = [9u8; 25];
    grid_pattern(4, 2, false, &table, &mut |i, j, v| log.borrow_mut().push((i, j, v)));
    assert!(log.borrow().is_empty());
    grid_pattern(5, 2, true, &table, &mut |i, j, v| log.borrow_mut().push((i, j, v)));
    assert_eq!(log.borrow().len(), 4);
    assert!(log.borrow().iter().all(|&(_, _, v)| v == 0));
    grid_pattern(5, 3, true, &table, &mut |i, j, v| log.borrow_mut().push((i, j, v)));
    assert!(log.borrow().iter().any(|&(i, j, v)| i == 2 && j == 2 && v == 1));
}

#[test]
fn register_names_once() {
    let mut st = NameRegistry { done: false };
    let log = RefCell::new(Vec::new());
    register_names(&mut st, ["n1", "", "n3", "", "", "", "", ""], &mut |n| {
        log.borrow_mut().push(n.to_string());
        100
    }, &mut |e| log.borrow_mut().push(format!("add{e}")));
    assert!(st.done);
    assert_eq!(*log.borrow(), vec!["n1".to_string(), "add100".to_string(), "n3".to_string(), "add100".to_string()]);
    register_names(&mut st, ["x"; 8], &mut |_| 1, &mut |_| log.borrow_mut().push("again".into()));
    assert_eq!(log.borrow().len(), 4);
}

