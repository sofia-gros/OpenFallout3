//! 波B1-7 第一群 m02 のトレース期待値テスト。
use fo3_gamebryo_core::reatk_b1_460000::m02::*;
use std::cell::RefCell;
use std::rc::Rc;

// ---------- m02 ----------

#[test]
fn db30_clear_releases_then_empties_and_kind3() {
    let a = RefPtr { target: Some(RefCounted { refs: 1, destroyed: false }) };
    let b = RefPtr { target: None };
    let o = KindThree::new(a, b);
    assert_eq!(o.kind, 3);
    assert!(o.a.target.is_none());
}

#[test]
fn b00_loads_into_table_only_when_distinct_and_probe_ok() {
    let table: Vec<ModelSlot> = (0..20).map(|i| ModelSlot { id: i, loaded_path: None }).collect();
    let mut arr: [ModelSlot; 20] = table.try_into().unwrap();
    // 同一要素なら引数をそのまま返す
    let r = load_model_into_table(&mut arr, 3, 3, &mut |_, _| true);
    assert_eq!(r, ModelReturn::Source);
    // probe 失敗なら引数をそのまま返す
    let r = load_model_into_table(&mut arr, 3, 99, &mut |_, _| false);
    assert_eq!(r, ModelReturn::Source);
    assert!(arr[3].loaded_path.is_none());
    // probe 成功なら読み込んでテーブルを返す
    let r = load_model_into_table(&mut arr, 3, 99, &mut |_, p| {
        *p = "path.nif".to_string();
        true
    });
    assert_eq!(r, ModelReturn::Table(3));
    assert_eq!(arr[3].loaded_path.as_deref(), Some("path.nif"));
}

struct GItem {
    q: bool,
    log: Rc<RefCell<Vec<&'static str>>>,
    name: &'static str,
}
impl GateItem for GItem {
    fn query(&mut self) -> bool {
        self.q
    }
    fn act(&mut self) {
        self.log.borrow_mut().push(self.name);
    }
}

#[test]
fn d230_acts_only_on_first_when_query_true() {
    let log = Rc::new(RefCell::new(vec![]));
    let mut items: Vec<Option<Box<dyn GateItem>>> = vec![
        Some(Box::new(GItem { q: true, log: log.clone(), name: "first" })),
        Some(Box::new(GItem { q: true, log: log.clone(), name: "second" })),
    ];
    run_first_gated(&mut items);
    assert_eq!(*log.borrow(), vec!["first"]);
    // 先頭が空なら何もしない／query が偽なら act しない
    let mut items2: Vec<Option<Box<dyn GateItem>>> =
        vec![Some(Box::new(GItem { q: false, log: log.clone(), name: "first" }))];
    run_first_gated(&mut items2);
    assert_eq!(*log.borrow(), vec!["first"]);
    let mut empty: Vec<Option<Box<dyn GateItem>>> = vec![None];
    run_first_gated(&mut empty);
}

#[test]
fn n69050_scales_components() {
    let mut out = Output4::default();
    out.apply(&Input3 { x: 1.0, y: 2.0, z: -1.0 });
    assert_eq!(out.x, SCALE_69050);
    assert_eq!(out.y, 2.0 * SCALE_69050);
    assert_eq!(out.z, -SCALE_69050);
}

#[test]
fn n70600_assigns_then_calls() {
    let mut o = ValueThenCall { value: 0 };
    let mut seen = vec![];
    o.apply(10, 20, 30, &mut |a, b| seen.push((a, b)));
    assert_eq!(o.value, 20);
    assert_eq!(seen, vec![(10, 30)]);
}

struct Mgr {
    log: Vec<(i32, i32)>,
}
impl ManagerSeam for Mgr {
    fn register(&mut self, f: i32, s: i32) {
        self.log.push((f, s));
    }
}

struct Prov {
    mgr: Mgr,
    creates: Vec<bool>,
}
impl ManagerProvider for Prov {
    fn manager(&mut self, create: bool) -> &mut dyn ManagerSeam {
        self.creates.push(create);
        &mut self.mgr
    }
}

