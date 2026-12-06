use crate::band_b::*;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;
fn log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

#[test]
fn teardown_order() {
    let lg = log();
    let l = lg.clone();
    let mut registry_remove = move |id: u32| l.borrow_mut().push(format!("reg{id}"));
    let l = lg.clone();
    let mut counter_dec = move || l.borrow_mut().push("dec".into());
    let l = lg.clone();
    let mut detach = move |o: Option<u32>| l.borrow_mut().push(format!("det{:?}", o));
    let l = lg.clone();
    let mut queue_remove = move |o: u32, a: i32| l.borrow_mut().push(format!("q{o}:{a}"));
    let l = lg.clone();
    let mut cleanup = move |o: Option<u32>| l.borrow_mut().push(format!("clean{:?}", o));
    let l = lg.clone();
    let mut global_cleanup = move || l.borrow_mut().push("gclean".into());
    let out = owner_teardown(
        Some(1),
        Some(2),
        Some(4),
        99,
        true,
        &mut registry_remove,
        &mut counter_dec,
        &mut detach,
        &mut queue_remove,
        &mut cleanup,
        &mut global_cleanup,
    );
    assert_eq!(
        *lg.borrow(),
        vec!["reg99", "dec", "detSome(2)", "detSome(1)", "q4:0", "cleanSome(2)", "gclean"]
    );
    assert_eq!(out, [None, None, None, None]);

    // Nothing present, flag off -> only cleanup(None).
    let lg2 = log();
    let l = lg2.clone();
    let mut cleanup2 = move |o: Option<u32>| l.borrow_mut().push(format!("clean{:?}", o));
    owner_teardown(
        None,
        None,
        None,
        1,
        false,
        &mut |_| panic!("no"),
        &mut || panic!("no"),
        &mut |_| panic!("no"),
        &mut |_, _| panic!("no"),
        &mut cleanup2,
        &mut || panic!("no"),
    );
    assert_eq!(*lg2.borrow(), vec!["cleanNone"]);
}

#[test]
fn preference_registration() {
    let lg = log();
    let mut collection = None;
    let l = lg.clone();
    let mut create = move || {
        l.borrow_mut().push("create".into());
        7
    };
    let l = lg.clone();
    let mut add = move |c: u32, n: &str, v: bool| {
        l.borrow_mut().push(format!("add{c}:{n}:{v}"))
    };
    preference_setting_new("Volume", true, &mut collection, &mut create, &mut add);
    preference_setting_new("Mute", false, &mut collection, &mut create, &mut add);
    assert_eq!(*lg.borrow(), vec!["create", "add7:Volume:true", "add7:Mute:false"]);
}

#[test]
fn dispatch_paths() {
    let lg = log();
    let l = lg.clone();
    let mut helper = move |_: u32, _: u32| {
        l.borrow_mut().push("helper".into());
        false
    };
    let r = dispatch_request(true, true, 1, 2, &mut helper, &mut || 9, &mut |_, _| true, &mut |_, _, _| {});
    assert!(!r);
    assert_eq!(*lg.borrow(), vec!["helper"]);

    let lg = log();
    let l = lg.clone();
    let mut handle = move |h: u32, failed: i32, obj: u32| {
        l.borrow_mut().push(format!("h{h}:{failed}:{obj}"))
    };
    let r = dispatch_request(
        true,
        false,
        1,
        2,
        &mut |_, _| panic!("no"),
        &mut || 9,
        &mut |_, _| false,
        &mut handle,
    );
    assert!(r);
    assert_eq!(*lg.borrow(), vec!["h2:1:9"]);
}

#[test]
fn tab_layout() {
    let lg = log();
    let l = lg.clone();
    let mut create_tab = move |_: u32, name: &str, f: i32| {
        l.borrow_mut().push(format!("create:{name}:{f}"));
        50
    };
    let mut resolve_tab = |r: u32| r + 1;
    let l = lg.clone();
    let mut find_tab = move |_: u32, name: &str| {
        l.borrow_mut().push(format!("find:{name}"));
        60
    };
    let l = lg.clone();
    let mut tab_text = move |t: u32, id: i32, s: &str, p: bool| {
        l.borrow_mut().push(format!("text{t}:{id}:{s}:{p}"))
    };
    let l = lg.clone();
    let mut tab_name = move |t: u32, s: &str| l.borrow_mut().push(format!("name{t}:{s}"));
    let l = lg.clone();
    let mut tab_int = move |t: u32, id: i32, v: i32| {
        l.borrow_mut().push(format!("int{t}:{id}:{v}"))
    };
    let l = lg.clone();
    let mut parent_int = move |_: u32, id: i32, v: i32| {
        l.borrow_mut().push(format!("pint{id}:{v}"))
    };
    let mut tab_float = |_: u32, _: i32| 30.0f32;
    let mut parent_float = |_: u32, _: i32| 100.0f32;
    let l = lg.clone();
    let mut global_call = move |v: bool| l.borrow_mut().push(format!("glob{v}"));
    let mut trait_id = |name: &str| match name {
        "_LeftLineLength" => 1001,
        "_ButtonCount" => 1002,
        "_x" => 1003,
        _ => 0,
    };
    tab_buttons(
        1,
        500,
        &["Alpha", "Beta", ""],
        &mut create_tab,
        &mut resolve_tab,
        &mut find_tab,
        &mut tab_text,
        &mut tab_name,
        &mut tab_int,
        &mut parent_int,
        &mut tab_float,
        &mut parent_float,
        &mut global_call,
        &mut trait_id,
    );
    // total width = 60; position = (100 - 60) / 3 = 13 (truncated).
    // spacing: 13, then 30 + 13 + 13 = 56.
    assert_eq!(
        *lg.borrow(),
        vec![
            "create:TabButtonTemplate:0",
            "text51:4036:Alpha:true",
            "name51:Alpha",
            "int51:4012:0",
            "int51:4010:500",
            "globfalse",
            "create:TabButtonTemplate:0",
            "text51:4036:Beta:true",
            "name51:Beta",
            "int51:4012:1",
            "int51:4010:501",
            "globfalse",
            "pint1001:13",
            "pint1002:2",
            "find:Alpha",
            "int60:1003:13",
            "find:Beta",
            "int60:1003:56",
        ]
    );
}

