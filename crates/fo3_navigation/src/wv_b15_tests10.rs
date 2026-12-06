use crate::wv_b15_m1::Lock;
use crate::wv_b15_m10::*;
use std::cell::Cell;

#[test]
fn retry_add() {
    let mut lock = Lock { owner: 1, count: 1 };
    let mut items = vec![];
    let (mut s, mut c) = (0u32, 0u32);
    let mut ev = vec![];
    let attempts = Cell::new(0);
    let ok = add_with_retry(
        &mut lock,
        &mut items,
        &mut s,
        &mut c,
        42,
        &|| {
            attempts.set(attempts.get() + 1);
            attempts.get() >= 3
        },
        &|_| -1,
        &mut ev,
    );
    assert!(ok);
    assert_eq!(items, vec![42]);
    assert_eq!(ev.iter().filter(|e| **e == "sleep").count(), 2);

    // always failing submit: 100 tries, value removed, false
    let mut lock = Lock { owner: 1, count: 1 };
    let mut items = vec![];
    let (mut s, mut c) = (0u32, 0u32);
    let mut ev = vec![];
    let ok = add_with_retry(&mut lock, &mut items, &mut s, &mut c, 42, &|| false, &|v| if v == 42 { 0 } else { -1 }, &mut ev);
    assert!(!ok);
    assert!(items.is_empty());
    assert_eq!(ev.iter().filter(|e| **e == "sleep").count(), 99);
    assert!(ev.contains(&"remove_found"));
}

#[test]
fn map_clear() {
    let mut ev = vec![];
    clear_map(&[Some(5), None, Some(6)], &mut ev);
    assert_eq!(
        ev,
        vec![
            ("lock", 0),
            ("destroy_item", 5),
            ("free_item", 5),
            ("destroy_item", 6),
            ("free_item", 6),
            ("clear_map", 0),
            ("unlock", 0),
        ]
    );
}

#[test]
fn rebuild() {
    let values = Cell::new(100u64);
    let next = || {
        let v = values.get();
        values.set(v + 1);
        v
    };
    let mut array = RebuildArray::default();
    let mut ev = vec![];
    rebuild_from_node(&mut array, 2, &next, &mut ev);
    assert_eq!(array.data, vec![(100, 0), (101, 1)]);
    assert_eq!(array.cached, Some(102));
    assert_eq!(array.capacity, 2);
    // cached and size matches -> no-op (value seam untouched)
    let mut ev = vec![];
    rebuild_from_node(&mut array, 2, &|| panic!("no value call"), &mut ev);
    assert!(ev.is_empty());
    // different count -> rebuild: size resets, reserve to 1
    let mut ev = vec![];
    rebuild_from_node(&mut array, 1, &next, &mut ev);
    assert_eq!(array.data, vec![(103, 0)]);
    assert_eq!(array.capacity, 1);
}

#[test]
fn reset() {
    let mut nodes = vec![
        ResetNode { next: Some(1), item: Some(9) },
        ResetNode { next: None, item: Some(8) },
    ];
    let mut head = Some(0);
    let mut ev = vec![];
    let tail = reset_owner(&mut nodes, &mut head, 3, false, &mut ev);
    assert_eq!(head, None);
    assert_eq!(tail, Some(usize::MAX));
    assert_eq!(nodes[0].item, None);
    assert_eq!(
        ev,
        vec![
            ("tag_enter", 6),
            ("delete_table", 3),
            ("delete_node", 0),
            ("delete_node", 1),
            ("create_node", 0),
            ("create_table", 3),
            ("tag_exit", 0),
        ]
    );
    // keep: no recreation
    let mut nodes = vec![ResetNode { next: None, item: None }];
    let mut head = Some(0);
    let mut ev = vec![];
    let tail = reset_owner(&mut nodes, &mut head, 0, true, &mut ev);
    assert_eq!(tail, None);
}

#[test]
fn height() {
    let mut ev = vec![];
    assert_eq!(height_query([1.0, 2.0, 3.0], 5.0, &|_| false, &|| panic!("x"), &|| None, &|_, _, _, _| None, &mut ev), (false, 3.0));
    let mut ev = vec![];
    let r = height_query(
        [1.0, 2.0, 3.0],
        5.0,
        &|_| true,
        &|| true,
        &|| Some((7, 1)),
        &|res, idx, pos, range| {
            assert_eq!((res, idx, pos, range), (7, 1, [1.0, 2.0, 3.0], 5.0));
            Some(9.5)
        },
        &mut ev,
    );
    assert_eq!(r, (true, 9.5));
    assert_eq!(ev, vec!["release_resource"]);
    // query fails -> fallback z, still releases
    let mut ev = vec![];
    let r = height_query([0.0, 0.0, 4.0], 5.0, &|_| true, &|| true, &|| Some((7, 1)), &|_, _, _, _| None, &mut ev);
    assert_eq!(r, (false, 4.0));
    assert_eq!(ev, vec!["release_resource"]);
}

#[test]
fn acquire() {
    assert_eq!(acquire_entry(None, 0, &|_| Some(1)), (false, None, None));
    assert_eq!(acquire_entry(Some((0, 9)), 0xffff, &|_| Some(1)), (false, None, None));
    assert_eq!(acquire_entry(Some((0x10, 9)), 3, &|_| Some(1)), (false, None, None));
    assert_eq!(acquire_entry(Some((0, 9)), 3, &|p| Some(p + 1)), (true, Some(10), Some(3)));
    assert_eq!(acquire_entry(Some((0, 9)), 3, &|_| None), (false, None, None));
}
