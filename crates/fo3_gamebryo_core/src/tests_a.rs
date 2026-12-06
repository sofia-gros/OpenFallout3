use crate::band_a::*;
use std::cell::RefCell;

type Log = RefCell<Vec<String>>;
fn push(log: &Log, s: String) {
    log.borrow_mut().push(s);
}

#[test]
fn apply_movement_trace() {
    let log = Log::new(vec![]);
    let mut owner = ApplyOwner::default();
    let mut notify = |a: u32| push(&log, format!("notify{a}"));
    let mut apply = || {
        push(&log, "apply".into());
        1u8
    };
    let result = apply_movement(&mut owner, &Point3 { x: 2.0, y: 3.0, z: 4.0 }, 0.5, 9, &mut notify, &mut apply);
    assert!(!result);
    assert_eq!(owner.position, Vec4 { x: 1.0, y: 1.5, z: 2.0, w: 0.0 });
    assert_eq!(owner.state.scale, 1.0);
    assert_eq!(owner.state.field14, -1);
    assert_eq!(owner.state.field20, -1);
    assert_eq!(owner.other.value, 1.0);
    assert_eq!(owner.revision, 1);
    assert_eq!(*log.borrow(), vec!["notify9".to_string(), "apply".to_string()]);
}

#[test]
fn bounds_two_entries() {
    let entries = [Point3 { x: 1.0, y: 2.0, z: 3.0 }, Point3 { x: -1.0, y: 5.0, z: 0.0 }];
    let r = compute_bounds(&entries, 100.0, -100.0, 0.5, 0.5);
    assert_eq!(r.center, Point3 { x: 0.0, y: 3.5, z: 1.5 });
    assert!((r.radius - 2.8452078799117155).abs() < 1e-6, "{}", r.radius);
}

#[test]
fn bounds_empty() {
    let r = compute_bounds(&[], 100.0, -100.0, 0.5, 0.25);
    assert_eq!(r.center, Point3 { x: 0.0, y: 0.0, z: 0.0 });
    assert!((r.radius - (30000f32.sqrt() + 0.25)).abs() < 1e-4);
}

#[test]
fn session_attach_and_detach() {
    let log = Log::new(vec![]);
    let mut cfg = SessionCfg::default();
    let mut hide = |id: usize| push(&log, format!("hide{id}"));
    let mut show = |id: usize| push(&log, format!("show{id}"));
    let mut setv = |a: u32, b: f32, c: i32| push(&log, format!("set{a},{b},{c}"));
    let mut detach = |id: usize, a: i32| push(&log, format!("detach{id},{a}"));
    let mut release = |id: usize| push(&log, format!("release{id}"));
    let mut disable = |id: usize, a: i32| push(&log, format!("disable{id},{a}"));
    // attach with flag28 set, values present
    set_session_object(&mut cfg, Some(SessionObject { id: 7, flag28: 1, has_values: true }), &mut hide, &mut show, &mut setv, &mut detach, &mut release, &mut disable);
    assert_eq!(cfg.flag168, 1);
    assert_eq!(cfg.stored, Some(7));
    // detach, stored != alt (alt none)
    set_session_object(&mut cfg, None, &mut hide, &mut show, &mut setv, &mut detach, &mut release, &mut disable);
    assert_eq!(cfg.flag168, 0);
    assert_eq!(
        *log.borrow(),
        vec![
            "show7".to_string(),
            "set4003,0,1".to_string(),
            "detach7,0".to_string(),
            "release7".to_string(),
            "disable7,1".to_string()
        ]
    );
}

#[test]
fn session_detach_alt_skips_disable() {
    let log = Log::new(vec![]);
    let mut cfg = SessionCfg { flag168: 1, stored: Some(3), alt: Some(3) };
    let mut hide = |_: usize| {};
    let mut show = |_: usize| {};
    let mut setv = |_: u32, _: f32, _: i32| {};
    let mut detach = |id: usize, _: i32| push(&log, format!("detach{id}"));
    let mut release = |id: usize| push(&log, format!("release{id}"));
    let mut disable = |id: usize, _: i32| push(&log, format!("disable{id}"));
    set_session_object(&mut cfg, None, &mut hide, &mut show, &mut setv, &mut detach, &mut release, &mut disable);
    assert_eq!(*log.borrow(), vec!["detach3".to_string(), "release3".to_string()]);
}

#[test]
fn route_object_paths() {
    let log = Log::new(vec![]);
    let mut value = || {
        push(&log, "value".into());
        42
    };
    let mut key = || {
        push(&log, "key".into());
        5
    };
    let mut find = |k: i32| {
        push(&log, format!("find{k}"));
        true
    };
    let mut apply = |v: i32, b: i32| push(&log, format!("apply{v},{b}"));
    let mut add = || push(&log, "add".into());
    route_object(true, true, &mut value, &mut key, &mut find, &mut apply, &mut add);
    assert_eq!(*log.borrow(), vec!["value".to_string(), "key".to_string(), "find5".to_string(), "apply42,1".to_string()]);
    log.borrow_mut().clear();
    let mut find2 = |_: i32| false;
    route_object(false, true, &mut value, &mut key, &mut find2, &mut apply, &mut add);
    assert_eq!(*log.borrow(), vec!["value".to_string(), "key".to_string(), "add".to_string()]);
}

#[test]
fn ratio_update_and_reset() {
    let log = Log::new(vec![]);
    let mut owner = RatioOwner { start50: 10, mode58: 3, has_node: true, target: Some(RatioTarget::default()) };
    let mut now = || {
        push(&log, "now".into());
        25u32
    };
    let mut total = || {
        push(&log, "total".into());
        100u32
    };
    let mut reset = || push(&log, "reset".into());
    update_ratio(&mut owner, 2.0, &mut now, &mut total, &mut reset);
    let t = owner.target.unwrap();
    assert_eq!((t.field_f0, t.field_f4), (2.0, 2.0));
    assert!((t.field_f8 - 0.15).abs() < 1e-7);
    // over total -> reset, no writes
    let mut now2 = || 500u32;
    update_ratio(&mut owner, 2.0, &mut now2, &mut total, &mut reset);
    assert_eq!(log.borrow().last().unwrap(), "reset");
    // no node -> total never read
    log.borrow_mut().clear();
    let mut owner2 = RatioOwner { start50: 0, mode58: 1, has_node: false, target: None };
    let mut now3 = || {
        push(&log, "now".into());
        1u32
    };
    update_ratio(&mut owner2, 2.0, &mut now3, &mut total, &mut reset);
    assert_eq!(*log.borrow(), vec!["now".to_string()]);
}

#[test]
fn factory_kinds() {
    assert_eq!(create_request(0), Some(RequestKind::Base));
    assert_eq!(create_request(6), None);
    assert_eq!(create_request(7), Some(RequestKind::OptimalLocation));
    assert_eq!(create_request(8), Some(RequestKind::CoveredMove));
    assert_eq!(create_request(99), None);
}

#[test]
fn tagged_call_restores() {
    let mut tag = 59i32;
    let mut seen = 0i32;
    let mut call = |current: i32, a: i32, b: i32| {
        seen = current * 100 + a * 10 + b;
    };
    tagged_call(&mut tag, &mut call);
    assert_eq!(seen, 13 * 100 + 21);
    assert_eq!(tag, 59);
}
