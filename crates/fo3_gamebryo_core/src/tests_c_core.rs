use crate::big_c_core::*;
use std::collections::VecDeque;

#[test]
fn shared_state_transitions() {
    for (from, to) in [(1u32, 0u32), (2, 3), (0, 0), (5, 5)] {
        let mut s = SharedState { state: from, events: vec![] };
        s.advance();
        assert_eq!(s.state, to);
        assert_eq!(s.events, vec!["enter_lock", "leave_lock"]);
    }
}

fn owner() -> Owner {
    Owner {
        flag04: false,
        key18: 3,
        slot_item: None,
        listener_present: true,
        flag64: false,
        check_ok: true,
        validate_result: true,
        lock_acquired: true,
        manager_flag_c34: false,
        next_item: 55,
        events: vec![],
    }
}

#[test]
fn owner_check_false_sets_flag() {
    let mut o = owner();
    o.check_ok = false;
    o.refresh();
    assert!(o.flag04);
    assert_eq!(
        o.events,
        vec!["guard:45", "holder", "lock_try:ok", "check:false", "lock_release", "holder"]
    );
}

#[test]
fn owner_success_clears_flag_and_dispatches0() {
    let mut o = owner();
    o.flag04 = true;
    o.refresh();
    assert!(!o.flag04);
    assert_eq!(o.slot_item, Some(55));
    assert!(o.events.iter().any(|e| e == "send:0"));
    assert!(o.events.iter().any(|e| e == "dispatch:0"));
}

#[test]
fn owner_validate_false_sends1() {
    let mut o = owner();
    o.validate_result = false;
    o.refresh();
    assert!(o.events.iter().any(|e| e == "send:1"));
    assert!(o.events.iter().any(|e| e == "dispatch:1"));
}

#[test]
fn owner_flag64_suppresses_send_but_releases() {
    let mut o = owner();
    o.flag64 = true;
    o.refresh();
    assert!(!o.events.iter().any(|e| e.starts_with("send:")));
    assert!(o.events.iter().any(|e| e == "lock_release"));
}

#[test]
fn owner_lock_fail_c34_sends1() {
    let mut o = owner();
    o.lock_acquired = false;
    o.manager_flag_c34 = true;
    o.refresh();
    assert!(!o.flag04);
    assert!(o.events.iter().any(|e| e == "send:1"));
    assert!(!o.events.iter().any(|e| e == "lock_release"));
}

#[test]
fn owner_lock_fail_no_c34_sets_flag() {
    let mut o = owner();
    o.lock_acquired = false;
    o.refresh();
    assert!(o.flag04);
    assert!(!o.events.iter().any(|e| e.starts_with("send:")));
}
