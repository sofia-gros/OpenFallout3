use crate::m1::*;

#[test]
fn locked_getters() {
    let mut lock = Lock { owner: 7, count: 2 };
    let mut ev = vec![];
    assert_eq!(locked_get_a(&mut lock, 42, &mut ev), 42);
    assert_eq!(lock.count, 1);
    assert_eq!(lock.owner, 7);
    assert_eq!(ev, vec!["lock"]);
    assert_eq!(locked_get_b(&mut lock, 9, &mut ev), 9);
    assert_eq!(lock.count, 0);
    assert_eq!(lock.owner, 0);
    assert_eq!(ev, vec!["lock", "lock", "release_owner"]);
}

#[test]
fn ref_assignment() {
    let dec = |c: &mut i32| {
        *c -= 1;
        *c
    };
    let inc = |c: &mut i32| *c += 1;
    let mut refs = vec![RefCell { count: 1, destroyed: false }, RefCell { count: 5, destroyed: false }];
    let mut targets = vec![RefCell { count: 1, destroyed: false }, RefCell { count: 2, destroyed: false }];
    let mut this = RefValue { first: Some(0), second: 1, third: 2, tail_target: Some(0) };
    let other = RefValue { first: Some(1), second: 3, third: 4, tail_target: Some(1) };
    let mut ev = vec![];
    assign_ref_value(&mut this, &other, &mut refs, &mut targets, &dec, &inc, &mut ev);
    assert!(refs[0].destroyed);
    assert_eq!(refs[1].count, 6);
    assert!(targets[0].destroyed);
    assert_eq!(targets[1].count, 3);
    assert_eq!((this.second, this.third), (3, 4));
    assert_eq!(ev, vec![("destroy_ref", 0), ("destroy_target_ref", 0)]);

    // same first: no count changes
    let mut ev = vec![];
    assign_ref_value(&mut this, &other, &mut refs, &mut targets, &dec, &inc, &mut ev);
    assert_eq!(refs[1].count, 6);
    assert!(ev.is_empty());
}

#[test]
fn guarded_clear_trace() {
    let mut buf = GuardedBuffer { vtable: "orig", data: Some(5), size: 3, capacity: 4 };
    let mut ev = vec![];
    guarded_clear(&mut buf, &mut ev);
    assert_eq!(ev, vec!["install_guard_vtable", "free_global", "install_base_vtable"]);
    assert_eq!(buf.vtable, "base_table");
    assert_eq!(buf.data, None);
    assert_eq!((buf.size, buf.capacity), (0, 0));

    let mut buf = GuardedBuffer { vtable: "orig", data: None, size: 0, capacity: 0 };
    let mut ev = vec![];
    guarded_clear(&mut buf, &mut ev);
    assert_eq!(ev, vec!["install_guard_vtable", "install_base_vtable"]);
}

#[test]
fn process_input_paths() {
    let mut lists = TokenLists { list_a: vec![10, 20], list_b: vec![], list_c: vec![] };
    let mut ev = vec![];
    process_input(0x1c, &|| false, 20, 77, &mut lists, &mut ev);
    assert_eq!(ev, vec!["process_form", "remove_from_a", "add_to_c"]);
    assert_eq!(lists.list_a, vec![10]);
    assert_eq!(lists.list_c, vec![77]);

    // contained in list_b -> remove there and return, no add
    let mut lists = TokenLists { list_a: vec![], list_b: vec![20], list_c: vec![] };
    let mut ev = vec![];
    process_input(0x1c, &|| true, 20, 77, &mut lists, &mut ev);
    assert_eq!(ev, vec!["remove_from_a", "remove_from_b"]);
    assert!(lists.list_c.is_empty());

    // id already in list_c -> no add event
    let mut lists = TokenLists { list_a: vec![], list_b: vec![], list_c: vec![77] };
    let mut ev = vec![];
    process_input(0x10, &|| false, 20, 77, &mut lists, &mut ev);
    assert_eq!(ev, vec!["remove_from_a"]);
}

#[test]
fn entry_range_and_reserve() {
    let mut ev = vec![];
    init_entry_range(0, &mut ev);
    assert!(ev.is_empty());
    init_entry_range(3, &mut ev);
    assert_eq!(ev, vec![0, 1, 2]);

    let alloc = |cap: u32| 1000 + cap as u64;
    // no data: capacity set
    let mut a = ArrayHeader::default();
    let mut ev = vec![];
    array_reserve(&mut a, 8, 0, &alloc, &mut ev);
    assert_eq!(a.capacity, 8);
    assert_eq!(a.data, Some(1008));
    // copy_count == capacity: reallocate, capacity unchanged
    let mut ev = vec![];
    array_reserve(&mut a, 16, 8, &alloc, &mut ev);
    assert_eq!(ev, vec![("reallocate", 16)]);
    assert_eq!(a.capacity, 8);
    assert_eq!(a.data, Some(1016));
    // otherwise: allocate + move + free, capacity unchanged
    let mut ev = vec![];
    array_reserve(&mut a, 32, 3, &alloc, &mut ev);
    assert_eq!(ev, vec![("allocate", 32), ("move", 3), ("free_old", 0)]);
    assert_eq!(a.capacity, 8);
}

#[test]
fn resource_init() {
    let mut ev = vec![];
    assert!(!init_resource(&|| false, &|| panic!("second check not reached"), &mut ev));
    assert!(!init_resource(&|| true, &|| false, &mut ev));
    assert!(ev.is_empty());
    assert!(init_resource(&|| true, &|| true, &mut ev));
    assert_eq!(ev, vec!["create_a", "create_b"]);
}
