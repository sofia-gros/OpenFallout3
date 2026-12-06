use crate::band_b::{HermiteEndpoint, HermitePoint};
use crate::band_c::*;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;
fn log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}
fn pt(x: f32, y: f32, z: f32) -> HermitePoint {
    HermitePoint { x, y, z }
}

#[test]
fn path_point_cases() {
    let keys = vec![
        PathKey {
            point: pt(0.0, 0.0, 0.0),
            tangent: pt(0.0, 0.0, 0.0),
        },
        PathKey {
            point: pt(2.0, 0.0, 0.0),
            tangent: pt(0.0, 0.0, 0.0),
        },
        PathKey {
            point: pt(9.0, 9.0, 9.0),
            tangent: pt(0.0, 0.0, 0.0),
        },
    ];
    let p = path_point(&keys, 0.5);
    assert_eq!((p.x, p.y, p.z), (1.0, 0.0, 0.0));
    let p = path_point(&keys, 2.0);
    assert_eq!((p.x, p.y, p.z), (9.0, 9.0, 9.0));
    let p = path_point(&keys, 1.5);
    assert_eq!((p.x, p.y, p.z), (5.5, 4.5, 4.5));
    let _ = HermiteEndpoint::default();
}

#[test]
fn serialize_sequence() {
    let lg = log();
    let l = lg.clone();
    let mut write_bytes = move |data: &[u8], flags: i32| {
        l.borrow_mut().push(format!("bytes{}:{flags}", data.len()))
    };
    let l = lg.clone();
    let mut write_count = move |c: u32| l.borrow_mut().push(format!("count{c}"));
    let l = lg.clone();
    let mut write_item_a = move |v: u32| l.borrow_mut().push(format!("a{v}"));
    let l = lg.clone();
    let mut write_item_b = move |v: u32| l.borrow_mut().push(format!("b{v}"));
    let l = lg.clone();
    let mut write_value = move |v: u32, f: i32| l.borrow_mut().push(format!("v{v}:{f}"));
    serialize_owner(
        1,
        2,
        3,
        &[10, 11],
        &[20],
        &[30, 31, 32],
        &mut write_bytes,
        &mut write_count,
        &mut write_item_a,
        &mut write_item_b,
        &mut write_value,
    );
    assert_eq!(
        *lg.borrow(),
        vec![
            "bytes1:0", "bytes4:0", "bytes4:0", "count2", "a10", "a11", "count1", "b20",
            "count0", "count3", "v30:0", "v31:0", "v32:0"
        ]
    );
}

