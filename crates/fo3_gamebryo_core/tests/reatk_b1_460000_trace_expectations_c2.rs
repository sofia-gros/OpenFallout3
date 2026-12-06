//! 波B1-7 第一群 m06 のトレース期待値テスト。
use fo3_gamebryo_core::reatk_b1_460000::m06::*;
use std::cell::RefCell;
use std::rc::Rc;

// ---------- m06 ----------

struct XSrc {
    extra: Option<ExtraInfo>,
}
impl ExtraSource for XSrc {
    fn get_extra(&mut self, _t: usize) -> Option<ExtraInfo> {
        self.extra
    }
}

#[test]
fn n708d0_flag_bit_test() {
    let mut called = vec![];
    // flags_field 0x10 → >>4 = 1 → ビット1 → 呼ぶ
    let mut s = XSrc { extra: Some(ExtraInfo { flags_field: 0x10 }) };
    apply_flagged_extra(&mut s, 1, 99, &mut |v| called.push(v));
    assert_eq!(called, vec![99]);
    // 0x20 → >>4 = 2 → ビット0 → 呼ばない
    let mut s = XSrc { extra: Some(ExtraInfo { flags_field: 0x20 }) };
    apply_flagged_extra(&mut s, 1, 99, &mut |v| called.push(v));
    assert_eq!(called, vec![99]);
    // 追加情報が無ければ呼ばない
    let mut s = XSrc { extra: None };
    apply_flagged_extra(&mut s, 1, 99, &mut |v| called.push(v));
    assert_eq!(called, vec![99]);
}

#[test]
fn a70_walk_options_and_result() {
    let mut seen = None;
    let count = walk_and_count(
        5,
        &mut |node, opts, elem| {
            assert_eq!(node, 5);
            seen = Some((opts.kind08, opts.flag04, opts.count0c));
            elem(opts);
            opts.count0c = 3;
        },
        &|opts| {
            assert_eq!(opts.kind08, 18);
        },
    );
    assert_eq!(seen, Some((18, 1, 0)));
    assert_eq!(count, 3);
}

#[test]
fn b3c0_clears_cell_and_valid() {
    let mut m = ValidMatrix { size: 2, data: vec![1, 2, 3, 4], valid: true };
    m.clear_cell(1, 0);
    assert_eq!(m.data, vec![1, 2, 0, 4]);
    assert!(!m.valid);
}

#[test]
fn ffe0_cleanup_twice_then_ref_dec() {
    let log = Rc::new(RefCell::new(vec![]));
    let l1 = log.clone();
    let l2 = log.clone();
    destroy_with_owned_list(
        &mut move || l1.borrow_mut().push("cleanup"),
        &mut move || l2.borrow_mut().push("dec"),
    );
    assert_eq!(*log.borrow(), vec!["cleanup", "cleanup", "dec"]);
}

#[test]
fn n757a0_counter_order() {
    // 増分順（基底2件→本体 seam→自カウンタ）は実装の記述順で担保し、
    // ここでは最終値と seam へ渡る引数を観測する
    let mut counters = ActionCounters::default();
    let mut order = vec![];
    construct_mouse_spring(12, &mut counters, &mut |t| order.push(t));
    assert_eq!(order, vec![12]);
    assert_eq!(
        (counters.action, counters.unary, counters.mouse_spring),
        (1, 1, 1)
    );
}

struct QList {
    answers: Vec<i32>,
    calls: usize,
}
impl CountList for QList {
    fn count_query(&mut self) -> i32 {
        let a = self.answers[self.calls];
        self.calls += 1;
        a
    }
}

#[test]
fn d170_queries_twice_when_nonzero() {
    let mut holder = Some(ListHolder {
        list: Some(Box::new(QList { answers: vec![5, 5], calls: 0 }) as Box<dyn CountList>),
    });
    assert_eq!(holder_count(&mut holder), 5);
    let mut holder2 = Some(ListHolder {
        list: Some(Box::new(QList { answers: vec![0], calls: 0 }) as Box<dyn CountList>),
    });
    assert_eq!(holder_count(&mut holder2), 0);
    let mut none_holder: Option<ListHolder> = None;
    assert_eq!(holder_count(&mut none_holder), 0);
}

