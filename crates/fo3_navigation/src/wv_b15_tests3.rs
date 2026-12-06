use crate::wv_b15_m3::*;
use std::cell::Cell;

#[test]
fn fetch_and_attempt() {
    let mut ev = vec![];
    assert_eq!(fetch_vector(&|_| false, &|| panic!("no fetch"), &|_, _| [0; 3], &mut ev), None);
    let mut ev = vec![];
    assert_eq!(fetch_vector(&|_| true, &|| None, &|_, _| [0; 3], &mut ev), None);
    assert!(ev.is_empty());
    let mut ev = vec![];
    let out = fetch_vector(&|_| true, &|| Some((9, 3)), &|r, i| [r as i32, i, 0], &mut ev);
    assert_eq!(out, Some([9, 3, 0]));
    assert_eq!(ev, vec!["release_resource"]);

    let mut ev = vec![];
    assert_eq!(
        attempt_with_subjects(true, &|_| 1, &|_| 0, &|| panic!("no fetch"), &|_, _| panic!("no attempt"), &mut ev),
        0
    );
    assert_eq!(ev, vec!["copy_first"]);
    let mut ev = vec![];
    assert_eq!(
        attempt_with_subjects(false, &|_| 0, &|_| 0, &|| None, &|_, _| 9, &mut ev),
        1
    );
    // fetch fails -> index 65535, no resource
    let seen = Cell::new((false, 0));
    let r = attempt_with_subjects(false, &|_| 1, &|_| 1, &|| None, &|res, idx| {
        seen.set((res.is_some(), idx));
        7
    }, &mut ev);
    assert_eq!(r, 7);
    assert_eq!(seen.get(), (false, 65535));
    // fetch succeeds
    let r = attempt_with_subjects(false, &|_| 1, &|_| 1, &|| Some((5, 2)), &|res, idx| {
        assert_eq!((res, idx), (Some(5), 2));
        3
    }, &mut ev);
    assert_eq!(r, 3);
}

#[test]
fn serialize_descriptor_log() {
    let mut log = vec![];
    serialize_descriptor(Some(42), true, &mut log);
    assert_eq!(
        log,
        vec![
            ("write", 12),
            ("write_id", 42),
            ("write_ptr", 0),
            ("write_ptr", 0),
            ("write", 4),
            ("write", 2),
            ("write", 1),
            ("write_present", 1),
        ]
    );
    let mut log = vec![];
    serialize_descriptor(None, false, &mut log);
    assert_eq!(log[1], ("write_id", 0));
    assert_eq!(log[7], ("write_present", 0));
}

#[test]
fn source_init_family() {
    let get_calls = Cell::new(0);
    let get = || {
        get_calls.set(get_calls.get() + 1);
        100
    };
    // cast A resolves: one get call
    let init = init_from_source(&get, &|v| Some(v + 1), &|_| panic!("no cast b"), 77);
    assert_eq!(init.main_result, Some(101));
    assert_eq!(init.other_result, Some(0));
    assert_eq!(init.id_field, 77);
    assert_eq!(get_calls.get(), 1);
    // cast A fails: get called again for cast B
    let init = init_from_source(&get, &|_| None, &|v| Some(v + 2), 77);
    assert_eq!(init.main_result, None);
    assert_eq!(init.other_result, Some(102));
    assert_eq!(init.id_field, 0xdead_dead);
    assert_eq!(get_calls.get(), 3);

    let mut ev = vec![];
    let (_, flags, index) = init_record_a(&|| 1, &|_| Some(2), &|_| None, 5, &mut ev);
    assert_eq!((flags, index), (1, 0xffff));
    assert_eq!(ev, vec!["install_vtable"]);
    let (_, flags, _) = init_record_b(&|| 1, &|_| Some(2), &|_| None, 5, 0b100);
    assert_eq!(flags, 0b101);
    let mut ev = vec![];
    let (_, _, index) = init_record_c(&|| 1, &|_| None, &|_| Some(3), 5, 1234, &mut ev);
    assert_eq!(index, 1234);
}