#[test]
fn search_run_single_and_full() {
    // Single-item list shortcut.
    let lg = log();
    let mut s = SearchRun {
        src_radius: 0.0,
        stored_src: 0,
        stored_start: pt(0.0, 0.0, 0.0),
        stored_goal: pt(0.0, 0.0, 0.0),
        stored_list_a: 0,
        stored_list_b: 0,
        stored_mode: 0,
        stored_out: 0,
    };
    let l = lg.clone();
    let mut clone_node = move |n: u32| {
        l.borrow_mut().push(format!("clone{n}"));
        n + 1
    };
    let l = lg.clone();
    let mut place = move |_: &HermitePoint, n: u32| l.borrow_mut().push(format!("place{n}"));
    let r = search_run(
        &mut s,
        1,
        3.5,
        10,
        20,
        &[42],
        1,
        7,
        pt(1.0, 0.0, 0.0),
        pt(2.0, 0.0, 0.0),
        5,
        11,
        0,
        false,
        &mut clone_node,
        &mut place,
        &mut |_, _| panic!("no"),
        &mut |_| panic!("no"),
        &mut || panic!("no"),
        &mut || panic!("no"),
        &mut || panic!("no"),
        &mut || panic!("no"),
        &mut || panic!("no"),
        &mut || panic!("no"),
        &mut || panic!("no"),
        &mut || panic!("no"),
        &mut || panic!("no"),
        &mut |_, _| panic!("no"),
        &mut || panic!("no"),
    );
    assert!(r);
    assert_eq!(*lg.borrow(), vec!["clone42", "place43", "clone42", "place43"]);
    assert_eq!(s.src_radius, 3.5);
    assert_eq!(s.stored_list_a, 10);
    assert_eq!(s.stored_list_b, 20);

    // Full path.
    let lg = log();
    let l = lg.clone();
    let mut set_cap = move |i: usize, c: u32| l.borrow_mut().push(format!("cap{i}:{c}"));
    let l = lg.clone();
    let mut clear = move |i: usize| l.borrow_mut().push(format!("clr{i}"));
    let l = lg.clone();
    let mut phase1 = move || l.borrow_mut().push("p1".into());
    let l = lg.clone();
    let mut phase2 = move || l.borrow_mut().push("p2".into());
    let l = lg.clone();
    let mut phase3 = move || {
        l.borrow_mut().push("p3".into());
        true
    };
    let l = lg.clone();
    let mut cleanup = move || l.borrow_mut().push("clean".into());
    let l = lg.clone();
    let mut global_a = move || l.borrow_mut().push("ga".into());
    let l = lg.clone();
    let mut global_b = move || l.borrow_mut().push("gb".into());
    let l = lg.clone();
    let mut step_a = move || l.borrow_mut().push("sa".into());
    let l = lg.clone();
    let mut step_b = move || l.borrow_mut().push("sb".into());
    let l = lg.clone();
    let mut step_c = move || l.borrow_mut().push("sc".into());
    let l = lg.clone();
    let mut finish = move |a: i32, b: i32| l.borrow_mut().push(format!("fin{a}:{b}"));
    let l = lg.clone();
    let mut finish2 = move || l.borrow_mut().push("fin2".into());
    let r = search_run(
        &mut s,
        1,
        1.0,
        10,
        20,
        &[1, 2],
        2,
        7,
        pt(0.0, 0.0, 0.0),
        pt(0.0, 0.0, 0.0),
        5,
        11,
        0,
        false,
        &mut |_| 0,
        &mut |_, _| {},
        &mut set_cap,
        &mut clear,
        &mut phase1,
        &mut phase2,
        &mut phase3,
        &mut cleanup,
        &mut global_a,
        &mut global_b,
        &mut step_a,
        &mut step_b,
        &mut step_c,
        &mut finish,
        &mut finish2,
    );
    assert!(r);
    assert_eq!(
        *lg.borrow(),
        vec![
            "cap0:14", "cap1:14", "cap2:14", "cap3:14", "cap4:14", "clr0", "clr1", "clr2",
            "clr3", "clr4", "p1", "p2", "p3", "clean", "ga", "gb", "sa", "sb", "sc", "fin1:1",
            "fin2"
        ]
    );
}

#[test]
fn tile_sweep_cases() {
    let lg = log();
    let l = lg.clone();
    let mut set_busy = move |b: bool| l.borrow_mut().push(format!("busy{b}"));
    let mut root_of = |t: u32| if t == 99 { None } else { Some(t) };
    let mut id_of = |t: u32| match t {
        1 => 1002,
        2 => 1060,
        3 => 1013,
        _ => 2000,
    };
    let mut cast_check = |_| true;
    let l = lg.clone();
    let mut global_call = move || l.borrow_mut().push("glob".into());
    let mut keep_check = || false;
    let l = lg.clone();
    let mut remove_value = move |t: u32| {
        l.borrow_mut().push(format!("rmv{t}"));
        t + 100
    };
    let l = lg.clone();
    let mut find_pos = move |t: u32| {
        l.borrow_mut().push(format!("pos{t}"));
        if t == 4 {
            Some(3usize)
        } else {
            None
        }
    };
    let l = lg.clone();
    let mut remove_at = move |p: usize| {
        l.borrow_mut().push(format!("rma{p}"));
        77
    };
    let l = lg.clone();
    let mut delete = move |t: u32| l.borrow_mut().push(format!("del{t}"));
    tile_sweep(
        vec![Some(1), Some(99), Some(2), Some(3), Some(4), Some(5)],
        &mut set_busy,
        &mut root_of,
        &mut id_of,
        &mut cast_check,
        &mut global_call,
        &mut keep_check,
        &mut remove_value,
        &mut find_pos,
        &mut remove_at,
        &mut delete,
    );
    // 1: kept id. 99: no root. 2: 1060 -> glob + remove_value + delete.
    // 3: 1013 but keep_check false -> nothing. 4: default, pos found -> del77.
    // 5: default, no pos -> delete tile itself.
    assert_eq!(
        *lg.borrow(),
        vec![
            "busytrue", "glob", "rmv2", "del102", "pos4", "rma3", "del77", "pos5", "del5",
            "busyfalse"
        ]
    );
}

