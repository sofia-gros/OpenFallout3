//! b02 テスト。期待値は各本体の計算トレースだけから導いた。
use super::*;

// ---------- 0x00433570 touch_mru_item ----------

#[test]
fn mru_present_item_moves_to_front() {
    let mut items = vec![10, 20, 30, 40];
    let mut evicted = Vec::new();
    touch_mru_item(&mut items, 4, 30, &mut |_| true, &mut |v| evicted.push(v));
    assert_eq!(items, vec![30, 10, 20, 40]);
    assert!(evicted.is_empty());
}

#[test]
fn mru_present_front_item_stays() {
    let mut items = vec![10, 20, 30, 40];
    touch_mru_item(&mut items, 4, 10, &mut |_| true, &mut |_| {});
    assert_eq!(items, vec![10, 20, 30, 40]);
}

#[test]
fn mru_absent_evicts_last_and_shifts() {
    let mut items = vec![10, 20, 30, 40];
    let mut evicted = Vec::new();
    touch_mru_item(&mut items, 4, 99, &mut |_| false, &mut |v| evicted.push(v));
    assert_eq!(evicted, vec![40]);
    assert_eq!(items, vec![99, 10, 20, 30]);
}

#[test]
fn mru_absent_with_empty_last_evicts_nothing() {
    let mut items = vec![10, 20, 0, 0];
    let mut evicted = Vec::new();
    touch_mru_item(&mut items, 4, 99, &mut |_| false, &mut |v| evicted.push(v));
    assert!(evicted.is_empty());
    assert_eq!(items, vec![99, 10, 20, 0]);
}

// ---------- 0x00433800 remove_and_evict_item ----------

#[test]
fn remove_found_evicts_clears_and_compacts() {
    let mut items = vec![10, 20, 30, 40];
    let mut evicted = Vec::new();
    let mut dirty = false;
    remove_and_evict_item(&mut items, 4, 20, &mut |v| evicted.push(v), &mut dirty);
    assert_eq!(evicted, vec![20]);
    assert_eq!(items, vec![10, 30, 40, 0]);
    assert!(dirty);
}

#[test]
fn remove_not_found_still_clears_last_and_dirties() {
    let mut items = vec![10, 20, 30, 40];
    let mut evicted = Vec::new();
    let mut dirty = false;
    remove_and_evict_item(&mut items, 4, 99, &mut |v| evicted.push(v), &mut dirty);
    assert!(evicted.is_empty());
    // 見つからなくても末尾は 0 にされ dirty が立つ（本体トレース）
    assert_eq!(items, vec![10, 20, 30, 0]);
    assert!(dirty);
}

// ---------- 0x00430bc0 update_queued_states ----------

#[test]
fn queued_states_update_only_when_changed() {
    // ref 1 → obj 100（target 一致・チェック真 → state 0）
    // ref 2 → obj 200（mgr が state 7 を返す。現在値 7 なので書かない）
    let refs = vec![
        RefView { field_3c: 100 },
        RefView { field_3c: 200 },
        RefView { field_3c: 0 },
    ];
    let mut queues = vec![
        QueuedEntry { flags: 3 << 16, state_sets: Vec::new() },
        QueuedEntry { flags: 7 << 16, state_sets: Vec::new() },
        QueuedEntry { flags: 0, state_sets: Vec::new() },
    ];
    let mut iter = IterState::default();
    let mut step = 0usize;
    let pairs: Vec<(u32, u32)> = vec![(1, 1), (2, 2), (3, 3)];
    update_queued_states(
        &refs,
        &mut queues,
        100,
        &mut |state, key, value| {
            if step < pairs.len() {
                *key = pairs[step].0;
                *value = pairs[step].1;
                step += 1;
                if step == pairs.len() {
                    state.flags |= 2;
                }
                true
            } else {
                state.flags |= 2;
                false
            }
        },
        &mut iter,
        &mut |_r| true,
        &mut |_obj, _flag| 7,
    );
    assert_eq!(queues[0].state_sets, vec![0]);
    assert!(queues[1].state_sets.is_empty());
    assert!(queues[2].state_sets.is_empty());
}

