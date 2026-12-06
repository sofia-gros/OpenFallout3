//! b04 テスト。期待値は各本体の計算トレースだけから導いた。
use super::*;
use crate::reatk_b1_420000b::b01::RefCounted;

// ---------- 0x00439940 update_grid_position ----------

#[derive(Default)]
struct GridMock {
    calls: Vec<String>,
}
impl GridSeams for GridMock {
    fn set_value(&mut self, v: u32) {
        self.calls.push(format!("set({v})"));
    }
    fn inner_update(&mut self, has_pos: bool, flags: u32) {
        self.calls.push(format!("inner({has_pos},{flags})"));
    }
    fn finish(&mut self) {
        self.calls.push("finish".into());
    }
}

#[test]
fn grid_blocked_by_mgr_absent_or_field_or_flag() {
    let mut owner = GridOwner { x: 1, y: 2, x2: 0, y2: 0, field34: 0, field88: 1 };
    let mut mock = GridMock::default();
    let mgr = MgrState { present: false, flag: 0, value: 9 };
    update_grid_position(&mut owner, &mgr, Some([0.0, 0.0]), 0, |v| v as i32, &mut mock);
    assert!(mock.calls.is_empty());
    let mgr = MgrState { present: true, flag: 0, value: 9 };
    owner.field34 = 3;
    update_grid_position(&mut owner, &mgr, Some([0.0, 0.0]), 0, |v| v as i32, &mut mock);
    assert!(mock.calls.is_empty());
    owner.field34 = 0;
    let mgr = MgrState { present: true, flag: 1, value: 9 };
    update_grid_position(&mut owner, &mgr, Some([0.0, 0.0]), 0, |v| v as i32, &mut mock);
    assert!(mock.calls.is_empty());
}

#[test]
fn grid_updates_from_position_and_mirrors() {
    let mut owner = GridOwner { x: 1, y: 2, x2: 0, y2: 0, field34: 0, field88: 0 };
    let mut mock = GridMock::default();
    let mgr = MgrState { present: true, flag: 0, value: 9 };
    // 8192.0 → 8192 >> 12 = 2、4096.0 → 1
    update_grid_position(&mut owner, &mgr, Some([8192.0, 4096.0]), 5, |v| v as i32, &mut mock);
    assert_eq!(mock.calls, vec!["set(9)".to_string(), "inner(true,5)".to_string(), "finish".to_string()]);
    assert_eq!((owner.x, owner.y, owner.x2, owner.y2), (2, 1, 2, 1));
}

#[test]
fn grid_without_position_keeps_saved() {
    let mut owner = GridOwner { x: 7, y: 8, x2: 0, y2: 0, field34: 0, field88: 1 };
    let mut mock = GridMock::default();
    let mgr = MgrState { present: true, flag: 0, value: 9 };
    update_grid_position(&mut owner, &mgr, None, 0, |v| v as i32, &mut mock);
    assert_eq!((owner.x, owner.y, owner.x2, owner.y2), (7, 8, 7, 8));
    assert_eq!(mock.calls, vec!["inner(false,0)".to_string(), "finish".to_string()]);
}

// ---------- 0x00430ae0 notify_refs_for_cell ----------

#[derive(Default)]
struct NotifyMock {
    pairs: Vec<(u32, u32)>,
    step: usize,
    notified: Vec<u32>,
}
impl NotifyMock {
    fn next(&mut self, iter: &mut IterState, key: &mut u32, value: &mut u32) -> bool {
        if self.step < self.pairs.len() {
            *key = self.pairs[self.step].0;
            *value = self.pairs[self.step].1;
            self.step += 1;
            if self.step == self.pairs.len() {
                iter.flags |= 2;
            }
            true
        } else {
            iter.flags |= 2;
            false
        }
    }
}

#[test]
fn notify_only_matching_cell_refs_and_decrefs_values() {
    let refs = vec![
        RefCell { cell: 50 },
        RefCell { cell: 60 },
    ];
    let mut objs = vec![
        RefCounted { ref_count: 2, delete_this_calls: 0 },
        RefCounted { ref_count: 1, delete_this_calls: 0 },
    ];
    let mut mock = NotifyMock { pairs: vec![(1, 1), (2, 2)], ..Default::default() };
    let mut iter = IterState::default();
    let notified = std::cell::RefCell::new(Vec::new());
    notify_refs_for_cell(
        Some((50, 1)),
        &refs,
        &mut objs,
        &mut |it, k, v| mock.next(it, k, v),
        &mut iter,
        &mut |r| notified.borrow_mut().push(r),
    );
    assert_eq!(*notified.borrow(), vec![1]);
    // 値スマートポインタは各反復の終わりに DecRef される
    assert_eq!(objs[0].ref_count, 1);
    assert_eq!(objs[1].ref_count, 0);
    assert_eq!(objs[1].delete_this_calls, 1);
}

#[test]
fn notify_null_or_disabled_cell_noop() {
    let refs: Vec<RefCell> = Vec::new();
    let mut objs: Vec<RefCounted> = Vec::new();
    let mut mock = NotifyMock::default();
    let mut iter = IterState::default();
    let notified = std::cell::RefCell::new(Vec::new());
    notify_refs_for_cell(None, &refs, &mut objs, &mut |it, k, v| mock.next(it, k, v), &mut iter, &mut |r| notified.borrow_mut().push(r));
    notify_refs_for_cell(Some((50, 0)), &refs, &mut objs, &mut |it, k, v| mock.next(it, k, v), &mut iter, &mut |r| notified.borrow_mut().push(r));
    assert!(notified.borrow().is_empty());
}

// ---------- 0x00436aa0 find_slot_for_key ----------

fn slot_obj(rc: i64, f18: i32) -> SlotObj {
    SlotObj { ref_count: rc, field18: f18, delete_this_calls: 0 }
}

#[test]
fn find_slot_returns_2_for_first_free_slot() {
    let nodes = vec![
        KeySlotNode { key: 10, slots: None, next: 2 },
        KeySlotNode { key: 20, slots: Some([1, 2, 3]), next: 0 },
    ];
    let mut objs = vec![slot_obj(1, 5), slot_obj(1, 0), slot_obj(1, 0)];
    let mut out = 0u32;
    let r = find_slot_for_key(&nodes, 1, 20, &mut objs, &mut out);
    assert_eq!(r, 2);
    assert_eq!(out, 2);
    assert_eq!(objs[1].ref_count, 2); // コピー代入で Incref
}

#[test]
fn find_slot_key_only_returns_1_and_missing_returns_0() {
    let nodes = vec![KeySlotNode { key: 20, slots: Some([1, 0, 0]), next: 0 }];
    let mut objs = vec![slot_obj(1, 9)];
    let mut out = 0u32;
    assert_eq!(find_slot_for_key(&nodes, 1, 20, &mut objs, &mut out), 1);
    assert_eq!(out, 0);
    assert_eq!(find_slot_for_key(&nodes, 1, 99, &mut objs, &mut out), 0);
}

#[test]
fn find_slot_initial_out_assignment_decrefs_old() {
    let nodes: Vec<KeySlotNode> = Vec::new();
    let mut objs = vec![slot_obj(1, 0)];
    let mut out = 1u32;
    assert_eq!(find_slot_for_key(&nodes, 0, 20, &mut objs, &mut out), 0);
    assert_eq!(out, 0);
    assert_eq!(objs[0].ref_count, 0);
    assert_eq!(objs[0].delete_this_calls, 1);
}

