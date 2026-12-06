//! 波B1-7a m05 のトレース期待値テスト。期待値は原典本体のトレースだけから書いた（実装前確定）。
use fo3_gamebryo_core::reatk_b1_460000a::m05::*;
use std::cell::RefCell;
use std::rc::Rc;

// ---------- 0x0046de00 ----------
#[derive(Default)]
struct FacRec {
    log: Vec<String>,
}
impl ObjFactory for FacRec {
    fn create(&mut self) -> usize {
        self.log.push("create".into());
        0
    }
    fn set_value(&mut self, _id: usize, v: i32) {
        self.log.push(format!("value:{v}"));
    }
    fn set_pos(&mut self, _id: usize, p: [f32; 3]) {
        self.log.push(format!("pos:{},{},{}", p[0], p[1], p[2]));
    }
    fn set_field04(&mut self, _id: usize, v: i32) {
        self.log.push(format!("f04:{v}"));
    }
}

#[test]
fn de00_create_positioned() {
    let mut f = FacRec::default();
    let id = create_positioned(&mut f, [2.0, 4.0, 6.0], 7, 0.5);
    assert_eq!(id, 0);
    assert_eq!(f.log, vec!["create", "value:7", "pos:1,2,3", "f04:1"]);
}

// ---------- 0x004710f0 ----------
#[test]
fn f0_lookup_slot() {
    let handles = [0, -1, 3, 0, 0, 0, 0, 0];
    let mut out = 5;
    let mut called = false;
    lookup_slot(&handles, &mut out, 2, &mut |_o, _i| called = true);
    assert!(!called);
    assert_eq!(out, 5);
    let mut out2 = 0;
    lookup_slot(&handles, &mut out2, 0, &mut |_o, _i| called = true);
    assert!(!called);
    lookup_slot(&handles, &mut out2, 1, &mut |_o, _i| called = true);
    assert!(!called);
    let mut seen_idx = None;
    lookup_slot(&handles, &mut out2, 2, &mut |o, i| {
        seen_idx = Some(i);
        *o = 77;
    });
    assert_eq!(seen_idx, Some(2));
    assert_eq!(out2, 77);
}

// ---------- 0x00479b50 ----------
#[derive(Default)]
struct PickRec {
    log: Vec<String>,
    dec_result: i64,
}
impl PickOps for PickRec {
    fn dec_counter(&mut self, id: usize) -> i64 {
        self.log.push(format!("dec:{id}"));
        self.dec_result
    }
    fn release_counter(&mut self, id: usize) {
        self.log.push(format!("rel:{id}"));
    }
    fn perform_pick(&mut self) {
        self.log.push("perform".into());
    }
    fn pick_impl(&mut self, a2: i32, a3: i32, a4: f32, a5: i32) -> i8 {
        self.log.push(format!("impl:{a2},{a3},{a4},{a5}"));
        5
    }
}

#[test]
fn b50_pick() {
    // no pick object
    let mut ops = PickRec::default();
    assert_eq!(do_pick(&mut ops, None, 1, 2, 3.0, 4, 1), 0);
    assert!(ops.log.is_empty());
    // a5 == 0
    let mut p = PickObj { counter: Some(9) };
    assert_eq!(do_pick(&mut ops, Some(&mut p), 1, 2, 3.0, 0, 1), 0);
    assert!(ops.log.is_empty());
    // a4 == 0
    assert_eq!(do_pick(&mut ops, Some(&mut p), 1, 2, 0.0, 4, 1), 0);
    assert!(ops.log.is_empty());
    // a6 == 0: no dec/perform, impl still runs
    let mut ops2 = PickRec::default();
    let mut p2 = PickObj { counter: Some(9) };
    assert_eq!(do_pick(&mut ops2, Some(&mut p2), 1, 2, 3.0, 4, 0), 5);
    assert_eq!(ops2.log, vec!["impl:1,2,3,4"]);
    assert_eq!(p2.counter, Some(9));
    // a6 != 0: dec to 0 -> release, counter cleared, perform, impl
    let mut ops3 = PickRec {
        log: vec![],
        dec_result: 0,
    };
    let mut p3 = PickObj { counter: Some(9) };
    assert_eq!(do_pick(&mut ops3, Some(&mut p3), 1, 2, 3.0, 4, 1), 5);
    assert_eq!(ops3.log, vec!["dec:9", "rel:9", "perform", "impl:1,2,3,4"]);
    assert_eq!(p3.counter, None);
}

