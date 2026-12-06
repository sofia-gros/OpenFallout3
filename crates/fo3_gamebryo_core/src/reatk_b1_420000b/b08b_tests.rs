//! b08b テスト。期待値は各本体の計算トレースだけから導いた。
use super::*;
use crate::reatk_b1_420000b::b01::RefCounted;

// ---------- 0x00435200 count_extra_recursive ----------

fn tree_node(children: Vec<u32>, cont: bool, leaf: bool, flags: u8, extra: u16) -> TreeNode {
    TreeNode {
        children,
        is_container: cont,
        is_leaf: leaf,
        flags30: flags,
        extra_count: extra,
        ref_count: 1,
        v01_calls: 0,
    }
}

#[test]
fn count_extra_sums_matching_leaves() {
    // root の子: 1=コンテナ（子に 3=リーフ extra 10）, 2=リーフ（flags bit0 で除外）
    let mut nodes = vec![
        tree_node(vec![2, 3], false, false, 0, 0),
        tree_node(vec![4], true, false, 0, 0),
        tree_node(vec![], false, true, 1, 99),
        tree_node(vec![], false, true, 0, 10),
    ];
    // flag=false: リーフ 3 は flags&1 で除外、リーフ 4 は 10
    assert_eq!(count_extra_recursive(&mut nodes, 1, false), 10);
    // flag=true: 両方数える
    assert_eq!(count_extra_recursive(&mut nodes, 1, true), 109);
    assert_eq!(count_extra_recursive(&mut nodes, 0, true), 0);
}

// ---------- 0x00435fb0 set_current_cell ----------

#[derive(Default)]
struct SwitchMock {
    calls: Vec<String>,
    sweep_result: i32,
    call_b_result: i32,
    tex_result: u32,
}
impl CellSwitchSeams for SwitchMock {
    fn call_a(&mut self) {
        self.calls.push("a".into());
    }
    fn sweep(&mut self, a: i32, cell: u32) -> i32 {
        self.calls.push(format!("sweep({a},{cell})"));
        self.sweep_result
    }
    fn call_b(&mut self, a: i32) -> i32 {
        self.calls.push(format!("b({a})"));
        self.call_b_result
    }
    fn release(&mut self, a: i32) {
        self.calls.push(format!("release({a})"));
    }
    fn extra_call(&mut self, extra: u32) {
        self.calls.push(format!("extra({extra})"));
    }
    fn set_key(&mut self, key: i32) {
        self.calls.push(format!("key({key})"));
    }
    fn refresh(&mut self) {
        self.calls.push("refresh".into());
    }
    fn apply_cell(&mut self, cell: u32) {
        self.calls.push(format!("apply({cell})"));
    }
    fn load_tex(&mut self, name: &str, _a: i32, _b: i32) -> u32 {
        self.calls.push(format!("tex({name})"));
        self.tex_result
    }
    fn sub_assign(&mut self, v: u32) {
        self.calls.push(format!("sub({v})"));
    }
    fn sub_clear(&mut self) {
        self.calls.push("sub_clear".into());
    }
}

fn switch_cell(id: u32, name: Option<&str>) -> SwitchCell {
    SwitchCell { id, extra: 0, key48: 77, name: name.map(|s| s.to_string()), check_result: true }
}

#[test]
fn switch_same_or_null_cell_noop() {
    let mut owner = SwitchOwner { current: 5, field34: 0, fields: [0; 6] };
    let mut flag_b = false;
    let mut tls = 0i32;
    let mut objs: Vec<RefCounted> = Vec::new();
    let mut mock = SwitchMock::default();
    set_current_cell(None, &mut owner, false, &mut flag_b, &mut tls, &mut objs, &mut mock);
    set_current_cell(Some(&switch_cell(5, None)), &mut owner, false, &mut flag_b, &mut tls, &mut objs, &mut mock);
    assert!(mock.calls.is_empty());
}

#[test]
fn switch_full_sequence_with_name() {
    let mut owner = SwitchOwner { current: 5, field34: 0, fields: [0; 6] };
    let mut flag_b = true;
    let mut tls = 0i32;
    let mut objs = vec![RefCounted { ref_count: 1, delete_this_calls: 0 }];
    let mut mock = SwitchMock { sweep_result: 2, tex_result: 1, ..Default::default() };
    let cell = switch_cell(9, Some("tex.dds"));
    set_current_cell(Some(&cell), &mut owner, true, &mut flag_b, &mut tls, &mut objs, &mut mock);
    assert_eq!(
        mock.calls,
        vec![
            "sweep(1,5)".to_string(),
            "b(1)".to_string(),
            "release(0)".to_string(),
            "key(77)".to_string(),
            "a".to_string(),
            "refresh".to_string(),
            "apply(9)".to_string(),
            "tex(tex.dds)".to_string(),
            "sub(1)".to_string(),
        ]
    );
    assert_eq!(owner.current, 9);
    assert_eq!(owner.fields, [i32::MAX; 6]);
    assert!(!flag_b); // check_result=true の否定
    assert_eq!(tls, 0);
    // result の RefPtr 破棄で DecRef
    assert_eq!(objs[0].delete_this_calls, 1);
}

