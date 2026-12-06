use crate::band_a::*;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;
fn log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

#[test]
fn hotkey_fill_mixed_items() {
    let lg = log();
    let l = lg.clone();
    let mut get_item = move |i: i32| {
        l.borrow_mut().push(format!("item{i}"));
        if i == 1 {
            None
        } else {
            Some(100 + i as u32)
        }
    };
    let mut item_object = |_: u32| 7;
    let mut form_of = |_: i32| 55;
    let mut name_of = |_: u32| "Name".to_string();
    let mut count_of = |it: u32| if it == 100 { 3 } else { 1 };
    let mut display_of = |_: u32| "Disp".to_string();
    let mut format_text = |_: &str, d: &str, c: i32| format!("{d} x{c}");
    let mut trait_id = |_: &str| 42u32;
    let l = lg.clone();
    let mut tile_text = move |i: usize, t: u32, s: &str, p: bool| {
        l.borrow_mut().push(format!("text{i}:{t}:{s}:{p}"));
    };
    let l = lg.clone();
    let mut tile_value = move |i: usize, t: u32, v: f32, p: bool| {
        l.borrow_mut().push(format!("val{i}:{t}:{v}:{p}"));
    };
    let l = lg.clone();
    let mut release_item = move |it: u32| l.borrow_mut().push(format!("rel{it}"));
    let l = lg.clone();
    let mut free_item = move |it: u32| l.borrow_mut().push(format!("free{it}"));
    hotkey_menu_fill(
        true,
        "P:",
        "tn",
        "tv",
        "fmt",
        "EMPTY",
        &mut get_item,
        &mut item_object,
        &mut form_of,
        &mut name_of,
        &mut count_of,
        &mut display_of,
        &mut format_text,
        &mut trait_id,
        &mut tile_text,
        &mut tile_value,
        &mut release_item,
        &mut free_item,
    );
    let g = lg.borrow();
    assert_eq!(g[0], "item0");
    assert_eq!(g[1], "text0:42:P:Name:true");
    assert_eq!(g[2], "val0:42:1:true");
    assert_eq!(g[3], "text0:4036:Disp x3:true");
    assert_eq!(g[4], "rel100");
    assert_eq!(g[5], "free100");
    assert_eq!(g[6], "item1");
    assert_eq!(g[7], "val1:42:0:true");
    assert_eq!(g[8], "text1:4036:EMPTY:true");
    assert_eq!(g[12], "text2:4036:Disp:true");
}

#[test]
fn hotkey_fill_no_list() {
    let lg = log();
    let l = lg.clone();
    let mut get_item = move |_: i32| {
        l.borrow_mut().push("x".into());
        None
    };
    hotkey_menu_fill(
        false,
        "",
        "",
        "",
        "",
        "",
        &mut get_item,
        &mut |_| 0,
        &mut |_| 0,
        &mut |_| String::new(),
        &mut |_| 0,
        &mut |_| String::new(),
        &mut |_, _, _| String::new(),
        &mut |_| 0,
        &mut |_, _, _, _| {},
        &mut |_, _, _, _| {},
        &mut |_| {},
        &mut |_| {},
    );
    assert!(lg.borrow().is_empty());
}

#[test]
fn table_iterate_paths() {
    let mut st = TableIterState {
        index: 0,
        key: 9,
        flags: 2,
    };
    let mut res = None;
    let r = table_iterate(
        &mut st,
        3,
        1,
        &mut || panic!("no call"),
        &mut |_, _, _| panic!("no call"),
        &mut |_, _, _| panic!("no call"),
        &mut res,
    );
    assert!(!r);

    let mut st = TableIterState {
        index: 0,
        key: 9,
        flags: 0,
    };
    let mut res = None;
    let r = table_iterate(
        &mut st,
        3,
        1,
        &mut || 1,
        &mut |_, _, _| true,
        &mut |_, _, _| false,
        &mut res,
    );
    assert!(r);
    assert_eq!(res, Some(9));
    assert_eq!(st.flags & 1, 1);

    let mut st = TableIterState {
        index: 0,
        key: 9,
        flags: 0,
    };
    let mut res = None;
    let r = table_iterate(
        &mut st,
        1,
        1,
        &mut || 1,
        &mut |_, _, _| false,
        &mut |_, _, _| false,
        &mut res,
    );
    assert!(!r);
    assert_eq!(st.flags & 2, 2);
    assert_eq!(st.index, 1);

    let mut st = TableIterState {
        index: 0,
        key: 9,
        flags: 0,
    };
    let mut res = None;
    let r = table_iterate(
        &mut st,
        5,
        0,
        &mut || 1,
        &mut |_, _, _| false,
        &mut |_, _, _| false,
        &mut res,
    );
    assert!(!r);
    assert_eq!(st.flags & 2, 0);
    assert_eq!(st.index, 1);
}

