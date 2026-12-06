use super::*;
use std::cell::RefCell;

#[test]
fn load_list_cached_and_group_paths() {
    let events = RefCell::new(Vec::new());
    let names = vec!["a".to_string(), "b".to_string(), "c".to_string()];
    load_list(&names, true, 3, 99, Some("pre/"),
        &mut |path| if path == "pre/a" { Some(7) } else { None },
        &mut || None,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec![
        "scope:51", "notify:7",
        "make_group", "make_item:pre/b", "item_apply_group", "item_slot20",
        "make_item:pre/c", "item_apply_group", "item_slot20",
        "group_apply:99", "group_put:1", "group_state:5", "group_slot28"]);
}

#[test]
fn load_list_group_with_zero_count_is_released() {
    let events = RefCell::new(Vec::new());
    let names = vec!["b".to_string()];
    load_list(&names, true, 3, 99, None,
        &mut |_| None,
        &mut || Some((55, 0)),
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec![
        "scope:51", "make_item:b", "item_apply_group", "item_slot20", "group_release"]);
}

#[test]
fn load_list_empty_or_no_owner_does_nothing() {
    let events = RefCell::new(Vec::new());
    load_list(&[], true, 3, 99, None, &mut |_| None, &mut || None,
        &mut |e| events.borrow_mut().push(e.to_string()));
    load_list(&["x".to_string()], false, 3, 99, None, &mut |_| None, &mut || None,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert!(events.borrow().is_empty());
}

#[test]
fn stat_report_a_keep_and_b_strict() {
    let events = RefCell::new(Vec::new());
    let a = vec![Some((2, [0, 1, 2, 0, 0])), Some((1, [0, 0, 0, 0, 0])), None];
    let b = vec![Some((3, [0, 0, 0, 4, 5])), Some((1, [0, 0, 0, 0, 0]))];
    stat_report(true, &a, true, &b, true, true,
        &mut |sum, x, y, cnt| format!("A:{sum}:{x}:{y}:{cnt}"),
        &mut |sum, x, y, cnt| format!("B:{sum}:{x}:{y}:{cnt}"),
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec![
        "log:A:3:1:2:2", "sink44:A:3:1:2:2",
        "log:A:0:0:0:1", "sink44:A:0:0:0:1",
        "log:B:9:4:5:3", "sink34:B:9:4:5:3"]);
}

#[test]
fn stat_report_inactive_sinks_do_nothing() {
    let events = RefCell::new(Vec::new());
    stat_report(false, &[Some((1, [0, 9, 9, 9, 9]))], false, &[Some((1, [0, 9, 9, 9, 9]))],
        false, false,
        &mut |_, _, _, _| "A".into(), &mut |_, _, _, _| "B".into(),
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert!(events.borrow().is_empty());
}

#[test]
fn enqueue_ref_order() {
    let events = RefCell::new(Vec::new());
    enqueue_ref(42, &mut || { events.borrow_mut().push("get_queue".into()); 8 },
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["get_queue", "incref:42", "enqueue:8:42", "decref:42"]);
}

fn mref(entry_flags: u8, bits: u32, obj: Option<RefObj>) -> ProcessRef {
    ProcessRef { entry_flags, bits, check90: false, checka0: false, obj }
}

#[test]
fn process_refs_base_and_bit16() {
    let events = RefCell::new(Vec::new());
    let mut counter = 0i32;
    let refs = vec![
        mref(0x7c, 1 << 16, Some(RefObj { type_: 0x28, name_len: 3, id: 5 })),
        mref(0x00, 0, None),
    ];
    process_refs(4, 0x12, false, false, &refs, &mut counter,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec![
        "load_base:18", "release_base",
        "load_name:5:18", "reset_ref",
        "state:5", "slot_a"]);
    assert_eq!(counter, 0);
}

#[test]
fn process_refs_bit17_two_loads_and_counter() {
    let events = RefCell::new(Vec::new());
    let mut counter = 0i32;
    let refs = vec![mref(0x7c, 1 << 17, Some(RefObj { type_: 0x18, name_len: 0, id: 6 }))];
    process_refs(0, 0, false, false, &refs, &mut counter,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec![
        "release_base", "load_sub:6:0", "load_sub:6:1", "reset_ref", "state:5", "slot_a"]);
}

#[test]
fn process_refs_bit18_counter_and_2b() {
    let events = RefCell::new(Vec::new());
    let mut counter = 0i32;
    let refs = vec![mref(0x7c, 1 << 18, Some(RefObj { type_: 0x2b, name_len: 0, id: 7 }))];
    process_refs(0, 0, false, false, &refs, &mut counter,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec![
        "release_base", "load_c:7", "load_name:7:0", "reset_ref", "state:5", "slot_a"]);
    assert_eq!(counter, 1);
}

#[test]
fn process_refs_bit18_2a_temp_object() {
    let events = RefCell::new(Vec::new());
    let mut counter = 0i32;
    let refs = vec![mref(0x7c, 1 << 18, Some(RefObj { type_: 0x2a, name_len: 0, id: 8 }))];
    process_refs(0, 0, false, false, &refs, &mut counter,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec![
        "release_base", "make_temp:8", "load_temp:8", "destroy_temp:8", "reset_ref", "state:5", "slot_a"]);
    assert_eq!(counter, 1);
}

#[test]
fn process_refs_done_and_a0_skips() {
    let events = RefCell::new(Vec::new());
    let mut counter = 0i32;
    let mut r = mref(0x7c, 1 << 16, Some(RefObj { type_: 0x28, name_len: 3, id: 5 }));
    r.checka0 = true;
    process_refs(4, 0, false, false, &[r], &mut counter,
        &mut |e| events.borrow_mut().push(e.to_string()));
    // base load makes done=true; ref skipped entirely (no reset either,
    // because the continue happens before it)
    assert_eq!(*events.borrow(), vec!["load_base:0", "release_base", "state:5", "slot_a"]);
}
