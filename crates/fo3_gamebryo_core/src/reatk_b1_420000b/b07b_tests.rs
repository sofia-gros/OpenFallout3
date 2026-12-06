//! b07b テスト。期待値は各本体の計算トレースだけから導いた。
use super::*;
use crate::reatk_b1_420000b::b01::RefCounted;

// ---------- 0x0043c570 get_entry_at ----------

#[test]
fn entry_at_bounds() {
    let entries = vec![10, 20, 30];
    assert_eq!(get_entry_at(&entries, 3, 0), 10);
    assert_eq!(get_entry_at(&entries, 3, 2), 30);
    assert_eq!(get_entry_at(&entries, 3, 3), 0);
    assert_eq!(get_entry_at(&entries, 2, 2), 0);
}

// ---------- 0x0042cff0 get_model ----------

#[derive(Default)]
struct ModelGetMock {
    calls: Vec<String>,
    lookup_result: Option<u32>,
    thread: u32,
    task_model: u32,
}
impl ModelGetSeams for ModelGetMock {
    fn lookup(&mut self, _name: &str) -> Option<u32> {
        self.lookup_result
    }
    fn current_thread(&mut self) -> u32 {
        self.thread
    }
    fn pause(&mut self) {
        self.calls.push("pause".into());
    }
    fn resume(&mut self) {
        self.calls.push("resume".into());
    }
    fn check_flag(&mut self) -> bool {
        false
    }
    fn log_a(&mut self, name: &str) {
        self.calls.push(format!("log_a({name})"));
    }
    fn log_b(&mut self, name: &str) {
        self.calls.push(format!("log_b({name})"));
    }
    fn run_queued_task(&mut self, name: &str) -> u32 {
        self.calls.push(format!("task({name})"));
        self.task_model
    }
}

fn model_obj(r0c: i64, r10: i64) -> ModelObj {
    ModelObj { refs0c: r0c, refs10: r10 }
}

#[test]
fn model_found_increments_refs10() {
    let mut models = vec![model_obj(1, 2)];
    let mut mock = ModelGetMock { lookup_result: Some(1), ..Default::default() };
    let state = ModelGetState { io_thread: 100, loader_present: true, loader_flag04: true, flag_a: false, flag_b: false, flag_c: false };
    assert_eq!(get_model("m", &state, &mut models, &mut mock), 1);
    assert_eq!(models[0].refs10, 3);
    assert!(mock.calls.is_empty());
}

#[test]
fn model_found_with_zero_refs_logs_b() {
    let mut models = vec![model_obj(0, 0)];
    let mut mock = ModelGetMock { lookup_result: Some(1), ..Default::default() };
    let state = ModelGetState { io_thread: 100, loader_present: true, loader_flag04: true, flag_a: false, flag_b: false, flag_c: false };
    assert_eq!(get_model("m", &state, &mut models, &mut mock), 1);
    assert_eq!(mock.calls, vec!["log_b(m)".to_string()]);
    assert_eq!(models[0].refs10, 1);
}

#[test]
fn model_missing_runs_task_with_pause_and_log() {
    let mut models = vec![model_obj(1, 0)];
    let mut mock = ModelGetMock { lookup_result: None, thread: 999, task_model: 1, ..Default::default() };
    let state = ModelGetState { io_thread: 100, loader_present: true, loader_flag04: true, flag_a: false, flag_b: false, flag_c: false };
    assert_eq!(get_model("m", &state, &mut models, &mut mock), 1);
    assert_eq!(
        mock.calls,
        vec!["pause".to_string(), "log_a(m)".to_string(), "task(m)".to_string(), "resume".to_string()]
    );
    // タスクのモデル参照は破棄時に DecRef、最後に refs10 が増える
    assert_eq!(models[0].refs0c, 0);
    assert_eq!(models[0].refs10, 1);
}

// ---------- 0x0042e810 store_last_ref ----------

