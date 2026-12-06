//! 波B1-7 第一群 m04 のトレース期待値テスト。
use fo3_gamebryo_core::reatk_b1_460000::m04::*;
use std::cell::RefCell;
use std::rc::Rc;

// ---------- m04 ----------

struct EObj {
    log: Rc<RefCell<Vec<bool>>>,
}
impl EnableObject for EObj {
    fn set_enabled(&mut self, enabled: bool) {
        self.log.borrow_mut().push(enabled);
    }
}

#[test]
fn ce10_enables_each_object_once() {
    let log = Rc::new(RefCell::new(vec![]));
    let mut nodes = vec![
        EnableNode { object: Some(Box::new(EObj { log: log.clone() }) as Box<dyn EnableObject>), next: Some(1) },
        EnableNode { object: Some(Box::new(EObj { log: log.clone() }) as Box<dyn EnableObject>), next: None },
    ];
    enable_and_delete_all(&mut nodes, Some(0));
    assert_eq!(*log.borrow(), vec![true, true]);
    // オブジェクトの無い節点で停止する
    let mut nodes2 = vec![EnableNode { object: None, next: Some(0) }];
    enable_and_delete_all(&mut nodes2, Some(0));
    assert_eq!(*log.borrow(), vec![true, true]);
}

#[test]
fn c070_zeroes_globals_then_calls_in_order() {
    let (mut a, mut b) = (5, 6);
    let log = Rc::new(RefCell::new(vec![]));
    let l1 = log.clone();
    let l2 = log.clone();
    reset_and_run(&mut a, &mut b, &mut move || l1.borrow_mut().push(1), &mut move || l2.borrow_mut().push(2));
    assert_eq!((a, b), (0, 0));
    assert_eq!(*log.borrow(), vec![1, 2]);
}

#[test]
fn c5e0_copies_vectors_and_sets_vtable() {
    let order = Rc::new(RefCell::new(vec![]));
    let (o1, o2) = (order.clone(), order.clone());
    let o = VecPairObject::new(
        &Vec3 { x: 1.0, y: 2.0, z: 3.0 },
        &Vec3 { x: 4.0, y: 5.0, z: 6.0 },
        &mut move || o1.borrow_mut().push("base"),
        &mut move || {
            o2.borrow_mut().push("vtable");
            4242
        },
    );
    assert_eq!(*order.borrow(), vec!["base", "vtable"]);
    assert_eq!(o.vtable, 4242);
    assert_eq!(o.first.y, 2.0);
    assert_eq!(o.second.z, 6.0);
}

#[test]
fn n72200_passes_indexed_entry() {
    let mut entries: [Entry4; 16] = [Entry4::default(); 16];
    entries[5].fields = [1, 2, 3, 4];
    let mut seen = None;
    apply_entry(&mut entries, 5, &mut |e| seen = Some(e.fields));
    assert_eq!(seen, Some([1, 2, 3, 4]));
}

#[test]
fn n77f60_builds_difference() {
    let mut seen = None;
    let r = sphere_test(
        &Vec3 { x: 5.0, y: 3.0, z: 1.0 },
        &Vec3 { x: 2.0, y: 3.0, z: -1.0 },
        0.25,
        &mut |d, r| {
            seen = Some((d.x, d.y, d.z, r));
            9
        },
    );
    assert_eq!(r, 9);
    assert_eq!(seen, Some((3.0, 0.0, 2.0, 0.25)));
}

#[test]
fn b180_stores_float_bits() {
    let mut f = BitFields { x: 0, y: 0, z: 0 };
    f.set(1.0, -0.0, 0.5);
    assert_eq!(f.x, 0x3f800000);
    assert_eq!(f.y, 0x80000000);
    assert_eq!(f.z, 0x3f000000);
}

#[test]
fn n65160_constructor_defaults() {
    let o = FlaggedObject::new(&mut || {}, &mut || 77);
    assert_eq!(o.vtable, 77);
    assert_eq!(o.value1c, 0);
    assert_eq!(o.value20, -1);
    assert_eq!(o.flags18, 0x4180);
}

struct T3 {
    log: Rc<RefCell<Vec<(i32, i32, i32)>>>,
}
impl TripleTarget for T3 {
    fn call3(&mut self, a: i32, b: i32, c: i32) {
        self.log.borrow_mut().push((a, b, c));
    }
}

#[test]
fn n70480_calls_with_pair_value() {
    let log = Rc::new(RefCell::new(vec![]));
    let mut p = TargetPair { target: Some(Box::new(T3 { log: log.clone() }) as Box<dyn TripleTarget>), value: 33 };
    call_pair_target(1, 2, &mut p);
    assert_eq!(*log.borrow(), vec![(1, 2, 33)]);
    let mut empty = TargetPair { target: None, value: 1 };
    call_pair_target(1, 2, &mut empty);
}

#[test]
fn n766a0_reports_only_on_success() {
    let mut printed = vec![];
    let mut buf = [0u8; 260];
    buf[..4].copy_from_slice(b"GROS");
    report_user_name(
        "hello",
        &mut |b, size| {
            assert_eq!(*size, 260);
            b[..4].copy_from_slice(b"GROS");
            true
        },
        &mut buf,
        &mut |s| printed.push(s.to_string()),
    );
    assert_eq!(printed, vec!["hello".to_string(), "Computer Name: GROS".to_string()]);
    let mut printed2: Vec<String> = vec![];
    report_user_name("x", &mut |_, _| false, &mut buf, &mut |s| printed2.push(s.to_string()));
    assert!(printed2.is_empty());
}

#[test]
fn n71550_init_then_assign() {
    let mut o = TripleFloat { f10: 0.0, f14: 0.0, f18: 0.0 };
    let mut seen = vec![];
    o.apply(2.5, &mut |flags| seen.push(flags));
    assert_eq!(seen, vec![0x101]);
    assert_eq!((o.f10, o.f14, o.f18), (2.5, 2.5, 2.5));
}

