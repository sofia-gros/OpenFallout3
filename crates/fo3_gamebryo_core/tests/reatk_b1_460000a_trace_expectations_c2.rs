//! 波B1-7a m06 のトレース期待値テスト。期待値は原典本体のトレースだけから書いた（実装前確定）。
use fo3_gamebryo_core::reatk_b1_460000a::m06::*;
use fo3_gamebryo_core::reatk_b1_460000a::m07::*;

// ---------- 0x0046e340 ----------
#[derive(Default)]
struct ModRec {
    log: Vec<String>,
}
impl ModDispatch for ModRec {
    fn on_point2(&mut self, p: [f32; 3], _params: [f32; 4]) -> i32 {
        self.log.push(format!("p2:{},{},{}", p[0], p[1], p[2]));
        31
    }
    fn on_point3(&mut self, p: [f32; 3], _params: [f32; 4]) -> i32 {
        self.log.push(format!("p3:{},{},{}", p[0], p[1], p[2]));
        32
    }
    fn on_scalar(&mut self, x: f32, _params: [f32; 4]) -> i32 {
        self.log.push(format!("s:{x}"));
        33
    }
}

fn req(ty: i32) -> ModRequest {
    ModRequest {
        req_type: ty,
        params: [0.0; 4],
        values: [1.0, 2.0, 3.0],
    }
}

#[test]
fn e340_dispatch_request() {
    let mut d = ModRec::default();
    assert_eq!(dispatch_request(&mut d, &req(3)), 31);
    // type 3: x doubled, y = z doubled, z unchanged
    assert_eq!(d.log, vec!["p2:2,6,3"]);
    let mut d1 = ModRec::default();
    assert_eq!(dispatch_request(&mut d1, &req(1)), 32);
    assert_eq!(d1.log, vec!["p3:2,4,6"]);
    let mut d2 = ModRec::default();
    assert_eq!(dispatch_request(&mut d2, &req(2)), 33);
    assert_eq!(d2.log, vec!["s:1"]);
    let mut d9 = ModRec::default();
    assert_eq!(dispatch_request(&mut d9, &req(9)), 0);
    assert!(d9.log.is_empty());
}

// ---------- 0x00474a70 ----------
#[test]
fn a470_add_unique_pair() {
    let mut arr = PairArray {
        capacity: 0,
        count: 0,
        growth: 2,
        data: vec![],
    };
    let mut grows = Vec::new();
    let r = add_unique_pair(
        &mut |_a, _b| -1,
        &mut || true,
        &mut arr,
        &mut |ar: &mut PairArray, want: u32| {
            grows.push(want);
            ar.capacity = want;
        },
        3,
        4,
    );
    assert!(!r); // always false
    assert_eq!(grows, vec![2]);
    assert_eq!(arr.count, 1);
    assert_eq!(arr.data, vec![Some((3, 4))]);
    // already present: nothing happens
    let mut arr2 = PairArray {
        capacity: 4,
        count: 0,
        growth: 2,
        data: vec![],
    };
    let r2 = add_unique_pair(
        &mut |_a, _b| 0,
        &mut || panic!("alloc must not run"),
        &mut arr2,
        &mut |_ar: &mut PairArray, _w: u32| panic!("grow must not run"),
        3,
        4,
    );
    assert!(!r2);
    assert_eq!(arr2.count, 0);
    // alloc fails: None is appended
    let mut arr3 = PairArray {
        capacity: 4,
        count: 0,
        growth: 2,
        data: vec![],
    };
    add_unique_pair(
        &mut |_a, _b| -1,
        &mut || false,
        &mut arr3,
        &mut |_ar: &mut PairArray, _w: u32| panic!("grow must not run"),
        3,
        4,
    );
    assert_eq!(arr3.data, vec![None]);
    assert_eq!(arr3.count, 1);
}

// ---------- 0x00477790 ----------
fn transpose(m: &Matrix3) -> Matrix3 {
    let mut e = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            e[i][j] = m.e[j][i];
        }
    }
    Matrix3 { e }
}

