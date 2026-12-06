//! a02 テスト期待値（本体実装前にトレースだけから記述）。
use super::*;
use std::cell::RefCell;

#[test]
fn thread_ctor_fields() {
    let log = RefCell::new(Vec::new());
    let t = thread_ctor(11, &mut |a, b| log.borrow_mut().push((a, b)));
    assert_eq!(t.priority, 3);
    assert_eq!(t.name, "BackgroundCloneThread");
    assert!(!t.flag24);
    assert_eq!(t.ptr28, 0);
    assert_eq!(*log.borrow(), vec![(11, 8)]);
}

#[test]
fn get_or_create_child_conditions() {
    let mut child = 0u32;
    assert_eq!(get_or_create_child(&mut child, None, &mut || 7), 0);
    assert_eq!(get_or_create_child(&mut child, Some(true), &mut || 7), 0);
    assert_eq!(get_or_create_child(&mut child, Some(false), &mut || 7), 7);
    assert_eq!(get_or_create_child(&mut child, Some(false), &mut || 9), 7);
}

#[test]
fn center_target_lookup() {
    let log = RefCell::new(Vec::new());
    let r = center_target(0, 10, &mut |x, y| {
        log.borrow_mut().push((x, y));
        33
    }, &mut |t, v| t + v, 10);
    assert_eq!(r, 43);
    assert_eq!(*log.borrow(), vec![(5, 5)]);
    assert_eq!(center_target(21, 10, &mut |_, _| 33, &mut |t, v| t + v, 10), 31);
    assert_eq!(center_target(0, 10, &mut |_, _| 0, &mut |t, v| t + v, 10), 0);
}

#[test]
fn reset_bounds_max() {
    let mut o = BoundsObj::default();
    reset_bounds(&mut o);
    assert_eq!(o, BoundsObj { f: [i32::MAX; 6] });
}

#[test]
fn heap_ctx_scoped_create() {
    let mut tls = 1i32;
    let log = RefCell::new(Vec::new());
    let e = heap_ctx_create(&mut tls, &mut || {
        log.borrow_mut().push("created");
        42
    });
    assert_eq!(e, 42);
    assert_eq!(tls, 1);
    assert_eq!(*log.borrow(), vec!["created"]);
}

#[test]
fn report_names_skips_empty() {
    let log = RefCell::new(Vec::new());
    report_names(
        ["a", "", "c", "", "e", "last"],
        &mut |n| log.borrow_mut().push(format!("rep:{n}")),
        &mut |p| log.borrow_mut().push(format!("load:{p}")),
        &mut |n| format!("path:{n}"),
    );
    assert_eq!(*log.borrow(), vec!["rep:a", "rep:c", "rep:e", "load:path:last"]);
}

#[test]
fn camera_vector_scales() {
    let mut c = CameraVec { base: [1.0, 2.0, 3.0, 4.0], mid: [10.0, 20.0, 30.0, 40.0], hi: [100.0, 200.0, 300.0, 400.0] };
    let r = camera_vector(&mut c, true, 0.5);
    assert_eq!(r, [50.5, 101.0, 151.5]);
    assert_eq!(c.mid, [101.0, 202.0, 303.0, 404.0]);
    let r2 = camera_vector(&mut c, false, 1.0);
    assert_eq!(r2, [101.0, 202.0, 303.0]);
}

#[test]
fn update_controller_time_choice() {
    let log = RefCell::new(Vec::new());
    update_controller(true, 2.0, 3.0, 9.0, 7.0, &mut |t| log.borrow_mut().push(t), &mut |t| log.borrow_mut().push(-t));
    assert_eq!(*log.borrow(), vec![6.0, -7.0]);
    log.borrow_mut().clear();
    update_controller(false, 2.0, 3.0, 9.0, 7.0, &mut |t| log.borrow_mut().push(t), &mut |t| log.borrow_mut().push(-t));
    assert_eq!(*log.borrow(), vec![9.0, -7.0]);
}

#[test]
fn singleton_stores_when_created() {
    let mut slot = 0u32;
    let r = singleton_store(&mut slot, &mut || 55);
    assert_eq!(r, 55);
    assert_eq!(slot, 55);
    assert_eq!(singleton_store(&mut slot, &mut || 66), 55);
}

#[test]
fn dispatch34_else08() {
    let log = RefCell::new(Vec::new());
    dispatch34_or08(3, &mut |_| log.borrow_mut().push("34"), &mut || log.borrow_mut().push("08"));
    dispatch34_or08(0, &mut |_| log.borrow_mut().push("34"), &mut || log.borrow_mut().push("08"));
    assert_eq!(*log.borrow(), vec!["34", "08"]);
}

#[test]
fn land_query_normal_and_state() {
    let mut normal = [0.0f32; 3];
    let mut out = [0.0f32; 3];
    let ok = land_query([8192.0, 0.0, 0.0], &mut normal, &mut out, [9.0, 8.0, 7.0], &mut |_, _| Some(4), &mut |_, _, _| true);
    assert!(ok);
    assert_eq!(normal, [9.0, 8.0, 1.0]);
    let ng = land_query([0.0, 0.0, 0.0], &mut normal, &mut out, [9.0, 8.0, 7.0], &mut |_, _| Some(1), &mut |_, _, _| true);
    assert!(!ng);
}

#[test]
fn land_query2_state_gate() {
    let mut out = [0.0f32; 4];
    assert!(land_query2([0.0, 0.0, 0.0], &mut out, &mut |_, _| Some(6), &mut |_, _| true));
    assert!(!land_query2([0.0, 0.0, 0.0], &mut out, &mut |_, _| Some(7), &mut |_, _| true));
    assert!(!land_query2([0.0, 0.0, 0.0], &mut out, &mut |_, _| None, &mut |_, _| true));
}
