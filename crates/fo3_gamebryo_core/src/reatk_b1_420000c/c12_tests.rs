use super::*;
use std::cell::RefCell;

fn entry(flag: u8) -> QueueEntry {
    QueueEntry { flag5a: flag, path: "p.nif".into(), f50: 10, f5c: 20, f58: 3 }
}

#[test]
fn build_queued_noop_when_present() {
    let events = RefCell::new(Vec::new());
    let mut ctx = 0i32;
    let mut cur = Some(5u32);
    build_queued(&mut cur, &mut ctx, 3,
        &mut |_| Some(entry(1)), &mut |_| Some(9),
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert!(events.borrow().is_empty());
}

#[test]
fn build_queued_flagged_and_unflagged() {
    let events = RefCell::new(Vec::new());
    let mut ctx = 0i32;
    let mut cur = None;
    let entries = [entry(1), entry(0), entry(1)];
    let mut idx = 0usize;
    build_queued(&mut cur, &mut ctx, 3,
        &mut |_| { let e = entries[idx].clone(); idx += 1; Some(e) },
        &mut |path| if path == "p.nif" { Some(9) } else { None },
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(cur, Some(100));
    assert_eq!(*events.borrow(), vec![
        "make_queued:5",
        "set_model:10:20:3", "add_scene:9:1", "notify_load:p.nif:1:1",
        "queue_load:p.nif:5:100",
        "set_model:10:20:3", "add_scene:9:1", "notify_load:p.nif:1:1"]);
    assert_eq!(ctx, 0);
}

#[test]
fn build_queued_flagged_without_model_still_notifies() {
    let events = RefCell::new(Vec::new());
    let mut ctx = 0i32;
    let mut cur = None;
    build_queued(&mut cur, &mut ctx, 1,
        &mut |_| Some(entry(1)), &mut |_| None,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["make_queued:5", "notify_load:p.nif:1:1"]);
}

fn route() -> RouteOwner {
    RouteOwner { state: 5, tasks_empty: Some(true), related_asset: None, asset: Some(9),
                 is_player: false, special220: false, special224: false }
}

#[test]
fn route_direct() {
    let events = RefCell::new(Vec::new());
    route_task(&route(),
        &mut || true, &mut || true, &mut || false,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["queue_route"]);
}

#[test]
fn route_io_when_special() {
    let events = RefCell::new(Vec::new());
    let mut o = route();
    o.special224 = true;
    route_task(&o,
        &mut || true, &mut || true, &mut || false,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["io_route"]);
}

#[test]
fn route_early_returns() {
    let events = RefCell::new(Vec::new());
    let mut o = route();
    o.state = 3;
    route_task(&o, &mut || true, &mut || true, &mut || false,
        &mut |e| events.borrow_mut().push(e.to_string()));
    o.state = 6;
    route_task(&o, &mut || true, &mut || true, &mut || false,
        &mut |e| events.borrow_mut().push(e.to_string()));
    o.state = 5;
    o.tasks_empty = Some(false);
    route_task(&o, &mut || true, &mut || true, &mut || false,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert!(events.borrow().is_empty());
}

#[test]
fn route_assigns_asset_from_related() {
    let events = RefCell::new(Vec::new());
    let mut o = route();
    o.asset = None;
    o.related_asset = Some(9);
    route_task(&o,
        &mut || true, &mut || true, &mut || false,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["assign_asset:9", "queue_route"]);
}