#[test]
fn f790_invert_transform() {
    let src = Transform {
        rotate: Matrix3 {
            e: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        },
        translate: [1.0, 2.0, 3.0],
        scale: 2.0,
    };
    let dest = invert_transform(&src, &transpose);
    assert_eq!(dest.scale, 0.5);
    assert_eq!(dest.translate, [-0.5, -1.0, -1.5]);
    // rotation permutation: transpose matters
    let src2 = Transform {
        rotate: Matrix3 {
            e: [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]],
        },
        translate: [1.0, 0.0, 0.0],
        scale: 1.0,
    };
    let dest2 = invert_transform(&src2, &transpose);
    // transpose = [[0,0,1],[1,0,0],[0,1,0]]; transpose * -(1,0,0) = (0,-1,0)
    assert_eq!(dest2.translate, [0.0, -1.0, 0.0]);
}

// ---------- 0x0047b9c0 ----------
#[test]
fn b9c0_gated_cells() {
    let cells = vec![
        Some(GateCell { cell_type: 6 }),
        Some(GateCell { cell_type: 1 }),
        None,
        Some(GateCell { cell_type: 6 }),
    ];
    let mut got = Vec::new();
    apply_gated_cells(0, 2, &cells, |idx, a| got.push((idx, a)), 8);
    assert!(got.is_empty());
    apply_gated_cells(5, 2, &cells, |idx, a| got.push((idx, a)), 8);
    assert_eq!(got, vec![(0, 8), (3, 8)]);
}

// ---------- 0x00472c60 ----------
#[derive(Default)]
struct BipedRec {
    log: Vec<String>,
    valid: bool,
}
impl BipedOps for BipedRec {
    fn detach(&mut self, scene: usize) {
        self.log.push(format!("detach:{scene}"));
    }
    fn scene_valid(&mut self) -> bool {
        self.log.push("valid".into());
        self.valid
    }
    fn mgr_release(&mut self, scene: usize) {
        self.log.push(format!("mgr:{scene}"));
    }
    fn release_notify(&mut self, scene: usize) {
        self.log.push(format!("notify:{scene}"));
    }
    fn model_path(&mut self, model: usize) -> String {
        self.log.push(format!("path:{model}"));
        "m.nif".to_string()
    }
    fn load_model(&mut self, path: &str, a: bool, b: bool) {
        self.log.push(format!("load:{path}:{a}:{b}"));
    }
}

fn biped_entries() -> Vec<BipedEntry> {
    let mut v: Vec<BipedEntry> = (0..20)
        .map(|_| BipedEntry {
            key: 0,
            scene: None,
            model: None,
        })
        .collect();
    v[2] = BipedEntry {
        key: 7,
        scene: Some(3),
        model: Some(4),
    };
    v[5] = BipedEntry {
        key: 7,
        scene: None,
        model: Some(6),
    };
    v
}

#[test]
fn c60_release_by_key() {
    // key 0: nothing
    let mut ops = BipedRec::default();
    let mut e = biped_entries();
    release_by_key(&mut ops, &mut e, 0);
    assert!(ops.log.is_empty());
    // valid scene: mgr branch
    let mut ops2 = BipedRec {
        log: vec![],
        valid: true,
    };
    let mut e2 = biped_entries();
    release_by_key(&mut ops2, &mut e2, 7);
    assert_eq!(
        ops2.log,
        vec!["detach:3", "valid", "mgr:3", "path:4", "load:m.nif:true:true"]
    );
    assert_eq!(e2[2].key, 0);
    assert_eq!(e2[2].scene, None);
    assert_eq!(e2[2].model, None);
    // scene-less matching entry also cleared without ops
    assert_eq!(e2[5].key, 0);
    assert_eq!(e2[5].model, None);
    // invalid scene: notify branch
    let mut ops3 = BipedRec {
        log: vec![],
        valid: false,
    };
    let mut e3 = biped_entries();
    release_by_key(&mut ops3, &mut e3, 7);
    assert_eq!(
        ops3.log,
        vec!["detach:3", "valid", "notify:3", "path:4", "load:m.nif:true:true"]
    );
}

// ---------- 0x00476780 ----------
fn planes_with(constant: f32) -> [Plane; 6] {
    [Plane {
        normal: [1.0, 0.0, 0.0],
        constant,
    }; 6]
}

