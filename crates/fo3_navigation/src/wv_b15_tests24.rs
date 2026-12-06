use crate::wv_b15_m24::*;
use std::cell::Cell;

#[test]
fn broadcast() {
    let mut ev = vec![];
    let (ok, fraction) = broadcast_input(&[(5, 2), (6, 3)], 3, 1, &|key, _| {
        if key == 5 { vec![100, 101] } else { vec![] }
    }, &mut ev);
    assert!(ok);
    assert_eq!(fraction, 0.75);
    assert_eq!(
        ev,
        vec![
            ("lock", 0),
            ("item_ref", 5),
            ("handle_input", 100),
            ("handle_input", 101),
            ("item_unref", 5),
            ("item_ref", 6),
            ("item_unref", 6),
            ("unlock", 0),
        ]
    );
    let mut ev = vec![];
    let (_, fraction) = broadcast_input(&[], 0, 0, &|_, _| vec![], &mut ev);
    assert_eq!(fraction, 1.0);
}

#[test]
fn dispatch() {
    let mut ev = vec![];
    assert_eq!(path_build_dispatch(false, false, &|| panic!("no classify"), &|| false, &|| 9, &|| 9, &|| Some(1), &mut ev), 1);
    assert_eq!(ev, vec!["store_start", "append_goal"]);
    let mut ev = vec![];
    assert_eq!(path_build_dispatch(false, false, &|| 0, &|| false, &|| 9, &|| 9, &|| None, &mut ev), 2);
    let mut ev = vec![];
    assert_eq!(path_build_dispatch(true, false, &|| 0, &|| false, &|| 9, &|| 9, &|| None, &mut ev), 2);
    let mut ev = vec![];
    assert_eq!(path_build_dispatch(true, false, &|| 1, &|| false, &|| 9, &|| 9, &|| None, &mut ev), 1);
    // async path: poll 0, 0, 1
    let polls = Cell::new(0);
    let mut ev = vec![];
    let r = path_build_dispatch(true, true, &|| 2, &|| false, &|| 9, &|| {
        let n = polls.get();
        polls.set(n + 1);
        if n < 2 { 0 } else { 1 }
    }, &|| None, &mut ev);
    assert_eq!(r, 1);
    assert_eq!(ev, vec!["copy_goal", "type_full", "copy_doors", "copy_output"]);
    // manager thread direct
    let mut ev = vec![];
    assert_eq!(path_build_dispatch(true, false, &|| 2, &|| true, &|| 42, &|| 9, &|| None, &mut ev), 42);
}

#[test]
fn register() {
    let mut ev = vec![];
    register_input(false, 5, false, 9, &|_| panic!("no holders"), &mut ev);
    assert!(ev.is_empty());
    let mut ev = vec![];
    register_input(true, 5, false, 9, &|id| {
        assert_eq!(id, 5);
        Some(vec![1, 2])
    }, &mut ev);
    assert_eq!(ev, vec![("list_add", 5), ("process_holder", 1), ("process_holder", 2), ("mark_id", 9)]);
    let mut ev = vec![];
    register_input(true, 5, true, 9, &|_| panic!("no holders"), &mut ev);
    assert_eq!(ev, vec![("list_add", 5)]);
}

#[test]
fn debug_box() {
    let mut ev = vec![];
    let g = build_debug_box([0.0, 0.0, 0.0], [1.0, 2.0, 3.0], &|corners, color| {
        assert_eq!(color, [1.0, 0.0, 1.0, 0.5]);
        assert_eq!(corners[0], [0.0, 2.0, 3.0]); // corner 7 first
        assert_eq!(corners[7], [0.0, 0.0, 0.0]); // corner 0 last
        55
    }, &mut ev);
    assert_eq!(g, 55);
    assert_eq!(ev, vec![("set_translate", 55), ("set_rotate", 55), ("store_geometry", 55)]);
}

#[test]
fn drain() {
    let mut ev = vec![];
    drain_map(&[1, 2], true, &mut ev);
    assert_eq!(ev, vec![("submit_value", 1), ("submit_value", 2), ("clear_map", 0)]);
    let mut ev = vec![];
    drain_map(&[1], false, &mut ev);
    assert_eq!(ev, vec![("lock", 0), ("array_add", 1), ("unlock", 0), ("release_value", 1), ("clear_map", 0)]);
}

#[test]
fn search_disp() {
    let mut ev = vec![];
    assert!(search_dispatch(true, false, 200.0, &[(10, 1), (20, 2)], &|| true, &|| panic!("b"), &|| panic!("c"), &mut ev));
    assert_eq!(ev, vec![("list_entry", 11), ("list_entry", 22)]);
    let mut ev = vec![];
    assert!(search_dispatch(true, true, 100.0, &[], &|| panic!("a"), &|| true, &|| panic!("c"), &mut ev));
    let mut ev = vec![];
    assert!(!search_dispatch(false, false, 0.0, &[], &|| panic!("a"), &|| panic!("b"), &|| false, &mut ev));
}

#[test]
fn collect() {
    let leaf = |t: Option<Option<u32>>| CollectNode { item_type: t, children: vec![] };
    let tree = CollectNode {
        item_type: Some(Some(0x80 | 4)), // masked to 4
        children: vec![leaf(Some(Some(3))), leaf(Some(None)), leaf(Some(Some(28))), leaf(None)],
    };
    let mut ev = vec![];
    assert!(collect_typed_records(&tree, &mut ev));
    // root (4) and child 28 produce records; type 3 and untyped do not
    assert_eq!(ev.len(), 8);
    assert_eq!(ev.iter().filter(|e| **e == "create_record").count(), 2);
}

#[test]
fn wrapper() {
    let mut ev = vec![];
    assert!(build_wrapper(&|| true, &mut ev));
    assert_eq!(ev, vec!["enter_scope", "reset_output", "reserve_vertices", "reserve_triangles", "store_start", "store_end"]);
    let mut ev = vec![];
    assert!(!build_wrapper(&|| false, &mut ev));
    assert_eq!(ev.len(), 4);
}
