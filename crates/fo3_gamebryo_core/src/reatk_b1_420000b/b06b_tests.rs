//! b06b テスト。期待値は各本体の計算トレースだけから導いた。
use super::*;

// ---------- 0x0042e700 process_record ----------

#[derive(Default)]
struct RecordMock {
    calls: Vec<String>,
}
impl RecordSeams for RecordMock {
    fn prepare(&mut self, _c: u32) {
        self.calls.push("prepare".into());
    }
    fn get_groups(&mut self, _c: u32) -> Option<GroupList> {
        Some(GroupList {
            groups: vec![
                Group { elements: vec![10, 20] },
                Group { elements: vec![30] },
            ],
        })
    }
    fn process(&mut self, element: u32, kind: u32, _r: u32, _c: u32) {
        self.calls.push(format!("process({element},{kind})"));
    }
    fn finish(&mut self, _r: u32) {
        self.calls.push("finish".into());
    }
}

#[test]
fn record_processes_all_elements_with_kind() {
    let record = ProcessRecord { key: 7 << 16, owner: 3, container: 9 };
    let mut tls = 59i32;
    let mut mock = RecordMock::default();
    process_record(&record, 1, &mut tls, &mut mock);
    assert_eq!(
        mock.calls,
        vec![
            "prepare".to_string(),
            "process(10,7)".to_string(),
            "process(20,7)".to_string(),
            "process(30,7)".to_string(),
            "finish".to_string(),
        ]
    );
    assert_eq!(tls, 59); // スコープ復元
}

// ---------- 0x0043ba00 destroy_setting ----------

#[derive(Default)]
struct SettingMock {
    calls: Vec<String>,
}
impl SettingSeams for SettingMock {
    fn create_collection(&mut self) -> u32 {
        self.calls.push("create".into());
        8
    }
    fn register(&mut self, coll: u32, setting: u32) {
        self.calls.push(format!("register({coll},{setting})"));
    }
}

#[test]
fn setting_destroy_creates_singleton_once_and_registers() {
    let mut singleton = 0u32;
    let mut mock = SettingMock::default();
    destroy_setting(5, &mut singleton, &mut mock);
    assert_eq!(singleton, 8);
    destroy_setting(6, &mut singleton, &mut mock);
    assert_eq!(
        mock.calls,
        vec!["create".to_string(), "register(8,5)".to_string(), "register(8,6)".to_string()]
    );
}

// ---------- 0x00430cd0 drain_thread_items ----------

#[test]
fn drain_calls_v14_until_empty_and_returns_true() {
    let mut items = vec![5u32, 6, 0].into_iter();
    let mut calls = Vec::new();
    let r = drain_thread_items(
        &mut || items.next().unwrap_or(0),
        &mut |item| calls.push(item),
    );
    assert!(r);
    assert_eq!(calls, vec![5, 6]);
}

// ---------- 0x0042b6a0 process_all_values ----------

#[test]
fn values_result_is_bitwise_and_of_bytes() {
    // 初期 1、値 0xff → 1、値 0xfe → 0、その後も全ノード呼ばれる
    let mut calls = Vec::new();
    let r = process_all_values(3, &[10, 20, 30], &mut |v| {
        calls.push(v);
        match v {
            10 => 0xff,
            20 => 0xfe,
            _ => 0xff,
        }
    });
    assert_eq!(r, 0);
    assert_eq!(calls, vec![10, 20, 30]);
}

#[test]
fn values_zero_field_skips_all() {
    let mut calls = Vec::new();
    let r = process_all_values(0, &[10], &mut |v| {
        calls.push(v);
        0xff
    });
    assert_eq!(r, 0);
    assert!(calls.is_empty());
}
