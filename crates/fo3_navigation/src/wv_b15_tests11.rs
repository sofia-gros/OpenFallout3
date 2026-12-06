use crate::wv_b15_m11::*;

#[test]
fn prune() {
    let mut ev = vec![];
    let (retained, count) = prune_deleted(&[1, 2, 3, 4], &[2, 4], &mut ev);
    assert_eq!(retained, vec![4, 2]); // retained chain is prepended
    assert_eq!(count, 2);
    assert_eq!(
        ev,
        vec![
            ("context_enter", 6),
            ("free_node", 1),
            ("free_node", 3),
            ("free_keep", 0),
            ("context_exit", 0),
        ]
    );
}

#[test]
fn path_build() {
    let mut ev = vec![];
    assert_eq!(build_path(0, &|| panic!("x"), &|| 9, &|| 1, &mut ev), 2);
    assert!(ev.is_empty());
    let mut ev = vec![];
    assert_eq!(build_path(1, &|| true, &|| 7, &|| panic!("no search"), &mut ev), 7);
    let mut ev = vec![];
    assert_eq!(build_path(1, &|| false, &|| 9, &|| 1, &mut ev), 1);
    assert_eq!(
        ev,
        vec![
            "request_create",
            "copy_start",
            "copy_goal",
            "result_create",
            "search_create",
            "move_path_out",
            "search_destroy",
            "result_destroy",
            "request_destroy",
        ]
    );
    let mut ev = vec![];
    assert_eq!(build_path(1, &|| false, &|| 9, &|| 0, &mut ev), 2);
    assert!(!ev.contains(&"move_path_out"));
}

#[test]
fn get_create() {
    let mut ev = vec![];
    assert_eq!(get_or_create(5, &|_| Some(9), &|_| panic!("no alloc"), &|_| None, &mut ev), Some(9));
    assert!(ev.is_empty());
    let mut ev = vec![];
    assert_eq!(get_or_create(5, &|_| None, &|n| Some(n as u64), &|m| Some(m + 1), &mut ev), Some(89));
    assert_eq!(ev, vec![("allocate", 88), ("insert", 5)]);
    // allocation fails: insert still runs with none
    let mut ev = vec![];
    assert_eq!(get_or_create(5, &|_| None, &|_| None, &|_| panic!("no construct"), &mut ev), None);
    assert_eq!(ev, vec![("insert", 5)]);
}

#[test]
fn update_and_groups() {
    let mut ev = vec![];
    assert_eq!(locked_update(2.5, &|_| true, &mut ev), 2.5);
    assert_eq!(
        ev,
        vec!["lock", "set_field", "construct_result", "apply_result", "destroy_result", "unlock"]
    );
    let mut ev = vec![];
    assert_eq!(locked_update(2.5, &|_| false, &mut ev), 0.0);

    let mut ev = vec![];
    process_groups(&[vec![1, 2], vec![3]], &mut ev);
    assert_eq!(
        ev,
        vec![
            ("inc_item", 1),
            ("process_item", 1),
            ("dec_item", 1),
            ("inc_item", 2),
            ("process_item", 2),
            ("dec_item", 2),
            ("release_group", 0),
            ("inc_item", 3),
            ("process_item", 3),
            ("dec_item", 3),
            ("release_group", 0),
        ]
    );
}

#[test]
fn resize_elems() {
    let alloc = |n: u32| n as u64;
    let mut a = ElemArray::default();
    let mut ev = vec![];
    resize_elements(&mut a, 0, true, &alloc, &mut ev);
    assert_eq!(ev, vec![("clear", 1)]);
    // grow from zero capacity
    let mut ev = vec![];
    resize_elements(&mut a, 4, false, &alloc, &mut ev);
    assert_eq!(ev, vec![("allocate", 4), ("construct", 4)]);
    assert_eq!((a.size, a.capacity), (4, 4));
    // grow within capacity: construct only
    let mut ev = vec![];
    a.size = 2;
    resize_elements(&mut a, 3, false, &alloc, &mut ev);
    assert_eq!(ev, vec![("construct", 1)]);
    // shrink with flag into quarter: reserve down (cap 4, index 1 <= 1)
    let mut ev = vec![];
    resize_elements(&mut a, 1, true, &alloc, &mut ev);
    assert_eq!(ev, vec![("destroy", 2), ("reserve", 1)]);
    assert_eq!(a.capacity, 1);
    // grow past capacity with existing capacity: reserve
    let mut ev = vec![];
    resize_elements(&mut a, 5, false, &alloc, &mut ev);
    assert_eq!(ev, vec![("reserve", 5), ("construct", 4)]);
}
