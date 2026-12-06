//! 波B1-7a m03 のトレース期待値テスト。期待値は原典本体のトレースだけから書いた（実装前確定）。
use fo3_gamebryo_core::reatk_b1_460000a::m03::*;

// ---------- 0x0047b740 ----------
#[test]
fn b740_type6_only() {
    let cells = vec![
        Some(FormCell {
            type_id: 6,
            target: Some(0),
        }),
        Some(FormCell {
            type_id: 5,
            target: Some(1),
        }),
        Some(FormCell {
            type_id: 6,
            target: None,
        }),
        None,
    ];
    let mut got = Vec::new();
    apply_to_type6(2, &cells, 99, |t, a| got.push((t, a)));
    assert_eq!(got, vec![(0, 99)]);
}

// ---------- 0x0047d050 ----------
struct State {
    set: bool,
    calls: usize,
}
impl UsesState for State {
    fn is_set(&mut self) -> bool {
        self.calls += 1;
        self.set
    }
}

#[test]
fn d050_uses_type_branches() {
    // not a uses form
    assert_eq!(uses_type(false, 7, None), -1);
    // no state: returns uses type
    assert_eq!(uses_type(true, 7, Some(None)), 7);
    // state set: is_set called twice, returns 1
    let mut st = State {
        set: true,
        calls: 0,
    };
    assert_eq!(uses_type(true, 7, Some(Some(&mut st))), 1);
    assert_eq!(st.calls, 2);
    // state present but not set: -1, one call
    let mut st2 = State {
        set: false,
        calls: 0,
    };
    assert_eq!(uses_type(true, 7, Some(Some(&mut st2))), -1);
    assert_eq!(st2.calls, 1);
}

// ---------- 0x0047bab0 ----------
#[test]
fn ab0_grid_dimension_rule() {
    let mut w = GridWorld {
        counter: 3,
        flag: false,
    };
    let g = new_grid(&mut w);
    assert_eq!(g.dimension, 5);
    assert_eq!(g.cells.len(), 25);
    assert!(g.cells.iter().all(|c| *c == 0));
    assert_eq!(g.position, [0.0; 3]);
    assert!(!g.loaded);
    assert!(w.flag);
    let mut w2 = GridWorld {
        counter: 6,
        flag: false,
    };
    assert_eq!(new_grid(&mut w2).dimension, 7);
    let mut w3 = GridWorld {
        counter: 7,
        flag: false,
    };
    assert_eq!(new_grid(&mut w3).dimension, 7);
}

// ---------- 0x00477a30 / 0x004779d0 ----------
fn type_chain() -> Vec<TypeInfo> {
    // 0: base 1, 1: base 2, 2: base none
    vec![
        TypeInfo { base: Some(1) },
        TypeInfo { base: Some(2) },
        TypeInfo { base: None },
    ]
}

#[test]
fn a30_find_typed() {
    let types = type_chain();
    // type 0 chain reaches target 2
    let obj = ClassifiedObj { type_idx: Some(0) };
    let r = find_object_of_type(true, move || Some(obj), &types, 2);
    assert!(r.is_some());
    // chain does not reach target 5
    let obj2 = ClassifiedObj { type_idx: Some(0) };
    assert!(find_object_of_type(true, move || Some(obj2), &types, 5).is_none());
    // owner null: lookup not consulted -> none
    assert!(find_object_of_type(false, || panic!("must not look up"), &types, 2).is_none());
    // lookup yields null item
    assert!(find_object_of_type(true, || None, &types, 2).is_none());
    // variant b (0x004779d0): same trace, own target
    let obj3 = ClassifiedObj { type_idx: Some(1) };
    assert!(find_object_of_type_b(true, move || Some(obj3), &types, 1).is_some());
}

// ---------- 0x0047d300 ----------
#[test]
fn d300_current_health() {
    // no base: -1, extra not consulted
    let mut extra_calls = 0;
    let v = current_health(None::<u32>, ExtraState::HasList, &mut || {
        extra_calls += 1;
        3.0
    });
    assert_eq!(v, -1.0);
    assert_eq!(extra_calls, 0);
    // extra list value != -1: called twice, that value returned
    let mut calls = 0;
    let v2 = current_health(Some(80u32), ExtraState::HasList, &mut || {
        calls += 1;
        12.5
    });
    assert_eq!(v2, 12.5);
    assert_eq!(calls, 2);
    // extra value == -1: base health returned, one call
    let mut calls3 = 0;
    let v3 = current_health(Some(80u32), ExtraState::HasList, &mut || {
        calls3 += 1;
        -1.0
    });
    assert_eq!(v3, 80.0);
    assert_eq!(calls3, 1);
    // no extra / null list: base health
    assert_eq!(
        current_health(Some(80u32), ExtraState::NoExtra, &mut || 1.0),
        80.0
    );
    assert_eq!(
        current_health(Some(80u32), ExtraState::NullList, &mut || 1.0),
        80.0
    );
}

