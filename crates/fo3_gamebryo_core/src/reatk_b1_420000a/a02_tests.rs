//! a02 テスト期待値（本体実装前にトレースだけから記述）。
use super::*;
use std::cell::RefCell;

#[test]
fn flag_dispatch_only_when_item() {
    let log = RefCell::new(Vec::new());
    flag_dispatch(None, &mut || log.borrow_mut().push("a"), &mut || log.borrow_mut().push("b"));
    assert!(log.borrow().is_empty());
    flag_dispatch(Some(1), &mut || log.borrow_mut().push("a"), &mut || log.borrow_mut().push("b"));
    flag_dispatch(Some(0), &mut || log.borrow_mut().push("a"), &mut || log.borrow_mut().push("b"));
    assert_eq!(*log.borrow(), vec!["a", "b"]);
}

#[test]
fn raw_vec_reset_zeroes_then_erases() {
    let mut v = RawVec { first: 1, last: 2, cap: 3, f10: 4, f14: 5 };
    let log = RefCell::new(Vec::new());
    raw_vec_reset(&mut v, &mut || log.borrow_mut().push("erase"));
    assert_eq!(v, RawVec::default());
    assert_eq!(*log.borrow(), vec!["erase"]);
}

#[test]
fn grid_fill_only_mode5() {
    let log = RefCell::new(Vec::new());
    let types = vec![vec![1u8, 2], vec![3, 4]];
    grid_fill(4, 2, &types, &mut |r, c, t| log.borrow_mut().push((r, c, t)));
    assert!(log.borrow().is_empty());
    grid_fill(5, 2, &types, &mut |r, c, t| log.borrow_mut().push((r, c, t)));
    assert_eq!(*log.borrow(), vec![(0, 0, 1), (0, 1, 2), (1, 0, 3), (1, 1, 4)]);
}

#[test]
fn scoped_handle_releases_on_exit() {
    let log = RefCell::new(Vec::new());
    scoped_handle4(
        (1, 2, 3, 4),
        &mut |a| {
            log.borrow_mut().push(format!("fill{a:?}"));
            9
        },
        &mut |o| {
            log.borrow_mut().push(format!("dec{o}"));
            0
        },
        &mut |o| log.borrow_mut().push(format!("del{o}")),
    );
    assert_eq!(*log.borrow(), vec!["fill(1, 2, 3, 4)", "dec9", "del9"]);
}

#[test]
fn reserve_paths() {
    let mut s = ReserveState::default();
    assert!(!reserve(&mut s, 0, &mut |_, _| 100, &mut || panic!("no")));
    let mut s2 = ReserveState::default();
    assert!(reserve(&mut s2, 3, &mut |_, _| 100, &mut || panic!("no")));
    assert_eq!((s2.begin, s2.current, s2.end), (100, 100, 112));
}

#[test]
fn toggle_bool_global() {
    let mut g = false;
    let log = RefCell::new(Vec::new());
    toggle_bool_dispatch(&mut g, 8, &mut |f| log.borrow_mut().push(("mode", f)), &mut |f| log.borrow_mut().push(("child", f)));
    assert!(g);
    assert_eq!(*log.borrow(), vec![("mode", true)]);
    toggle_bool_dispatch(&mut g, 0, &mut |f| log.borrow_mut().push(("mode", f)), &mut |f| log.borrow_mut().push(("child", f)));
    assert!(!g);
    assert_eq!(log.borrow()[1], ("child", false));
}

#[test]
fn set_byte_guarded_cases() {
    let mut o = ByteGuard { value: 1, field34: 0 };
    let log = RefCell::new(Vec::new());
    set_byte_guarded(&mut o, 1, true, &mut |v| log.borrow_mut().push(v));
    assert!(log.borrow().is_empty());
    set_byte_guarded(&mut o, 2, true, &mut |v| log.borrow_mut().push(v));
    assert_eq!(*log.borrow(), vec![2]);
    o.field34 = 5;
    set_byte_guarded(&mut o, 3, true, &mut |v| log.borrow_mut().push(v));
    assert_eq!(o.value, 3);
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn path_dispatch_builds_hkx() {
    let log = RefCell::new(Vec::new());
    path_dispatch(None, Some((1, 55)), 77, &mut |p| log.borrow_mut().push(p.to_string()));
    assert!(log.borrow().is_empty());
    path_dispatch(Some("a/b"), Some((0, 55)), 77, &mut |p| log.borrow_mut().push(p.to_string()));
    assert_eq!(*log.borrow(), vec!["a/b.hkx".to_string()]);
    // 対象が 0 なら呼ばない。
    path_dispatch(Some("a/b"), None, 0, &mut |p| log.borrow_mut().push(p.to_string()));
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn normalize_vector() {
    let mut v = [3.0f32, 4.0, 0.0];
    let len = normalize(&mut v);
    assert!((len - 5.0).abs() < 1e-6);
    assert!((v[0] - 0.6).abs() < 1e-6 && (v[1] - 0.8).abs() < 1e-6);
    let mut z = [0.0f32; 3];
    assert_eq!(normalize(&mut z), 0.0);
    assert_eq!(z, [0.0; 3]);
}

#[test]
fn link_array_set_counts() {
    let mut a = LinkArray { data: vec![0, 0, 0], size: 3, count: 0 };
    link_array_set(&mut a, 1, 5);
    assert_eq!(a.count, 1);
    link_array_set(&mut a, 1, 6);
    assert_eq!(a.count, 1);
    link_array_set(&mut a, 1, 0);
    assert_eq!(a.count, 0);
    link_array_set(&mut a, 5, 7);
    assert_eq!(a.size, 6);
    assert_eq!(a.count, 1);
    assert_eq!(a.data[5], 7);
}

#[test]
fn notify_attachments_slots_7_8() {
    let log = RefCell::new(Vec::new());
    let mut slots = [0u32; 9];
    slots[7] = 70;
    slots[8] = 0;
    let removed = RefCell::new(false);
    notify_attachments(Some(&slots), 0x3_0000, &mut |p, b| log.borrow_mut().push((p, b)), &mut || *removed.borrow_mut() = true);
    assert_eq!(*log.borrow(), vec![(70, 3)]);
    assert!(*removed.borrow());
}

#[test]
fn smart_assign_events() {
    let log = RefCell::new(Vec::new());
    let mut cur = 5u32;
    smart_assign(&mut cur, 5, &mut |o| log.borrow_mut().push(format!("dec{o}")), &mut |o| log.borrow_mut().push(format!("inc{o}")));
    assert!(log.borrow().is_empty());
    smart_assign(&mut cur, 9, &mut |o| log.borrow_mut().push(format!("dec{o}")), &mut |o| log.borrow_mut().push(format!("inc{o}")));
    assert_eq!(*log.borrow(), vec!["dec5", "inc9"]);
    assert_eq!(cur, 9);
}

