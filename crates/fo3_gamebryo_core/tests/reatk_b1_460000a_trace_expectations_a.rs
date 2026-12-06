//! 波B1-7a m01 のトレース期待値テスト。期待値は原典本体のトレースだけから書いた（実装前確定）。
use fo3_gamebryo_core::reatk_b1_460000a::m01::*;
use std::cell::RefCell;
use std::rc::Rc;

// ---------- 0x00468bd0 ----------
#[derive(Default)]
struct WaterRec {
    log: Vec<String>,
}
impl WaterSteps for WaterRec {
    fn push_context(&mut self, tag: u32) {
        self.log.push(format!("ctx{tag:#x}"));
    }
    fn clear_points(&mut self) {
        self.log.push("clear".into());
    }
    fn reset_points(&mut self) {
        self.log.push("reset".into());
    }
    fn step_one(&mut self, _c: &WaterCell) {
        self.log.push("s1".into());
    }
    fn step_two(&mut self, _c: &WaterCell) {
        self.log.push("s2".into());
    }
    fn step_three(&mut self, _c: &WaterCell) {
        self.log.push("s3".into());
    }
}

#[test]
fn bd0_no_cell_only_context() {
    let mut r = WaterRec::default();
    update_water_cell(&mut r, None, true, true);
    assert_eq!(r.log, vec!["ctx0x1d"]);
}

#[test]
fn bd0_no_water_only_context() {
    let mut r = WaterRec::default();
    let cell = WaterCell { cell_flags: 0 };
    update_water_cell(&mut r, Some(&cell), true, true);
    assert_eq!(r.log, vec!["ctx0x1d"]);
}

#[test]
fn bd0_full_sequence_and_optional_globals() {
    let cell = WaterCell { cell_flags: 2 };
    let mut r = WaterRec::default();
    update_water_cell(&mut r, Some(&cell), true, false);
    assert_eq!(r.log, vec!["ctx0x1d", "clear", "s1", "s2", "s3"]);
    let mut r2 = WaterRec::default();
    update_water_cell(&mut r2, Some(&cell), false, true);
    assert_eq!(r2.log, vec!["ctx0x1d", "reset", "s1", "s2", "s3"]);
}

// ---------- 0x00478ae0 ----------
#[test]
fn ae0_search_fields_and_result() {
    let seen = Rc::new(RefCell::new(None));
    let seen2 = seen.clone();
    let r = find_by_key(
        move |s: &mut KeySearch| {
            *seen2.borrow_mut() = Some((s.search_type, s.flag, s.unk0c, s.key, s.result));
            s.result = 42;
        },
        77,
    );
    assert_eq!(r, 42);
    assert_eq!(*seen.borrow(), Some((0x12, true, 0, 77, -1)));
    let r2 = find_by_key(|_s: &mut KeySearch| {}, 5);
    assert_eq!(r2, -1);
}

// ---------- 0x0047af10 ----------
#[test]
fn f10_visits_row_major() {
    let v = CellVisitor { count: 3 };
    let mut got = Vec::new();
    v.visit_all(|r, c| got.push((r, c)));
    assert_eq!(
        got,
        vec![
            (0, 0),
            (0, 1),
            (0, 2),
            (1, 0),
            (1, 1),
            (1, 2),
            (2, 0),
            (2, 1),
            (2, 2)
        ]
    );
}

// ---------- 0x0047deb0 ----------
struct Tgt {
    log: Rc<RefCell<Vec<i32>>>,
}
impl NotifyTarget for Tgt {
    fn notify(&mut self, a: i32, b: i32, c: i32, arg: i32) {
        self.log.borrow_mut().push(a + b + c + arg);
    }
}

#[test]
fn eb0_notify_chain_breaks_on_empty_tail() {
    // node0: target 0, next 1 / node1: target 1, next 2 / node2: no target, no next -> break
    let nodes = vec![
        NotifyNode {
            target: Some(0),
            next: Some(1),
        },
        NotifyNode {
            target: Some(1),
            next: Some(2),
        },
        NotifyNode {
            target: None,
            next: None,
        },
    ];
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut targets = vec![
        Some(Tgt { log: log.clone() }),
        Some(Tgt { log: log.clone() }),
    ];
    notify_list(&nodes, &mut targets, Some(0), 9);
    // node2 must NOT notify (break before call); two notifies with arg 9
    assert_eq!(*log.borrow(), vec![9, 9]);
}

#[test]
fn eb0_tail_with_target_still_notifies() {
    let nodes = vec![NotifyNode {
        target: Some(0),
        next: None,
    }];
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut targets = vec![Some(Tgt { log: log.clone() })];
    notify_list(&nodes, &mut targets, Some(0), 4);
    assert_eq!(*log.borrow(), vec![4]);
}

