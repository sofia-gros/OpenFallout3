use crate::band_a::Point3;
use crate::band_e::*;
use std::cell::RefCell;

type Log = RefCell<Vec<String>>;
fn push(log: &Log, s: String) {
    log.borrow_mut().push(s);
}

#[test]
fn pair_build_dot_and_order() {
    let log = Log::new(vec![]);
    let mut b = PairBuilder::default();
    b.first_vertices.push(900);
    b.second_vertices.push(901);
    let mut create_vertex = |v: &mut Vec<VertexData>| {
        v.push(VertexData::default());
        v.len() - 1
    };
    let mut arena_link = |v: &mut Vec<LinkObj>| {
        v.push(LinkObj::default());
        v.len() - 1
    };
    let mut arena_conn = |v: &mut Vec<ConnObj>| {
        v.push(ConnObj::default());
        v.len() - 1
    };
    let info_calls = RefCell::new(0);
    let mut info = || {
        let mut c = info_calls.borrow_mut();
        *c += 1;
        42u32
    };
    let mut normal = |first: bool, tri: u16| {
        push(&log, format!("normal{first},{tri}"));
        if first {
            Point3 { x: 1.0, y: 2.0, z: 3.0 }
        } else {
            Point3 { x: 4.0, y: 5.0, z: 6.0 }
        }
    };
    build_pair(
        &mut b,
        Point3 { x: 1.0, y: 0.0, z: 0.0 },
        Point3 { x: 0.0, y: 1.0, z: 0.0 },
        7,
        99,
        3,
        4,
        &mut create_vertex,
        &mut arena_link,
        &mut arena_conn,
        &mut info,
        &mut normal,
    );
    assert_eq!(*info_calls.borrow(), 5);
    assert_eq!(b.conns[0].normal_dot, 32.0);
    assert_eq!(b.conns[0].field44, 99);
    assert_eq!(b.links[0].previous, Some(900));
    assert_eq!(b.links[0].index, -1);
    assert!(b.links[0].active);
    assert_eq!(b.first_vertices, vec![900, 0]);
    assert_eq!(b.connections, vec![0]);
    assert_eq!(*log.borrow(), vec!["normaltrue,3".to_string(), "normalfalse,4".to_string()]);
}

#[test]
fn move_request_order() {
    let log = Log::new(vec![]);
    let mut req = MoveRequest::default();
    let mut make_loc = || {
        push(&log, "makeloc".into());
        Point3 { x: 1.0, y: 2.0, z: 3.0 }
    };
    let mut copy_loc = |r: &mut MoveRequest, p: Point3| {
        push(&log, "copyloc".into());
        r.location_pos = p;
    };
    let mut speed = || {
        push(&log, "speed".into());
        10.0f32
    };
    let mut make_dir = || {
        push(&log, "makedir".into());
        Point3 { x: 0.0, y: 1.0, z: 0.0 }
    };
    let mut copy_dir = |r: &mut MoveRequest, p: Point3| {
        push(&log, "copydir".into());
        r.direction = p;
    };
    let mut fe0 = || {
        push(&log, "fe0".into());
        true
    };
    let mut ff0 = || {
        push(&log, "ff0".into());
        false
    };
    let mut special = || {
        push(&log, "special".into());
        true
    };
    let mut cant = || {
        push(&log, "cant".into());
        true
    };
    let mut heading = |a: i32| {
        push(&log, format!("heading{a}"));
        1.5f32
    };
    init_move_request(
        &mut req, 0.5, &mut make_loc, &mut copy_loc, &mut speed, &mut make_dir, &mut copy_dir, &mut fe0,
        &mut ff0, &mut special, &mut cant, &mut heading,
    );
    assert_eq!(req.speed, 5.0);
    assert!(req.flag9d && !req.flag9e && req.cant_open);
    assert_eq!(req.ready, 1);
    assert_eq!(req.heading, 1.5);
    assert_eq!(
        *log.borrow(),
        vec![
            "makeloc".to_string(),
            "copyloc".to_string(),
            "speed".to_string(),
            "makedir".to_string(),
            "copydir".to_string(),
            "fe0".to_string(),
            "ff0".to_string(),
            "special".to_string(),
            "cant".to_string(),
            "heading0".to_string()
        ]
    );
}

#[allow(clippy::too_many_arguments)]
fn run_dtor(log: &Log, s: &mut DtorState, flag: bool, manager: Option<usize>, active: bool) {
    let mut reg = || push(log, "registry".into());
    let mut dec = || push(log, "dec".into());
    let mut grel = |id: usize| push(log, format!("grel{id}"));
    let mut submit = |id: usize, a: i32| push(log, format!("submit{id},{a}"));
    let mut attach = |g: usize, f: usize, r: usize| push(log, format!("attach{g},{f},{r}"));
    let mut rrel = |id: usize| push(log, format!("rrel{id}"));
    let mut del = |id: usize| push(log, format!("del{id}"));
    let mut rel = |id: Option<usize>| push(log, format!("rel{:?}", id));
    let mut fact = || active;
    let mut refresh = || push(log, "refresh".into());
    destroy_owner(
        s, flag, manager, &mut reg, &mut dec, &mut grel, &mut submit, &mut attach, &mut rrel, &mut del,
        &mut rel, &mut fact, &mut refresh,
    );
}

#[test]
fn dtor_primary_resource() {
    let log = Log::new(vec![]);
    let mut s = DtorState { primary: Some(1), resource: Some(2), tertiary: Some(9), ..Default::default() };
    run_dtor(&log, &mut s, false, None, true);
    assert_eq!(
        *log.borrow(),
        vec![
            "registry".to_string(),
            "dec".to_string(),
            "grel2".to_string(),
            "relSome(2)".to_string(),
            "relNone".to_string(),
            "relNone".to_string(),
            "refresh".to_string()
        ]
    );
    assert_eq!(s.primary, None);
    assert_eq!(s.tertiary, Some(9)); // canon does not clear tertiary
}

#[test]
fn dtor_task_path() {
    let log = Log::new(vec![]);
    let mut s = DtorState { task: Some(5), ..Default::default() };
    run_dtor(&log, &mut s, false, None, false);
    assert_eq!(log.borrow()[0], "submit5,0");
}

#[test]
fn dtor_group_detach() {
    let log = Log::new(vec![]);
    let mut s = DtorState {
        primary: Some(1),
        secondary: Some(2),
        group: Some(3),
        resource2: Some(4),
        root_first: 10,
        root_renderer: 11,
        ..Default::default()
    };
    run_dtor(&log, &mut s, true, Some(99), false);
    let l = log.borrow();
    assert!(l.contains(&"attach3,10,11".to_string()), "{l:?}");
    assert!(l.contains(&"rrel4".to_string()));
    assert!(l.contains(&"del3".to_string()));
    assert_eq!(s.group, None);
}