#[test]
fn packet_build_order() {
    let lg = log();
    let mut b = PacketBuilder {
        first: 10,
        second: 20,
        third: 30,
        entries: vec![PacketEntry { item: 5, value: 9 }],
        packets_first: vec![Packet::default()],
        packets_second: vec![Packet::default()],
        ..Default::default()
    };
    let l = lg.clone();
    let mut make_packet = move || {
        l.borrow_mut().push("make".into());
        Packet::default()
    };
    let l = lg.clone();
    let mut clone_item = move |it: u32| {
        l.borrow_mut().push(format!("clone{it}"));
        it + 1000
    };
    let l = lg.clone();
    let mut alloc_side = move |sz: u32, tag: u32| {
        l.borrow_mut().push(format!("alloc{sz}:{tag}"))
    };
    build_packet(&mut b, 32, 77, &mut make_packet, &mut clone_item, &mut alloc_side);
    assert_eq!(
        *lg.borrow(),
        vec!["make", "clone5", "alloc32:77", "clone5", "alloc32:77", "clone5"]
    );
    let p = b.packets_first[1];
    assert_eq!((p.item, p.value, p.first, p.second, p.third), (1005, 9, 10, 20, 30));
    let s1 = b.sides_first[0];
    assert_eq!(s1.previous, Some(0));
    assert_eq!(s1.packet, 1);
    assert!(s1.active);
    assert_eq!(s1.index, -1);
    assert_eq!(s1.state, 0);
    assert_eq!(b.sides_second[0].state, 0);
}

#[test]
fn menu_refresh_open_and_close() {
    let lg = log();
    let l = lg.clone();
    let mut lookup = move |id: i32| {
        l.borrow_mut().push(format!("lk{id}"));
        match id {
            1003 => Some(1),
            1002 => None,
            1035 => Some(3),
            _ => None,
        }
    };
    let mut change = |_, mode| {
        assert_eq!(mode, 11);
        false
    };
    let l = lg.clone();
    let mut create_main = move || {
        l.borrow_mut().push("create".into());
        Some(2)
    };
    let l = lg.clone();
    let mut show_root = move |m: u32| l.borrow_mut().push(format!("show{m}"));
    let l = lg.clone();
    let mut focus = move || l.borrow_mut().push("focus".into());
    let l = lg.clone();
    let mut notify = move || l.borrow_mut().push("notify".into());
    let l = lg.clone();
    let mut activate_root = move |m: u32| l.borrow_mut().push(format!("act{m}"));
    let l = lg.clone();
    let mut refresh = move || l.borrow_mut().push("refresh".into());
    let l = lg.clone();
    let mut tile_set = move |t: u32, v: f32, p: bool| {
        l.borrow_mut().push(format!("tile{t}:{v}:{p}"))
    };
    let l = lg.clone();
    let mut overlay_update = move || l.borrow_mut().push("ov".into());
    let l = lg.clone();
    let mut overlay_mode = move |m: i32| l.borrow_mut().push(format!("ovm{m}"));
    let l = lg.clone();
    let mut deactivate = move |m: i32| l.borrow_mut().push(format!("deact{m}"));
    let l = lg.clone();
    let mut tail_call = move || l.borrow_mut().push("tail".into());
    menu_refresh(
        Some(true),
        true,
        true,
        true,
        true,
        2.5,
        &mut lookup,
        &mut change,
        &mut create_main,
        &mut show_root,
        &mut focus,
        &mut notify,
        &mut activate_root,
        &mut refresh,
        &mut tile_set,
        &mut overlay_update,
        &mut overlay_mode,
        &mut deactivate,
        &mut tail_call,
    );
    assert_eq!(
        *lg.borrow(),
        vec![
            "lk1003", "lk1002", "lk1035", "lk1023", "create", "show1", "focus", "show3",
            "notify", "act2", "refresh", "tile6001:2.5:true", "ov", "ovm2", "deact0"
        ]
    );

    let lg2 = log();
    let l = lg2.clone();
    let mut lookup2 = |_: i32| Some(9);
    let mut change2 = |_, _| true;
    let l2 = l.clone();
    let mut show2 = move |m: u32| l2.borrow_mut().push(format!("show{m}"));
    let l2 = l.clone();
    let mut tail2 = move || l2.borrow_mut().push("tail".into());
    menu_refresh(
        Some(true),
        false,
        false,
        false,
        false,
        0.0,
        &mut lookup2,
        &mut change2,
        &mut || None,
        &mut show2,
        &mut || {},
        &mut || {},
        &mut |_| {},
        &mut || {},
        &mut |_, _, _| {},
        &mut || {},
        &mut |_| {},
        &mut |_| {},
        &mut tail2,
    );
    assert_eq!(*lg2.borrow(), vec!["show9", "tail"]);

    let mut called = false;
    menu_refresh(
        Some(false),
        true,
        false,
        false,
        false,
        0.0,
        &mut |_| {
            called = true;
            None
        },
        &mut |_, _| false,
        &mut || None,
        &mut |_| {},
        &mut || {},
        &mut || {},
        &mut |_| {},
        &mut || {},
        &mut |_, _, _| {},
        &mut || {},
        &mut |_| {},
        &mut |_| {},
        &mut || {},
    );
    assert!(!called);
}

