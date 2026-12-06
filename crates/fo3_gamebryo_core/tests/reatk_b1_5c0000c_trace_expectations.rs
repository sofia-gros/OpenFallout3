use fo3_gamebryo_core::reatk_b1_5c0000c::m01::*;
use fo3_gamebryo_core::reatk_b1_5c0000c::m02::*;
use fo3_gamebryo_core::reatk_b1_5c0000c::m03::*;
use fo3_gamebryo_core::reatk_b1_5c0000c::m04::*;
use fo3_gamebryo_core::reatk_b1_5c0000c::m05::*;
use std::cell::RefCell;

#[test]
fn t_d0170() {
    let log = RefCell::new(Vec::new());
    let r = v005d0170(77, || log.borrow_mut().push(1));
    assert_eq!(r, (77, 0.0, 0));
    assert_eq!(*log.borrow(), vec![1]);
}

#[test]
fn t_dba90() {
    let r = v005dba90(5, 2.5);
    assert_eq!(r.table_seam, 5);
    assert_eq!(r.storage_size, 0x4800);
    assert_eq!(r.region_bytes, 0x1fdc);
    assert_eq!(r.region_count, 0);
    assert_eq!(r.float_field, 2.5);
    assert_eq!(r.tail_bytes, 0x50);
    assert_eq!(r.tail, [0, 0, 0]);
    assert!(!r.flag);
}

#[test]
fn t_c9200() {
    let r = v005c9200(9.0, |_, _| 0, |_| false);
    assert_eq!(r.colors[4], [0.0, 1.0, 0.5, 1.0]);
    assert_eq!(r.colors[12], [0.75, 0.25, 1.0, 1.0]);
    assert_eq!(r.alpha_a[10], 0.75);
    assert_eq!(r.alpha_b[9], 1.0);
    assert_eq!(r.alpha_b[5], 9.0);
    // 1 alpha + 17 * 5 events + 1 trailing material
    assert_eq!(r.events.len(), 1 + 17 * 6 + 1);
    assert_eq!(r.events[0], (1, 0));
    assert_eq!(*r.events.last().unwrap(), (9, 0));
    let r2 = v005c9200(9.0, |_, _| 0, |i| i == 3);
    assert!(r2.events.contains(&(5, 3)));
    assert!(!r2.events.contains(&(5, 4)));
}

#[test]
fn t_d5490() {
    let meshes = vec![
        vec![([1.0, 2.0, 3.0], 10.0), ([4.0, 5.0, 6.0], 20.0)],
        vec![([7.0, 8.0, 9.0], 30.0)],
    ];
    let (path, req) = v005d5490(&[1, 0, 1], &meshes, 5.0);
    assert_eq!(path.len(), 3);
    assert_eq!(path, req);
    // unique order: mesh 1 first (i=0), then mesh 0 (i=1)
    assert_eq!(path[0].composite_id, 0);
    assert_eq!(path[0].center, [7.0, 8.0, 9.0]);
    assert_eq!(path[1].composite_id, 1000);
    assert_eq!(path[2].composite_id, 1001);
    assert!((path[0].radius - (30.0 + 5.0 * 1.2000000476837158)).abs() < 1e-4);
    assert_eq!(path[0].reference_index, 0xffff_ffff);
    assert_eq!(path[0].kind, 4);
}

fn pt(x: f32, y: f32, z: f32) -> fo3_gamebryo_core::reatk_b1_5c0000c::m02::Pt {
    fo3_gamebryo_core::reatk_b1_5c0000c::m02::Pt::new(x, y, z)
}

#[test]
fn t_ce140_cec30() {
    // centroid (3,4,0), anchor origin, radius 10 -> distance 5 -> q = 5
    let r = v005ce140(9, 7, pt(0.0, 0.0, 0.0), 10.0, |_| pt(3.0, 4.0, 0.0));
    assert_eq!(r, (9, 7, pt(3.0, 4.0, 0.0), 5.0));
    // distance 20 > radius -> q clamped to 0
    let r2 = v005cec30(9, 7, pt(0.0, 0.0, 0.0), 10.0, |_| pt(0.0, 0.0, 20.0));
    assert_eq!(r2.3, 0.0);
}

