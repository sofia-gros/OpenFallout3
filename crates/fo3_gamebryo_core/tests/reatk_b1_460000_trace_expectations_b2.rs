//! 波B1-7 第一群 m03 のトレース期待値テスト。
use fo3_gamebryo_core::reatk_b1_460000::m03::*;
use std::cell::RefCell;
use std::rc::Rc;

// ---------- m03 ----------

#[test]
fn n75280_cross_product() {
    let a = Point3 { x: 1.0, y: 2.0, z: 3.0 };
    let b = Point3 { x: 4.0, y: 5.0, z: 6.0 };
    assert_eq!(a.cross(&b), Point3 { x: -3.0, y: 6.0, z: -3.0 });
}

#[test]
fn n751d0_returns_second_and_751f0_returns_index() {
    assert_eq!(lookup_second(9, &mut |id| LookupPair { first: id, second: -4 }), -4);
    assert_eq!(lookup_index(9, &mut |v| LookupPair { first: v as u32 + 1, second: 0 }), 10);
}

struct CNode {
    id: usize,
    cleans: Rc<RefCell<Vec<usize>>>,
}
impl CleanNode for CNode {
    fn clean(&mut self) {
        self.cleans.borrow_mut().push(self.id);
    }
    fn id(&self) -> usize {
        self.id
    }
}

#[test]
fn fd30_cleans_twice_then_frees() {
    let cleans = Rc::new(RefCell::new(vec![]));
    let mut head: Option<Box<dyn CleanNode>> =
        Some(Box::new(CNode { id: 3, cleans: cleans.clone() }));
    let mut freed = vec![];
    clean_and_free_head(&mut head, &mut |id| freed.push(id));
    assert_eq!(*cleans.borrow(), vec![3, 3]);
    assert_eq!(freed, vec![3]);
    assert!(head.is_none());
    let mut none_head: Option<Box<dyn CleanNode>> = None;
    clean_and_free_head(&mut none_head, &mut |id| freed.push(id));
    assert_eq!(freed, vec![3]);
}

#[test]
fn n768c0_requires_p4() {
    assert!(!forward_record(1, 2, 3, None, 0.5, &mut |_, _| true));
    let mut seen = None;
    let r = forward_record(1, 2, 3, Some(8), 0.5, &mut |s, p| {
        seen = Some((s.a, s.b, s.c, s.f, p));
        true
    });
    assert!(r);
    assert_eq!(seen, Some((1, 2, 3, 0.5, 8)));
}

struct RItem;
impl RemoveItem for RItem {
    fn call_with(&mut self, arg: i32) {
        assert_eq!(arg, 1);
    }
}

#[test]
fn b370_removes_present_cell() {
    let mut g = RemoveGrid {
        dimension: 2,
        data: vec![Some(Box::new(RItem) as Box<dyn RemoveItem>), None, None, None],
        remove_log: vec![],
    };
    g.remove_cell(0, 0);
    assert_eq!(g.remove_log, vec![(0, 0)]);
    assert!(g.data[0].is_none());
    g.remove_cell(0, 1);
    assert_eq!(g.remove_log, vec![(0, 0)]);
}

struct Del {
    log: Rc<RefCell<Vec<bool>>>,
}
impl DeleteThis for Del {
    fn delete_this(&mut self, free: bool) {
        self.log.borrow_mut().push(free);
    }
}

#[test]
fn cbf0_deletes_singleton_with_true() {
    let log = Rc::new(RefCell::new(vec![]));
    let mut slot: Option<Box<dyn DeleteThis>> = Some(Box::new(Del { log: log.clone() }));
    delete_singleton(&mut slot);
    assert_eq!(*log.borrow(), vec![true]);
    assert!(slot.is_none());
}

#[test]
fn d120_call_chain_and_step() {
    let order = Rc::new(RefCell::new(vec![]));
    let (o1, o2, o3, o4) = (order.clone(), order.clone(), order.clone(), order.clone());
    let v = rounded_form_value(
        44,
        &mut move |t| {
            o1.borrow_mut().push("form");
            assert_eq!(t, 44);
            10
        },
        &mut move |m| {
            o2.borrow_mut().push("mode");
            assert_eq!(m, 1);
            3.0
        },
        &mut move |a, b| {
            o3.borrow_mut().push("max");
            a.max(b)
        },
        &mut move |v, step| {
            o4.borrow_mut().push("round");
            assert_eq!(step, 0.1);
            v
        },
    );
    assert_eq!(v, 10.0);
    assert_eq!(*order.borrow(), vec!["form", "mode", "max", "round"]);
}

#[test]
fn c0f0_constructor_fields() {
    let o = TaskObject::new(
        Point3 { x: 1.0, y: 2.0, z: 3.0 },
        PairU { x: 4, y: 5 },
        Matrix9 { elements: [0.0; 9] },
    );
    assert_eq!(o.center.x, 1.0);
    assert_eq!(o.pair.y, 5);
    assert_eq!(o.value40, 0);
    assert_eq!(o.planes_mask, 0x3f);
    assert!(o.flag_e4 && o.flag_e5 && o.flag_ea);
}

#[test]
fn relative_targets_by_tag() {
    let v = RelativeValue { offset: -3, tag: 2 };
    assert_eq!(relative_target_2(&v), Some(-3));
    assert_eq!(relative_target_1(&v), None);
    let v = RelativeValue { offset: 5, tag: 1 };
    assert_eq!(relative_target_1(&v), Some(5));
    assert_eq!(relative_target_2(&v), None);
}
