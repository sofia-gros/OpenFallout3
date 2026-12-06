//! a01 テスト期待値（本体実装前にトレースだけから記述）。
use super::*;
use std::cell::RefCell;

#[test]
fn cast_lookup_returns_seam_result() {
    assert_eq!(cast_lookup(7, &mut |_| 42), 42);
    assert_eq!(cast_lookup(7, &mut |_| 0), 0);
}

#[test]
fn byte_getter_null_fallback_zeroes() {
    let mut fb = 9u8;
    assert_eq!(byte_getter(None, &mut fb), 0);
    assert_eq!(fb, 0);
    let h = ByteHolder { value: 5 };
    assert_eq!(byte_getter(Some(&h), &mut fb), 5);
}

#[test]
fn float_getter_null_fallback_zeroes() {
    let mut fb = 9.0f32;
    assert_eq!(float_getter(None, &mut fb), 0.0);
    let h = FloatHolder { value: 2.5 };
    assert_eq!(float_getter(Some(&h), &mut fb), 2.5);
}

#[test]
fn cached_cell_lookup_order() {
    assert_eq!(cached_cell(11, 1, 2, &mut |_, _| 99), 11);
    assert_eq!(cached_cell(0, i32::MAX, 2, &mut |_, _| 99), 0);
    assert_eq!(cached_cell(0, 1, i32::MAX, &mut |_, _| 99), 0);
    assert_eq!(cached_cell(0, 1, 2, &mut |_, _| 99), 99);
}

#[test]
fn name_by_flag() {
    assert_eq!(form_name(1, "real", "def"), "real");
    assert_eq!(form_name(0, "real", "def"), "def");
    assert_eq!(form_name(2, "real", "def"), "def");
}

#[test]
fn list_contains_scans() {
    assert!(list_contains(&[3, 5, 7], 5));
    assert!(!list_contains(&[3, 5, 7], 4));
    assert!(!list_contains(&[], 4));
}

#[test]
fn dispatch_child_else_other() {
    let log = RefCell::new(Vec::new());
    dispatch_child_or_other(9, &mut |_| log.borrow_mut().push("child"), &mut || log.borrow_mut().push("other"));
    dispatch_child_or_other(0, &mut |_| log.borrow_mut().push("child"), &mut || log.borrow_mut().push("other"));
    assert_eq!(*log.borrow(), vec!["child", "other"]);
}

#[test]
fn entry_set_init_six_then_mask() {
    let mut s = EntrySet { mask: 0 };
    let log = RefCell::new(Vec::new());
    entry_set_init(&mut s, &mut |i| log.borrow_mut().push(i));
    assert_eq!(*log.borrow(), vec![0, 1, 2, 3, 4, 5]);
    assert_eq!(s.mask, 0x3f);
}

#[test]
fn result_array_or_zero() {
    let obj = ArrObj { arr: vec![10, 20, 30] };
    assert_eq!(result_array_value(Some(&obj), 1), 20);
    assert_eq!(result_array_value(None, 1), 0);
}

#[test]
fn refcount_check_threshold() {
    // rc <= extra+2 のときだけ解放シームを呼んで true。
    let log = RefCell::new(Vec::new());
    let ok = refcount_check(&mut || Some((7, 5)), 3, &mut |o| log.borrow_mut().push(o));
    assert!(ok);
    assert_eq!(*log.borrow(), vec![7]);
    let ng = refcount_check(&mut || Some((7, 6)), 3, &mut |o| log.borrow_mut().push(o));
    assert!(!ng);
    assert!(!refcount_check(&mut || None, 3, &mut |_| {}));
}

#[test]
fn toggle_flag_writes_negation() {
    let mut g = ToggleGlobals { flag_a: 0, flag_b: 1 };
    let log = RefCell::new(Vec::new());
    toggle_flag(&mut g, Some((1, 55)), 77, &mut |t, v| log.borrow_mut().push((t, v)));
    assert_eq!(g.flag_a, 1); // b = (旧値==0) = true
    assert_eq!(*log.borrow(), vec![(55, false)]); // !b を書く
    assert_eq!(g.flag_b, 0); // !b
    // フラグなしなら既定対象へ。
    let mut g2 = ToggleGlobals { flag_a: 1, flag_b: 0 };
    toggle_flag(&mut g2, Some((0, 55)), 77, &mut |t, v| log.borrow_mut().push((t, v)));
    assert_eq!(log.borrow()[1], (77, true));
}