#[test]
fn t_ced20() {
    // no mask bits -> false
    assert!(!v005ced20(0, pt(0.0, 0.0, 0.0), pt(10.0, 0.0, 0.0), 1.0, || pt(0.0, 0.0, 0.0), None));
    // length 10 >= radius 1; plane dir x<0 and flags>>22 nibble set -> true without water
    let flags = 0x0100_0000u32; // bit 24: inside the mask and inside the flags>>22 nibble
    assert!(v005ced20(flags, pt(0.0, 0.0, 0.0), pt(10.0, 0.0, 0.0), 1.0, || pt(-1.0, 0.0, 0.0), None));
    // plane dir fails the gate -> false
    assert!(!v005ced20(flags, pt(0.0, 0.0, 0.0), pt(10.0, 0.0, 0.0), 1.0, || pt(1.0, 0.0, 0.0), None));
    // length below radius -> false
    assert!(!v005ced20(flags, pt(0.0, 0.0, 0.0), pt(0.5, 0.0, 0.0), 1.0, || pt(-1.0, 0.0, 0.0), None));
}

#[test]
fn t_c46e0() {
    let source = QueryObj { id: 1, kind: 0, pos: pt(0.0, 0.0, 0.0), radius: 2.0, links: vec![] };
    let far = QueryObj { id: 2, kind: 5, pos: pt(100.0, 0.0, 0.0), radius: 1.0, links: vec![] };
    let groups = vec![vec![far.clone()]];
    assert_eq!(v005c46e0(&source, (1.0, 0.0), 99, &groups, |_, _, _, _| false), 2.0);
    let plain = QueryObj { kind: 3, ..far.clone() };
    assert_eq!(v005c46e0(&source, (1.0, 0.0), 99, &vec![vec![plain]], |_, _, _, _| false), 100.0);
    // sphere seam accepts -> skipped -> 1.0
    assert_eq!(v005c46e0(&source, (1.0, 0.0), 99, &groups, |_, _, _, _| true), 1.0);
    // linked back to source -> skipped
    let linked = QueryObj { links: vec![1], ..far };
    assert_eq!(v005c46e0(&source, (1.0, 0.0), 99, &vec![vec![linked]], |_, _, _, _| false), 1.0);
}

fn node3(mesh: usize, tri: u16, cost: f32) -> fo3_gamebryo_core::reatk_b1_5c0000c::m03::ExpNode {
    fo3_gamebryo_core::reatk_b1_5c0000c::m03::ExpNode {
        key: 0,
        cost,
        mesh,
        tri,
        pos: fo3_gamebryo_core::reatk_b1_5c0000c::m03::Pt::new(0.0, 0.0, 0.0),
        pred_mesh: 0,
        pred_tri: 0,
        pred_edge: 0,
    }
}

#[test]
fn t_cdc60() {
    // random 0 -> direction 0 -> start 0, step 1 -> edges 0,1,2
    let mut nodes = vec![node3(0, 10, 0.0)];
    let mut out = Vec::new();
    let ok = v005cdc60(
        &mut nodes,
        0,
        false,
        0.0,
        80.0,
        3.0,
        || 0,
        |_, _, e| Some((1, 20 + e as u16, 7)),
        |_, _| 0,
        |_, _, _| None,
        |_, _| 0,
        |_| None,
        |_| true,
        |_| false,
        |n, m, t| {
            n.mesh = m;
            n.tri = t;
        },
        &mut out,
    );
    assert!(ok);
    assert_eq!(out.len(), 3);
    assert_eq!(nodes[out[0]].pred_edge, 0);
    assert_eq!(nodes[out[2]].pred_edge, 2);
    assert_eq!(nodes[out[0]].key, (7 << 16) | 20);
}