#[test]
fn fe0_registers_only_when_both_nonzero() {
    let mut prov = Prov { mgr: Mgr { log: vec![] }, creates: vec![] };
    let mut o = PairRegister { first00: 0, second04: 0, result08: 9 };
    o.apply(4, 5, &mut prov);
    assert_eq!(o.result08, 0);
    assert_eq!(prov.mgr.log, vec![(4, 5)]);
    assert_eq!(prov.creates, vec![true]);
    o.apply(0, 5, &mut prov);
    assert_eq!(prov.creates, vec![true]);
    assert_eq!(o.first00, 0);
    assert_eq!(o.second04, 5);
}

#[test]
fn b220_matrix_get_bounds() {
    let data = vec![1, 2, 3, 4];
    assert_eq!(matrix_get(&data, 2, 1, 1), Some(&4));
    assert_eq!(matrix_get(&data, 2, 2, 0), None);
}

struct Writer {
    pos: u32,
    flags: u32,
    field: u32,
    events: Vec<String>,
}
impl WriterSeam for Writer {
    fn position(&self) -> u32 {
        self.pos
    }
    fn flags(&self) -> u32 {
        self.flags
    }
    fn set_flags(&mut self, f: u32) {
        self.flags = f;
        self.events.push(format!("flags={f:#x}"));
    }
    fn set_position_field(&mut self, p: u32) {
        self.field = p;
        self.events.push(format!("field={p}"));
    }
    fn begin_marker(&mut self) -> u32 {
        self.events.push("begin".into());
        55
    }
    fn finish(&mut self, count: u32, marker: u32) {
        self.events.push(format!("finish={count},{marker}"));
    }
}
struct WItem;
impl WriteItem for WItem {
    fn write_to(&mut self, _w: &mut dyn WriterSeam) {}
}

#[test]
fn f8b0_writer_sequence_and_restore() {
    let mut w = Writer { pos: 123, flags: 7, field: 0, events: vec![] };
    let mut nodes: Vec<Option<Box<dyn WriteItem>>> =
        vec![Some(Box::new(WItem)), None, Some(Box::new(WItem))];
    write_all_with_marker(&mut nodes, &mut w);
    assert_eq!(
        w.events,
        vec!["field=0", "flags=0x400", "begin", "finish=2,55", "field=123", "flags=0x7"]
    );
}

struct Stage {
    calls: Rc<RefCell<i32>>,
}
impl NextStage for Stage {
    fn call(&mut self) {
        *self.calls.borrow_mut() += 1;
    }
}
struct CItem {
    stage: Stage,
}
impl ChainItem for CItem {
    fn next_stage(&mut self) -> &mut dyn NextStage {
        &mut self.stage
    }
}

#[test]
fn b500_chain_calls_present_cells() {
    let calls = Rc::new(RefCell::new(0));
    let mk = || CItem { stage: Stage { calls: calls.clone() } };
    let mut items: Vec<Option<Box<dyn ChainItem>>> = vec![
        Some(Box::new(mk())),
        None,
        Some(Box::new(mk())),
        Some(Box::new(mk())),
    ];
    chain_call_all(&mut items, 2);
    assert_eq!(*calls.borrow(), 3);
}

struct Table {
    has: bool,
    lookup_ok: bool,
    inserted: Vec<(i32, i32)>,
}
impl LookupTable for Table {
    fn lookup(&mut self, _key: i32, found: &mut bool) -> bool {
        *found = self.has;
        self.lookup_ok
    }
    fn insert(&mut self, key: i32, value: i32) {
        self.inserted.push((key, value));
    }
}

#[test]
fn e700_add_once_semantics() {
    // 既存なら何もしない
    let mut t = Table { has: true, lookup_ok: true, inserted: vec![] };
    let mut counter = 10;
    add_once(&mut t, 5, 3, &mut counter);
    assert_eq!(counter, 10);
    assert!(t.inserted.is_empty());
    // lookup 自体が偽なら短絡して加算・登録する
    let mut t = Table { has: true, lookup_ok: false, inserted: vec![] };
    add_once(&mut t, 5, 3, &mut counter);
    assert_eq!(counter, 13);
    assert_eq!(t.inserted, vec![(5, 1)]);
    // 未存在なら加算・登録する
    let mut t = Table { has: false, lookup_ok: true, inserted: vec![] };
    add_once(&mut t, 7, 2, &mut counter);
    assert_eq!(counter, 15);
    assert_eq!(t.inserted, vec![(7, 1)]);
}