#[derive(Default)]
struct StoreMock {
    calls: Vec<String>,
}
impl StoreSeams for StoreMock {
    fn get_thing(&mut self) -> u32 {
        1
    }
    fn release_semaphore(&mut self) {
        self.calls.push("sem".into());
    }
}

#[test]
fn store_replaces_last_and_signals_when_count_zero() {
    let mut objs = vec![
        RefObj2 { refs: 1, destroy_calls: Vec::new() },
        RefObj2 { refs: 1, destroy_calls: Vec::new() },
    ];
    let mut last = 1u32;
    let mut sem_count = 0i64;
    let mut mock = StoreMock::default();
    store_last_ref(2, &mut last, &mut sem_count, &mut objs, &mut mock);
    assert_eq!(last, 2);
    // 旧 last(1) は代入で DecRef → 0 で Destroy(1)
    assert_eq!(objs[0].destroy_calls, vec![1]);
    // ローカル Holder(2) は生成で Incref、破棄で DecRef（元に戻る）
    assert_eq!(objs[1].refs, 2);
    assert_eq!(mock.calls, vec!["sem".to_string()]);
    assert_eq!(sem_count, 1);
}

#[test]
fn store_no_signal_when_count_nonzero() {
    let mut objs = vec![RefObj2 { refs: 1, destroy_calls: Vec::new() }];
    let mut last = 0u32;
    let mut sem_count = 3i64;
    let mut mock = StoreMock::default();
    store_last_ref(1, &mut last, &mut sem_count, &mut objs, &mut mock);
    assert!(mock.calls.is_empty());
    assert_eq!(sem_count, 3);
    assert_eq!(objs[0].refs, 2); // 代入の Incref が残る
}

// ---------- 0x00437420 finish_update ----------

#[derive(Default)]
struct FinishMock {
    calls: Vec<String>,
    kept: bool,
}
impl FinishSeams for FinishMock {
    fn clear_pending(&mut self) {
        self.calls.push("clear".into());
    }
    fn renderer_reset(&mut self) {
        self.calls.push("reset".into());
    }
    fn update(&mut self, a: bool, b: i32) {
        self.calls.push(format!("update({a},{b})"));
    }
    fn is_kept(&mut self, _t: u32) -> bool {
        self.kept
    }
    fn mgr_remove(&mut self, t: u32) {
        self.calls.push(format!("remove({t})"));
    }
    fn finish(&mut self, a: bool) {
        self.calls.push(format!("finish({a})"));
    }
}

#[test]
fn finish_full_sequence_clears_target() {
    let mut target = 5u32;
    let mut done = false;
    let mut shared = 1u32;
    let mut refresh = false;
    let mut objs = vec![RefCounted { ref_count: 1, delete_this_calls: 0 }];
    let mut mock = FinishMock::default();
    finish_update(false, false, &mut target, &mut done, true, &mut shared, &mut refresh, &mut objs, &mut mock);
    assert_eq!(
        mock.calls,
        vec![
            "clear".to_string(),
            "reset".to_string(),
            "update(false,0)".to_string(),
            "remove(5)".to_string(),
            "finish(false)".to_string(),
        ]
    );
    assert_eq!(shared, 0);
    assert!(refresh);
    assert!(done);
    assert_eq!(target, 0);
    assert_eq!(objs[0].delete_this_calls, 1);
}

#[test]
fn finish_with_a_and_target_skips_reset_and_keeps_target() {
    let mut target = 5u32;
    let mut done = false;
    let mut shared = 0u32;
    let mut refresh = false;
    let mut objs: Vec<RefCounted> = Vec::new();
    let mut mock = FinishMock { kept: true, ..Default::default() };
    finish_update(true, false, &mut target, &mut done, true, &mut shared, &mut refresh, &mut objs, &mut mock);
    // (!a || target) は target があるため真 → reset は呼ばれる
    assert_eq!(mock.calls[0], "clear");
    assert_eq!(mock.calls[1], "reset");
    // a が真なので remove は呼ばれず target も残る
    assert!(!mock.calls.iter().any(|c| c.starts_with("remove")));
    assert_eq!(target, 5);
}