#[test]
fn f6780_bound_visible() {
    let bound = BoundSphere {
        center: [0.0; 3],
        radius: 1.0,
    };
    let mut cache = FrustumCache::new();
    // no camera
    assert!(!bound_visible(&mut cache, &bound, None, 1, &mut |_, _| panic!(
        "no rebuild"
    )));
    // rebuild once, visible
    let mut rebuilds = 0;
    let r = bound_visible(&mut cache, &bound, Some(7), 1, &mut |p, _cam| {
        rebuilds += 1;
        *p = planes_with(-100.0);
    });
    assert!(r);
    assert_eq!(rebuilds, 1);
    // same cam and frame: no rebuild
    let r2 = bound_visible(&mut cache, &bound, Some(7), 1, &mut |_, _| {
        rebuilds += 1;
    });
    assert!(r2);
    assert_eq!(rebuilds, 1);
    // frame changed: rebuild; plane now culls
    let r3 = bound_visible(&mut cache, &bound, Some(7), 2, &mut |p, _cam| {
        rebuilds += 1;
        *p = planes_with(100.0);
    });
    assert!(!r3);
    assert_eq!(rebuilds, 2);
}

// ---------- 0x0047e4f0 ----------
struct CounterRec {
    value: i32,
}
impl Counter for CounterRec {
    fn count_for(&mut self, _key: i32) -> i32 {
        self.value
    }
}
struct SourceRec {
    counter: Option<CounterRec>,
}
impl Source for SourceRec {
    fn counter(&mut self) -> Option<&mut dyn Counter> {
        self.counter.as_mut().map(|c| c as &mut dyn Counter)
    }
}

#[test]
fn e4f0_count_with_extra() {
    let items = vec![CountItem { key: 5, extra: 0 }];
    let nodes = vec![CountNode {
        item: Some(0),
        next: None,
    }];
    // no source, extra 0 and count 0 -> 1
    let mut src = SourceRec { counter: None };
    assert_eq!(count_with_extra(&mut src, &nodes, &items, Some(0), 5), 1);
    // negative count abs, plus extra
    let items2 = vec![CountItem { key: 5, extra: 5 }];
    let mut src2 = SourceRec {
        counter: Some(CounterRec { value: -3 }),
    };
    assert_eq!(count_with_extra(&mut src2, &nodes, &items2, Some(0), 5), 8);
    // no node found: just count
    let mut src3 = SourceRec {
        counter: Some(CounterRec { value: 4 }),
    };
    assert_eq!(count_with_extra(&mut src3, &nodes, &items, Some(0), 99), 4);
    // count nonzero and extra 0: count as-is (not 1)
    let mut src4 = SourceRec {
        counter: Some(CounterRec { value: 2 }),
    };
    assert_eq!(count_with_extra(&mut src4, &nodes, &items, Some(0), 5), 2);
}

// ---------- 0x0047fee0 ----------
#[derive(Default)]
struct ExtraRec {
    log: Vec<String>,
    check_result: bool,
    val: i16,
    kind_value: i32,
    name: &'static str,
}
impl ExtraElemOps for ExtraRec {
    fn check(&mut self, _mode: i32) -> bool {
        self.check_result
    }
    fn value(&mut self) -> i16 {
        self.log.push(format!("val:{}", self.name));
        self.val
    }
    fn kind(&mut self) -> i32 {
        self.kind_value
    }
    fn clear(&mut self) {
        self.log.push(format!("clear:{}", self.name));
    }
    fn dispose(&mut self) {
        self.log.push(format!("dispose:{}", self.name));
    }
}

#[test]
fn fee0_count_extra_restart() {
    let mk = |name: &'static str, val: i16, kind: i32| ExtraRec {
        log: Vec::new(),
        check_result: false,
        val,
        kind_value: kind,
        name,
    };
    let a = mk("A", 2, 2);
    let b = mk("B", 3, 1);
    let mut elems = vec![a, b];
    let mut nodes = vec![
        ExtraNode {
            data: Some(0),
            next: Some(1),
        },
        ExtraNode {
            data: Some(1),
            next: None,
        },
    ];
    let mut head = Some(0usize);
    let count = count_extra(&mut nodes, &mut head, &mut elems);
    assert_eq!(count, 1);
    // B: value called twice (count check + removal check), clear before dispose
    assert_eq!(elems[1].log, vec!["val:B", "val:B", "clear:B", "dispose:B"]);
    // A: value called once per pass, two passes
    assert_eq!(elems[0].log, vec!["val:A", "val:A"]);
    // B unlinked
    assert_eq!(nodes[0].next, None);
}
