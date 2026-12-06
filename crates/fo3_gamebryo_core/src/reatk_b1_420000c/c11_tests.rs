use super::*;
use std::cell::RefCell;

#[test]
fn notify_inner_gates() {
    let events = RefCell::new(Vec::new());
    let mut o = ObjState { active: true, holder: Some(9), inner: Some(3), ready: true };
    notify_inner(&o, &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["inner_call:3:9", "apply:0", "notify:0"]);
    o.ready = false;
    notify_inner(&o, &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(events.borrow().len(), 3);
    o.ready = true;
    o.inner = None;
    notify_inner(&o, &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(events.borrow()[3..], vec!["apply:0", "notify:0"]);
}

fn geom(id: u32, flags: u16, controller: bool, clone_result: Option<u32>) -> SceneObj {
    SceneObj { geometry: Some(GeomProp { id, flags, controller, clone_result }), node_children: None }
}

#[test]
fn fix_props_clone_and_set() {
    let events = RefCell::new(Vec::new());
    fix_props(&geom(1, 0, true, Some(50)), &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["clone:1", "set_prop:50"]);
}

#[test]
fn fix_props_no_clone_when_flagged_or_no_controller() {
    let events = RefCell::new(Vec::new());
    fix_props(&geom(1, 0x7000, true, Some(50)), &mut |e| events.borrow_mut().push(e.to_string()));
    fix_props(&geom(2, 0, false, Some(51)), &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["set_prop:1", "set_prop:2"]);
}

#[test]
fn fix_props_node_reverse_order() {
    let events = RefCell::new(Vec::new());
    let root = SceneObj { geometry: None, node_children: Some(vec![geom(1, 0, false, None), geom(2, 0, false, None), geom(3, 0, false, None)]) };
    fix_props(&root, &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["set_prop:3", "set_prop:2", "set_prop:1"]);
}

#[test]
fn fix_props_null_prop_and_null_object() {
    let events = RefCell::new(Vec::new());
    let o = SceneObj { geometry: Some(GeomProp { id: 0, flags: 0, controller: false, clone_result: None }), node_children: None };
    // id 0 models a null property pointer
    fix_props(&o, &mut |e| events.borrow_mut().push(e.to_string()));
    assert!(events.borrow().is_empty());
}

#[test]
fn cell_test_full() {
    let events = RefCell::new(Vec::new());
    let elems = vec![
        Elem { id: 0xabc, name: None, editor: "EdA".into(), b: [4096.0, 0.0, 8192.0, 4096.0] },
        Elem { id: 2, name: Some("Named".into()), editor: "EdB".into(), b: [0.0, 0.0, 0.0, 0.0] },
    ];
    cell_test(7, 1, &elems,
        &mut || 555,
        &mut |x, y| if (x, y) == (1, 0) { Some(90) } else { None },
        &mut |x, y| if (x, y) == (1, 0) { None } else { Some(91) },
        &mut || 1,
        &mut |_| 77,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec![
        "flag51:1", "set_flag:1", "print:Running Cell Test",
        "load_world:2748",
        "start:2748:EdA:1:0:2:1",
        "process:90:7:555",
        "load_world:2",
        "start:2:Named:0:0:0:0",
        "mgr_clear", "process:77:7:555", "flag52:0"]);
}