#[test]
fn switch_without_name_clears_sub() {
    let mut owner = SwitchOwner { current: 0, field34: 1, fields: [0; 6] };
    let mut flag_b = false;
    let mut tls = 0i32;
    let mut objs: Vec<RefCounted> = Vec::new();
    let mut mock = SwitchMock { sweep_result: 0, ..Default::default() };
    let cell = switch_cell(9, None);
    set_current_cell(Some(&cell), &mut owner, true, &mut flag_b, &mut tls, &mut objs, &mut mock);
    // field34 非 0: 先に call_a、call_b は呼ばれない。count 0 で release なし
    assert_eq!(mock.calls[0], "a");
    assert!(!mock.calls.iter().any(|c| c.starts_with("b(")));
    assert!(!mock.calls.iter().any(|c| c.starts_with("release")));
    assert_eq!(mock.calls.last().unwrap(), "sub_clear");
    assert!(!flag_b); // check_result=true の否定
}

// ---------- 0x004353f0 load_texture ----------

#[derive(Default)]
struct TexMock {
    calls: Vec<String>,
    found: u32,
    exists: bool,
    created: u32,
    thread: u32,
}
impl TexSeams for TexMock {
    fn lookup_tex(&mut self, _name: &str) -> u32 {
        self.found
    }
    fn exists_check(&mut self, _name: &str, _archive: u32) -> bool {
        self.exists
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
    fn create_tex(&mut self, name: &str) -> u32 {
        self.calls.push(format!("create({name})"));
        self.created
    }
    fn post_load(&mut self, tex: u32) {
        self.calls.push(format!("post({tex})"));
    }
    fn log(&mut self, name: &str) {
        self.calls.push(format!("log({name})"));
    }
}

#[test]
fn texture_cache_hit_returns_early() {
    let mut out = 0u32;
    let mut objs: Vec<RefCounted> = Vec::new();
    let mut mock = TexMock { found: 3, ..Default::default() };
    load_texture("t.dds", &mut out, true, false, 1, &mut objs, &mut mock);
    assert_eq!(out, 3);
    assert!(mock.calls.is_empty());
}

#[test]
fn texture_quiet_miss_returns_without_create() {
    let mut out = 0u32;
    let mut objs: Vec<RefCounted> = Vec::new();
    let mut mock = TexMock { found: 0, exists: false, ..Default::default() };
    load_texture("t.dds", &mut out, true, false, 1, &mut objs, &mut mock);
    assert_eq!(out, 0);
    assert!(mock.calls.is_empty());
}

#[test]
fn texture_create_and_post_load() {
    let mut out = 0u32;
    let mut objs: Vec<RefCounted> = Vec::new();
    let mut mock = TexMock { found: 0, exists: true, created: 4, thread: 2, ..Default::default() };
    load_texture("t.dds", &mut out, false, true, 1, &mut objs, &mut mock);
    assert_eq!(out, 4);
    assert_eq!(
        mock.calls,
        vec!["pause".to_string(), "create(t.dds)".to_string(), "resume".to_string(), "post(4)".to_string()]
    );
}

#[test]
fn texture_create_failure_logs_when_not_quiet() {
    let mut out = 0u32;
    let mut objs: Vec<RefCounted> = Vec::new();
    let mut mock = TexMock { found: 0, exists: true, created: 0, thread: 1, ..Default::default() };
    load_texture("t.dds", &mut out, false, false, 1, &mut objs, &mut mock);
    assert_eq!(mock.calls, vec!["create(t.dds)".to_string(), "log(t.dds)".to_string()]);
}

// ---------- 0x0043bd10 get_entry_255 ----------

#[test]
fn entry_255_bounds() {
    let mut entries = [0u32; 255];
    entries[0] = 10;
    entries[254] = 20;
    assert_eq!(get_entry_255(&entries, 0), 10);
    assert_eq!(get_entry_255(&entries, 254), 20);
    assert_eq!(get_entry_255(&entries, 255), 0);
    assert_eq!(get_entry_255(&entries, -1), 0);
}
