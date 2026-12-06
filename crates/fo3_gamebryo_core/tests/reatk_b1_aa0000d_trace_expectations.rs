// Trace-derived expectations, written from the canon traces before implementation.
use fo3_gamebryo_core::reatk_b1_aa0000d::m01::*;
use fo3_gamebryo_core::reatk_b1_aa0000d::m02::*;
use fo3_gamebryo_core::reatk_b1_aa0000d::m03::*;
use fo3_gamebryo_core::reatk_b1_aa0000d::m04::*;
use fo3_gamebryo_core::reatk_b1_aa0000d::m05::*;
use fo3_gamebryo_core::reatk_b1_aa0000d::Pt;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn graph_links_simple() {
    // kinds: 1,4,6 then zeros, count=6 -> end=7, beyond=8; stack capacity 3
    // (a smaller count would make the canon stack writes exceed the
    // count/2 allocation, which is undefined behavior in the original)
    let mut recs = vec![GraphRecord { kind: 0, yes: 0, no: 0 }; 9];
    recs[0].kind = 1; recs[1].kind = 4; recs[2].kind = 6;
    let mut g = ControlGraph { ready: false, count: 6, first: -1, records: recs, capacity: 10 };
    let freed: Rc<RefCell<Vec<&'static str>>> = Rc::new(RefCell::new(Vec::new()));
    let f2 = freed.clone();
    g.build_links(move |name| f2.borrow_mut().push(name));
    assert!(g.ready);
    assert_eq!((g.records[0].yes, g.records[0].no), (7, 8));
    assert_eq!((g.records[1].yes, g.records[1].no), (2, 2));
    assert_eq!((g.records[2].yes, g.records[2].no), (3, 3));
    assert_eq!(g.first, 7);
    assert!(freed.borrow().is_empty()); // not-found path returns before the three frees
}

#[test]
fn graph_links_early_depth_return() {
    // kind 4 then kind 1: at i=1 depth=1 -> count=0, return, ready stays false
    let mut recs = vec![GraphRecord { kind: 0, yes: 0, no: 0 }; 9];
    recs[0].kind = 4; recs[1].kind = 1;
    let mut g = ControlGraph { ready: false, count: 6, first: -1, records: recs, capacity: 10 };
    g.build_links(|_| {});
    assert_eq!(g.count, 0);
    assert!(!g.ready);
}

#[test]
fn timed_children_expire() {
    let removed: Rc<RefCell<Vec<usize>>> = Rc::new(RefCell::new(Vec::new()));
    let r2 = removed.clone();
    let mut n = TimedNode {
        time: 2.0,
        first_free: 2,
        children: vec![
            ChildState { is_kind: true, time: 0.5 },
            ChildState { is_kind: false, time: 9.0 },
            ChildState { is_kind: true, time: 9.0 },
        ],
    };
    // delta = 3.0-2.0 = 1.0; iterate i=1 then i=0 (first_free=2, post-decrement)
    n.update(3.0, move |i| r2.borrow_mut().push(i));
    assert_eq!(n.time, 3.0);
    // child1 not kind: untouched
    assert_eq!(n.children[1].time, 9.0);
    // child0: 0.5-1.0 <0 -> clamped 0 -> expired -> removed at 0
    assert_eq!(n.children[0].time, 0.0);
    assert_eq!(*removed.borrow(), vec![0]);
}

#[test]
fn timed_first_call_delta_zero() {
    let mut n = TimedNode { time: 0.0, first_free: 0, children: vec![] };
    n.update(5.0, |_| {});
    assert_eq!(n.time, 5.0);
}

#[test]
fn stream_load_order_and_version_gate() {
    let log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let mut o = StreamLoadOwner { value: 0 };
    o.load(
        16,
        || { l.borrow_mut().push("base".into()); },
        || { l.borrow_mut().push("read".into()); 0x1234 },
        || { l.borrow_mut().push("extra".into()); },
    );
    assert_eq!(o.value, 0x1234);
    assert_eq!(*log.borrow(), vec!["base", "read", "extra"]);
    let l = log.clone();
    o.load(
        15,
        || { l.borrow_mut().push("base".into()); },
        || { l.borrow_mut().push("read".into()); 7 },
        || { l.borrow_mut().push("extra".into()); },
    );
    assert_eq!(o.value, 7);
    assert_eq!(log.borrow().len(), 5); // no second extra
}

#[test]
fn box_shape_vertices_and_filters() {
    // start=(0,0,0) end=(2,0,0): direction=start-end=(-2,0,0); cross with (0,0,1) = (0*1-0*0, 0*0-(-2)*1, ..)=(0,2,0); z=0; normalized (0,1,0)
    let start = Pt::new(0.0, 0.0, 0.0);
    let end = Pt::new(2.0, 0.0, 0.0);
    let shape = make_box_shape(
        start, end, 3.0, 1.0, 4.0, 2.0,
        Some([10.0, 0.0, 0.0, 1.0]), None,
        || vec![9u16; 36],
        |n, _v, _z, _f, _a, _b, _c, _t, _d| n,
        |_id| {},
    );
    assert_eq!(shape, 8);
}