#[test]
fn array_construction() {
    let alloc = |n: u32| 500 + n as u64;
    let mut ev = vec![];
    let a = construct_array_a(2, 5, None, 999, &alloc, &mut ev);
    assert_eq!(a.allocator, 999);
    assert_eq!(a.data, Some(505));
    assert_eq!((a.count, a.capacity), (5, 5));
    let mut ev = vec![];
    let a = construct_array_b(0, 0, Some(7), 999, &alloc, &mut ev);
    assert_eq!(a.allocator, 7);
    assert_eq!(a.data, None);
    assert_eq!((a.count, a.capacity), (0, 0));
    assert_eq!(ev, vec![("install_vtable", 0)]);
}

#[test]
fn array_resize() {
    let alloc = |n: u32| 500 + n as u64;
    let mut a = ResizableArray::default();
    let mut ev = vec![];
    resize_array(&mut a, 4, false, &alloc, &mut ev);
    assert_eq!(ev, vec![("allocate", 4), ("construct", 4)]);
    assert_eq!((a.size, a.capacity), (4, 4));
    // grow within seam reserve
    let mut ev = vec![];
    resize_array(&mut a, 6, false, &alloc, &mut ev);
    assert_eq!(ev, vec![("reserve", 6), ("construct", 2)]);
    // shrink without trim into quarter: no reserve-down (6>>2=1, n=3 > 1)
    let mut ev = vec![];
    resize_array(&mut a, 3, true, &alloc, &mut ev);
    assert_eq!(ev, vec![("destroy", 3)]);
    assert_eq!(a.capacity, 6);
    // shrink with trim into quarter: n=1 <= 6>>2=1 -> reserve down
    let mut ev = vec![];
    resize_array(&mut a, 1, true, &alloc, &mut ev);
    assert_eq!(ev, vec![("destroy", 2), ("reserve", 1)]);
    assert_eq!(a.capacity, 1);
    // zero with trim frees
    let mut ev = vec![];
    resize_array(&mut a, 0, true, &alloc, &mut ev);
    assert_eq!(ev, vec![("free", 0)]);
    assert_eq!(a.data, None);
    assert_eq!(a.size, 0);
    // zero without trim keeps data/capacity, zeroes size
    let mut a = ResizableArray { data: Some(9), size: 2, capacity: 4 };
    let mut ev = vec![];
    resize_array(&mut a, 0, false, &alloc, &mut ev);
    assert!(ev.is_empty());
    assert_eq!(a.data, Some(9));
    assert_eq!(a.size, 0);
}

#[test]
fn overlap_location_smart() {
    assert!(boxes_overlap([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [0.5, 0.5, 0.5], [2.0, 2.0, 2.0]));
    assert!(!boxes_overlap([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [1.0, 0.0, 0.0], [2.0, 1.0, 1.0]));
    assert!(!boxes_overlap([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 1.0]));

    let a = Location { field18: 1, field1c: 0, field20: 9, position: [0.0, 0.0, 0.0] };
    let b = Location { field18: 1, field1c: 0, field20: 8, position: [3.0, 4.0, 0.0] };
    assert!(location_matches(&a, &b, 5.0));
    assert!(!location_matches(&a, &b, 4.9));
    let c = Location { field18: 2, field1c: 0, field20: 9, position: [0.0, 0.0, 0.0] };
    assert!(!location_matches(&a, &c, 100.0));
    let d = Location { field18: 9, field1c: 3, field20: 9, position: [0.0, 0.0, 0.0] };
    let e = Location { field18: 8, field1c: 3, field20: 9, position: [0.0, 0.0, 0.0] };
    assert!(location_matches(&d, &e, 1.0));

    let mut counts = vec![1, 0];
    let mut slot = Some(0usize);
    let mut ev = vec![];
    assign_smart_pointer(&mut slot, Some(1), &mut counts, &mut ev);
    assert_eq!(counts, vec![0, 1]);
    assert_eq!(ev, vec![("destroy", 0)]);
    // same pointer: nothing
    let mut ev = vec![];
    assign_smart_pointer(&mut slot, Some(1), &mut counts, &mut ev);
    assert_eq!(counts, vec![0, 1]);
    assert!(ev.is_empty());
    // to null: decrement, no destroy (count was 1 -> 0? count[1]=1 -> 0 -> destroy!)
    let mut ev = vec![];
    assign_smart_pointer(&mut slot, None, &mut counts, &mut ev);
    assert_eq!(counts, vec![0, 0]);
    assert_eq!(ev, vec![("destroy", 1)]);
}
