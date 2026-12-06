//! B139 バンドルのテスト。期待値は実装前に原典本体・台帳トレースだけから作成した。
use fo3_gamebryo_core::b139_a::*;
use fo3_gamebryo_core::b139_b::*;
use std::cell::RefCell;

#[test]
fn set_value_only_when_enabled_and_state_present() {
    let mut st = ValueState { value: 1.0 };
    set_value_006139f0(1, Some(&mut st), 2.5);
    assert_eq!(st.value, 2.5);
    set_value_006139f0(0, Some(&mut st), 9.0);
    assert_eq!(st.value, 2.5);
    set_value_006139f0(1, None, 9.0); // null state: no-op, no panic
}

#[test]
fn entries_mark_bounds() {
    let mut e = Entries0061dd00 { entries: [0; 29] };
    e.entries[3] = 0b101;
    assert!(entries_mark_0061dd00(&mut e, 3));
    assert_eq!(e.entries[3], 0b110);
    assert!(entries_mark_0061dd00(&mut e, 28));
    assert!(!entries_mark_0061dd00(&mut e, 29));
}

#[test]
fn owner_init_comparisons() {
    let o = owner_init_00602020(300, 200, 250, 7, 8, 9);
    assert_eq!(o.value, 44); // (unsigned char)300
    assert!(o.at_least);
    assert!(o.greater);
    assert_eq!((o.a, o.b, o.c), (7, 8, 9));
    assert!(!o.zero);
    let o2 = owner_init_00602020(100, 200, 250, 0, 0, 0);
    assert!(!o2.at_least && !o2.greater);
}

#[test]
fn flee_ctor_sets_128() {
    assert_eq!(flee_request_new_00602d70().unk_b0, 128.0);
}

#[test]
fn alloc_sizes_multiply() {
    assert_eq!(alloc48_00605c60(3, |n| n as usize), 144);
    assert_eq!(alloc60_00605ca0(2, |n| n as usize), 120);
    assert_eq!(realloc48_00605c80(11, 2, |_p, n| n as usize), 96);
    assert_eq!(realloc60_00605cc0(11, 2, |_p, n| n as usize), 120);
}

#[test]
fn query_global_flag() {
    assert!(!query_006193a0(None));
    assert!(!query_006193a0(Some(&QueryState { enabled: false, value: true })));
    assert!(query_006193a0(Some(&QueryState { enabled: true, value: true })));
    assert!(!query_006193a0(Some(&QueryState { enabled: true, value: false })));
}

#[test]
fn cleanup_sets_table_and_frees_only_when_present() {
    let freed = RefCell::new(Vec::new());
    let mut o = CleanupObject { table: 0, storage: 55 };
    cleanup_00611940(&mut o, 777, |p| freed.borrow_mut().push(p));
    assert_eq!(o.table, 777);
    assert_eq!(*freed.borrow(), vec![55]);
    let mut o2 = CleanupObject { table: 0, storage: 0 };
    cleanup_00611940(&mut o2, 777, |p| freed.borrow_mut().push(p));
    assert_eq!(*freed.borrow(), vec![55]);
}

#[test]
fn flags_set_only_when_clear_and_check_passes() {
    let mut f = FlagsObject { flags: 0 };
    flags_apply_006102c0(&mut f, |arg| {
        assert_eq!(arg, 0);
        true
    });
    assert_eq!(f.flags, 1);
    let mut f2 = FlagsObject { flags: 0 };
    flags_apply_006102c0(&mut f2, |_| false);
    assert_eq!(f2.flags, 0);
    let mut f3 = FlagsObject { flags: 1 };
    flags_apply_006102c0(&mut f3, |_| panic!("must not be called"));
    assert_eq!(f3.flags, 1);
}

#[test]
fn copy_pair_stores_then_calls_and_returns_output() {
    let mut o = PairOwner { first: [0; 6], second: [0; 6] };
    let a = [1, 2, 3, 4, 5, 6];
    let b = [6, 5, 4, 3, 2, 1];
    let seen = RefCell::new((false, [0; 6], [0; 6]));
    let out = copy_pair_00605ce0(&mut o, 4242, &a, &b, |output, x, y| {
        *seen.borrow_mut() = (output == 4242, *x, *y);
    });
    assert_eq!(out, 4242);
    assert_eq!(o.first, a);
    assert_eq!(o.second, b);
    assert_eq!(*seen.borrow(), (true, a, b));
}

