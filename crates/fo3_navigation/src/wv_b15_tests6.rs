use crate::wv_b15_m1::TokenLists;
use crate::wv_b15_m6::*;
use std::cell::Cell;

#[test]
fn insert_float_cases() {
    // append path
    let mut a = FloatArray { data: vec![1.0, 2.0], capacity: 2 };
    let mut ev = vec![];
    insert_float(&mut a, 2, 3.0, &mut ev);
    assert_eq!(a.data, vec![1.0, 2.0, 3.0]);
    assert_eq!(a.capacity, 4);
    assert_eq!(ev, vec![("resize", 4)]);
    // middle insert with room: shift only
    let mut ev = vec![];
    insert_float(&mut a, 1, 9.0, &mut ev);
    assert_eq!(a.data, vec![1.0, 9.0, 2.0, 3.0]);
    assert_eq!(ev, vec![("shift_tail", 2), ("store", 1)]);
    // middle insert full: reallocate
    let mut ev = vec![];
    insert_float(&mut a, 0, 7.0, &mut ev);
    assert_eq!(a.data, vec![7.0, 1.0, 9.0, 2.0, 3.0]);
    assert_eq!(a.capacity, 8);
    assert_eq!(
        ev,
        vec![("allocate", 8), ("copy_head", 0), ("copy_tail", 4), ("deallocate", 0), ("store", 0)]
    );
}

#[test]
fn obstacle_collect() {
    let (mut mesh, mut mc) = (vec![], 0u32);
    let (mut undo, mut uc) = (vec![], 0u32);
    let mut ev = vec![];
    let verts = [(true, 5u16), (false, 6), (true, 7)];
    collect_obstacle_vertices(&verts, &mut mesh, &mut mc, &mut undo, &mut uc, &mut ev);
    assert_eq!(mesh, vec![5, 7]);
    assert_eq!(undo, vec![5, 7]);
    assert_eq!(ev, vec![("allocate", 4), ("allocate", 4)]);
    // growth at capacity: 1024 boundary doubles, 1025 adds
    let mut buf: Vec<u16> = (0..1024).collect();
    let mut cap = 1024u32;
    let mut ev = vec![];
    append_u16(&mut buf, &mut cap, 1, &mut ev);
    assert_eq!(cap, 2048);
    let mut buf: Vec<u16> = (0..1025).collect();
    let mut cap = 1025u32;
    let mut ev = vec![];
    append_u16(&mut buf, &mut cap, 1, &mut ev);
    assert_eq!(cap, 2049);
}

#[test]
fn box_test() {
    let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(point_in_box([0.0, 0.0, 0.0], [0.0; 3], identity, [-1.0; 3], [1.0; 3], 2.0, 2.0));
    assert!(!point_in_box([0.0, 0.0, 3.0], [0.0; 3], identity, [-1.0; 3], [1.0; 3], 2.0, 2.0));
    assert!(!point_in_box([5.0, 0.0, 0.0], [0.0; 3], identity, [-1.0; 3], [1.0; 3], 2.0, 2.0));
    assert!(!point_in_box([0.0, -5.0, 0.0], [0.0; 3], identity, [-1.0; 3], [1.0; 3], 2.0, 2.0));
    // z below -c
    assert!(!point_in_box([0.0, 0.0, -2.5], [0.0; 3], identity, [-9.0; 3], [9.0; 3], 2.0, 2.0));
}

#[test]
fn remove_shrink() {
    // no shrink flag: in-place
    let mut a = RemovableArray { data: vec![1, 2, 3], capacity: 12 };
    let mut ev = vec![];
    remove_at_shrink(&mut a, 0, false, &mut ev);
    assert_eq!(a.data, vec![2, 3]);
    assert_eq!(ev, vec![("destroy", 0), ("shift", 2)]);
    // shrink flag but count too large: 3 <= 12>>2=3 -> shrink actually applies
    let mut a = RemovableArray { data: vec![1, 2, 3], capacity: 12 };
    let mut ev = vec![];
    remove_at_shrink(&mut a, 1, true, &mut ev);
    assert_eq!(a.data, vec![1, 3]);
    assert_eq!(a.capacity, 6);
    assert_eq!(
        ev,
        vec![("allocate", 6), ("copy_head", 1), ("destroy", 1), ("copy_tail", 2), ("free", 0)]
    );
    // shrink flag, count above quarter: in-place
    let mut a = RemovableArray { data: vec![1, 2, 3, 4], capacity: 12 };
    let mut ev = vec![];
    remove_at_shrink(&mut a, 0, true, &mut ev);
    assert_eq!(a.capacity, 12);
    assert_eq!(ev, vec![("destroy", 0), ("shift", 3)]);
    // large capacity branch: cap 0x900, count <= cap-0x800=0x100
    let mut a = RemovableArray { data: vec![1, 2], capacity: 0x900 };
    let mut ev = vec![];
    remove_at_shrink(&mut a, 0, true, &mut ev);
    assert_eq!(a.capacity, 0x500);
}

#[test]
fn spawn() {
    // preset wins, rng untouched
    let out = spawn_position(&|| Some([9.0, 9.0, 9.0]), &|| panic!("no rng"), 0.0, 1.0, [0.0; 3], &|| None, &|_, _| None);
    assert_eq!(out, [9.0, 9.0, 9.0]);
    // zero draws: angle 0, radius = min
    let draws = Cell::new(0);
    let out = spawn_position(
        &|| None,
        &|| {
            draws.set(draws.get() + 1);
            0
        },
        5.0,
        10.0,
        [1.0, 2.0, 3.0],
        &|| Some(1),
        &|_, _| Some(42.0),
    );
    assert_eq!(draws.get(), 2);
    assert_eq!(out, [6.0, 2.0, 42.0]);
    // no ground: z unchanged
    let out = spawn_position(&|| None, &|| 0, 5.0, 10.0, [1.0, 2.0, 3.0], &|| None, &|_, _| panic!("no query"));
    assert_eq!(out, [6.0, 2.0, 3.0]);
}

#[test]
fn queue_and_dual() {
    let mut ev = vec![];
    queue_push(None, 3, &|_| panic!("no tls"), &|| panic!("no create"), &mut ev);
    assert!(ev.is_empty());
    let mut ev = vec![];
    queue_push(Some(55), 3, &|_| Some(9), &|| panic!("no create"), &mut ev);
    assert_eq!(ev, vec![("get_state", 0), ("push", 55)]);
    let mut ev = vec![];
    queue_push(Some(55), 3, &|_| None, &|| 9, &mut ev);
    assert_eq!(ev, vec![("get_state", 0), ("create_list", 0), ("push", 55)]);

    let mut lists = TokenLists { list_a: vec![], list_b: vec![], list_c: vec![77] };
    let mut ev = vec![];
    process_input_dual(0x1c, &|| false, 10, 77, &|_| false, &|_| false, &mut lists, &mut ev);
    assert_eq!(ev, vec!["process_form", "remove_from_c", "add_to_b"]);
    assert!(lists.list_c.is_empty());
    assert_eq!(lists.list_b, vec![10]);
    // finds succeed: release event, no list changes
    let mut ev = vec![];
    process_input_dual(0x10, &|| true, 10, 77, &|_| true, &|_| true, &mut lists, &mut ev);
    assert_eq!(ev, vec!["release_result"]);
}
