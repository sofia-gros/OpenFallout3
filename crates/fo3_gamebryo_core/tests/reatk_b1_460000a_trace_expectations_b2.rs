//! 波B1-7a m04 のトレース期待値テスト。期待値は原典本体のトレースだけから書いた（実装前確定）。
use fo3_gamebryo_core::reatk_b1_460000a::m04::*;
use std::cell::RefCell;
use std::rc::Rc;

// ---------- 0x00471e50 ----------
struct Obj50 {
    count: i64,
    log: Rc<RefCell<Vec<String>>>,
}
impl TempRefObj for Obj50 {
    fn dec_ref(&mut self) -> i64 {
        self.count -= 1;
        self.log.borrow_mut().push("dec".into());
        self.count
    }
    fn release(&mut self, flags: i32) {
        self.log.borrow_mut().push(format!("rel:{flags}"));
    }
}

#[test]
fn e50_lookup_temp_ref() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut entries = vec![0i32; 8];
    entries[5] = 9; // (a3+3) with a3=2
    let mut objs = vec![Obj50 {
        count: 1,
        log: log.clone(),
    }];
    let mut filled = false;
    lookup_with_temp_ref(&entries, 2, |tmp: &mut Option<usize>| {
        filled = true;
        *tmp = Some(0);
    }, &mut objs);
    assert!(filled);
    assert_eq!(*log.borrow(), vec!["dec", "rel:1"]);
    // entry 0: fill not called, no dec
    let mut entries0 = vec![0i32; 8];
    entries0[5] = 0;
    let mut called = false;
    lookup_with_temp_ref(&entries0, 2, |_t: &mut Option<usize>| called = true, &mut objs);
    assert!(!called);
    // entry -1: fill not called
    entries0[5] = -1;
    lookup_with_temp_ref(&entries0, 2, |_t: &mut Option<usize>| called = true, &mut objs);
    assert!(!called);
    assert_eq!(log.borrow().len(), 2);
}

// ---------- 0x0047fe70 ----------
struct SumElem {
    name: &'static str,
    check_result: bool,
    val: i16,
    unk04: i32,
    log: Rc<RefCell<Vec<String>>>,
}
impl SumElemOps for SumElem {
    fn check(&mut self, mode: i32) -> bool {
        self.log.borrow_mut().push(format!("chk{}:{mode}", self.name));
        self.check_result
    }
    fn value(&mut self) -> i16 {
        self.log.borrow_mut().push(format!("val{}", self.name));
        self.val
    }
    fn release(&mut self, flags: i32) {
        self.log.borrow_mut().push(format!("rel{}:{flags}", self.name));
    }
    fn unk04(&self) -> i32 {
        self.unk04
    }
}

#[test]
fn fe70_sum_with_restart() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut elems = vec![
        SumElem {
            name: "A",
            check_result: true,
            val: 5,
            unk04: 1,
            log: log.clone(),
        },
        SumElem {
            name: "B",
            check_result: false,
            val: 7,
            unk04: 0,
            log: log.clone(),
        },
    ];
    let mut nodes = vec![
        SumNode {
            elem: Some(0),
            next: Some(1),
        },
        SumNode {
            elem: Some(1),
            next: None,
        },
    ];
    let mut head = Some(0usize);
    let total = sum_list_restart(&mut nodes, &mut head, &mut elems);
    assert_eq!(total, 5);
    assert_eq!(
        *log.borrow(),
        vec!["chkA:0", "valA", "chkB:0", "relB:1", "chkA:0", "valA"]
    );
    // B unlinked: head chain is just A
    assert_eq!(nodes[0].next, None);
}

