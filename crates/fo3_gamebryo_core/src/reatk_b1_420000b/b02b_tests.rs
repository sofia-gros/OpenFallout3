//! b02b テスト。期待値は各本体の計算トレースだけから導いた。
use super::*;
use crate::reatk_b1_420000b::b01::RefCounted;

// ---------- 0x0043e450 process_node_tree ----------

#[derive(Default)]
struct NodeMock {
    containers: Vec<u32>,
    parents: Vec<u32>,
    kind5: i32,
    entries: Vec<(u8, i32, Option<EntryInfo>)>,
    lookups: Vec<(u8, i32)>,
    kind_calls: Vec<(u32, i32)>,
}
impl NodeSeams for NodeMock {
    fn is_container(&mut self, node: u32) -> bool {
        self.containers.contains(&node)
    }
    fn is_parent(&mut self, node: u32) -> bool {
        self.parents.contains(&node)
    }
    fn kind_value(&mut self, node: u32, kind: i32) -> i32 {
        self.kind_calls.push((node, kind));
        if kind == 5 {
            self.kind5
        } else {
            0
        }
    }
    fn lookup(&mut self, table: u8, key: i32) -> Option<EntryInfo> {
        self.lookups.push((table, key));
        self.entries
            .iter()
            .find(|(t, k, _)| *t == table && *k == key)
            .and_then(|(_, _, e)| e.clone())
    }
}

#[test]
fn node_null_noop() {
    let nodes: Vec<NodeInfo> = Vec::new();
    let mut mock = NodeMock::default();
    process_node_tree(&nodes, &[], 0, 0, &mut mock);
    assert!(mock.lookups.is_empty());
}

#[test]
fn node_container_looks_up_slots_in_trace_order() {
    let nodes = vec![NodeInfo { children: vec![], child_count: 0 }];
    // item id → その unk08 キー
    let item_keys = vec![100, 200, 300, 400, 500, 600];
    let entry = EntryInfo {
        slots: [1, 2, 3, 4, 5], // +04,+08,+0C,+10,+14 の順の id
        count_field: 1 << 4,    // ((x>>4)&0xff) = 1
        items: vec![6],
    };
    let mut mock = NodeMock {
        containers: vec![1],
        kind5: 42,
        entries: vec![(TABLE_A, 42, Some(entry))],
        ..Default::default()
    };
    process_node_tree(&nodes, &item_keys, 1, 0, &mut mock);
    assert_eq!(mock.kind_calls, vec![(1, 3), (1, 5)]);
    // 走査順は +08,+14,+10,+0C,+04 → キー 200,500,400,300,100、その後 items の 600
    assert_eq!(
        mock.lookups,
        vec![
            (TABLE_A, 42),
            (TABLE_B, 200),
            (TABLE_B, 500),
            (TABLE_B, 400),
            (TABLE_B, 300),
            (TABLE_B, 100),
            (TABLE_B, 600),
        ]
    );
}

#[test]
fn node_parent_recurses_children() {
    let nodes = vec![
        NodeInfo { children: vec![2, 0, 3], child_count: 3 },
        NodeInfo { children: vec![], child_count: 0 },
        NodeInfo { children: vec![], child_count: 0 },
    ];
    let mut mock = NodeMock { parents: vec![1], containers: vec![2, 3], kind5: 9, ..Default::default() };
    process_node_tree(&nodes, &[], 1, 0, &mut mock);
    // 子 2 と 3 が container として処理され、それぞれ kind(3), kind(5) が呼ばれる
    assert_eq!(mock.kind_calls, vec![(2, 3), (2, 5), (3, 3), (3, 5)]);
}

// ---------- 0x0043ec60 sort_entries ----------

#[test]
fn ptr_array_set_at_tracks_used() {
    let mut arr = PtrArray { data: vec![0, 0, 0], size: 2, used: 0 };
    arr.set_at(0, 5);
    assert_eq!(arr.used, 1);
    arr.set_at(0, 6);
    assert_eq!(arr.used, 1);
    arr.set_at(0, 0);
    assert_eq!(arr.used, 0);
    arr.set_at(2, 7); // index >= size → size 拡張し used 加算
    assert_eq!(arr.size, 3);
    assert_eq!(arr.used, 1);
}

#[test]
fn sort_with_equal_names_only_fills_null_best() {
    // 本体では比較対象が同一の大域文字列同士なので、比較結果は常に 0
    // → best が非 null の間は入れ替わらない。null の best は後方で埋まる。
    let mut arr = PtrArray { data: vec![0, 9, 7], size: 3, used: 3 };
    let mut cmp_calls = 0u32;
    sort_entries(&mut arr, &mut |_a: &mut PtrArray| {}, &mut || {
        cmp_calls += 1;
        0
    });
    assert_eq!(arr.data, vec![9, 7, 0]);
    assert!(cmp_calls > 0);
}

// ---------- 0x0042bd10 construct_sequence ----------

#[derive(Default)]
struct SeqMock {
    anim_result: u32,
    calls: Vec<String>,
}
impl SeqSeams for SeqMock {
    fn alloc(&mut self, size: usize) {
        self.calls.push(format!("alloc({size})"));
    }
    fn copy_str(&mut self, size: usize, src: &str) {
        self.calls.push(format!("copy({size},{src})"));
    }
    fn load(&mut self, stream: u32, flag: i32) -> u32 {
        self.calls.push(format!("load({stream},{flag})"));
        self.anim_result
    }
    fn init_from_name(&mut self, name: &str) {
        self.calls.push(format!("init({name})"));
    }
    fn log(&mut self, msg: String) {
        self.calls.push(format!("log:{msg}"));
    }
}

#[test]
fn sequence_with_anim_initializes() {
    let mut objs: Vec<RefCounted> = Vec::new();
    let mut mock = SeqMock { anim_result: 0, ..Default::default() };
    let seq = construct_sequence("walk", 12, &mut objs, &mut mock);
    assert_eq!(seq.name, "walk");
    assert_eq!(seq.name_alloc_len, 5); // strlen+1
    assert_eq!(seq.unk0c, 0);
    assert_eq!(seq.unk10, 0);
    assert_eq!(
        mock.calls,
        vec![
            "alloc(5)".to_string(),
            "copy(5,walk)".to_string(),
            "load(12,0)".to_string(),
            "log:ANIMATION: Could not create ControllerManager Sequence for \"walk\".\r\n".to_string(),
        ]
    );
}

#[test]
fn sequence_load_success_skips_error_log() {
    let mut objs = vec![RefCounted { ref_count: 1, delete_this_calls: 0 }];
    let mut mock = SeqMock { anim_result: 1, ..Default::default() };
    let seq = construct_sequence("run", 3, &mut objs, &mut mock);
    assert_eq!(seq.anim, 1);
    assert_eq!(mock.calls.last().unwrap(), "init(run)");
}