// ---------- 0x004344f0 replace_item ----------

#[test]
fn replace_destroys_and_frees_different_old() {
    let mut slot = 5u32;
    let events = std::cell::RefCell::new(Vec::new());
    replace_item(&mut slot, 9, &mut |v| events.borrow_mut().push(format!("destroy({v})")), &mut |v| events.borrow_mut().push(format!("free({v})")));
    assert_eq!(*events.borrow(), vec!["destroy(5)".to_string(), "free(5)".to_string()]);
    assert_eq!(slot, 9);
}

#[test]
fn replace_same_or_null_old_does_nothing_extra() {
    let events = std::cell::RefCell::new(Vec::new());
    let mut slot = 5u32;
    replace_item(&mut slot, 5, &mut |v| events.borrow_mut().push(format!("{v}")), &mut |v| events.borrow_mut().push(format!("{v}")));
    assert_eq!(slot, 5);
    let mut slot = 0u32;
    replace_item(&mut slot, 3, &mut |v| events.borrow_mut().push(format!("{v}")), &mut |v| events.borrow_mut().push(format!("{v}")));
    assert_eq!(slot, 3);
    assert!(events.borrow().is_empty());
}

// ---------- 0x004365d0 move_to_cell_test ----------

#[derive(Default)]
struct MoveMock {
    ticks: Vec<u32>,
    tick_idx: usize,
    calls: Vec<String>,
}
impl MoveSeams for MoveMock {
    fn log(&mut self, msg: String) {
        self.calls.push(format!("log:{msg}"));
    }
    fn tick(&mut self) -> u32 {
        let v = self.ticks[self.tick_idx];
        self.tick_idx += 1;
        v
    }
    fn load_cell(&mut self, a: i32, cell: u32) {
        self.calls.push(format!("load({a},{cell})"));
    }
    fn set_mode(&mut self, v: i32) {
        self.calls.push(format!("mode({v})"));
    }
    fn set_float(&mut self, v: f32) {
        self.calls.push(format!("float({v})"));
    }
    fn mgr_call(&mut self, which: u8) {
        self.calls.push(format!("mgr({which})"));
    }
    fn set_type(&mut self, ty: u32) {
        self.calls.push(format!("type({ty})"));
    }
}

#[test]
fn move_null_cell_noop() {
    let mut mock = MoveMock::default();
    move_to_cell_test(None, 4, 0, &mut mock);
    assert!(mock.calls.is_empty());
}

#[test]
fn move_interior_logs_and_runs_sequence() {
    let cell = CellInfo { id: 0x1a2b, flags: 1, name: Some("Vault".into()), grid_x: 0, grid_y: 0 };
    // begin=1000, end=2500, total 用 tick= 3661000 → total-start(0)=3661000 → 1:01:01
    let mut mock = MoveMock { ticks: vec![1000, 2500, 3661000], ..Default::default() };
    move_to_cell_test(Some(&cell), 5, 0, &mut mock);
    assert_eq!(
        mock.calls,
        vec![
            "log:Moving to interior cell 00001A2B Vault".to_string(),
            "load(0,6699)".to_string(),
            "mode(5)".to_string(),
            "log:Interior cell finished loading in 1.50 seconds.  Total test time: 01:01:01".to_string(),
            "float(120)".to_string(),
            "mgr(1)".to_string(),
            "mgr(2)".to_string(),
            "mgr(1)".to_string(),
            "type(5)".to_string(),
        ]
    );
}

#[test]
fn move_exterior_type_other_skips_set_type() {
    let cell = CellInfo { id: 0xff, flags: 0, name: None, grid_x: -3, grid_y: 7 };
    let mut mock = MoveMock { ticks: vec![0, 500, 500], ..Default::default() };
    move_to_cell_test(Some(&cell), 2, 0, &mut mock);
    assert_eq!(mock.calls[0], "log:Moving to exterior cell 000000FF (-3,7) ");
    assert_eq!(
        mock.calls[3],
        "log:Exterior cell (-3,7) finished loading in 0.50 seconds.  Total test time: 00:00:00"
    );
    assert!(!mock.calls.iter().any(|c| c.starts_with("type(")));
}

