use crate::band_a::Point3;
use crate::band_d::*;
use std::cell::RefCell;

type Log = RefCell<Vec<String>>;
fn push(log: &Log, s: String) {
    log.borrow_mut().push(s);
}

#[allow(clippy::too_many_arguments)]
fn run_mesh(
    log: &Log,
    open: bool,
    node: bool,
    child_count_v: u32,
    root_count_v: u32,
    kind: Option<i32>,
    flag: bool,
) -> MeshLoader {
    let mut loader = MeshLoader::default();
    let mut set_ctx = |v: i32| {
        push(log, format!("ctx{v}"));
        0i32
    };
    let mut restore = |v: i32| push(log, format!("restore{v}"));
    let mut provider = |a: bool, b: bool| {
        push(log, format!("provider{a},{b}"));
        77u32
    };
    let mut open_s = |p: u32| {
        push(log, format!("open{p}"));
        open
    };
    let mut root = |i: u32| {
        push(log, format!("root{i}"));
        1000 + i as usize
    };
    let mut rc = || root_count_v;
    let mut is_node = |_: usize| node;
    let mut child = |p: usize, i: u32| {
        push(log, format!("child{p},{i}"));
        p * 10 + i as usize
    };
    let mut cc = |_: usize| child_count_v;
    let mut convert = |id: usize| {
        push(log, format!("convert{id}"));
        id + 5000
    };
    let mut rkind = |_: usize| kind;
    let mut assign = |name: &str, id: usize| push(log, format!("assign:{name}:{id}"));
    let mut clear = |name: &str| push(log, format!("clear:{name}"));
    load_mesh(
        &mut loader, flag, &mut set_ctx, &mut restore, &mut provider, &mut open_s, &mut root, &mut rc,
        &mut is_node, &mut child, &mut cc, &mut convert, &mut rkind, &mut assign, &mut clear,
    );
    loader
}

#[test]
fn mesh_node_path_clears_secondary() {
    let log = Log::new(vec![]);
    let loader = run_mesh(&log, true, true, 3, 0, Some(3), true);
    assert_eq!(loader.root_node, Some(1000));
    assert_eq!(loader.primary, Some(10000));
    assert_eq!(loader.secondary, None);
    assert_eq!(loader.third, Some(15002));
    let l = log.borrow();
    assert!(l.contains(&"clear:secondary".to_string()));
    assert_eq!(l[0], "ctx35");
    assert_eq!(l.last().unwrap(), "restore0");
}

#[test]
fn mesh_non_node_path() {
    let log = Log::new(vec![]);
    let loader = run_mesh(&log, true, false, 0, 2, None, true);
    assert_eq!(loader.primary, Some(1000));
    assert_eq!(loader.secondary, Some(1001));
    assert_eq!(loader.root_node, None);
}

#[test]
fn mesh_open_fail() {
    let log = Log::new(vec![]);
    let loader = run_mesh(&log, false, true, 3, 0, None, true);
    assert_eq!(loader, MeshLoader::default());
}

#[test]
fn scaled_box_and_heap() {
    let log = Log::new(vec![]);
    let mut owner = BuildOwner { fields: [2.0, 4.0, 6.0, 8.0, 10.0, 12.0], buffer: None };
    let mut heap = BumpHeap { cur: 0, limit: 0x100 };
    let mut flags = || 1u32;
    let mut from_res = || Some(42usize);
    let mut def_ref = || None;
    let mut touch = |id: usize| push(&log, format!("touch{id}"));
    let mut object_of = |_: Option<usize>| 7usize;
    let mut sub_size = |_: usize| 0x25u32;
    let mut slow = |_: u32| -> u32 { panic!("no slow") };
    let mut build = |id: usize, bx: [f32; 6], buf: u32| push(&log, format!("build{id},{bx:?},{buf}"));
    build_scaled_box(
        &mut owner, &mut heap, 0.5, &mut flags, &mut from_res, &mut def_ref, &mut touch, &mut object_of,
        &mut sub_size, &mut slow, &mut build,
    );
    assert_eq!(owner.buffer, Some(0));
    assert_eq!(heap.cur, 0x30);
    let l = log.borrow();
    assert_eq!(l.iter().filter(|s| *s == "touch42").count(), 4);
    assert_eq!(l.last().unwrap(), "touch42");
    assert!(l.iter().any(|s| s.starts_with("build7,[1.0, 2.0, 3.0, 4.0, 5.0, 6.0],0")));
    drop(l);
    // slow path
    let mut heap2 = BumpHeap { cur: 0xf0, limit: 0x100 };
    let mut slow2 = |n: u32| {
        push(&log, format!("slow{n}"));
        0x999u32
    };
    assert_eq!(heap2.allocate(0x25, &mut slow2), 0x999);
}

