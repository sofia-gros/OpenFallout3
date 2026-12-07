//! Trace expectations for wv_b38_c: guards, call order, and field
//! stores are checked with recording seams.

use fo3_gamebryo_core::wv_b38_c::*;
use std::cell::RefCell;

#[test]
fn init_registries_order() {
    let log = RefCell::new(Vec::new());
    let mut flags = 0x1i32;
    init_with_registries(
        &mut flags,
        &|| log.borrow_mut().push("base"),
        Some(&|| log.borrow_mut().push("a")),
        None,
    );
    assert_eq!(*log.borrow(), vec!["base", "a"]);
    assert_eq!(flags, 0x4001);
}

#[test]
fn notify_guard() {
    let log = RefCell::new(0);
    notify_when_enabled(true, false, &|| *log.borrow_mut() += 1);
    notify_when_enabled(false, true, &|| *log.borrow_mut() += 1);
    assert_eq!(*log.borrow(), 0);
    notify_when_enabled(true, true, &|| *log.borrow_mut() += 1);
    assert_eq!(*log.borrow(), 1);
}

#[test]
fn validate_current() {
    let table = [10usize, 20, 30];
    let mut cur = Some(20usize);
    // key_of(20) = 1, table[1] == 20 -> kept.
    validate_current_entry(&mut cur, &table, &|v| if v == 20 { 1 } else { 0 });
    assert_eq!(cur, Some(20));
    // key_of(20) = 0, table[0] = 10 != 20 -> cleared.
    validate_current_entry(&mut cur, &table, &|_| 0);
    assert_eq!(cur, None);
}

#[test]
fn collect_points_order() {
    let log = RefCell::new(Vec::new());
    let mut size = 55i32;
    collect_points(
        &|| log.borrow_mut().push("prepare"),
        &mut size,
        &|t| {
            assert!(t.identity);
            log.borrow_mut().push("gather")
        },
    );
    assert_eq!(*log.borrow(), vec!["prepare", "gather"]);
    assert_eq!(size, 0);
}

#[test]
fn owner_flags_after_register() {
    let log = RefCell::new(Vec::new());
    let mut flags = 0x10u8;
    set_owner_state_flags(&|| log.borrow_mut().push("reg"), &mut flags, 0x3);
    assert_eq!(flags, 0x13);
    assert_eq!(*log.borrow(), vec!["reg"]);
}

#[test]
fn guard_family() {
    let log = RefCell::new(0);
    let inc = || *log.borrow_mut() += 1;
    forward_when_present(false, &inc);
    forward_when_present(true, &inc);
    call_when_indexed(true, 0, &inc);
    call_when_indexed(false, 5, &inc);
    call_when_indexed(true, 5, &inc);
    handle_when_present(true, &inc);
    handle_when_present_twin(true, &inc);
    forward_arg_when_present(true, &inc);
    forward_when_present_b3d0(true, &inc);
    init_when_present(true, &inc);
    forward_second_when_present(true, &inc);
    forward_when_present_ba50(true, &inc);
    call_helper_when_present(true, &inc);
    call_shifted_helper_when_present(true, &inc);
    call_shifted_only(&inc);
    dispatch_when_present(true, &inc);
    run_target(&inc);
    process_when_present(true, &inc);
    assert_eq!(*log.borrow(), 15);
}

#[test]
fn both_helpers_and_shifted() {
    let log = RefCell::new(Vec::new());
    call_both_helpers(
        true,
        &|| log.borrow_mut().push("first"),
        &|| log.borrow_mut().push("second"),
    );
    call_both_helpers(
        false,
        &|| log.borrow_mut().push("x"),
        &|| log.borrow_mut().push("y"),
    );
    assert_eq!(*log.borrow(), vec!["first", "second"]);
    let order = RefCell::new(Vec::new());
    call_shifted_then_self(&|shifted| order.borrow_mut().push(shifted));
    assert_eq!(*order.borrow(), vec![true, false]);
}

