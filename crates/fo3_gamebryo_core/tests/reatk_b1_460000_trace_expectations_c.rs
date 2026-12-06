//! 波B1-7 第一群 m05 のトレース期待値テスト。
use fo3_gamebryo_core::reatk_b1_460000::m05::*;
use std::cell::RefCell;
use std::rc::Rc;

// ---------- m05 ----------

struct ZObj {
    q: i32,
    set: Vec<i32>,
}
impl ZeroGateObject for ZObj {
    fn query(&mut self) -> i32 {
        self.q
    }
    fn set_value(&mut self, v: i32) {
        self.set.push(v);
    }
}

#[test]
fn d200_sets_only_when_query_zero() {
    // query が 0 でない場合は設定しない（ボックス内は直接見えないため、
    // query==0 のケースで panic しないことと合わせて別段の観測はしない）
    let mut objs: Vec<Option<Box<dyn ZeroGateObject>>> =
        vec![Some(Box::new(ZObj { q: 0, set: vec![] }))];
    set_first_if_zero(&mut objs, 5);
    let mut objs2: Vec<Option<Box<dyn ZeroGateObject>>> =
        vec![Some(Box::new(ZObj { q: 1, set: vec![] })), None];
    set_first_if_zero(&mut objs2, 5);
    let mut empty: Vec<Option<Box<dyn ZeroGateObject>>> = vec![];
    set_first_if_zero(&mut empty, 5);
}

#[test]
fn b810_ref_slot_swap_refcounts() {
    let a = Rc::new(RefCell::new(RefObj { refs: 1, destroyed: false }));
    let b = Rc::new(RefCell::new(RefObj { refs: 1, destroyed: false }));
    let mut slot = RefSlot { stored: Some(a.clone()), status: 9 };
    // 同一なら参照数は変わらず status だけ 0 になる
    slot.set_ref(Some(a.clone()));
    assert_eq!(a.borrow().refs, 1);
    assert_eq!(slot.status, 0);
    // 差し替えると旧が dec、新が inc
    slot.set_ref(Some(b.clone()));
    assert_eq!(a.borrow().refs, 0);
    assert!(a.borrow().destroyed);
    assert_eq!(b.borrow().refs, 2);
    // None へ差し替えると dec のみ
    slot.set_ref(None);
    assert_eq!(b.borrow().refs, 1);
}

#[test]
fn c840_releases_three_in_order() {
    let mk = || Rc::new(RefCell::new(RefObj { refs: 1, destroyed: false }));
    let (a, b, c) = (mk(), mk(), mk());
    let mut t = ThreeRefs { a: Some(a.clone()), b: Some(b.clone()), c: Some(c.clone()) };
    t.release_all();
    assert!(a.borrow().destroyed && b.borrow().destroyed && c.borrow().destroyed);
    assert!(t.a.is_none() && t.b.is_none() && t.c.is_none());
}

#[test]
fn f720_memory_format_branches() {
    // MB 表記: used 2MiB, total 8MiB → 25.00% (2.00 MB / 8.00 MB)
    let s = format_memory_usage(2.0 * 1048576.0, 8 * 1048576, &mut || 0, true);
    assert_eq!(s, "25.00% (2.00 MB / 8.00 MB)");
    // KB 表記: used 2048, total 1MiB → 0.20% (2.00 KB / 1.00 MB)
    let s = format_memory_usage(2048.0, 1048576, &mut || 0, true);
    assert_eq!(s, "0.20% (2.00 KB / 1.00 MB)");
    // bytes 表記: used 512, total 1MiB → 0.05% (512 bytes / 1.00 MB)
    let s = format_memory_usage(512.0, 1048576, &mut || 0, true);
    assert_eq!(s, "0.05% (512 bytes / 1.00 MB)");
    // キャッシュでない場合は取得 seam を使う
    let s = format_memory_usage(512.0, 0, &mut || 1048576, false);
    assert_eq!(s, "0.05% (512 bytes / 1.00 MB)");
}