#[test]
fn t_cdc60_door_multiplier() {
    let mut nodes = vec![node3(0, 10, 0.0)];
    let mut out = Vec::new();
    v005cdc60(
        &mut nodes,
        0,
        false,
        0.0,
        80.0,
        3.0,
        || 0,
        |_, _, e| if e == 0 { Some((1, 20, 7)) } else { None },
        |m, _| if m == 1 { 1 << 12 } else { 0 },
        |_, _, _| None,
        |_, _| 42,
        |_| Some(5),
        |_| true,
        |_| true,
        |n, m, t| {
            n.mesh = m;
            n.tri = t;
        },
        &mut out,
    );
    assert_eq!(out.len(), 1);
    assert_eq!(nodes[out[0]].cost, 3.0);
}

#[test]
fn t_d05b0() {
    let mut nodes = vec![node3(0, 10, 1.0)];
    let mut out = Vec::new();
    let ok = v005d05b0(
        &mut nodes,
        0,
        100.0,
        false,
        |_, _, e| Some((1, 30 + e as u16, 7)),
        |_, _| 0,
        |_, _, _| None,
        |_, _| fo3_gamebryo_core::reatk_b1_5c0000c::m03::Pt::new(3.0, 4.0, 99.0),
        |_, _| 0,
        |_| None,
        |_| true,
        |_| false,
        |n, m, t| {
            n.mesh = m;
            n.tri = t;
        },
        &mut out,
    );
    assert!(ok);
    assert_eq!(out.len(), 3);
    // 2D distance = 5 (z ignored), cost = 1 + 5
    assert_eq!(nodes[out[0]].cost, 6.0);
    // max cost gate: cost 6 > 5.9 -> nothing
    let mut nodes2 = vec![node3(0, 10, 1.0)];
    let mut out2 = Vec::new();
    v005d05b0(
        &mut nodes2,
        0,
        5.9,
        false,
        |_, _, e| Some((1, 30 + e as u16, 7)),
        |_, _| 0,
        |_, _, _| None,
        |_, _| fo3_gamebryo_core::reatk_b1_5c0000c::m03::Pt::new(3.0, 4.0, 99.0),
        |_, _| 0,
        |_| None,
        |_| true,
        |_| false,
        |n, m, t| {
            n.mesh = m;
            n.tri = t;
        },
        &mut out2,
    );
    assert!(out2.is_empty());
}

fn pt4(x: f32, y: f32, z: f32) -> fo3_gamebryo_core::reatk_b1_5c0000c::m04::Pt {
    fo3_gamebryo_core::reatk_b1_5c0000c::m04::Pt::new(x, y, z)
}

fn node4(mesh: usize, tri: u16, cost: f32, pos: fo3_gamebryo_core::reatk_b1_5c0000c::m04::Pt) -> fo3_gamebryo_core::reatk_b1_5c0000c::m04::ExpNode {
    fo3_gamebryo_core::reatk_b1_5c0000c::m04::ExpNode {
        key: 0,
        cost,
        dist: 0.0,
        mesh,
        tri,
        pos,
        has_owner: true,
        pred_mesh: 0,
        pred_tri: 0,
        pred_edge: 0,
    }
}

#[test]
fn t_cf920() {
    let mut nodes = vec![node4(0, 10, 2.0, pt4(0.0, 0.0, 0.0))];
    let mut out = Vec::new();
    let ok = v005cf920(
        &mut nodes,
        0,
        false,
        0.0,
        80.0,
        0.0,
        pt4(0.0, 0.0, 0.0),
        false,
        pt4(0.0, 0.0, 0.0),
        |_, _, e| if e == 0 { Some((0, 11, 3)) } else { None },
        |_, _, _| None,
        |_, _| 0,
        |_| true,
        |_, _| 0,
        |_| None,
        |_| true,
        |_| false,
        |_, _| pt4(3.0, 4.0, 0.0),
        None,
        &mut out,
    );
    assert!(ok);
    assert_eq!(out.len(), 1);
    // cost = (2 + 5) * 1 * 1
    assert_eq!(nodes[out[0]].cost, 7.0);
    assert_eq!(nodes[out[0]].dist, 0.0);
}

