use crate::wv_b15_m7::*;
use std::cell::Cell;

#[test]
fn type_dispatch() {
    let mut ev = vec![];
    assert!(dispatch_by_type(3, &|t| t == 3, &mut ev));
    assert_eq!(ev, vec!["context_enter", "context_exit"]);
    let mut ev = vec![];
    assert!(!dispatch_by_type(1, &|_| panic!("no handler"), &mut ev));
    assert!(!dispatch_by_type(9, &|_| panic!("no handler"), &mut ev));
    assert!(dispatch_by_type(0, &|_| true, &mut ev));
    assert!(dispatch_by_type(8, &|_| true, &mut ev));
}

#[test]
fn flagged_process() {
    let p = |_: i32, _: i32| true;
    let s = |_: i32, _: i32| true;
    let mut ev = vec![];
    // unflagged entries run secondary only
    assert!(process_entries_flagged(&[ProcessEntry { flagged: false, a: 0, b: 0 }], false, &p, &s, &mut ev));
    // flagged pair with owner flag clear -> set_flag + false
    let two = [
        ProcessEntry { flagged: true, a: 0, b: 0 },
        ProcessEntry { flagged: true, a: 0, b: 0 },
    ];
    let mut ev = vec![];
    assert!(!process_entries_flagged(&two, false, &p, &s, &mut ev));
    assert_eq!(ev, vec!["set_flag"]);
    // with owner flag set: no set_flag, primary success continues
    let mut ev = vec![];
    assert!(process_entries_flagged(&two, true, &p, &s, &mut ev));
    assert!(ev.is_empty());
    // primary fails, owner flag clear -> false without secondary
    let secondary_called = Cell::new(false);
    let mut ev = vec![];
    let r = process_entries_flagged(
        &[ProcessEntry { flagged: true, a: 0, b: 0 }],
        false,
        &|_, _| false,
        &|_, _| {
            secondary_called.set(true);
            true
        },
        &mut ev,
    );
    assert!(!r);
    assert!(!secondary_called.get());
    // primary fails, owner flag set -> falls through to secondary
    let mut ev = vec![];
    let r = process_entries_flagged(
        &[ProcessEntry { flagged: true, a: 0, b: 0 }],
        true,
        &|_, _| false,
        &|_, _| true,
        &mut ev,
    );
    assert!(r);
    // secondary failure -> false
    let mut ev = vec![];
    assert!(!process_entries_flagged(
        &[ProcessEntry { flagged: false, a: 0, b: 0 }],
        true,
        &p,
        &|_, _| false,
        &mut ev
    ));
}

#[test]
fn point_query_paths() {
    let mut ev = vec![];
    let out = query_point([1.0, 2.0, 3.0], &|_| true, &|| true, &|| panic!("no gate"), &|| None, &|_, _| [0.0; 3], &mut ev);
    assert_eq!(out, Some([1.0, 2.0, 3.0]));
    assert_eq!(ev, vec!["context_enter", "construct_point", "context_exit"]);
    let mut ev = vec![];
    let out = query_point(
        [1.0, 2.0, 3.0],
        &|_| true,
        &|| false,
        &|| true,
        &|| Some((7, 2)),
        &|r, i| [r as f32, i as f32, 0.0],
        &mut ev,
    );
    assert_eq!(out, Some([7.0, 2.0, 0.0]));
    assert_eq!(ev, vec!["context_enter", "construct_point", "release_resource", "context_exit"]);
    let mut ev = vec![];
    let out = query_point([0.0; 3], &|_| false, &|| panic!("no accept"), &|| false, &|| None, &|_, _| [0.0; 3], &mut ev);
    assert_eq!(out, None);
}

#[test]
fn key_object_dispatch() {
    assert!(!dispatch_by_key_object(None, 0, &|_| true, &|| true));
    assert!(!dispatch_by_key_object(Some(3), 0xffff, &|_| true, &|| true));
    assert!(dispatch_by_key_object(Some(3), 0, &|k| k == 3, &|| true));
}

#[test]
fn edge_pairing() {
    let e = |start, end, w08, w0a, f10| EdgeInit { start, end, word08: w08, word0a: w0a, field10: f10 };
    let edges = vec![
        e(1, 2, 0xffff, 0, 0),   // candidate via word08
        e(2, 3, 0, 0xffff, 0),   // candidate
        e(9, 9, 0, 0, 0),        // not candidate (word0a set)
    ];
    let mut ev = vec![];
    pair_edges(&edges, &|_, _| true, &|| Some(50), &mut ev);
    // pair (0,1): first.end == second.start -> (first.start, second.end) = (1, 3)
    assert_eq!(ev, vec![("construct_edge", 1, 3), ("add_edge", 50, 0)]);
    // helper rejects
    let mut ev = vec![];
    pair_edges(&edges, &|_, _| false, &|| Some(50), &mut ev);
    assert!(ev.is_empty());
    // allocation fails: add still runs with null
    let mut ev = vec![];
    pair_edges(&edges, &|_, _| true, &|| None, &mut ev);
    assert_eq!(ev, vec![("add_edge", 0, 0)]);
    // field10 in {1,3,4} blocks candidacy
    let edges2 = vec![e(1, 2, 0, 0xffff, 3), e(2, 3, 0, 0xffff, 0)];
    let mut ev = vec![];
    pair_edges(&edges2, &|_, _| true, &|| Some(1), &mut ev);
    assert!(ev.is_empty());
}

#[test]
fn holder_scan() {
    assert!(!scan_holder(0, &[0], &|| 1, &|_| true));
    // positive flags skip the member call
    let called = Cell::new(0);
    let r = scan_holder(1, &[1, 0, -1], &|| 3, &|i| {
        called.set(called.get() + 1);
        i == 2
    });
    assert!(r);
    assert_eq!(called.get(), 2);
    assert!(!scan_holder(1, &[1, 1], &|| 2, &|_| true));
}

#[test]
fn path_query_cases() {
    let mut ev = vec![];
    // flags 0: checks gate scores; combine fails -> false, finish not reached
    let finish_called = Cell::new(false);
    let r = path_query(
        0,
        &|| true,
        &|| 10,
        &|| false,
        &|| panic!("no second score"),
        &|a, b| {
            assert_eq!((a, b), (10, 0));
            false
        },
        &|_| {
            finish_called.set(true);
            true
        },
        &mut ev,
    );
    assert!(!r);
    assert!(!finish_called.get());
    assert_eq!(ev, vec!["reset_first", "reset_second"]);
    // flags nonzero: checks run, scores not; finish decides
    let mut ev = vec![];
    let r = path_query(4, &|| true, &|| panic!("no score"), &|| true, &|| panic!("no score"), &|_, _| panic!("no combine"), &|i| i == 0, &mut ev);
    assert!(r);
}
