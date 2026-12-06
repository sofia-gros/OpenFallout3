// Trace-derived expectations, written before the implementations.
use fo3_gamebryo_core::reatk_b1_6e0000c::m01::*;
use fo3_gamebryo_core::reatk_b1_6e0000c::m02::*;
use fo3_gamebryo_core::reatk_b1_6e0000c::m04::*;
use fo3_gamebryo_core::reatk_b1_6e0000c::m07::*;
use fo3_gamebryo_core::reatk_b1_6e0000c::m10::*;

#[test]
fn facing_within_half_threshold() {
    // diff = |angle_wrap(self_heading=0, heading of delta)|; true iff diff < thr*0.5
    assert!(facing_check([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 0.0, |_d| 0.0, |a, _b, _o| a));
    assert!(!facing_check([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 0.0, |_d| 0.0, |_a, _b, _o| 0.6));
}

#[test]
fn flag_query_paths() {
    // table test fails -> true immediately
    assert!(flag_query(false, None, 0));
    // extra present -> its byte at +0xC
    assert!(flag_query(true, Some(true), 0));
    assert!(!flag_query(true, Some(false), 0xFFFF));
    // no extra -> (flags >> 13) & 1
    assert!(flag_query(true, None, 1 << 13));
    assert!(!flag_query(true, None, 1 << 12));
}

#[test]
fn cached_value_only_fills_on_minus_one() {
    let mut calls = 0;
    let v = cached_value(-1.0, || { calls += 1; 42.0 });
    assert_eq!(v, 42.0); assert_eq!(calls, 1);
    let v2 = cached_value(3.5, || { calls += 1; 9.0 });
    assert_eq!(v2, 3.5); assert_eq!(calls, 1);
}

#[test]
fn process_range_two_to_six_inclusive() {
    assert!(!process_in_range(None));
    assert!(!process_in_range(Some(1)));
    assert!(process_in_range(Some(2)));
    assert!(process_in_range(Some(6)));
    assert!(!process_in_range(Some(7)));
}

#[test]
fn enqueue_dedup_and_release() {
    let mut s = EnqueueState { items: vec![7], capacity: 4, grow_by: 2, enabled: true, checker_bit1: false, log: Vec::new() };
    enqueue_or_release(&mut s, Some(7));
    assert_eq!(s.items, vec![7]); // duplicate: lock acquire/release only
    enqueue_or_release(&mut s, Some(9));
    assert_eq!(s.items, vec![7, 9]);
    let mut s2 = EnqueueState { items: vec![], capacity: 4, grow_by: 2, enabled: false, checker_bit1: false, log: Vec::new() };
    enqueue_or_release(&mut s2, Some(5));
    assert_eq!(s2.log, vec!["release_fn:5".to_string(), "heap_free:5".to_string()]);
    enqueue_or_release(&mut s2, None);
    assert_eq!(s2.log.len(), 2); // null target: nothing beyond lock
}

#[test]
fn forward_when_count_below_two() {
    let mut log = Vec::new();
    ensure_package_item(1, &mut log);
    assert_eq!(log, vec!["create:27".to_string(), "flags_or:4".to_string(), "init:0".to_string(), "add:1:1".to_string()]);
    let mut log2 = Vec::new();
    ensure_package_item(2, &mut log2);
    assert!(log2.is_empty());
}

#[test]
fn state_predicates() {
    assert!(state_is_nine(Some(9)));
    assert!(!state_is_nine(Some(8)));
    assert!(!state_is_nine(None));
    assert!(child_state_is_seven(Some(7)));
    assert!(!child_state_is_seven(Some(6)));
    assert!(!child_state_is_seven(None));
}

#[test]
fn scale_or_one_cases() {
    assert_eq!(scale_or_one(None), 1.0);
    assert_eq!(scale_or_one(Some((false, 2.5))), 1.0);
    assert_eq!(scale_or_one(Some((true, 2.5))), 2.5);
}

#[test]
fn gated_forward_only_for_zero_or_four() {
    let mut seen = Vec::new();
    gated_forward(0, 1.5, &mut seen); gated_forward(4, 2.5, &mut seen); gated_forward(1, 3.5, &mut seen);
    assert_eq!(seen, vec![1.5, 2.5]);
}

#[test]
fn modify_value_locked_is_noop() {
    let mut log = Vec::new();
    modify_value(true, false, 10.0, 5.0, 1.0, &mut log);
    assert!(log.is_empty());
    modify_value(false, true, 10.0, 5.0, 1.0, &mut log);
    // Original body 006f5450: Set(Base + delta) unconditionally (5 + 1 = 6);
    // previous is Current (=10) only when the presence test passes.
    assert_eq!(log, vec!["set:6".to_string(), "notify:prev=10:delta=1".to_string()]);
    let mut log2 = Vec::new();
    modify_value(false, false, 10.0, 5.0, 1.0, &mut log2);
    assert_eq!(log2, vec!["set:6".to_string(), "notify:prev=0:delta=1".to_string()]);
}