#[test]
fn cell_wrapper_ctor() {
    let lg = log();
    let l = lg.clone();
    let mut scope_enter = move |c: i32| l.borrow_mut().push(format!("enter{c}"));
    let l = lg.clone();
    let mut scope_exit = move || l.borrow_mut().push("exit".into());
    let mut parent_world = |_| 77;
    let l = lg.clone();
    let mut volatile_write = move |v: bool| l.borrow_mut().push(format!("vol{v}"));
    let l = lg.clone();
    let mut make_task = move |o: u32, w: u32, x: i32, y: i32, lv: i32, f: bool, k: bool| {
        l.borrow_mut()
            .push(format!("task{o}:{w}:{x}:{y}:{lv}:{f}:{k}"));
        5
    };
    let l = lg.clone();
    let mut task_start = move |t: u32| l.borrow_mut().push(format!("start{t}"));
    let w = cell_wrapper_new(
        1,
        2,
        3,
        4,
        5,
        true,
        &mut scope_enter,
        &mut scope_exit,
        &mut parent_world,
        &mut volatile_write,
        &mut make_task,
        &mut task_start,
    );
    assert_eq!(
        *lg.borrow(),
        vec!["enter36", "volfalse", "task1:77:4:5:3:false:false", "start5", "exit"]
    );
    assert!(!w.flag4);
    assert_eq!(w.task, Some(5));
    assert_eq!(w.parent, 2);
}

#[test]
fn wheel_init_cases() {
    let lg = log();
    let mut w = Wheel::default();
    wheel_init(
        &mut w,
        None,
        "fmt",
        "hk",
        "tx",
        "E",
        &mut |_, _| panic!("no call"),
        &mut |_, _| panic!("no call"),
        &mut |_, _| panic!("no call"),
        &mut |_, _, _, _| panic!("no call"),
        &mut |_, _, _, _| panic!("no call"),
    );
    assert!(w.tile.is_none());

    let l = lg.clone();
    let mut format_name = move |_: &str, i: i32| {
        l.borrow_mut().push(format!("name{i}"));
        format!("slot{i}")
    };
    let mut child_of = |_: u32, name: &str| Some(name.len() as u32);
    let mut trait_id = |_: &str, fb: i32| fb + 100;
    let l = lg.clone();
    let mut tile_value = move |_: u32, id: i32, v: f32, p: i32| {
        l.borrow_mut().push(format!("val{id}:{v}:{p}"))
    };
    let l = lg.clone();
    let mut tile_text = move |_: u32, id: i32, s: &str, p: i32| {
        l.borrow_mut().push(format!("txt{id}:{s}:{p}"))
    };
    wheel_init(
        &mut w,
        Some(9),
        "fmt",
        "hk",
        "tx",
        "E",
        &mut format_name,
        &mut child_of,
        &mut trait_id,
        &mut tile_value,
        &mut tile_text,
    );
    assert_eq!(w.tile, Some(9));
    assert_eq!(w.slots[0], Some(5)); // "slot0".len()
    assert_eq!(w.slots[7], Some(5));
    assert!(!w.has_selection);
    let g = lg.borrow();
    assert_eq!(g.len(), 10);
    assert_eq!(g[8], "val99:-1:1");
    assert_eq!(g[9], "txt99:E:1");
}