#[test]
fn box_shape_vertex_positions() {
    let start = Pt::new(0.0, 0.0, 0.0);
    let end = Pt::new(2.0, 0.0, 0.0);
    let captured: Rc<RefCell<Vec<Pt>>> = Rc::new(RefCell::new(Vec::new()));
    let c2 = captured.clone();
    let _ = make_box_shape(
        start, end, 3.0, 1.0, 4.0, 2.0, None, None,
        || vec![0u16; 36],
        move |_n, v, _z, _f, _a, _b, _c, _t, _d| { *c2.borrow_mut() = v.to_vec(); 0 },
        |_id| {},
    );
    let v = captured.borrow();
    // forward=(0,3,0) reverse=(0,-1,0) offset=(0,0,4) below=(0,0,-2)
    // v0 = offset+(reverse+end) = (2,-1,4); v1 = offset+(forward+end)=(2,3,4)
    assert_eq!(v[0], Pt::new(2.0, -1.0, 4.0));
    assert_eq!(v[1], Pt::new(2.0, 3.0, 4.0));
    // v4 = offset+(reverse+start) = (0,-1,4); v7 = below+(forward+start) = (0,3,-2)
    assert_eq!(v[4], Pt::new(0.0, -1.0, 4.0));
    assert_eq!(v[7], Pt::new(0.0, 3.0, -2.0));
}

#[test]
fn emitter_strings_sequence() {
    let out: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let o1 = out.clone(); let o2 = out.clone();
    let nodes = vec![(Some("Alpha".to_string()), 11usize), (None, 22usize)];
    emit_mesh_strings(
        "RootType", 42, 7, &nodes,
        |s: &str| s.to_string(),
        |label: &str, v: u32| format!("{}={}", label, v),
        |label: &str, v: u16| format!("{}={}", label, v),
        |label: &str, id: usize| format!("{}@{}", label, id),
        move |s: String| o1.borrow_mut().push(s),
        move || o2.borrow_mut().push("BASE".to_string()),
    );
    let out = out.borrow();
    assert_eq!(out[0], "BASE");
    assert_eq!(out[1], "RootType");
    assert_eq!(out[2], "Index=42");
    assert_eq!(out[3], "Max Emitter Objs=7");
    assert_eq!(out[4], "Emitter Objs");
    assert_eq!(out[5], "Alpha@11");
    assert_eq!(out[6], "No Name@22");
}

#[test]
fn tls_ctor_fields() {
    let s = construct_with_tls(5, || 777);
    assert_eq!(s.base_arg, 5);
    assert_eq!(s.ptr_is_null, true);
    assert_eq!(s.field20, 0);
    assert_eq!(s.field24, 0);
    assert_eq!(s.field18, 777);
}

#[test]
fn set_apply_branches() {
    let mut calls: Vec<(i32, i32)> = Vec::new();
    let mut field_writes: Vec<i32> = Vec::new();
    let nodes = vec![
        NodeEntry { result: 5, sub_ptr_field: None },
        NodeEntry { result: 0, sub_ptr_field: Some(0) },
        NodeEntry { result: 0, sub_ptr_field: None },
    ];
    apply_to_set(Some(&nodes), 9, |r, b| calls.push((r, b)), |b| field_writes.push(b));
    assert_eq!(calls, vec![(5, 9)]);
    assert_eq!(field_writes, vec![9]);
    // null set and zero value are early returns
    let mut calls2: Vec<(i32, i32)> = Vec::new();
    apply_to_set(None, 9, |r, b| calls2.push((r, b)), |_| {});
    apply_to_set(Some(&nodes), 0, |r, b| calls2.push((r, b)), |_| {});
    assert!(calls2.is_empty());
}

#[test]
fn manager_load_counts() {
    let order: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let o2 = order.clone();
    let mut owner = ManagerLoadOwner { buf: BufferState { base: 0, size: 0, capacity: 0 } };
    owner.load(
        | | { o2.borrow_mut().push("global".into()); },
        | | { o2.borrow_mut().push("read".into()); 3 },
        | | { o2.borrow_mut().push("step".into()); },
        |n: u32| -> usize { n as usize },
        |_n: u32, _old: u32| {},
        |_p: usize| {},
    );
    assert_eq!(*order.borrow(), vec!["global", "read", "step", "step", "step"]);
    assert_eq!(owner.buf.size, 3);
    assert_eq!(owner.buf.capacity, 3);
}

#[test]
fn buffer_set_size_shrink() {
    let mut b = BufferState { base: 5, size: 8, capacity: 8 };
    let mut freed = 0;
    b.set_size(0, |_n| 99, |_n, _o| {}, |_p| { freed += 1; });
    assert_eq!(freed, 1);
    assert_eq!((b.base, b.size, b.capacity), (0, 0, 0));
}