#[test]
fn cell_refresh_a_cases() {
    let lg = log();
    let mut slot_a = Some(8u32);
    let mut slot_c = None;
    let mut task = Some(3u32);
    let mut flags = [true; 4];
    let l = lg.clone();
    let mut scope_enter = move |c: i32| l.borrow_mut().push(format!("enter{c}"));
    let l = lg.clone();
    let mut scope_exit = move || l.borrow_mut().push("exit".into());
    let l = lg.clone();
    let mut queue_remove = move |t: u32, a: i32| l.borrow_mut().push(format!("q{t}:{a}"));
    let mut task_refs = |_: u32| 0;
    let l = lg.clone();
    let mut destroy_task = move |t: u32| l.borrow_mut().push(format!("del{t}"));
    let l = lg.clone();
    let mut make_task = move |o: u32, w: u32, x: i32, y: i32, lv: i32, f: bool, u: i32| {
        l.borrow_mut()
            .push(format!("task{o}:{w}:{x}:{y}:{lv}:{f}:{u}"));
        12
    };
    let l = lg.clone();
    let mut task_start = move |t: u32| l.borrow_mut().push(format!("start{t}"));
    cell_refresh_a(
        1,
        &mut slot_a,
        &mut slot_c,
        &mut task,
        &mut flags,
        &mut task_refs,
        &mut scope_enter,
        &mut scope_exit,
        &mut queue_remove,
        &mut destroy_task,
        &mut make_task,
        &mut task_start,
        55,
        2,
        3,
        4,
    );
    assert_eq!(slot_c, Some(8));
    assert_eq!(task, Some(12));
    assert_eq!(flags, [false, false, false, true]);
    assert_eq!(
        *lg.borrow(),
        vec!["enter36", "q3:0", "del3", "task1:55:3:4:2:false:1", "start12", "exit"]
    );
}

#[test]
fn fade_reset_cases() {
    let lg = log();
    let mut flag = 0u8;
    fade_reset(
        &mut flag,
        &mut || panic!("no"),
        &mut || panic!("no"),
        &mut || panic!("no"),
        &mut || panic!("no"),
        &mut |_, _, _, _| panic!("no"),
        &mut |_, _, _, _| panic!("no"),
        &mut || panic!("no"),
    );
    let mut flag = 1u8;
    let l = lg.clone();
    let mut float_set = move |r: u32, id: i32, v: f32, f: i32| {
        l.borrow_mut().push(format!("set{r}:{id}:{v}:{f}"))
    };
    let l = lg.clone();
    let mut pair_call = move |a: i32, b: i32, c: i32, d: i32| {
        l.borrow_mut().push(format!("pair{a}:{b}:{c}:{d}"))
    };
    let l = lg.clone();
    let mut refresh = move || l.borrow_mut().push("refresh".into());
    fade_reset(
        &mut flag,
        &mut || Some(1),
        &mut || None,
        &mut || Some(3),
        &mut || Some(4),
        &mut float_set,
        &mut pair_call,
        &mut refresh,
    );
    assert_eq!(flag, 0);
    assert_eq!(
        *lg.borrow(),
        vec!["set1:4003:0:1", "set3:4003:0:1", "set4:4003:0:1", "pair0:0:4:1003", "refresh"]
    );
}