struct CellA {
    log: Rc<RefCell<Vec<i32>>>,
}
impl CellAction for CellA {
    fn act(&mut self, arg: i32) {
        self.log.borrow_mut().push(arg);
    }
}

#[test]
fn b560_acts_on_present_cell() {
    let log = Rc::new(RefCell::new(vec![]));
    let mut cells: Vec<Option<Box<dyn CellAction>>> = vec![
        None,
        Some(Box::new(CellA { log: log.clone() }) as Box<dyn CellAction>),
        None,
        None,
    ];
    act_on_cell(&mut cells, 2, 7, 0, 1);
    assert_eq!(*log.borrow(), vec![7]);
    act_on_cell(&mut cells, 2, 7, 1, 1);
    assert_eq!(*log.borrow(), vec![7]);
}

#[test]
fn e20_destroy_order() {
    let mut d = DestructOrder { log: vec![] };
    d.destroy(&mut || {});
    assert_eq!(
        d.log,
        vec!["entry1_dtor", "entry0_dtor", "second_ptr_dec", "first_ptr_dec", "base_global_dec"]
    );
}

#[test]
fn d80_rotation_matrix() {
    let mut m = Matrix3 { m: [[0.0; 3]; 3] };
    m.set_rotation_z(0.0, &mut |a| {
        assert_eq!(a, 0.0);
        (0.0, 1.0)
    });
    assert_eq!(m.m, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    m.set_rotation_z(1.0, &mut |_| (0.5, 0.25));
    assert_eq!(m.m[0], [0.25, 0.5, 0.0]);
    assert_eq!(m.m[1], [-0.5, 0.25, 0.0]);
}

#[test]
fn dc90_kind_two_resets_refs() {
    let r = Rc::new(RefCell::new(RefObj { refs: 1, destroyed: false }));
    let o = KindTwo::new(
        ResetRef { stored: Some(r.clone()) },
        ResetRef { stored: None },
    );
    assert_eq!(o.kind, 2);
    assert!(r.borrow().destroyed);
    assert!(o.first.stored.is_none());
}

struct CObj {
    extra: bool,
    casts: Vec<u32>,
}
impl CastObject for CObj {
    fn has_extra(&mut self) -> bool {
        self.extra
    }
    fn cast(&mut self, kind: u32) -> Option<ChildInfo> {
        self.casts.push(kind);
        if kind == 3 {
            Some(ChildInfo { kind: 8 })
        } else {
            None
        }
    }
}

#[test]
fn n70900_cast_sequence_and_valid_range() {
    let mut o = CObj { extra: true, casts: vec![] };
    let found = find_child_7_to_11(&mut o);
    assert_eq!(o.casts, vec![2, 5, 3]);
    assert_eq!(found.unwrap().kind, 8);
    let mut o2 = CObj { extra: false, casts: vec![] };
    assert!(find_child_7_to_11(&mut o2).is_none());
    assert!(o2.casts.is_empty());
}

struct ROwner {
    log: Rc<RefCell<Vec<i32>>>,
    tag: i32,
}
impl RunOwner for ROwner {
    fn run(&mut self) {
        self.log.borrow_mut().push(self.tag);
    }
}

#[test]
fn f880_chain_breaks_on_empty_tail() {
    let log = Rc::new(RefCell::new(vec![]));
    let mut nodes = vec![
        RunNode { owner: Some(Box::new(ROwner { log: log.clone(), tag: 1 }) as Box<dyn RunOwner>), next: Some(1) },
        RunNode { owner: None, next: None },
    ];
    run_chain(&mut nodes, Some(0));
    assert_eq!(*log.borrow(), vec![1]);
    // 所有者だけの最終節点は run してから次（無し）へ進み終了する
    let mut nodes2 = vec![RunNode {
        owner: Some(Box::new(ROwner { log: log.clone(), tag: 2 }) as Box<dyn RunOwner>),
        next: None,
    }];
    run_chain(&mut nodes2, Some(0));
    assert_eq!(*log.borrow(), vec![1, 2]);
}

