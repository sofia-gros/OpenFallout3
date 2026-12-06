use super::*;
use crate::reatk_b1_420000c::chain::Chain;
use std::cell::RefCell;

#[test]
fn notify_all_visits_each_node_with_tag9_and_restores() {
    let chain = Chain::from_items(vec![5, 7, 9]);
    let mut tag = 3i32;
    let seen = RefCell::new(Vec::new());
    let n = notify_all(&chain, 42, &mut tag, &mut |item, value, tag_now| {
        seen.borrow_mut().push((item, value, tag_now));
    });
    assert_eq!(n, 3);
    assert_eq!(*seen.borrow(), vec![(5, 42, 9), (7, 42, 9), (9, 42, 9)]);
    assert_eq!(tag, 3);
}

#[test]
fn notify_all_single_node() {
    let chain = Chain::from_items(vec![11]);
    let mut tag = 0i32;
    let n = notify_all(&chain, 1, &mut tag, &mut |_, _, _| {});
    assert_eq!(n, 1);
}

fn queued(events: &RefCell<Vec<String>>) -> QueuedRef {
    QueuedRef { state: 0, memory_context: 77, ref_id: 5, cell: 9, model: Some(31) }
}

#[test]
fn queued_canceled_returns_after_context_scope() {
    let events = RefCell::new(Vec::new());
    let mut q = queued(&events);
    q.state = 6;
    let mut ctx = 1i32;
    process_queued(&mut q, &mut ctx, &mut |e: &str| events.borrow_mut().push(e.to_string()),
        &mut |_| false, &mut |_| false, &mut |_| true, &mut |_| false);
    assert!(events.borrow().is_empty());
    assert_eq!(ctx, 1);
}

#[test]
fn queued_full_path_order() {
    let events = RefCell::new(Vec::new());
    let mut q = queued(&events);
    let mut ctx = 1i32;
    process_queued(&mut q, &mut ctx, &mut |e: &str| events.borrow_mut().push(e.to_string()),
        &mut |_| false, &mut |_| false, &mut |_| true, &mut |_| true);
    assert_eq!(*events.borrow(), vec![
        "load_model:5:31", "queue_task:5:9", "remove_ref:5", "release_lock:9", "release_script:9"]);
    assert_eq!(ctx, 1);
}

#[test]
fn queued_disabled_skips_load_but_still_removes_and_releases() {
    let events = RefCell::new(Vec::new());
    let mut q = queued(&events);
    q.model = None;
    let mut ctx = 1i32;
    process_queued(&mut q, &mut ctx, &mut |e: &str| events.borrow_mut().push(e.to_string()),
        &mut |_| true, &mut |_| false, &mut |_| true, &mut |_| false);
    assert_eq!(*events.borrow(), vec!["remove_ref:5", "release_lock:9"]);
}

#[test]
fn queued_no_cell_skips_releases() {
    let events = RefCell::new(Vec::new());
    let mut q = queued(&events);
    q.cell = 0;
    let mut ctx = 1i32;
    process_queued(&mut q, &mut ctx, &mut |e: &str| events.borrow_mut().push(e.to_string()),
        &mut |_| false, &mut |_| true, &mut |_| false, &mut |_| false);
    assert_eq!(*events.borrow(), vec!["remove_ref:5"]);
}

#[test]
fn singleton_creates_once_with_context_0x21() {
    let mut slot: Option<u32> = None;
    let mut ctx = 5i32;
    let mut made = 0;
    let a = get_or_create_singleton(&mut slot, &mut ctx, |v| { made += 1; assert_eq!(v, 0x21); 77 });
    let b = get_or_create_singleton(&mut slot, &mut ctx, |_| { made += 1; 78 });
    assert_eq!((a, b, made, ctx), (77, 77, 1, 5));
}

struct FakeMap { values: Vec<Option<u32>>, idx: usize }
impl MapSource for FakeMap {
    fn next(&mut self, flags: &mut u8) -> Option<u32> {
        let v = self.values[self.idx];
        self.idx += 1;
        if self.idx >= self.values.len() { *flags |= 2; }
        v
    }
}

#[test]
fn drain_three_maps_order_and_loops() {
    let events = RefCell::new(Vec::new());
    let mut m1 = FakeMap { values: vec![Some(1), None, Some(2)], idx: 0 };
    let mut m2 = FakeMap { values: vec![Some(3)], idx: 0 };
    let mut m3 = FakeMap { values: vec![None], idx: 0 };
    drain_three_maps(
        &mut || events.borrow_mut().push("begin".into()),
        &mut m1, &mut m2, &mut m3,
        &mut |v| events.borrow_mut().push(format!("submit:{v}")),
        &mut |mode| events.borrow_mut().push(format!("source_mode:{mode}")),
        &mut || events.borrow_mut().push("slot50".into()),
        &mut || events.borrow_mut().push("end".into()),
    );
    assert_eq!(*events.borrow(), vec!["begin", "submit:1", "submit:2", "source_mode:0", "submit:3", "slot50", "end"]);
}
