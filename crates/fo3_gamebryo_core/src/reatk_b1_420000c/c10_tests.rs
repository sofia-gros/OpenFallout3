use super::*;
use std::cell::RefCell;

fn slot() -> Slot324 {
    Slot324 { inner_c: None, graph: None, children: vec![] }
}

fn owner() -> Owner324 {
    Owner324 { flag120: 1, queue_empty: Some(true), state0c: 5, saved_id: 1,
               slots: (0..20).map(|_| slot()).collect() }
}

#[test]
fn attach_flag_off_runs_base() {
    let events = RefCell::new(Vec::new());
    let mut o = owner();
    o.flag120 = 0;
    attach_graphs(&o, 999, false,
        &mut |_, _, _| None, &mut |_| None, &mut || true, &mut |_| 0, &mut |_, _| true,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["run_base"]);
}

#[test]
fn attach_empty_queue_and_zero_state_notifies_manager() {
    let events = RefCell::new(Vec::new());
    let mut o = owner();
    o.state0c = 0;
    attach_graphs(&o, 999, false,
        &mut |_, _, _| None, &mut |_| None, &mut || true, &mut |_| 0, &mut |_, _| true,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["mgr_v44"]);
}

#[test]
fn attach_found_child_skips_rotation() {
    let events = RefCell::new(Vec::new());
    let mut o = owner();
    o.slots[0].inner_c = Some(7);
    o.slots[0].graph = Some(3);
    o.slots[0].children = vec![Child324 { present: true, v18: true, source_present: true, flag_bc: 1 }];
    let node = Node324 { children: vec![Child324 { present: true, v18: true, source_present: true, flag_bc: 1 }] };
    attach_graphs(&o, 999, false,
        &mut |_, _, _| Some(node.clone()), &mut |_| None, &mut || true, &mut |_| 0, &mut |_, _| true,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["scope:50", "attach:0:7", "run_base"]);
}

#[test]
fn attach_rotates_when_global_flag_clear() {
    let events = RefCell::new(Vec::new());
    let mut o = owner();
    o.slots[0].inner_c = Some(7);
    o.slots[0].graph = Some(3);
    let node = Node324 { children: vec![Child324 { present: true, v18: false, source_present: true, flag_bc: 0 }] };
    attach_graphs(&o, 999, false,
        &mut |_, _, _| Some(node.clone()), &mut |_| None, &mut || true, &mut |_| 55, &mut |_, _| true,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec![
        "scope:50", "attach:0:7", "holder_assign:55", "child_set_target:55",
        "fill_list", "rotate_child", "run_base"]);
}

#[test]
fn attach_no_rotation_when_apply_fails_and_flag_set() {
    let events = RefCell::new(Vec::new());
    let mut o = owner();
    o.slots[0].inner_c = Some(7);
    o.slots[0].graph = Some(3);
    let node = Node324 { children: vec![Child324 { present: true, v18: false, source_present: true, flag_bc: 0 }] };
    attach_graphs(&o, 999, true,
        &mut |_, _, _| Some(node.clone()), &mut |_| None, &mut || true, &mut |_| 55, &mut |_, _| false,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert!(!events.borrow().iter().any(|e| e == "rotate_child"));
}

#[test]
fn create_cell_success_and_failure() {
    let events = RefCell::new(Vec::new());
    let mut ctx = 0i32;
    let r = create_cell(true, 3, 4, Some(11), &mut ctx,
        &mut || 77, &mut |_, _, _| Some(88), &mut |_| true,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(r, Some(77));
    assert_eq!(*events.borrow(), vec![
        "make_cell", "set_r:88:1", "set_a", "init0", "field24:2", "build", "place:3:4", "slot88"]);
    let r = create_cell(false, 3, 4, Some(11), &mut ctx,
        &mut || 78, &mut |_, _, _| None, &mut |_| false,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(r, None);
    assert_eq!(events.borrow()[8..], vec!["make_cell", "init0", "field24:2", "build", "place:3:4", "flag1"]);
    let r = create_cell(false, 3, 4, None, &mut ctx,
        &mut || 79, &mut |_, _, _| None, &mut |_| true,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(r, None);
    assert_eq!(ctx, 0);
}

#[test]
fn submit_ref_main_thread() {
    let events = RefCell::new(Vec::new());
    let mut r = RefSubmit { pos: [0.0; 3], matrix: [0.0; 9], scale: 0.0 };
    let a = ActorSubmit { pos: [1.0, 2.0, 3.0], matrix: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], angle: -2.5, cell: 42 };
    submit_ref(&mut r, &a, true, 0,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(r.pos, [1.0, 2.0, 3.0]);
    assert_eq!(r.scale, 2.5);
    assert_eq!(*events.borrow(), vec!["apply_ref", "mgr_submit:42", "notify:1"]);
}

#[test]
fn submit_ref_other_thread_queues_task() {
    let events = RefCell::new(Vec::new());
    let mut r = RefSubmit { pos: [0.0; 3], matrix: [0.0; 9], scale: 0.0 };
    let a = ActorSubmit { pos: [0.0; 3], matrix: [0.0; 9], angle: 1.5, cell: 42 };
    submit_ref(&mut r, &a, false, 1234,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["make_task", "incref_ref", "queue_assign", "enqueue:1234"]);
}