#[test]
fn release_records_decrements_and_destroys_at_zero() {
    let destroyed = RefCell::new(Vec::new());
    let mut r1 = RefObj { id: 1, references: 2 };
    let mut r2 = RefObj { id: 2, references: 1 };
    {
        let mut recs: Vec<Option<&mut RefObj>> = vec![Some(&mut r1), None, Some(&mut r2)];
        release_records_006121c0(&mut recs, |r| destroyed.borrow_mut().push(r.id));
    }
    assert_eq!(r1.references, 1);
    assert_eq!(r2.references, 0);
    assert_eq!(*destroyed.borrow(), vec![2]);
}

#[test]
fn describe_functions_return_true_and_pass_fields() {
    let got = RefCell::new((0, 0, 0));
    let o = DescribeOwner { f34: 10, f38: 20, f3c: 30, f40: 40 };
    assert!(describe_006138b0(&o, |x, y, z| *got.borrow_mut() = (x, y, z)));
    assert_eq!(*got.borrow(), (10, 20, 30));
    assert!(describe_00611910(&o, |x, y, z| *got.borrow_mut() = (x, y, z)));
    assert_eq!(*got.borrow(), (20, 30, 40));
    let t = LodTask { block_x: 1, block_y: 2, level: 3 };
    assert!(describe_00610450(&t, |x, y, z| *got.borrow_mut() = (x, y, z)));
    assert_eq!(*got.borrow(), (1, 2, 3));
}

#[test]
fn unselect_clears_item_and_indexed_item() {
    let mut items = vec![
        Item00611ec0 { index: 1, selected: true },
        Item00611ec0 { index: 0, selected: true },
    ];
    unselect_00611ec0(&mut items, 7, |_key| Some(0usize));
    assert!(!items[0].selected);
    assert!(!items[1].selected);
    let mut items2 = vec![Item00611ec0 { index: 0, selected: true }];
    unselect_00611ec0(&mut items2, 7, |_key| None);
    assert!(items2[0].selected);
}

#[test]
fn clear_global_zeroes_only_unskipped_present() {
    let mut v1 = 5u32;
    let mut v2 = 6u32;
    let mut v3 = 7u32;
    {
        let mut nodes: Vec<Option<ClearItem>> = vec![
            Some(ClearItem { skipped: false, target: Some(&mut v1) }),
            None,
            Some(ClearItem { skipped: true, target: Some(&mut v2) }),
            Some(ClearItem { skipped: false, target: None }),
            Some(ClearItem { skipped: false, target: Some(&mut v3) }),
        ];
        clear_global_entries_00610520(&mut nodes);
    }
    assert_eq!((v1, v2, v3), (0, 6, 0));
}

#[test]
fn owner_clear_order_and_active() {
    let log = RefCell::new(Vec::new());
    let mut o = ClearOwner {
        first: Some(1),
        second: Some(2),
        third: Some(3),
        fourth: Some(4),
        active: true,
    };
    owner_clear_00611370(
        &mut o,
        |what, v| log.borrow_mut().push((what, v)),
        |v| log.borrow_mut().push(("reset", v)),
    );
    // detach order: second, first, third; resets: second, first, third, fourth
    let l = log.borrow();
    let detaches: Vec<i32> = l.iter().filter(|(w, _)| *w == "detach").map(|(_, v)| *v).collect();
    let resets: Vec<i32> = l.iter().filter(|(w, _)| *w == "reset").map(|(_, v)| *v).collect();
    assert_eq!(detaches, vec![2, 1, 3]);
    assert_eq!(resets, vec![2, 1, 3, 4]);
    assert!(!o.active);
    assert_eq!((o.first, o.second, o.third, o.fourth), (None, None, None, None));
    // neither first nor second: only active=false
    let mut o2 = ClearOwner { first: None, second: None, third: Some(3), fourth: None, active: true };
    owner_clear_00611370(&mut o2, |_, _| panic!("no detach"), |_| panic!("no reset"));
    assert!(!o2.active);
    assert_eq!(o2.third, Some(3));
}