// ---------- 0x0047b5a0 ----------
struct CellU {
    log: Rc<RefCell<Vec<bool>>>,
}
impl GridCellU for CellU {
    fn update(&mut self, _t: f32, off: bool) {
        self.log.borrow_mut().push(off);
    }
}

#[test]
fn b5a0_alternating() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut cells: Vec<Option<CellU>> = (0..9)
        .map(|_| {
            Some(CellU {
                log: log.clone(),
            })
        })
        .collect();
    let mut flag = false;
    let mut pre_calls = Vec::new();
    update_grid_alternating(&mut cells, 3, 0.25, &mut flag, &mut |t| pre_calls.push(t));
    assert_eq!(pre_calls, vec![0.25]);
    assert!(flag);
    assert_eq!(
        *log.borrow(),
        vec![true, false, true, false, false, false, true, false, true]
    );
}

// ---------- 0x0047b650 ----------
struct CellV {
    id: usize,
    log: Rc<RefCell<Vec<usize>>>,
}
impl GridCellV for CellV {
    fn update(&mut self) {
        self.log.borrow_mut().push(self.id);
    }
}

#[test]
fn b650_gated() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut cells: Vec<Option<CellV>> = (0..9)
        .map(|i| {
            Some(CellV {
                id: i,
                log: log.clone(),
            })
        })
        .collect();
    let mut flag = false;
    update_grid_gated(&mut cells, 3, &mut flag);
    assert!(flag);
    // update==true cells after toggle: (0,1)=1,(1,0)=3,(1,1)=4,(1,2)=5,(2,1)=7
    assert_eq!(*log.borrow(), vec![1, 3, 4, 5, 7]);
}

// ---------- 0x0046b790 ----------
#[derive(Default)]
struct ResetRec {
    log: Vec<String>,
    gets: usize,
}
impl ResetOps for ResetRec {
    fn get_table(&mut self) -> usize {
        self.gets += 1;
        self.log.push(format!("get{}", self.gets));
        self.gets
    }
    fn reset_strings(&mut self, table: usize) {
        self.log.push(format!("strings:{table}"));
    }
    fn destroy_list(&mut self, table: usize) {
        self.log.push(format!("destroy:{table}"));
    }
}
#[derive(Default)]
struct ItemRec {
    log: Vec<String>,
}
impl ItemOps for ItemRec {
    fn process(&mut self, id: usize) {
        self.log.push(format!("proc:{id}"));
    }
    fn free(&mut self, id: usize) {
        self.log.push(format!("free:{id}"));
    }
}

#[test]
fn b790_reset_all() {
    let nodes = vec![
        ListNodeB {
            data: Some(5),
            next: Some(1),
        },
        ListNodeB {
            data: None,
            next: Some(2),
        },
        ListNodeB {
            data: Some(6),
            next: None,
        },
    ];
    let mut g = ResetRec::default();
    let mut items = ItemRec::default();
    let mut counters = [9, 9, 9, 9];
    reset_all(&mut g, &mut items, &nodes, Some(0), &mut counters);
    assert_eq!(counters, [0, 0, 0, 0]);
    assert_eq!(g.log, vec!["get1", "strings:1", "get2", "destroy:2"]);
    assert_eq!(items.log, vec!["proc:5", "free:5", "proc:6", "free:6"]);
}

// ---------- 0x00474b30 ----------
#[test]
fn b430_search_chain() {
    let mut mem = vec![0i32; 24];
    mem[0] = 10; // node A value
    mem[1] = 2; // node A next -> B
    mem[2] = 12; // node B value
    mem[3] = 0; // node B next null
    mem[10] = 111;
    mem[12] = 222; // key hit at B
    mem[13] = 20; // phase2 entry value
    mem[14] = 15; // phase2 entry next
    mem[21] = 1; // value[1] == 1 -> result
    assert_eq!(search_chain(&mem, 0, 222), Some(20));
    assert_eq!(search_chain(&mem, 0, 999), None);
    // found but phase2 entry is empty -> break, None
    let mut mem2 = vec![0i32; 24];
    mem2[0] = 10;
    mem2[1] = 0;
    mem2[10] = 222;
    assert_eq!(search_chain(&mem2, 0, 222), None);
}

// ---------- 0x0047b7b0 ----------
#[test]
fn b7b0_get_entry() {
    let holder = [Some(3), None, Some(5), None];
    assert_eq!(get_entry(Some(&holder), 0), Some(3));
    assert_eq!(get_entry(Some(&holder), 1), None);
    assert_eq!(get_entry(None, 0), None);
}