// ---------- 0x0047af50 ----------
#[test]
fn f50_delta_and_zero_check() {
    let cell = GridCellPos {
        unk04: 5,
        unk08: 5,
    };
    let mut got = Vec::new();
    let r = cell_delta(&cell, 5, 5, |x, y| got.push((x, y)));
    assert!(!r);
    assert_eq!(got, vec![(0, 0)]);
    let r2 = cell_delta(&cell, 7, 3, |x, y| got.push((x, y)));
    assert!(r2);
    assert_eq!(got, vec![(0, 0), (2, -2)]);
}

// ---------- 0x0047b6e0 ----------
struct Elem {
    id: usize,
    log: Rc<RefCell<Vec<usize>>>,
}
impl Cleanup for Elem {
    fn cleanup(&mut self) {
        self.log.borrow_mut().push(self.id);
    }
}

#[test]
fn e0_cleanup_order_skips_none() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut elems: Vec<Option<Elem>> = (0..4)
        .map(|i| {
            if i == 2 {
                None
            } else {
                Some(Elem {
                    id: i,
                    log: log.clone(),
                })
            }
        })
        .collect();
    cleanup_all(2, &mut elems);
    assert_eq!(*log.borrow(), vec![0, 1, 3]);
}

// ---------- 0x00464600 ----------
struct AnimRec {
    log: Vec<String>,
    found: bool,
    flag: bool,
}
impl AnimSource for AnimRec {
    fn find(&mut self, path: &str) -> bool {
        self.log.push(format!("find:{path}"));
        self.found
    }
    fn flag(&mut self) -> bool {
        self.log.push("flag".into());
        self.flag
    }
    fn add(&mut self, flag: bool) {
        self.log.push(format!("add:{flag}"));
    }
}

#[test]
fn c00_paths_and_order() {
    let mut s = AnimRec {
        log: vec![],
        found: true,
        flag: true,
    };
    load_special_anims(&mut s, &["a.kf", "b.kf"], "Folder");
    assert_eq!(
        s.log,
        vec![
            "find:Folder\\SpecialAnims\\a.kf",
            "flag",
            "add:true",
            "find:Folder\\SpecialAnims\\b.kf",
            "flag",
            "add:true",
        ]
    );
    let mut s2 = AnimRec {
        log: vec![],
        found: false,
        flag: false,
    };
    load_special_anims(&mut s2, &["x.kf"], "F");
    assert_eq!(s2.log, vec!["find:F\\SpecialAnims\\x.kf", "flag"]);
}

// ---------- 0x0046ff60 ----------
#[test]
fn f60_first_non_null_and_sum() {
    let items = vec![
        None,
        Some(SumNode { unk04: 3 }),
        Some(SumNode { unk04: 4 }),
    ];
    assert_eq!(first_non_null(&items), Some(1));
    assert_eq!(first_non_null(&[None, None]), None);
    // advance seam: yields Some(10), Some(20), None while consuming cursor
    let mut seq = vec![Some(10), Some(20), None].into_iter();
    let mut cur = Some(0usize);
    let total = sum_list(cur, &mut |c: &mut Option<usize>| {
        let v = seq.next().unwrap();
        if v.is_none() {
            *c = None;
        }
        v
    });
    assert_eq!(total, 30);
    let _ = &mut cur;
}

// ---------- 0x00470b70 ----------
struct RefObjRec {
    count: i64,
    log: Rc<RefCell<Vec<String>>>,
    name: &'static str,
}
impl RefObj for RefObjRec {
    fn dec_ref(&mut self) -> i64 {
        self.count -= 1;
        self.log.borrow_mut().push(format!("dec:{}", self.name));
        self.count
    }
    fn delete_this(&mut self) {
        self.log.borrow_mut().push(format!("del:{}", self.name));
    }
    fn inc_ref(&mut self) {
        self.count += 1;
        self.log.borrow_mut().push(format!("inc:{}", self.name));
    }
}

#[test]
fn b70_assign_ref_slot_order() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut objs = vec![
        RefObjRec {
            count: 1,
            log: log.clone(),
            name: "old",
        },
        RefObjRec {
            count: 0,
            log: log.clone(),
            name: "new",
        },
    ];
    let mut slot = Some(0usize);
    assign_ref_slot(&mut slot, &mut objs, Some(1));
    assert_eq!(slot, Some(1));
    assert_eq!(*log.borrow(), vec!["dec:old", "del:old", "inc:new"]);
    // same value: no calls
    let mut slot2 = Some(1usize);
    assign_ref_slot(&mut slot2, &mut objs, Some(1));
    assert_eq!(log.borrow().len(), 3);
    // to none: dec only (count 1 -> 0 -> delete)
    assign_ref_slot(&mut slot2, &mut objs, None);
    assert_eq!(*log.borrow(), vec!["dec:old", "del:old", "inc:new", "dec:new", "del:new"]);
}
