use crate::wv_b15_m12::*;

#[test]
fn control() {
    let mut st = ControlState::default();
    let mut flag = false;
    let mut ev = vec![];
    // find fails, empty -> 0
    assert_eq!(control_body(&mut st, &mut flag, 0, &|_, _| false, &|| true, &|| true, &mut ev), 0);
    // find fails, nonempty -> reset_all, 1
    st.count = 3;
    let mut ev = vec![];
    assert_eq!(control_body(&mut st, &mut flag, 0, &|_, _| false, &|| true, &|| true, &mut ev), 1);
    assert_eq!(ev, vec![("reset_all", 0)]);
    // find succeeds, cur >= last -> 0
    st.current = 5;
    let mut ev = vec![];
    let r = control_body(
        &mut st,
        &mut flag,
        2,
        &|f, l| {
            *f = 0;
            *l = 5;
            true
        },
        &|| true,
        &|| true,
        &mut ev,
    );
    assert_eq!(r, 0);
    // full path -> 2
    st.current = 1;
    let mut ev = vec![];
    let r = control_body(
        &mut st,
        &mut flag,
        2,
        &|f, l| {
            *f = 0;
            *l = 5;
            true
        },
        &|| true,
        &|| true,
        &mut ev,
    );
    assert_eq!(r, 2);
    assert_eq!(st.field18, 2);
    assert_eq!(st.current, 5);
    assert!(flag);
    assert_eq!(
        ev,
        vec![
            ("construct_temp", 2),
            ("apply_temp", 2),
            ("destroy_temp", 2),
            ("reset_nodes", 2),
            ("reset_list", 2),
        ]
    );
    // process fails -> -1
    let mut st = ControlState { count: 1, current: 0, ..Default::default() };
    let mut flag = false;
    let mut ev = vec![];
    let r = control_body(&mut st, &mut flag, 0, &|_, l| {
        *l = 3;
        true
    }, &|| false, &|| true, &mut ev);
    assert_eq!(r, -1);
    // empty + finish fails -> -1; finish ok -> 2
    let mut st = ControlState::default();
    let mut ev = vec![];
    assert_eq!(control_body(&mut st, &mut flag, 0, &|_, l| {
        *l = 3;
        true
    }, &|| true, &|| false, &mut ev), -1);
    let mut ev = vec![];
    assert_eq!(control_body(&mut st, &mut flag, 0, &|_, l| {
        *l = 3;
        true
    }, &|| true, &|| true, &mut ev), 2);
}

#[test]
fn insert_elem() {
    let mut a = ElemInsertArray::default();
    let mut ev = vec![];
    insert_element(&mut a, 0, 10, &mut ev);
    assert_eq!(a.data, vec![10]);
    assert_eq!(ev, vec![("allocate", 4), ("construct", 0), ("copy_assign", 0)]);
    // middle with room
    let mut ev = vec![];
    insert_element(&mut a, 0, 5, &mut ev);
    assert_eq!(a.data, vec![5, 10]);
    assert_eq!(ev, vec![("shift_tail", 1), ("construct", 0), ("copy_assign", 0)]);
    // fill to capacity then reallocate
    let mut a = ElemInsertArray { data: vec![1, 2], capacity: 2 };
    let mut ev = vec![];
    insert_element(&mut a, 1, 9, &mut ev);
    assert_eq!(a.data, vec![1, 9, 2]);
    assert_eq!(a.capacity, 4);
    assert_eq!(
        ev,
        vec![
            ("allocate", 4),
            ("copy_head", 1),
            ("construct", 1),
            ("copy_tail", 1),
            ("free_old", 0),
            ("copy_assign", 1),
        ]
    );
}

#[test]
fn pointer_value() {
    let mut counts = vec![1, 0];
    let mut slot = 100i32;
    let mut ev = vec![];
    assign_pointer_value(&mut slot, 200, &mut counts, &|v| (v / 100 - 1) as usize, &mut ev);
    assert_eq!(slot, 200);
    assert_eq!(counts, vec![0, 1]);
    assert_eq!(ev, vec![("destroy", 0)]);
}

#[test]
fn serialize() {
    let values = vec![
        Some((7u32, SerValue { id: Some(8), items: vec![1, 2] })),
        None,
        Some((9u32, SerValue { id: None, items: vec![] })),
    ];
    let mut ev = vec![];
    serialize_map(&values, &mut ev);
    assert_eq!(
        ev,
        vec![
            ("start", 0),
            ("write_id", 7),
            ("write_id", 8),
            ("write_count", 2),
            ("write_item", 1),
            ("write_item", 2),
            ("write_id", 9),
            ("write_id", 0),
            ("write_count", 0),
            ("patch_count", 2),
            ("write", 4),
            ("write", 4),
            ("write", 4),
            ("serialize_member", 0),
        ]
    );
}

#[test]
fn toggle() {
    // busy bit -> false, no resolve
    let mut kind = 0u8;
    let mut buf = ToggleBuffer::default();
    let mut ev = vec![];
    assert!(!toggle_form(&mut kind, &mut buf, 0x10, 5, true, &|| panic!("no resolve"), &|_| vec![], &mut ev));
    // kind set + enable -> true immediately
    let mut kind = 1u8;
    let mut ev = vec![];
    assert!(toggle_form(&mut kind, &mut buf, 0, 5, true, &|| Some(1), &|_| vec![5], &mut ev));
    assert_eq!(kind, 1);
    assert_eq!(ev, vec!["release_resource"]);
    // kind set + disable -> fill buffer
    let mut ev = vec![];
    assert!(toggle_form(&mut kind, &mut buf, 0, 5, false, &|| Some(1), &|_| vec![5, 6, 5], &mut ev));
    assert_eq!(kind, 0);
    assert_eq!(buf.data, vec![-1, 1, -1]);
    assert_eq!(ev, vec!["resize_buffer", "release_resource"]);
    // kind clear: count mismatch -> false
    let mut buf = ToggleBuffer { data: vec![0, 0] };
    let mut ev = vec![];
    assert!(!toggle_form(&mut kind, &mut buf, 0, 5, true, &|| Some(1), &|_| vec![5], &mut ev));
    // kind clear: match found
    let mut ev = vec![];
    assert!(toggle_form(&mut kind, &mut buf, 0, 5, true, &|| Some(1), &|_| vec![6, 5], &mut ev));
    assert_eq!(buf.data, vec![0, 1]);
    // kind clear: no match -> false
    let mut buf = ToggleBuffer { data: vec![0, 0] };
    let mut ev = vec![];
    assert!(!toggle_form(&mut kind, &mut buf, 0, 5, false, &|| Some(1), &|_| vec![6, 7], &mut ev));
}
