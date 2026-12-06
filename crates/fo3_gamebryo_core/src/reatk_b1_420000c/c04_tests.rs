use super::*;
use crate::reatk_b1_420000c::chain::Chain;
use std::cell::RefCell;

#[test]
fn process_list_stops_at_empty_node_and_calls_matching() {
    let events = RefCell::new(Vec::new());
    // chain items are node items; emptiness is modelled by a separate
    // has_next/items encoding in process_list's arguments: use items
    // [1,2,3] with predicates [true,false,true]
    process_list(&Chain::from_items(vec![1, 2, 3]),
        &[false, false, true],
        &mut |_| true,
        &mut |i| events.borrow_mut().push(i));
    assert_eq!(*events.borrow(), vec![1, 2]);
}

#[test]
fn process_list_processes_all_when_none_empty() {
    let events = RefCell::new(Vec::new());
    process_list(&Chain::from_items(vec![1, 2]),
        &[false, false],
        &mut |i| i == 2,
        &mut |i| events.borrow_mut().push(i));
    assert_eq!(*events.borrow(), vec![2]);
}

#[test]
fn get_or_create_task_found_returns_existing() {
    let events = RefCell::new(Vec::new());
    let out = get_or_create_task(500, 1, 2, 3,
        &mut |key| { events.borrow_mut().push(format!("find:{key}")); Some(42) },
        &mut |_, _, _| panic!("must not create"),
        &mut |_, _| panic!("must not insert"),
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(out, 42);
    assert_eq!(*events.borrow(), vec!["find:500"]);
}

#[test]
fn get_or_create_task_creates_inserts_and_starts() {
    let events = RefCell::new(Vec::new());
    let out = get_or_create_task(500, 10, 20, 30,
        &mut |_| None,
        &mut |a, b, c| { events.borrow_mut().push(format!("create:{a}:{b}:{c}")); 77 },
        &mut |_, _| true,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(out, 77);
    assert_eq!(*events.borrow(), vec!["create:0:10:30", "apply:20", "start"]);
}

#[test]
fn get_or_create_task_insert_failure_clears() {
    let out = get_or_create_task(500, 10, 20, 30,
        &mut |_| None,
        &mut |_, _, _| 77,
        &mut |_, _| false,
        &mut |_| {});
    assert_eq!(out, 0);
}

#[test]
fn find_nth_by_key() {
    let chain = Chain::from_items(vec![1, 2, 3, 4]);
    let keys = [0i32, 7, 7, 7];
    assert_eq!(find_nth(&chain, &keys, 7, 0), Some(2));
    assert_eq!(find_nth(&chain, &keys, 7, 1), Some(3));
    assert_eq!(find_nth(&chain, &keys, 7, 2), Some(4));
    assert_eq!(find_nth(&chain, &keys, 7, 3), None);
    assert_eq!(find_nth(&chain, &keys, 8, 0), None);
}

#[test]
fn find_nth_stops_at_null_item() {
    let chain = Chain::from_items(vec![1, 0, 2]);
    let keys = [0i32, 0, 7];
    assert_eq!(find_nth(&chain, &keys, 7, 0), None);
}

#[test]
fn find_by_compare_uses_value_plus_0x20() {
    let chain = Chain::from_items(vec![100, 200]);
    let out = find_by_compare(Some(9), &chain,
        &mut |obj, arg| { assert_eq!(obj, 9); arg == 232 });
    assert_eq!(out, Some(200));
}

#[test]
fn find_by_compare_null_object_returns_none() {
    let chain = Chain::from_items(vec![100]);
    assert_eq!(find_by_compare(None, &chain, &mut |_, _| true), None);
}

#[test]
fn find_by_compare_stops_at_null_value() {
    let chain = Chain::from_items(vec![0, 100]);
    assert_eq!(find_by_compare(Some(1), &chain, &mut |_, _| true), None);
}