// ---------- 0x00464b10 ----------
#[derive(Default)]
struct TagRec {
    log: Vec<String>,
}
impl TagScope for TagRec {
    fn enter(&mut self, tag: u32) {
        self.log.push(format!("enter:{tag:#x}"));
    }
    fn exit(&mut self) {
        self.log.push("exit".into());
    }
}
struct FacRec {
    log: Vec<String>,
    next_id: usize,
}
impl ModeFactory for FacRec {
    fn create(
        &mut self,
        first: u32,
        third: u32,
        zero: u32,
        second: u32,
        alt: u32,
        owner: bool,
    ) -> usize {
        self.log
            .push(format!("create:{first},{third},{zero},{second},{alt},{owner}"));
        let id = self.next_id;
        self.next_id += 1;
        id
    }
    fn post_create(&mut self) {
        self.log.push("post".into());
    }
}
struct ObjB {
    count: i64,
    log: Rc<RefCell<Vec<String>>>,
    name: &'static str,
}
impl RefObjB for ObjB {
    fn dec_ref(&mut self) -> i64 {
        self.count -= 1;
        self.log.borrow_mut().push(format!("dec:{}", self.name));
        self.count
    }
    fn destroy(&mut self) {
        self.log.borrow_mut().push(format!("destroy:{}", self.name));
    }
    fn inc_ref(&mut self) {
        self.count += 1;
        self.log.borrow_mut().push(format!("inc:{}", self.name));
    }
}

#[test]
fn b10_create_mode_object() {
    let shared = Rc::new(RefCell::new(Vec::new()));
    let mut objs = vec![
        ObjB {
            count: 1,
            log: shared.clone(),
            name: "old",
        },
        ObjB {
            count: 0,
            log: shared.clone(),
            name: "new",
        },
    ];
    let mut tag = TagRec::default();
    let mut fac = FacRec {
        log: vec![],
        next_id: 1,
    };
    let mut current = Some(0usize);
    create_mode_object(&mut tag, &mut fac, &mut objs, &mut current, false, 10, 20, 30);
    assert_eq!(tag.log, vec!["enter:0x33", "exit"]);
    assert_eq!(fac.log, vec!["create:10,30,0,20,0,true", "post"]);
    assert_eq!(*shared.borrow(), vec!["dec:old", "destroy:old", "inc:new"]);
    assert_eq!(current, Some(1));
    // alternate branch
    let mut fac2 = FacRec {
        log: vec![],
        next_id: 1,
    };
    let mut current2 = None;
    let mut objs2: Vec<ObjB> = vec![ObjB {
        count: 0,
        log: shared.clone(),
        name: "n2",
    }];
    // next_id 1 is out of range for objs2; use id 0 factory instead
    fac2.next_id = 0;
    create_mode_object(&mut tag, &mut fac2, &mut objs2, &mut current2, true, 1, 2, 3);
    assert_eq!(fac2.log, vec!["create:1,3,0,2,1,false", "post"]);
    assert_eq!(current2, Some(0));
}

// ---------- 0x0046fa90 ----------
#[derive(Default)]
struct TimerRec {
    log: Vec<String>,
}
impl LoadTimers for TimerRec {
    fn poke_a(&mut self) {
        self.log.push("a".into());
    }
    fn poke_b(&mut self) {
        self.log.push("b".into());
    }
    fn poke_c(&mut self) {
        self.log.push("c".into());
    }
    fn preload(&mut self) {
        self.log.push("pre".into());
    }
    fn load_block(&mut self, a: i32, block: &[i32; 16], b: i32, c: i32) {
        assert!(block.iter().all(|v| *v == 0));
        self.log.push(format!("load:{a},{b},{c}"));
    }
}

#[test]
fn fa90_load_sequence() {
    let mut t = TimerRec::default();
    let mut block = LoaderBlock([9; 16]);
    run_load(&mut t, &mut block, 5, true, 6, true, 0, true);
    assert_eq!(t.log, vec!["a", "b", "pre", "load:5,6,0", "c"]);
    assert!(block.0.iter().all(|v| *v == 0));
    // counter nonzero: no preload; cond2 false: no poke_c
    let mut t2 = TimerRec::default();
    let mut block2 = LoaderBlock([1; 16]);
    run_load(&mut t2, &mut block2, 5, true, 6, true, 3, false);
    assert_eq!(t2.log, vec!["a", "b", "load:5,6,0"]);
    // flag false: no preload even if others hold
    let mut t3 = TimerRec::default();
    let mut block3 = LoaderBlock([1; 16]);
    run_load(&mut t3, &mut block3, 5, false, 6, true, 0, false);
    assert_eq!(t3.log, vec!["a", "b", "load:5,6,0"]);
}