#[test]
fn d300_adjust_ratio() {
    // type != 40: 0.0 and no seam calls
    let mut called = false;
    let r = health_adjust(
        41,
        50.0,
        &mut || {
            called = true;
            100
        },
        &mut |_ratio, _m, _f| 1.0,
        2.0,
        3,
    );
    assert_eq!(r, 0.0);
    assert!(!called);
    // type 40: ratio = current / max, apply receives it
    let mut seen = None;
    let r2 = health_adjust(
        40,
        50.0,
        &mut || 200,
        &mut |ratio, m, f| {
            seen = Some((ratio, m, f));
            42.0
        },
        2.0,
        3,
    );
    assert_eq!(r2, 42.0);
    assert_eq!(seen, Some((0.25, 2.0, 3)));
}

// ---------- 0x0047e180 ----------
fn q_fixture() -> (Vec<QNode>, Vec<QItem>) {
    let items = vec![
        QItem {
            key08: 10,
            forms: vec![Some(100), None, Some(101)],
        },
        QItem {
            key08: 20,
            forms: vec![],
        },
    ];
    let nodes = vec![
        QNode {
            data: Some(1),
            next: Some(1),
        },
        QNode {
            data: Some(0),
            next: None,
        },
    ];
    (nodes, items)
}

#[test]
fn e180_find_item() {
    let (nodes, items) = q_fixture();
    // key found, no form key: returns item, base seam untouched
    let mut calls = 0;
    let r = find_item(&nodes, &items, Some(0), 10, 0, &mut |_f| {
        calls += 1;
        None
    });
    assert_eq!(r, Some(0));
    assert_eq!(calls, 0);
    // form key matches form 101 (base unk0C 77): base called twice per probed form
    let mut calls2 = 0;
    let r2 = find_item(&nodes, &items, Some(0), 10, 77, &mut |f| {
        calls2 += 1;
        match f {
            100 => Some(1),
            101 => Some(77),
            _ => None,
        }
    });
    assert_eq!(r2, Some(0));
    // form 100: Some -> second call; form 101: Some -> second call => 4 calls
    assert_eq!(calls2, 4);
    // form key unmatched: None
    let r3 = find_item(&nodes, &items, Some(0), 10, 55, &mut |_f| Some(1));
    assert_eq!(r3, None);
    // key missing: None
    let r4 = find_item(&nodes, &items, Some(0), 99, 0, &mut |_f| None);
    assert_eq!(r4, None);
}

// ---------- 0x0046e470 ----------
#[derive(Default)]
struct DispRec {
    log: Vec<String>,
}
impl PointDispatch for DispRec {
    fn on_point3(&mut self, p: &Pt3) -> i32 {
        self.log.push(format!("p3:{},{},{}", p.x, p.y, p.z));
        11
    }
    fn on_scalar(&mut self, v: f32) -> i32 {
        self.log.push(format!("s:{v}"));
        22
    }
    fn on_point2(&mut self, x: f32, y: f32) -> i32 {
        self.log.push(format!("p2:{x},{y}"));
        33
    }
}

#[test]
fn e470_dispatch() {
    let v = Pt3 {
        x: 1.0,
        y: 2.0,
        z: 3.0,
    };
    let mut d = DispRec::default();
    assert_eq!(dispatch_point(&mut d, 1, &v), 11);
    assert_eq!(d.log, vec!["p3:2,4,6"]);
    let mut d2 = DispRec::default();
    assert_eq!(dispatch_point(&mut d2, 2, &v), 22);
    assert_eq!(d2.log, vec!["s:1"]);
    let mut d3 = DispRec::default();
    assert_eq!(dispatch_point(&mut d3, 3, &v), 33);
    assert_eq!(d3.log, vec!["p2:2,6"]);
    let mut d4 = DispRec::default();
    assert_eq!(dispatch_point(&mut d4, 9, &v), 0);
    assert!(d4.log.is_empty());
}

// ---------- 0x0046fb10 ----------
#[derive(Default)]
struct SinkRec {
    got: Vec<i32>,
}
impl IfaceSink for SinkRec {
    fn apply14(&mut self, v: i32) {
        self.got.push(v);
    }
}

#[test]
fn b10_table_apply() {
    let mut entries = [[0i32; 5]; 16];
    for (i, e) in entries.iter_mut().enumerate() {
        e[0] = (i * 10) as i32;
        e[1] = (i * 10 + 1) as i32;
    }
    let mut sink = SinkRec::default();
    let mut gets = 0usize;
    apply_table(&entries, &mut sink, &mut || {
        gets += 1;
    });
    assert_eq!(gets, 32);
    let want: Vec<i32> = (0..16).flat_map(|i| [i * 10, i * 10 + 1]).collect();
    assert_eq!(sink.got, want);
}
