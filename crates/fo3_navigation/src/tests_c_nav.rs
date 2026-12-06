use crate::big_c_nav::*;
use std::collections::VecDeque;

fn res_owner(a: bool, b: bool) -> ResourceOwner {
    ResourceOwner {
        handle: None,
        register_a_ok: a,
        register_b_ok: b,
        fresh: Resource { f_c24: 9, f_c28: 8, f_c34: true },
        events: vec![],
    }
}

#[test]
fn resource_success_zeroes_fields() {
    let mut o = res_owner(true, true);
    assert!(o.create());
    assert_eq!(o.handle, Some(Resource { f_c24: 0, f_c28: 0, f_c34: false }));
}

#[test]
fn resource_a_fail_keeps_fields_and_handle() {
    let mut o = res_owner(false, true);
    assert!(!o.create());
    assert_eq!(o.handle, Some(Resource { f_c24: 9, f_c28: 8, f_c34: true }));
    assert!(!o.events.iter().any(|e| e == "register_b"));
}

#[test]
fn resource_b_fail_keeps_fields() {
    let mut o = res_owner(true, false);
    assert!(!o.create());
    assert_eq!(o.handle.unwrap().f_c24, 9);
}

fn manager() -> PathManager {
    PathManager {
        state: 0,
        state_count: 0,
        timer_check_ok: false,
        tasks: vec![],
        messages: vec![],
        detach_nodes: vec![],
        attach_nodes: vec![],
        world_checks: VecDeque::new(),
        events: vec![],
    }
}

#[test]
fn tick_state1_timer_fail_increments() {
    let mut m = manager();
    m.state = 1;
    m.tick();
    assert_eq!(m.state, 1);
    assert_eq!(m.state_count, 1);
    assert_eq!(m.events.first().map(|s| s.as_str()), Some("enter_lock"));
    assert_eq!(m.events.last().map(|s| s.as_str()), Some("leave_lock"));
}

#[test]
fn tick_state3_resets() {
    let mut m = manager();
    m.state = 3;
    m.state_count = 4;
    m.tick();
    assert_eq!((m.state, m.state_count), (0, 0));
}

#[test]
fn tick_count_breaks_over10_before_check() {
    let mut m = manager();
    m.tasks = vec![
        TaskData { queued: true, process_amount: 6, check_ok: true },
        TaskData { queued: true, process_amount: 6, check_ok: true },
    ];
    m.tick();
    assert_eq!(m.events.iter().filter(|e| *e == "process").count(), 2);
    assert_eq!(m.events.iter().filter(|e| *e == "data_check").count(), 1);
    assert_eq!(m.events.iter().filter(|e| *e == "submit_tasklet").count(), 1);
}

#[test]
fn tick_messages_types() {
    let mut m = manager();
    m.messages = vec![
        Message { msg_type: 0, request_id: 1 },
        Message { msg_type: 2, request_id: 2 },
        Message { msg_type: 1, request_id: 3 },
    ];
    m.tick();
    assert!(m.events.iter().any(|e| e == "map_remove:1"));
    assert!(m.events.iter().any(|e| e == "map_remove:3"));
    assert!(!m.events.iter().any(|e| e == "map_remove:2"));
    assert_eq!(m.events.iter().filter(|e| *e == "delete_message").count(), 2);
}

#[test]
fn tick_detach_world_alt_and_update_graph() {
    let mut m = manager();
    m.detach_nodes = vec![8];
    m.world_checks = VecDeque::from(vec![true, true]);
    m.tick();
    assert!(m.events.iter().any(|e| e == "alt_detach:8"));
    assert!(m.events.iter().any(|e| e == "alt_update_graph"));
}

#[test]
fn tick_attach_main_and_update() {
    let mut m = manager();
    m.attach_nodes = vec![4];
    m.world_checks = VecDeque::from(vec![false, false]);
    m.tick();
    assert!(m.events.iter().any(|e| e == "main_attach:4"));
    assert!(m.events.iter().any(|e| e == "main_update"));
}