// ---------- 0x0047b310 ----------
struct MoverRec {
    ok: bool,
    log: Vec<String>,
}
impl Mover for MoverRec {
    fn try_move(&mut self, _cell: &MoveCell, x: i32, y: i32) -> bool {
        self.log.push(format!("try:{x},{y}"));
        self.ok
    }
    fn apply_pos(&mut self, pos: &[f32; 3]) {
        self.log.push(format!("pos:{},{},{}", pos[0], pos[1], pos[2]));
    }
}

#[test]
fn b310_move_cell() {
    let mut m = MoverRec {
        ok: true,
        log: vec![],
    };
    let mut cell = MoveCell {
        pos: [1.0; 3],
        unk20: true,
    };
    assert!(move_cell(&mut m, &mut cell, 2, 3));
    assert_eq!(cell.pos, [8192.0, 12288.0, 0.0]);
    assert!(!cell.unk20); // overwritten with the pre-move result (false)
    assert_eq!(m.log, vec!["try:2,3", "pos:8192,12288,0"]);
    let mut m2 = MoverRec {
        ok: false,
        log: vec![],
    };
    let mut cell2 = MoveCell {
        pos: [1.0; 3],
        unk20: true,
    };
    assert!(!move_cell(&mut m2, &mut cell2, 2, 3));
    assert_eq!(cell2.pos, [1.0; 3]);
    assert!(cell2.unk20);
}

// ---------- 0x0047d0a0 ----------
#[test]
fn d0a0_float_value() {
    // lookup misses: -1, inner untouched
    let mut inner_calls = 0;
    let r = float_value(
        &mut |a, b, c, d, e| {
            assert_eq!((a, b, c, d, e), (9, 0, 0xF460FC, 0xF46A4C, 0));
            None
        },
        Some(&mut || {
            inner_calls += 1;
            2.5
        }),
        9,
    );
    assert_eq!(r, -1.0);
    assert_eq!(inner_calls, 0);
    // inner value != -1: called twice
    let mut calls = 0;
    let r2 = float_value(
        &mut |_, _, _, _, _| Some(9u16),
        Some(&mut || {
            calls += 1;
            2.5
        }),
        9,
    );
    assert_eq!(r2, 2.5);
    assert_eq!(calls, 2);
    // inner value == -1: result field returned, one call
    let mut calls3 = 0;
    let r3 = float_value(
        &mut |_, _, _, _, _| Some(9u16),
        Some(&mut || {
            calls3 += 1;
            -1.0
        }),
        9,
    );
    assert_eq!(r3, 9.0);
    assert_eq!(calls3, 1);
    // no inner: result field
    let r4 = float_value(&mut |_, _, _, _, _| Some(9u16), None, 9);
    assert_eq!(r4, 9.0);
}

// ---------- 0x00461a10 ----------
struct ObjA {
    count: i64,
    log: Rc<RefCell<Vec<String>>>,
}
impl RefObjA for ObjA {
    fn dec_ref(&mut self) -> i64 {
        self.count -= 1;
        self.log.borrow_mut().push("dec".into());
        self.count
    }
    fn on_zero(&mut self) {
        self.log.borrow_mut().push("zero".into());
    }
}
struct ChildRec {
    field: i32,
    log: Rc<RefCell<Vec<String>>>,
}
impl ChildA for ChildRec {
    fn fetch_next(&mut self, _p: &mut Option<usize>) {
        self.log.borrow_mut().push("fetch".into());
    }
    fn field08(&self) -> i32 {
        self.field
    }
    fn destroy(&mut self) {
        self.log.borrow_mut().push("destroy".into());
    }
}

