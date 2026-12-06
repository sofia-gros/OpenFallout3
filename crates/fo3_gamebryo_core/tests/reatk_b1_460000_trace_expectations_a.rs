//! 波B1-7 第一群 m01 のトレース期待値テスト。
//! 期待値は原典本体のトレースだけから書いた（実装前確定）。
use fo3_gamebryo_core::reatk_b1_460000::m01::*;
use std::cell::RefCell;
use std::rc::Rc;

// ---------- m01 ----------

struct Sink {
    got: Vec<f32>,
}
impl FloatSink for Sink {
    fn apply(&mut self, v: f32) {
        self.got.push(v);
    }
}

#[test]
fn dd40_forwards_dereferenced_value() {
    let mut s = Sink { got: vec![] };
    forward_deref(&mut s, &2.5);
    assert_eq!(s.got, vec![2.5]);
}

struct PairM {
    inited: bool,
}
impl PairInit for PairM {
    fn init(&mut self) {
        self.inited = true;
    }
}

#[test]
fn c20_constructor_zeroes_and_inits_member() {
    let o = PairOuter::new(PairM { inited: false });
    assert_eq!(o.unk00, 0);
    assert!(o.member04.inited);
}

#[test]
fn b460_swaps_cells_and_clears_on_none() {
    let mut m = SwapMatrix { size: 2, data: vec![1, 2, 3, 4] };
    let mut clears = vec![];
    m.swap_cells(0, 0, 1, 1, &mut |r, c| clears.push((r, c)));
    assert_eq!(m.data, vec![4, 2, 3, 1]);
    assert!(clears.is_empty());
    // 範囲外は原典が未定義動作のため早期 return（記録のみ）
    m.swap_cells(9, 0, 0, 0, &mut |r, c| clears.push((r, c)));
    assert_eq!(m.data, vec![4, 2, 3, 1]);
}

#[test]
fn ae0_calls_global_init_once() {
    let mut calls = 0;
    let o = GlobalInitOuter::new(&mut || calls += 1);
    assert_eq!(calls, 1);
    assert_eq!(o.pair.first, 0);
    assert_eq!(o.pair.second, 0);
}

fn find_leaf(kind: i32) -> FindNode {
    FindNode { is_node: false, is_leaf: true, controller: Some(Controller { kind, value: 0 }), children: vec![] }
}

#[test]
fn fa0_finds_first_valid_controller() {
    // 子が空なら 0（None）
    let root = FindNode { is_node: true, is_leaf: false, controller: None, children: vec![] };
    assert!(find_controller(&root).is_none());
    // 葉の種別9が妥当、種別3は不可
    let root = FindNode {
        is_node: true,
        is_leaf: false,
        controller: None,
        children: vec![find_leaf(3), find_leaf(9)],
    };
    assert_eq!(find_controller(&root).unwrap().kind, 9);
    // 節点の子は再帰し、結果が無ければ次へ進む
    let inner = FindNode { is_node: true, is_leaf: false, controller: None, children: vec![find_leaf(1)] };
    let root = FindNode { is_node: true, is_leaf: false, controller: None, children: vec![inner, find_leaf(11)] };
    assert_eq!(find_controller(&root).unwrap().kind, 11);
}

#[test]
fn b2e0_calls_in_order() {
    let log = Rc::new(RefCell::new(vec![]));
    let l1 = log.clone();
    let l2 = log.clone();
    forward_pair(&mut move || l1.borrow_mut().push(1), &mut move || l2.borrow_mut().push(2));
    assert_eq!(*log.borrow(), vec![1, 2]);
}

#[test]
fn f870_dispose_order_first_then_second() {
    let log = Rc::new(RefCell::new(vec![]));
    let mut t = TwoSlots {
        first: Some(DropSlot { log: log.clone(), name: "first" }),
        second: Some(DropSlot { log: log.clone(), name: "second" }),
    };
    t.dispose();
    assert_eq!(*log.borrow(), vec!["first", "second"]);
}

struct VItem {
    log: Rc<RefCell<Vec<(usize, usize)>>>,
    tag: usize,
}
impl VisitItem for VItem {
    fn visit(&mut self, arg: usize, ctx: usize) {
        self.log.borrow_mut().push((arg, ctx));
        let _ = self.tag;
    }
}

#[test]
fn df50_visits_only_present_items_in_order() {
    let log = Rc::new(RefCell::new(vec![]));
    let mut list = VisitList {
        nodes: vec![
            Some(Box::new(VItem { log: log.clone(), tag: 0 }) as Box<dyn VisitItem>),
            None,
            Some(Box::new(VItem { log: log.clone(), tag: 2 }) as Box<dyn VisitItem>),
        ],
        context: 77,
    };
    list.run(5);
    assert_eq!(*log.borrow(), vec![(5, 77), (5, 77)]);
}

struct Rng {
    seen_max: u32,
}
impl RandomSource for Rng {
    fn next_below_or_eq(&mut self, maximum: u32) -> u32 {
        self.seen_max = maximum;
        0
    }
}

#[test]
fn fd90_random_unit_uses_max_and_scale() {
    let mut rng = Rng { seen_max: 0 };
    let v = random_unit(&mut rng);
    assert_eq!(rng.seen_max, 0xffffffff);
    assert_eq!(v, 0.0);
    let mut rng2 = Rng { seen_max: 0 };
    // 戻り値を差し替えるためクロージャではなく固定値版を使う
    let _ = &mut rng2;
    struct Fixed(u32);
    impl RandomSource for Fixed {
        fn next_below_or_eq(&mut self, _m: u32) -> u32 {
            self.0
        }
    }
    let mut f = Fixed(1_000_000_000);
    let v = random_unit(&mut f);
    let expect = (1_000_000_000f64 * 1.462918119976564e-09) as f32;
    assert_eq!(v, expect);
}

#[test]
fn c40_assigns_only_valid_leaf_controllers() {
    let mut leaf_ok = AssignNode { is_leaf: true, controller: Some(Controller { kind: 1, value: 0 }), children: vec![] };
    assign_value(&mut leaf_ok, 42);
    assert_eq!(leaf_ok.controller.unwrap().value, 42);
    let mut leaf_bad = AssignNode { is_leaf: true, controller: Some(Controller { kind: 12, value: 0 }), children: vec![] };
    assign_value(&mut leaf_bad, 42);
    assert_eq!(leaf_bad.controller.unwrap().value, 0);
    let mut inner = AssignNode {
        is_leaf: false,
        controller: None,
        children: vec![AssignNode { is_leaf: true, controller: Some(Controller { kind: 11, value: 0 }), children: vec![] }],
    };
    assign_value(&mut inner, 7);
    assert_eq!(inner.children[0].controller.as_ref().unwrap().value, 7);
}