#[test]
fn message_loop_runs_until_flag_clears() {
    let lg = log();
    let flag = Rc::new(RefCell::new(0u8));
    let f = flag.clone();
    let mut set_flag = move |v: u8| *f.borrow_mut() = v;
    let f = flag.clone();
    let mut read_flag = move || *f.borrow();
    let l = lg.clone();
    let mut fades = move |i: i32, fo: bool| l.borrow_mut().push(format!("fade{i}:{fo}"));
    let mut open = |a1: i32, z1: i32, z2: i32, a2: i32, a3: i32, a4: i32, _: i32| {
        assert_eq!((a1, z1, z2, a2, a3, a4), (1, 0, 0, 2, 3, 4));
        true
    };
    let mut peeks = 0;
    let mut peek = move || {
        peeks += 1;
        peeks <= 1
    };
    let l = lg.clone();
    let mut translate = move || l.borrow_mut().push("tr".into());
    let l = lg.clone();
    let mut dispatch = move || l.borrow_mut().push("dsp".into());
    let l = lg.clone();
    let mut device_poll = move || l.borrow_mut().push("dev".into());
    let l = lg.clone();
    let mut step1 = move || l.borrow_mut().push("s1".into());
    let l = lg.clone();
    let mut step2 = move || l.borrow_mut().push("s2".into());
    let f = flag.clone();
    let l = lg.clone();
    let mut step3 = move || {
        l.borrow_mut().push("s3".into());
        *f.borrow_mut() = 0; // exit after first pass
    };
    let l = lg.clone();
    let mut record = move |a: i32, b: i32| l.borrow_mut().push(format!("rec{a}:{b}"));
    let l = lg.clone();
    let mut input_a = move |a: i32, b: i32| l.borrow_mut().push(format!("ia{a}:{b}"));
    let l = lg.clone();
    let mut input_b = move |a: i32, b: i32| l.borrow_mut().push(format!("ib{a}:{b}"));
    let mut gate = || false;
    let mut state = LoopState {
        enabled: true,
        flag: 9,
    };
    let r = message_loop(
        1,
        2,
        3,
        4,
        Some(&mut state),
        &mut set_flag,
        &mut read_flag,
        &mut fades,
        &mut open,
        &mut peek,
        &mut translate,
        &mut dispatch,
        &mut device_poll,
        &mut step1,
        &mut step2,
        &mut step3,
        &mut record,
        &mut input_a,
        &mut input_b,
        &mut gate,
    );
    assert_eq!(r, 0);
    assert_eq!(state.flag, 0);
    assert_eq!(
        *lg.borrow(),
        vec!["fade1:true", "tr", "dsp", "dev", "s1", "s2", "s3", "rec0:0"]
    );

    // Disabled state -> early 0 after fades.
    let lg2 = log();
    let l = lg2.clone();
    let mut fades2 = move |i: i32, fo: bool| l.borrow_mut().push(format!("fade{i}:{fo}"));
    let mut st2 = LoopState {
        enabled: false,
        flag: 0,
    };
    let r = message_loop(
        0,
        0,
        0,
        0,
        Some(&mut st2),
        &mut |_| {},
        &mut || 0,
        &mut fades2,
        &mut |_, _, _, _, _, _, _| panic!("no"),
        &mut || false,
        &mut || {},
        &mut || {},
        &mut || {},
        &mut || {},
        &mut || {},
        &mut || {},
        &mut |_, _| {},
        &mut |_, _| {},
        &mut |_, _| {},
        &mut || false,
    );
    assert_eq!(r, 0);
    assert_eq!(*lg2.borrow(), vec!["fade1:true"]);
}

#[test]
fn hermite_length_cases() {
    let start = HermiteEndpoint {
        point: HermitePoint { x: 0.0, y: 0.0, z: 0.0 },
        tangent: HermitePoint { x: 0.0, y: 0.0, z: 0.0 },
    };
    let end = HermiteEndpoint {
        point: HermitePoint { x: 1.0, y: 0.0, z: 0.0 },
        tangent: HermitePoint { x: 0.0, y: 0.0, z: 0.0 },
    };
    let mut set_parameter = |t: f32| assert_eq!(t, 0.0);
    let mut evaluate = |a: &HermiteEndpoint, _: &HermiteEndpoint| a.point;
    let len = hermite_segment_length(&start, &end, 0.0, 1.0, 2, &mut set_parameter, &mut evaluate);
    assert!((len - 1.0).abs() < 1e-6);
    let len = hermite_segment_length(&start, &end, 0.0, 1.0, 1, &mut set_parameter, &mut evaluate);
    assert!((len - 1.0).abs() < 1e-6);
    let len = hermite_segment_length(&start, &end, 0.0, 1.0, 0, &mut set_parameter, &mut evaluate);
    assert_eq!(len, 0.0);
}