#[test]
fn t_cee70() {
    let mut nodes = vec![node4(0, 10, 1.0, pt4(0.0, 0.0, 0.0))];
    let mut out = Vec::new();
    let ok = v005cee70(
        &mut nodes,
        0,
        false,
        0.0,
        80.0,
        0.0,
        pt4(100.0, 0.0, 0.0),
        pt4(0.0, 0.0, 0.0),
        10.0,
        pt4(0.0, 0.0, 0.0),
        0,
        |_, _, e| if e == 0 { Some((0, 11, 3)) } else { None },
        |_, _, _| None,
        |_, _| 0,
        |_, _| 0,
        |_| None,
        |_, _| true,
        |_| false,
        |_, _| pt4(3.0, 4.0, 0.0),
        None,
        &mut out,
    );
    assert!(ok);
    assert_eq!(out.len(), 1);
    // base = 5*1 + 1 = 6; proximity scale 0 -> extra += max(1-0,0)=1; heading: flee dir (100,0,0),
    // step (3,4,0): dot=300, lengths 100 and 5 -> 0.6; cost = 6 * (1 + 1 + 0.6) = 15.6
    assert!((nodes[out[0]].cost - 15.6).abs() < 1e-4);
    // dist: distance from anchor (0,0,0) to (3,4,0) = 5; q = 10 - 5 = 5
    assert_eq!(nodes[out[0]].dist, 5.0);
}

fn pt5(x: f32, y: f32, z: f32) -> fo3_gamebryo_core::reatk_b1_5c0000c::m05::Pt {
    fo3_gamebryo_core::reatk_b1_5c0000c::m05::Pt::new(x, y, z)
}

#[test]
fn t_ce550() {
    let mut nodes = vec![fo3_gamebryo_core::reatk_b1_5c0000c::m05::ExpNode {
        key: 0,
        cost: f32::INFINITY,
        dist: 0.0,
        mesh: 0,
        tri: 10,
        pos: pt5(0.0, 0.0, 0.0),
        pred_mesh: 0,
        pred_tri: 0,
        pred_edge: 0,
    }];
    let mut out = Vec::new();
    let ok = v005ce550(
        &mut nodes,
        0,
        false,
        0.0,
        80.0,
        pt5(0.0, 0.0, 0.0),
        10.0,
        pt5(0.0, 0.0, 0.0),
        None,
        |_, _, e| if e == 0 { Some((0, 11, 3)) } else { None },
        |_, _, _| None,
        |_, _| 0,
        |_, _| 0,
        |_| None,
        |_| true,
        |_| false,
        |_, _| pt5(3.0, 4.0, 0.0),
        None,
        &mut out,
    );
    assert!(ok);
    // non-finite origin cost reset to 0
    assert_eq!(nodes[0].cost, 0.0);
    assert_eq!(out.len(), 1);
    assert_eq!(nodes[out[0]].cost, 5.0);
    assert_eq!(nodes[out[0]].dist, 5.0);
}

#[test]
fn t_dc1c0() {
    use fo3_gamebryo_core::reatk_b1_5c0000c::m05::*;
    let infos = vec![
        Info { stored: 0.0, position: pt5(0.0, 0.0, 0.0), connected: vec![Some(1)], preferred: vec![Some(1)], doors: vec![] },
        Info { stored: 0.0, position: pt5(3.0, 4.0, 0.0), connected: vec![], preferred: vec![], doors: vec![] },
    ];
    let mut nodes = Vec::new();
    let mut out = Vec::new();
    let ok = v005dc1c0(
        &mut nodes,
        &infos,
        0,
        10.0,
        0.0,
        0,
        1,
        pt5(0.0, 0.0, 0.0),
        pt5(3.0, 4.0, 0.0),
        false,
        false,
        0,
        7.0,
        |_| (true, false),
        |_| false,
        |_| false,
        |_| None,
        &mut out,
    );
    assert!(ok);
    // connected first: cost = 5 * 1 * 3 + 10 = 25 (created); preferred: cost = 5 + 10 = 15 (updated)
    assert_eq!(out.len(), 2);
    assert_eq!(nodes[out[1]].cost, 15.0);
    assert_eq!(nodes[out[0]].heuristic, 1.0);
}
