use super::*;
use crate::reatk_b1_420000c::chain::Chain;
use std::cell::RefCell;

#[test]
fn forward_prefers_explicit_target() {
    let r = forward_virtual(Some(5), None, &mut |t| t == 5);
    assert!(r);
    let r = forward_virtual(None, Some(6), &mut |t| t == 6);
    assert!(r);
    let r = forward_virtual(None, None, &mut |_| panic!("no call"));
    assert!(!r);
}

fn form(type_: u8) -> FormInfo {
    FormInfo { id: 1, type_, is_player: false, flags_c0: 0, v224: false,
               script_check: false, parent_present: false }
}

#[test]
fn load_task_global_gate() {
    let events = RefCell::new(Vec::new());
    let mut ctx = 0i32;
    // bit1 set, bit3 clear -> return
    load_form_task(&form(0x25), 2, false, 0b10, &mut ctx,
        &mut |_| None, &mut |_, _| true, true, false,
        &mut |e| events.borrow_mut().push(e.to_string()));
    // bit1 and bit3 set -> proceeds (existing task path)
    load_form_task(&form(0x25), 2, false, 0b1010, &mut ctx,
        &mut |_| Some(2 << 16), &mut |_, _| true, true, false,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert!(events.borrow().is_empty());
}

#[test]
fn load_task_type_d_and_v224_skip() {
    let events = RefCell::new(Vec::new());
    let mut ctx = 0i32;
    load_form_task(&form(0x0d), 2, false, 0, &mut ctx,
        &mut |_| None, &mut |_, _| true, true, false,
        &mut |e| events.borrow_mut().push(e.to_string()));
    let mut f = form(0x25);
    f.v224 = true;
    f.flags_c0 = 0b10;
    load_form_task(&f, 2, false, 0, &mut ctx,
        &mut |_| None, &mut |_, _| true, true, false,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert!(events.borrow().is_empty());
}

#[test]
fn load_task_existing_priority_change() {
    let events = RefCell::new(Vec::new());
    let mut ctx = 0i32;
    load_form_task(&form(0x25), 7, false, 0, &mut ctx,
        &mut |_| Some(3 << 16), &mut |_, _| true, true, false,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["set_priority:7"]);
}

#[test]
fn load_task_create_b_queue_and_parent() {
    let events = RefCell::new(Vec::new());
    let mut ctx = 0i32;
    let mut f = form(0x25);
    f.parent_present = true;
    f.script_check = true;
    load_form_task(&f, 4, true, 0, &mut ctx,
        &mut |_| None, &mut |_, _| true, true, false,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec![
        "make_task_b:4", "put_main:0", "put_queue:1", "parent_inc_lock", "parent_inc_script"]);
    assert_eq!(ctx, 0);
}

#[test]
fn load_task_create_c_uses_inner_context_and_slot20() {
    let events = RefCell::new(Vec::new());
    let mut ctx = 0i32;
    load_form_task(&form(0x2a), 4, false, 0, &mut ctx,
        &mut |_| None, &mut |_, _| true, true, false,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["make_task_c:4", "put_main:0", "task_slot20"]);
}

#[test]
fn load_task_player_uses_task_a() {
    let events = RefCell::new(Vec::new());
    let mut ctx = 0i32;
    let mut f = form(0x30);
    f.is_player = true;
    load_form_task(&f, 1, false, 0, &mut ctx,
        &mut |_| None, &mut |_, _| true, true, false,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["make_task_a:1", "put_main:0", "task_slot20"]);
}

#[test]
fn load_task_put_failure_clears() {
    let events = RefCell::new(Vec::new());
    let mut ctx = 0i32;
    load_form_task(&form(0x30), 1, false, 0, &mut ctx,
        &mut |_| None, &mut |_, _| false, true, false,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["make_task_e:1", "task_clear"]);
}

#[test]
fn attach_temp_order() {
    let events = RefCell::new(Vec::new());
    attach_temp(true, 2.5, &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["make_node:2.5", "attach_to_target:1", "attach_to_owner:1", "update"]);
    let events2 = RefCell::new(Vec::new());
    attach_temp(false, 2.5, &mut |e| events2.borrow_mut().push(e.to_string()));
    assert!(events2.borrow().is_empty());
}

#[test]
fn find_by_slot_matches_compare_zero() {
    let chain = Chain::from_items(vec![10, 0, 20]);
    let slot_values = [100i32, 0, 200];
    let out = find_by_slot(true, &chain, &slot_values, 200, &mut |a, b| a - b);
    assert_eq!(out, Some(20));
    let out = find_by_slot(false, &chain, &slot_values, 200, &mut |a, b| a - b);
    assert_eq!(out, None);
    let out = find_by_slot(true, &chain, &slot_values, 999, &mut |a, b| a - b);
    assert_eq!(out, None);
}
