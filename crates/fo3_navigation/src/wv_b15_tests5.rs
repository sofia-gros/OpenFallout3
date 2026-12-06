use crate::wv_b15_m4::PathingLocation;
use crate::wv_b15_m5::*;
use std::cell::RefCell;

#[test]
fn append() {
    let (mut s, mut c) = (0u32, 0u32);
    let mut ev = vec![];
    assert_eq!(append_element(&mut s, &mut c, &mut ev), 0);
    assert_eq!(
        ev,
        vec![("construct_local", 0), ("check_local", 0), ("allocate", 4), ("place_element", 0)]
    );
}

#[test]
fn shape_query() {
    let mut ev = vec![];
    assert!(!query_shape(None, 0, [0.0; 3], 1.0, &|_| true, &mut ev));
    assert!(!query_shape(Some(0), 0, [0.0; 3], 1.0, &|_| true, &mut ev));
    assert!(!query_shape(Some(1), 0xffff, [0.0; 3], 1.0, &|_| true, &mut ev));
    assert!(query_shape(Some(1), 0, [0.0; 3], 0.0, &|_| panic!("no probe"), &mut ev));
    let probes = RefCell::new(vec![]);
    let ok = query_shape(Some(1), 0, [10.0, 20.0, 30.0], 2.0, &|v| {
        probes.borrow_mut().push(v);
        true
    }, &mut ev);
    assert!(ok);
    assert_eq!(
        *probes.borrow(),
        vec![
            [8.0, 20.0, 30.0],
            [12.0, 20.0, 30.0],
            [10.0, 18.0, 30.0],
            [10.0, 22.0, 30.0],
        ]
    );
    // second probe fails -> stops
    let probes = RefCell::new(vec![]);
    let ok = query_shape(Some(1), 0, [0.0; 3], 1.0, &|v| {
        probes.borrow_mut().push(v);
        probes.borrow().len() < 2
    }, &mut ev);
    assert!(!ok);
    assert_eq!(probes.borrow().len(), 2);
}

#[test]
fn entry_flags() {
    assert!(entry_allowed(0, 0));
    assert!(!entry_allowed(1 << 9, 0));
    assert!(entry_allowed(1 << 4, 0));
    assert!(!entry_allowed(1 << 4, 1));
    assert!(!entry_allowed(1 << 31, 0));
    assert!(!entry_allowed(1 << 12, 0));
    assert!(entry_allowed(0x0dff, 0)); // bit 9 clear, bit 12 clear (bit 4 set but owner byte clear)
}

#[test]
fn pooled_ctor() {
    let a = construct_pooled_array(3, 1, None, 77, &|n| n as u64);
    assert_eq!(a.pool, 77);
    assert_eq!(a.data, Some(3));
    assert_eq!((a.size, a.capacity), (1, 3));
    let a = construct_pooled_array(0, 0, Some(5), 77, &|n| n as u64);
    assert_eq!(a.pool, 5);
    assert_eq!(a.data, None);
}

#[test]
fn process_and_collect() {
    let mut ev = vec![];
    assert!(!process_entries(3, &|| None, &|_| vec![], &|_| true, &mut ev));
    let called = RefCell::new(vec![]);
    let r = process_entries(
        3,
        &|| Some(0),
        &|_| vec![0, 5, 2, 1],
        &|i| {
            called.borrow_mut().push(i);
            i == 2
        },
        &mut ev,
    );
    assert!(r);
    assert_eq!(*called.borrow(), vec![0, 2, 1]); // index 5 out of range, loop continues after true
    assert_eq!(ev, vec!["release_retained"]);

    let mut sink = vec![];
    let ok = collect_items(
        Some(9),
        &[Some(1), None, Some(2)],
        &|g| if g == 9 { Some(2) } else { Some(1) },
        &|g, i| g * 100 + i as u64,
        &mut sink,
    );
    assert!(ok);
    assert_eq!(sink, vec![900, 901]);
    let mut sink = vec![];
    collect_items(None, &[Some(1), None, Some(2)], &|g| if g == 1 { None } else { Some(2) }, &|g, i| g * 100 + i as u64, &mut sink);
    assert_eq!(sink, vec![200, 201]);
}

#[test]
fn ensure_call() {
    let mut ev = vec![];
    assert_eq!(ensure_and_call(None, 0, None, &|_| None, &|_| 5, &mut ev), 0);
    let mut arr = EnsureArray { field08: 0x30, field0c: 0x10 };
    let r = ensure_and_call(Some(7), 0, Some(&mut arr), &|_| None, &|p| p as i32, &mut ev);
    assert_eq!(r, 7);
    assert_eq!(arr.field08, 0x20);
    assert_eq!(arr.field0c, 0x20);
    assert_eq!(ev, vec![("reserve", 0x20)]);
    // resolved path
    let mut arr = EnsureArray { field08: 1, field0c: 0x20 };
    let mut ev = vec![];
    let r = ensure_and_call(Some(7), 0x41, Some(&mut arr), &|t| Some(t + 1), &|p| p as i32, &mut ev);
    assert_eq!(r, 8);
    assert!(ev.is_empty());
    // resolve to null
    let mut arr = EnsureArray { field08: 1, field0c: 0x20 };
    let r = ensure_and_call(Some(7), 0x41, Some(&mut arr), &|_| None, &|_| 5, &mut ev);
    assert_eq!(r, 0);
}

#[test]
fn copy_ctor() {
    let other = PathingLocation { position: [1.0, 2.0, 3.0], flags: 9, ..Default::default() };
    let mut ev = vec![];
    let copy = copy_construct(&other, &mut ev);
    assert_eq!(copy, other);
    assert_eq!(ev, vec!["install_vtable"]);
}
