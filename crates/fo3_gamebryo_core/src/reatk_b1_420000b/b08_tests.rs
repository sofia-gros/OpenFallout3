//! b08 テスト。期待値は各本体の計算トレースだけから導いた。
use super::*;
use crate::reatk_b1_420000b::chain::Chain;

// ---------- 0x00432d10 vec_differs_from_global ----------

#[test]
fn vec_differs_mask_logic() {
    // 全成分が閾値内 → mask 0xe → false（違いなし）
    assert!(!vec_differs_from_global([0.0005, 0.0, 0.001, 9.0], [0.0, 0.0, 0.0, 0.0]));
    // x だけ閾値超え → mask に 8 が立たない → (mask & 0xe) != 0xe → true
    assert!(vec_differs_from_global([1.0, 0.0, 0.0, 0.0], [0.0; 4]));
    // w だけ閾値超え → mask 0xe のまま → false
    assert!(!vec_differs_from_global([0.0, 0.0, 0.0, 1.0], [0.0; 4]));
}

// ---------- 0x0042a040 copy_text_list ----------

#[derive(Default)]
struct TextMock {
    allocs: Vec<usize>,
}
impl TextListSeams for TextMock {
    fn alloc(&mut self, bytes: usize) {
        self.allocs.push(bytes);
    }
    fn copy_text(&mut self, text: &str) -> String {
        text.to_string()
    }
}

#[test]
fn text_list_copies_in_order_and_stacks_old() {
    let nodes = vec!["one".to_string(), "two".to_string(), "three".to_string()];
    let mut mock = TextMock::default();
    let list = copy_text_list(&nodes, None, &mut mock);
    assert_eq!(list.text, Some("three".to_string()));
    // 旧 text は新しい順に tail の先頭へ積まれる
    assert_eq!(list.tail, vec!["two".to_string(), "one".to_string()]);
    // 確保: リスト 8、コピー (4,4,6)、ノード 8 x2
    assert_eq!(mock.allocs, vec![8, 4, 4, 8, 6, 8]);
}

#[test]
fn text_list_empty_nodes_creates_empty_list() {
    let mut mock = TextMock::default();
    let list = copy_text_list(&[], None, &mut mock);
    assert_eq!(list.text, None);
    assert!(list.tail.is_empty());
    assert_eq!(mock.allocs, vec![8]);
}

// ---------- 0x00429eb0 get_model_id ----------

#[derive(Default)]
struct ModelIdMock {
    calls: Vec<String>,
    lookup_result: Option<u32>,
    thread: u32,
    task_model: u32,
}
impl ModelIdSeams for ModelIdMock {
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
    fn loader_check(&mut self) -> bool {
        false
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
    fn run_queued_task(&mut self, name: &str, a2: i32, a3: bool, flags: u8) -> u32 {
        self.calls.push(format!("task({name},{a2},{a3},{flags})"));
        self.task_model
    }
}

fn model2(r04: i64, r08: i64, f0c: i32) -> ModelObj2 {
    ModelObj2 { refs04: r04, refs08: r08, field0c: f0c }
}

#[test]
fn model_id_found_returns_field_and_increments() {
    let mut models = vec![model2(1, 1, 42)];
    let mut mock = ModelIdMock { lookup_result: Some(1), ..Default::default() };
    let state = ModelIdState { io_thread: 1, loader_present: true, loader_flag04: true, flag_c: false };
    assert_eq!(get_model_id("m", 0, false, false, false, false, &state, &mut models, &mut mock), 42);
    assert_eq!(models[0].refs08, 2);
}

#[test]
fn model_id_no_ref_skips_increment() {
    let mut models = vec![model2(1, 1, 42)];
    let mut mock = ModelIdMock { lookup_result: Some(1), ..Default::default() };
    let state = ModelIdState { io_thread: 1, loader_present: true, loader_flag04: true, flag_c: false };
    assert_eq!(get_model_id("m", 0, false, false, false, true, &state, &mut models, &mut mock), 42);
    assert_eq!(models[0].refs08, 1);
}

#[test]
fn model_id_missing_task_flags_and_result() {
    let mut models = vec![model2(1, 0, 7)];
    let mut mock = ModelIdMock { lookup_result: None, thread: 9, task_model: 1, ..Default::default() };
    let state = ModelIdState { io_thread: 1, loader_present: true, loader_flag04: true, flag_c: false };
    // a5=true → flags は 0x20 | 0x10 = 0x30
    assert_eq!(get_model_id("m", 3, true, false, true, false, &state, &mut models, &mut mock), 7);
    assert_eq!(
        mock.calls,
        vec!["pause".to_string(), "log_a(m)".to_string(), "task(m,3,true,48)".to_string(), "resume".to_string()]
    );
    assert_eq!(models[0].refs04, 0); // タスク破棄で DecRef
    assert_eq!(models[0].refs08, 1);
}

#[test]
fn model_id_missing_and_task_empty_returns_zero() {
    let mut models: Vec<ModelObj2> = Vec::new();
    let mut mock = ModelIdMock { lookup_result: None, thread: 1, task_model: 0, ..Default::default() };
    let state = ModelIdState { io_thread: 1, loader_present: false, loader_flag04: false, flag_c: false };
    assert_eq!(get_model_id("m", 0, false, true, false, false, &state, &mut models, &mut mock), 0);
}

// ---------- 0x00437b60 ensure_notification_value ----------

#[test]
fn ensure_creates_and_notifies_chain_and_other() {
    let chain = Chain::from_items(vec![1, 2, 0]);
    let mut queued = 0u32;
    let mut tls = 0i32;
    let calls = std::cell::RefCell::new(Vec::new());
    ensure_notification_value(
        &mut queued,
        &chain,
        true,
        &mut tls,
        &mut |param| {
            calls.borrow_mut().push(format!("create({param})"));
            9
        },
        &mut |item, ty, v| calls.borrow_mut().push(format!("notify({item},{ty},{v})")),
        &mut |ty, v| calls.borrow_mut().push(format!("other({ty},{v})")),
    );
    assert_eq!(queued, 9);
    assert_eq!(
        *calls.borrow(),
        vec![
            "create(5)".to_string(),
            "notify(1,5,9)".to_string(),
            "notify(2,5,9)".to_string(),
            "other(5,9)".to_string(),
        ]
    );
    assert_eq!(tls, 0);
}

#[test]
fn ensure_existing_value_noop() {
    let chain = Chain::from_items(vec![1]);
    let mut queued = 3u32;
    let mut tls = 0i32;
    let calls = std::cell::RefCell::new(Vec::<String>::new());
    ensure_notification_value(
        &mut queued,
        &chain,
        true,
        &mut tls,
        &mut |_| {
            calls.borrow_mut().push("create".into());
            9
        },
        &mut |_, _, _| calls.borrow_mut().push("notify".into()),
        &mut |_, _| calls.borrow_mut().push("other".into()),
    );
    assert!(calls.borrow().is_empty());
    assert_eq!(queued, 3);
}