#[test]
fn singleton_creates_once() {
    let mut slot = 0u32;
    let calls = std::cell::RefCell::new(0);
    let mut create = || {
        *calls.borrow_mut() += 1;
        42
    };
    assert_eq!(singleton_get(&mut slot, &mut create), 42);
    // 本体はスロットへ書き戻さないため、スロットが埋まるまでは毎回生成側へ行く。
    assert_eq!(singleton_get(&mut slot, &mut create), 42);
    assert_eq!(*calls.borrow(), 2);
    slot = 42;
    assert_eq!(singleton_get(&mut slot, &mut create), 42);
    assert_eq!(*calls.borrow(), 2);
}

#[test]
fn grid_contains_scans() {
    assert!(grid_contains(&[1, 2, 3], 2));
    assert!(!grid_contains(&[1, 2, 3], 9));
}

#[test]
fn spawn_requires_type_0x33() {
    let mut create = |_: u32, _: [f32; 3], _: f32, _: f32| 88u32;
    let mut look = |_: i32, _: i32| 66u32;
    // 型違いは生成しない。
    assert_eq!(spawn_form(Some(0x10), true, [4096.0, 8192.0, 0.0], [0.1, 0.2], 5, &mut look, &mut create), 0);
    // 型一致+world ありなら world からセルを引き直して生成。
    assert_eq!(spawn_form(Some(0x33), true, [4096.0, 8192.0, 0.0], [0.1, 0.2], 5, &mut look, &mut create), 88);
    // セルが無ければ生成しない。
    assert_eq!(spawn_form(Some(0x33), false, [0.0, 0.0, 0.0], [0.0, 0.0], 0, &mut look, &mut create), 0);
}

#[test]
fn copy_globals_order_values() {
    let src = FloatGlobals { a: 1.0, b: 2.0, c: 3.0 };
    let mut dst = FloatGlobals::default();
    let mut out = [0.0f32; 7];
    copy_globals(&src, &mut out);
    assert_eq!(out, [1.0, 2.0, 3.0, 3.0, 3.0, 3.0, 3.0]);
    let _ = &mut dst;
    let _ = &src;
}

#[test]
fn cleanup_entries_drains_then_frees() {
    let log = RefCell::new(Vec::new());
    let counts = RefCell::new(vec![2i32]);
    cleanup_entries(
        &[10, 0, 20],
        &mut |id| if id == 10 { counts.borrow()[0] as u32 } else { 0 },
        &mut |id| {
            log.borrow_mut().push(format!("proc{id}"));
            if id == 10 {
                counts.borrow_mut()[0] -= 1;
            }
        },
        &mut |id| log.borrow_mut().push(format!("free{id}")),
        999,
        3,
        &mut |i| log.borrow_mut().push(format!("rel{i}")),
    );
    assert_eq!(
        *log.borrow(),
        vec!["proc10", "proc10", "free10", "free20", "free999", "rel3"]
    );
}

#[test]
fn clear_flag_then_dispatch() {
    let mut flag = 7i32;
    let log = RefCell::new(Vec::new());
    clear_flag_dispatch(&mut flag, 0, &mut |_| log.borrow_mut().push("child"), &mut || log.borrow_mut().push("other"));
    assert_eq!(flag, 0);
    assert_eq!(*log.borrow(), vec!["other"]);
}

#[test]
fn tls_dispatch_flow() {
    let log = RefCell::new(Vec::new());
    tls_dispatch(
        &mut || 0,
        &mut || 50,
        &mut |ctx, a, b, c| {
            log.borrow_mut().push((ctx, a, b, c));
            60
        },
        &mut |ctx, r| log.borrow_mut().push((ctx, r, 0, 0)),
        1,
        2,
    );
    assert_eq!(*log.borrow(), vec![(50, 1, 1, 2), (50, 60, 0, 0)]);
}