#[test]
fn insert_node_splits_link() {
    let log = Log::new(vec![]);
    let mut state = BuilderState::default();
    // nodes 0 (A) and 1 (B); A has no connections, B has conn 0
    state.nodes.push(NodeData { position: Point3 { x: 1.0, y: 2.0, z: 3.0 }, info: 9 });
    state.nodes.push(NodeData { position: Point3 { x: 4.0, y: 5.0, z: 6.0 }, info: 8 });
    state.node_conns.push(vec![]);
    state.node_conns.push(vec![0]);
    state.conn_objs.push(ConnData {
        weight: 3.0,
        bound: 55,
        index: 4,
        first: 0,
        second: 1,
        left: Some(70),
        right: Some(71),
    });
    state.link_objs.push(LinkData { first: 0, second: 1, info: 21, flag: true });
    state.links_a.push(0);
    state.nodes_a.push(0);
    let mut create_node = |nodes: &mut Vec<NodeData>| {
        nodes.push(NodeData::default());
        nodes.len() - 1
    };
    let mut create_link = |links: &mut Vec<LinkData>| {
        links.push(LinkData::default());
        links.len() - 1
    };
    let mut create_conn = |conns: &mut Vec<ConnData>| {
        conns.push(ConnData::default());
        conns.len() - 1
    };
    let mut register = |idx: usize, link: usize, side: bool| push(&log, format!("reg{idx},{link},{side}"));
    let mut insert_conn = |at: u32, conn: usize| push(&log, format!("insconn{at},{conn}"));
    let node = insert_node_on_link(
        &mut state, 0, true, &mut create_node, &mut create_link, &mut create_conn, &mut register,
        &mut insert_conn,
    );
    assert_eq!(node, 2);
    assert_eq!(state.nodes[2].position, Point3 { x: 1.0, y: 2.0, z: 3.0 });
    assert_eq!(state.nodes[2].info, 9);
    assert_eq!(state.nodes_a, vec![0, 2]);
    assert_eq!(state.link_objs[1].first, 0);
    assert_eq!(state.link_objs[1].second, 2);
    assert_eq!(state.link_objs[1].info, 21);
    assert!(state.link_objs[1].flag);
    assert_eq!(state.link_objs[0].first, 2); // rewired
    let conn = &state.conn_objs[1];
    assert_eq!(conn.weight, 1.0);
    assert_eq!(conn.bound, 55);
    assert_eq!(conn.first, 2);
    assert_eq!(conn.second, 1);
    assert_eq!(conn.right, Some(71));
    assert_eq!(conn.left, Some(1));
    assert_eq!(*log.borrow(), vec!["reg0,1,true".to_string(), "insconn4,1".to_string()]);
}

#[test]
fn singleton_lazy() {
    let log = Log::new(vec![]);
    let mut slot = None;
    let mut set_ctx = |v: i32| {
        push(&log, format!("ctx{v}"));
        0i32
    };
    let mut restore = |_: i32| push(&log, "restore".into());
    let mut create = || {
        push(&log, "create".into());
        5usize
    };
    assert_eq!(get_singleton(&mut slot, &mut set_ctx, &mut restore, &mut create), 5);
    assert_eq!(get_singleton(&mut slot, &mut set_ctx, &mut restore, &mut create), 5);
    assert_eq!(*log.borrow(), vec!["ctx13".to_string(), "create".to_string(), "restore".to_string()]);
}

#[test]
fn edge_chain_reports_first_failure() {
    let log = Log::new(vec![]);
    let entries = vec![
        EdgeEntry { side_a: 0, side_b: 1, location: 0, identifier: 1, extra: 10 },
        EdgeEntry { side_a: 0, side_b: 2, location: 0, identifier: 2, extra: 20 },
    ];
    let nodes = vec![NodePair::default(); 3];
    let locations = vec![LocationData { disabled: false, mesh: Some(88) }];
    let mut records: Vec<ErrorRecord> = Vec::new();
    let mut receiver = Some(&mut records);
    let mut check = |a: usize, b: usize, side: bool| {
        push(&log, format!("check{a},{b},{side}"));
        false
    };
    let mut intersect = |_: Point3, _: Point3, _: Point3, _: Point3| false;
    let ok = check_edge_chain(&entries, &nodes, &locations, &mut receiver, &mut check, &mut intersect);
    assert!(!ok);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0], ErrorRecord { handle: 88, identifier: 2, extra: 20 });
    assert_eq!(*log.borrow(), vec!["check2,0,false".to_string()]);
}

#[test]
fn edge_chain_intersect_and_pass() {
    let entries = vec![EdgeEntry { side_a: 0, side_b: 1, location: 0, identifier: 1, extra: 1 }];
    let nodes = vec![NodePair::default(); 2];
    let locations = vec![LocationData { disabled: true, mesh: Some(1) }];
    let mut records: Vec<ErrorRecord> = Vec::new();
    let mut receiver = Some(&mut records);
    let mut check = |_: usize, _: usize, _: bool| true;
    let mut intersect = |_: Point3, _: Point3, _: Point3, _: Point3| true;
    let ok = check_edge_chain(&entries, &nodes, &locations, &mut receiver, &mut check, &mut intersect);
    assert!(!ok);
    assert!(records.is_empty()); // disabled location loads nothing
    let mut intersect2 = |_: Point3, _: Point3, _: Point3, _: Point3| false;
    let mut receiver2: Option<&mut Vec<ErrorRecord>> = None;
    assert!(check_edge_chain(&entries, &nodes, &locations, &mut receiver2, &mut check, &mut intersect2));
}