struct RObj {
    log: Rc<RefCell<Vec<&'static str>>>,
}
impl ResultObject for RObj {
    fn run(&mut self) {
        self.log.borrow_mut().push("run");
    }
}

#[test]
fn b800_sets_owner_only_when_absent() {
    let log = Rc::new(RefCell::new(vec![]));
    let mut e = RegistryEntry { owner: None };
    register_and_run(77, &mut e, 1, 2, &mut |entry, a, b| {
        assert_eq!((a, b), (1, 2));
        assert_eq!(entry.owner, Some(77));
        Box::new(RObj { log: log.clone() })
    });
    assert_eq!(e.owner, Some(77));
    assert_eq!(*log.borrow(), vec!["run"]);
    let mut e2 = RegistryEntry { owner: Some(5) };
    register_and_run(77, &mut e2, 0, 0, &mut |_, _, _| Box::new(RObj { log: log.clone() }));
    assert_eq!(e2.owner, Some(5));
}

#[test]
fn b2a0_cell_kind6() {
    let cells = vec![Some(KindCell { kind: 6 }), Some(KindCell { kind: 5 }), None, None];
    assert!(cell_is_kind6(&cells, 2, 0, 0));
    assert!(!cell_is_kind6(&cells, 2, 0, 1));
    assert!(!cell_is_kind6(&cells, 2, 1, 0));
}

struct FElem {
    kind: u8,
    log: Rc<RefCell<Vec<bool>>>,
}
impl FlagElement for FElem {
    fn kind(&self) -> u8 {
        self.kind
    }
    fn set_flag(&mut self, f: bool) {
        self.log.borrow_mut().push(f);
    }
}

#[test]
fn b940_sets_inverted_flag_on_kind6() {
    let log = Rc::new(RefCell::new(vec![]));
    let mk = |k| FElem { kind: k, log: log.clone() };
    let mut elems: Vec<Option<Box<dyn FlagElement>>> = vec![
        Some(Box::new(mk(6))),
        Some(Box::new(mk(3))),
        None,
        Some(Box::new(mk(6))),
    ];
    // グローバルが無ければ何もしない
    set_all_kind6(None, &mut elems, 2);
    assert!(log.borrow().is_empty());
    // flag=0 → b=true、種別6だけ2件
    set_all_kind6(Some(0), &mut elems, 2);
    assert_eq!(*log.borrow(), vec![true, true]);
    // flag!=0 → b=false
    set_all_kind6(Some(1), &mut elems, 2);
    assert_eq!(*log.borrow(), vec![true, true, false, false]);
}

struct SItem(u16);
impl SizeItem for SItem {
    fn size_query(&mut self) -> u16 {
        self.0
    }
}

#[test]
fn f6a0_save_size_accumulation() {
    let mut nodes = vec![
        SizeNode { item: Some(Box::new(SItem(10)) as Box<dyn SizeItem>), next: Some(1) },
        SizeNode { item: None, next: Some(2) },
        SizeNode { item: None, next: None },
    ];
    let size = compute_save_size(
        &mut nodes,
        Some(0),
        &mut || true,
        &mut || false,
        None,
        &mut |_| String::new(),
        &mut |_| {},
    );
    // 6 + 2 + 10、空節点（添字2）で停止
    assert_eq!(size, 18);
    let mut nodes2 = vec![SizeNode { item: Some(Box::new(SItem(1)) as Box<dyn SizeItem>), next: None }];
    let size2 = compute_save_size(
        &mut nodes2,
        Some(0),
        &mut || false,
        &mut || false,
        None,
        &mut |_| String::new(),
        &mut |_| {},
    );
    assert_eq!(size2, 3);
}

#[test]
fn f6a0_debug_log_line() {
    let mut logged = vec![];
    let mut nodes: Vec<SizeNode> = vec![];
    let entity = DebugEntity { form: 0x123, id_bytes: [1, 0, 0, 0] };
    let size = compute_save_size(
        &mut nodes,
        None,
        &mut || false,
        &mut || true,
        Some(entity),
        &mut |form| {
            assert_eq!(form, 0x123);
            "NAME".to_string()
        },
        &mut |s| logged.push(s),
    );
    assert_eq!(size, 2);
    assert_eq!(logged.len(), 1);
    assert!(logged[0].starts_with("GetSaveSize(): 2     for form 00000123 NAME with flags 00000001 ending at line 9066 in file "));
}