#[test]
fn release_and_clear_slot() {
    let log = RefCell::new(0);
    let mut p = Some(123usize);
    release_and_clear(&mut p, &|| *log.borrow_mut() += 1);
    assert_eq!(p, None);
    assert_eq!(*log.borrow(), 1);
    release_and_clear(&mut p, &|| *log.borrow_mut() += 1);
    assert_eq!(*log.borrow(), 1);
}

#[test]
fn query_job_labels() {
    let log = RefCell::new(Vec::new());
    run_query_job(
        &|s| log.borrow_mut().push(s.to_string()),
        &|| log.borrow_mut().push("work".to_string()),
        &|| log.borrow_mut().push("cb".to_string()),
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "TtCollQueryPairGetClosestPoints".to_string(),
            "work".to_string(),
            "Et".to_string(),
            "cb".to_string()
        ]
    );
}

#[test]
fn typed_ref_release() {
    let log = RefCell::new(0);
    let mut rc = 2i32;
    assert_eq!(release_typed_ref(3, &mut rc, &|| *log.borrow_mut() += 1), 1);
    assert_eq!(rc, 1);
    assert_eq!(*log.borrow(), 0);
    assert_eq!(release_typed_ref(0, &mut rc, &|| *log.borrow_mut() += 1), 1);
    assert_eq!(rc, 0);
    assert_eq!(*log.borrow(), 1);
    // Tag outside 0..=5: no decrement.
    let mut rc2 = 1i32;
    assert_eq!(release_typed_ref(9, &mut rc2, &|| *log.borrow_mut() += 1), 1);
    assert_eq!(rc2, 1);
}

#[test]
fn split_job_dispatch() {
    let log = RefCell::new(Vec::new());
    let splits: [&dyn Fn() -> i32; 5] = [&|| 10, &|| 11, &|| 12, &|| 13, &|| 14];
    assert_eq!(split_job(3, &|| log.borrow_mut().push("copy"), &splits), 13);
    assert_eq!(split_job(0, &|| {}, &splits), 10);
    assert_eq!(split_job(7, &|| {}, &splits), 0);
    assert_eq!(*log.borrow(), vec!["copy"]);
}

#[test]
fn execute_job_flow() {
    let log = RefCell::new(Vec::new());
    let mut job = ExecuteJobFields { has_m20: true, field_48: 9, field_50: 9 };
    let r = execute_job(
        &|| log.borrow_mut().push("timer"),
        &mut job,
        &|j| {
            assert_eq!(j.field_48, 0);
            log.borrow_mut().push("a")
        },
        &|_| log.borrow_mut().push("b"),
        &|| 42,
    );
    assert_eq!(r, 42);
    assert_eq!(*log.borrow(), vec!["timer", "a", "timer"]);
    let mut job2 = ExecuteJobFields { has_m20: false, field_48: 1, field_50: 1 };
    execute_job(
        &|| {},
        &mut job2,
        &|_| log.borrow_mut().push("a2"),
        &|_| log.borrow_mut().push("b2"),
        &|| 0,
    );
    assert!(log.borrow().contains(&"b2"));
}

#[test]
fn finish_job_flow() {
    let log = RefCell::new(Vec::new());
    let mut slot = 0i32;
    let r = finish_job_with_pair(
        &|| log.borrow_mut().push("timer"),
        &|| 77,
        &mut slot,
        &|| 5,
    );
    assert_eq!(r, 5);
    assert_eq!(slot, 77);
    assert_eq!(*log.borrow(), vec!["timer", "timer"]);
}

#[test]
fn add_references_cases() {
    let log = RefCell::new(0);
    let mut v = 10i32;
    add_references(Some(&mut v), true, &|| *log.borrow_mut() += 1);
    assert_eq!(v, 11);
    assert_eq!(*log.borrow(), 1);
    add_references(None, false, &|| *log.borrow_mut() += 1);
    assert_eq!(*log.borrow(), 1);
}
