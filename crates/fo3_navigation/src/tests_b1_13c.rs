use crate::g3_path::*;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn path_advance() {
    let keys = vec![Point { x: 0.0, y: 0.0, z: 0.0 }; 5];
    let mut seams = AdvanceSeams {
        advance: Box::new(|_, _, _, np, _, _| { *np = Some(0.25); true }),
        segment_length: Box::new(|_, _, _| 3.0),
        end_point: Box::new(|| Point { x: 9.0, y: 9.0, z: 9.0 }),
    };
    let mut np = Some(0.0f32);
    let mut npt = Some(Point { x: 0.0, y: 0.0, z: 0.0 });
    assert!(!advance_along_path_00604f70(&keys, 4.5, 1.0, true, &mut np, &mut npt, &mut seams));
    assert_eq!(np, Some(4.0));
    // walk: first advance false, then true
    let calls = Rc::new(RefCell::new(0u32));
    let cc = calls.clone();
    let mut seams2 = AdvanceSeams {
        advance: Box::new(move |_, _, _, np, _, _| { let mut c = cc.borrow_mut(); *c += 1; if *c >= 2 { *np = Some(0.25); true } else { false } }),
        segment_length: Box::new(|_, _, _| 3.0),
        end_point: Box::new(|| Point { x: 9.0, y: 9.0, z: 9.0 }),
    };
    let mut np2 = Some(0.0f32);
    let mut npt2: Option<Point> = None;
    assert!(advance_along_path_00604f70(&keys, 1.5, 10.0, true, &mut np2, &mut npt2, &mut seams2));
    assert_eq!(np2, Some(2.25));
    // reverse at 0
    let mut np3 = Some(9.0f32);
    let mut npt3: Option<Point> = None;
    assert!(!advance_along_path_00604f70(&keys, 0.0, 1.0, false, &mut np3, &mut npt3, &mut seams));
    assert_eq!(np3, Some(0.0));
    assert!(!advance_along_path_00604f70(&[], 0.0, 1.0, true, &mut np3, &mut npt3, &mut seams));
}

fn split_fixture(count: usize) -> SplitWorld {
    let mut conns = Vec::new();
    for i in 0..count.max(1) {
        conns.push(Connection { first: 0, second: 1, first_link: 10 + i, second_link: 20 + i, index: i, metadata: 100 + i as i32, dot: 0.0 });
    }
    let v0 = Vertex { position: Point { x: 0.0, y: 0.0, z: 0.0 }, mesh: 1, triangle: 2, end: Point { x: 0.0, y: 0.0, z: 0.0 }, direction: Point { x: 0.0, y: 0.0, z: 0.0 }, connections: (0..count).collect() };
    let v1 = Vertex { position: Point { x: 5.0, y: 0.0, z: 0.0 }, mesh: 3, triangle: 4, end: Point { x: 6.0, y: 0.0, z: 0.0 }, direction: Point { x: 0.0, y: 0.0, z: 0.0 }, connections: Vec::new() };
    SplitWorld { vertices: vec![v0, v1], connections: conns, first_vertices: vec![0], second_vertices: vec![0], first_links: vec![Link { previous: 0, next: 0, metadata: 55, active: true }], second_links: vec![Link { previous: 0, next: 0, metadata: 66, active: false }], events: Vec::new() }
}

#[test]
fn vertex_split_count1() {
    let mut w = split_fixture(1);
    let added = split_vertex_0060c3d0(&mut w, 0, true, Point { x: 1.0, y: 0.0, z: 0.0 }, Point { x: 2.0, y: 0.0, z: 0.0 }, &mut |_, _, _, _| true);
    assert_eq!(w.vertices[added].connections, vec![0]);
    let new_conn = &w.connections[0]; // inserted at index of c0 = 0, shifting original to 1
    assert_eq!(new_conn.first, added);
    assert_eq!(new_conn.dot, 1.0);
    assert_eq!(w.connections[1].index, 1);
    assert_eq!(w.first_links[1].previous, added);
    assert_eq!(w.first_links[1].metadata, 55);
}

#[test]
fn vertex_split_count4() {
    let mut w = split_fixture(4);
    let added = split_vertex_0060c3d0(&mut w, 0, true, Point { x: 1.0, y: 0.0, z: 0.0 }, Point { x: 2.0, y: 0.0, z: 0.0 }, &mut |_, _, _, _| false);
    assert_eq!(w.vertices[0].connections, vec![0, 1]);
    assert_eq!(w.vertices[added].connections, vec![2, 3]);
    // insertion of the new connection at index 2 shifts originals 2,3 to slots 3,4
    assert_eq!(w.connections[3].first, added);
    assert_eq!(w.connections[4].first, added);
}

#[test]
fn cancel_pause() {
    let mut m = PathManager { active: false, state: 0, incoming: vec![
        PathMessage { kind: 0, request: 1, task: 10 },
        PathMessage { kind: 2, request: 2, task: 11 },
        PathMessage { kind: 1, request: 3, task: 12 },
    ], tasks: vec![(1, PathTask { solution: 7, deleted: false, pushed: Vec::new() }), (3, PathTask { solution: 8, deleted: false, pushed: Vec::new() }), (4, PathTask { solution: 9, deleted: false, pushed: Vec::new() })], events: Vec::new() };
    cancel_and_pause_00608e00(&mut m);
    assert_eq!(m.state, 2);
    assert!(!m.active);
    assert!(m.tasks.is_empty());
    assert!(m.events.contains(&"remove_delete:10".to_string()));
    assert!(m.events.contains(&"remove_delete:12".to_string()));
    assert!(!m.events.contains(&"remove_delete:11".to_string()));
    assert_eq!(m.events.first().unwrap(), "enter_critical");
    assert_eq!(m.events.last().unwrap(), "leave_critical");
}

#[test]
fn tree_type_load() {
    let mut arr = ValueArray { data: Vec::new(), capacity: 0, events: Vec::new() };
    let mut reads = Vec::new();
    let mut ev = Vec::new();
    load_tree_types_00612c00(&mut arr, &mut reads, &mut || 2, &mut || 42, &mut |_| {}, &mut ev);
    assert_eq!(reads, vec![4, 0x20, 0x20]);
    assert_eq!(arr.data, vec![42, 42]);
    assert_eq!(arr.capacity, 4);
}
