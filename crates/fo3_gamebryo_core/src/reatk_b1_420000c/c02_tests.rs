use super::*;
use crate::reatk_b1_420000c::chain::Chain;
use std::cell::RefCell;

fn cells() -> Vec<GridCell> {
    vec![
        GridCell { state: 1, items: vec![1, 0, 2] },
        GridCell { state: 3, items: vec![9] },
        GridCell { state: 0, items: vec![0] },
    ]
}

#[test]
fn grid_count_mode0_skips_present_and_state3() {
    let cells = cells();
    let notified = RefCell::new(Vec::new());
    let count = grid_count(0, 2, 10, 10, true, &cells,
        &mut |i, j| i == 1 && j == 1,
        &mut |_, _| false,
        &mut |x, y| if (x, y) == (9, 9) { Some(0) } else if (x, y) == (9, 10) { Some(1) } else { None },
        &mut |_, _| Some(2),
        &mut || notified.borrow_mut().push(1));
    // (1,1) skipped by lookup; (9,9): cell0 -> 2 items; (9,10): state3 -> 0;
    // (10,9): created cell2 -> 0 items
    assert_eq!(count, 2);
    assert_eq!(notified.borrow().len(), 1);
}

#[test]
fn grid_count_zero_when_no_world() {
    let cells = cells();
    let count = grid_count(2, 2, 0, 0, false, &cells,
        &mut |_, _| false, &mut |_, _| false,
        &mut |_, _| Some(0), &mut |_, _| Some(0), &mut || {});
    assert_eq!(count, 0);
}

#[test]
fn grid_count_mode1_uses_pointer_lookup() {
    let cells = cells();
    let count = grid_count(1, 1, 0, 0, true, &cells,
        &mut |_, _| false, &mut |_, _| true,
        &mut |_, _| Some(0), &mut |_, _| Some(0), &mut || {});
    assert_eq!(count, 0);
}

#[test]
fn activate_targets_array_then_chain() {
    let calls = RefCell::new(Vec::new());
    activate_targets(&[5, 0, 7], &Chain::from_items(vec![3, 0, 4]),
        &mut |item| item * 10,
        &mut |t| calls.borrow_mut().push(t));
    assert_eq!(*calls.borrow(), vec![5, 7, 30, 40]);
}

#[test]
fn rename_extracts_prefix_and_assigns() {
    let events = RefCell::new(Vec::new());
    let out = rename_node(Some("abc_def".to_string()), Some("xyz"),
        &mut |s| { events.borrow_mut().push(format!("intern:{s}")); 100 },
        &mut |h| events.borrow_mut().push(format!("set_view:{h}")),
        &mut |n| { events.borrow_mut().push(format!("find:{n}")); 55 },
        true,
        &mut |t| events.borrow_mut().push(format!("attach:{t}")),
        &mut |h| events.borrow_mut().push(format!("release_handle:{h}")));
    assert_eq!(out.saved, 55);
    assert_eq!(out.new_name.as_deref(), Some("xyz"));
    assert_eq!(*events.borrow(), vec!["intern:abc", "set_view:100", "release_handle:100", "find:xyz", "attach:55"]);
}

#[test]
fn rename_no_node_is_noop() {
    let out = rename_node(None, Some("xyz"),
        &mut |_| 0, &mut |_| {}, &mut |_| 9, true, &mut |_| {}, &mut |_| {});
    assert_eq!(out.saved, 0);
    assert_eq!(out.new_name, None);
}

#[test]
fn rename_no_underscore_skips_prefix() {
    let events = RefCell::new(Vec::new());
    let out = rename_node(Some("plain".to_string()), Some("n"),
        &mut |s| { events.borrow_mut().push(format!("intern:{s}")); 1 },
        &mut |_| {}, &mut |_| 3, false, &mut |_| {}, &mut |_| {});
    assert_eq!(out.saved, 3);
    assert!(events.borrow().is_empty());
}

#[test]
fn shader_found_with_value_creates_a() {
    let events = RefCell::new(Vec::new());
    let r = create_shader(0x12345, 2, true,
        &mut |bucket, key| { events.borrow_mut().push(format!("lookup:{bucket}:{key}")); Some((8, 1)) },
        false,
        &mut |_, _, _| false,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(r, ShaderOutcome::CreatedFromFound);
    assert_eq!(*events.borrow(), vec!["lookup:656:74565", "make_a:8:2", "apply", "slot28"]);
}

#[test]
fn shader_found_type3_blocked_without_tls_flag() {
    let events = RefCell::new(Vec::new());
    let r = create_shader(16, 0, true,
        &mut |_, _| Some((8, 3)), false,
        &mut |_, _, _| true,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(r, ShaderOutcome::CreatedByFallback);
}

#[test]
fn shader_found_without_value_returns_false() {
    let r = create_shader(16, 0, false,
        &mut |_, _| Some((8, 1)), false,
        &mut |_, _, _| panic!("must not fall back"),
        &mut |_| {});
    assert_eq!(r, ShaderOutcome::NoValue);
}

#[test]
fn shader_not_found_creates_b() {
    let events = RefCell::new(Vec::new());
    let r = create_shader(16, 7, false,
        &mut |_, _| None, false,
        &mut |_, _, _| false,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(r, ShaderOutcome::CreatedFromKey);
    assert_eq!(*events.borrow(), vec!["make_b:16:7", "apply", "slot20"]);
}