#[test]
fn a10_release_child() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut objs = vec![ObjA {
        count: 1,
        log: log.clone(),
    }];
    let mut owner = OwnerA {
        child: Some(ChildRec {
            field: 0,
            log: log.clone(),
        }),
    };
    assert!(release_child(&mut owner, &mut objs, 0));
    assert_eq!(*log.borrow(), vec!["dec", "zero", "fetch", "destroy"]);
    assert!(owner.child.is_none());
    // field08 != 0: child kept, returns false; dec to nonzero: no zero call
    let mut objs2 = vec![ObjA {
        count: 5,
        log: log.clone(),
    }];
    let mut owner2 = OwnerA {
        child: Some(ChildRec {
            field: 3,
            log: log.clone(),
        }),
    };
    assert!(!release_child(&mut owner2, &mut objs2, 0));
    assert!(owner2.child.is_some());
}

// ---------- 0x00470770 ----------
#[derive(Default)]
struct FormRec {
    log: Vec<String>,
}
impl FormOps for FormRec {
    fn pre(&mut self, form: i32) {
        self.log.push(format!("pre:{form}"));
    }
    fn mgr_notify(&mut self, form: i32) {
        self.log.push(format!("mgr:{form}"));
    }
    fn tree_update(&mut self, form: i32, a: i32, b: i32) {
        self.log.push(format!("tree:{form}:{a}:{b}"));
    }
    fn on_changed(&mut self, form: i32) {
        self.log.push(format!("chg:{form}"));
    }
}

#[test]
fn f770_notify_form() {
    let mut f = FormRec::default();
    notify_form(&mut f, None, true);
    assert!(f.log.is_empty());
    notify_form(&mut f, Some(8), false);
    assert_eq!(f.log, vec!["pre:8", "mgr:8"]);
    let mut f2 = FormRec::default();
    notify_form(&mut f2, Some(8), true);
    assert_eq!(f2.log, vec!["pre:8", "mgr:8", "tree:8:1:0", "chg:8"]);
}

// ---------- 0x004635f0 ----------
struct TaskObjRec {
    count: i64,
    log: Rc<RefCell<Vec<String>>>,
}
impl RefObjB for TaskObjRec {
    fn dec_ref(&mut self) -> i64 {
        self.count -= 1;
        self.log.borrow_mut().push("dec".into());
        self.count
    }
    fn destroy(&mut self) {
        self.log.borrow_mut().push("destroy".into());
    }
    fn inc_ref(&mut self) {
        self.log.borrow_mut().push("inc".into());
    }
}

#[test]
fn f5f0_try_complete() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut objs = vec![TaskObjRec {
        count: 1,
        log: log.clone(),
    }];
    let infos = vec![TaskInfo { state: 1, data: 42 }];
    let mut task = Some(0usize);
    let mut checked = Vec::new();
    assert!(try_complete_task(&mut objs, &mut task, &infos, &mut |d, z| {
        checked.push((d, z));
        true
    }));
    assert_eq!(checked, vec![(42, 0)]);
    assert_eq!(task, None);
    assert_eq!(*log.borrow(), vec!["dec", "destroy"]);
    // state != 1: no check
    let infos2 = vec![TaskInfo { state: 2, data: 42 }];
    let mut task2 = Some(0usize);
    let mut called = false;
    assert!(!try_complete_task(&mut objs, &mut task2, &infos2, &mut |_, _| {
        called = true;
        true
    }));
    assert!(!called);
    assert_eq!(task2, Some(0));
    // check false: task kept
    let mut task3 = Some(0usize);
    assert!(!try_complete_task(&mut objs, &mut task3, &infos, &mut |_, _| false));
    assert_eq!(task3, Some(0));
    // no task
    let mut task4 = None;
    assert!(!try_complete_task(&mut objs, &mut task4, &infos, &mut |_, _| true));
}
