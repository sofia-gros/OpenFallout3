use fo3_gamebryo_core::reatk_b1_5c0000c::m06::*;
use fo3_gamebryo_core::reatk_b1_5c0000c::m07::*;
use fo3_gamebryo_core::reatk_b1_5c0000c::m07b::*;
use fo3_gamebryo_core::reatk_b1_5c0000c::m08::*;
use fo3_gamebryo_core::reatk_b1_5c0000c::m09::*;
use fo3_gamebryo_core::reatk_b1_5c0000c::m09b::*;
use std::cell::RefCell;

fn p6(x: f32, y: f32, z: f32) -> fo3_gamebryo_core::reatk_b1_5c0000c::m06::Pt {
    fo3_gamebryo_core::reatk_b1_5c0000c::m06::Pt::new(x, y, z)
}

#[test]
fn t_c4a10() {
    let meshes = vec![vec![
        WalkTri { flags: 0, edge_types: [None, None, None] },
        WalkTri { flags: 0, edge_types: [None, None, None] },
    ]];
    // crossing: first call crosses edge 1, second call result 0
    let calls = RefCell::new(0);
    let (ok, r, p) = v005c4a10(
        &meshes,
        TriRef { mesh: 0, tri: 0, edge: 0 },
        p6(0.0, 0.0, 0.0),
        p6(9.0, 9.0, 9.0),
        0.0,
        80.0,
        |_, _, _| {
            let mut c = calls.borrow_mut();
            *c += 1;
            if *c == 1 {
                Crossing { result: 3, edge: 1, point: p6(1.0, 1.0, 1.0) }
            } else {
                Crossing { result: 0, edge: 0, point: p6(0.0, 0.0, 0.0) }
            }
        },
        |cur| Some(TriRef { mesh: 0, tri: 1, edge: 2 }),
        |_| (p6(0.0, 0.0, 0.0), p6(1.0, 0.0, 0.0)),
        |a, _, _, _| a,
    );
    assert!(ok);
    assert_eq!(r, TriRef { mesh: 0, tri: 1, edge: 2 });
    assert_eq!(p, p6(9.0, 9.0, 9.0));
    // blocked: neighbour seam returns None
    let (ok2, r2, p2) = v005c4a10(
        &meshes,
        TriRef { mesh: 0, tri: 0, edge: 0 },
        p6(0.0, 0.0, 0.0),
        p6(9.0, 9.0, 9.0),
        0.0,
        80.0,
        |_, _, _| Crossing { result: 3, edge: 1, point: p6(2.0, 2.0, 2.0) },
        |_| None,
        |_| (p6(0.0, 0.0, 0.0), p6(1.0, 0.0, 0.0)),
        |a, _, _, _| a,
    );
    assert!(!ok2);
    assert_eq!(r2, TriRef { mesh: 0, tri: 0, edge: 1 });
    assert_eq!(p2, p6(2.0, 2.0, 2.0));
}

#[test]
fn t_d0840() {
    let reg = RefCell::new(Vec::new());
    let (outcome, point, sampled) = v005d0840(
        3,
        5,
        p6(3.0, 4.0, 0.0),
        p6(0.0, 0.0, 0.0),
        0,
        (true, 9),
        (false, 7),
        || {},
        || false,
        || None,
        |_, _| p6(0.0, 0.0, 0.0),
        |k, d| reg.borrow_mut().push((k, d)),
        || true,
        || Some(4),
        |_, a, b| {
            *a = 2;
            *b = 1;
        },
    );
    assert!(outcome.found);
    assert!(outcome.runtime_flag);
    assert_eq!(outcome.first_count, 2);
    assert_eq!(outcome.second_count, 1);
    assert_eq!(point, p6(0.0, 0.0, 0.0));
    assert!(!sampled);
    assert_eq!(*reg.borrow(), vec![((3 << 16) | 5, 5.0)]);
}

#[test]
fn t_cdf00() {
    // no projection: remaining = clamp(0 - dist) = 0; random radius = (10-2)*0*scale + 2 = 2
    let (found, radius, _) = v005cdf00(
        p6(0.0, 0.0, 0.0),
        2.0,
        10.0,
        1,
        2,
        0,
        p6(0.0, 0.0, 0.0),
        0.5,
        None,
        0,
        0,
        || 0,
        None,
        |_, _| p6(3.0, 4.0, 0.0),
        |_, _| {},
        || false,
        || None,
        |_, _, _| {},
    );
    assert!(!found);
    assert_eq!(radius, 2.0);
}

#[test]
fn t_cd600() {
    let entries = vec![
        Entry { disabled: true, form: Some(1) },
        Entry { disabled: false, form: Some(2) },
        Entry { disabled: false, form: None },
    ];
    let (flag, radius, held, _) = v005cd600(
        (0, 4, 3),
        (0, 4, 8),
        Some(&entries),
        None,
        (true, 5),
        (true, 6),
        || {},
        |_, i| if i == 3 { p6(0.0, 0.0, 0.0) } else { p6(3.0, 4.0, 0.0) },
        |_, _| {},
        || true,
        || Some(1),
        |_, _, _| {},
    );
    assert_eq!(flag, 1);
    assert_eq!(radius, 10.0);
    assert_eq!(held, vec![None, Some(2), None]);
}

fn p7(x: f32, y: f32, z: f32) -> fo3_gamebryo_core::reatk_b1_5c0000c::m07::Pt {
    fo3_gamebryo_core::reatk_b1_5c0000c::m07::Pt::new(x, y, z)
}

#[test]
fn t_d4d10() {
    let mut builder = Builder::default();
    let points = vec![p7(0.0, 0.0, 0.0), p7(1.0, 0.0, 0.0), p7(2.0, 0.0, 0.0)];
    let links = vec![
        Link { a: 1, b: 2, c: 3, vertex: 10 },
        Link { a: 4, b: 5, c: 6, vertex: 11 },
        Link { a: 7, b: 8, c: 9, vertex: 12 },
    ];
    let mut out_idx = vec![-1; 3];
    // index 0 is an endpoint: no cross gate; before = start - p0 = (0,1,0) unitized
    let built = v005d4d10(
        &mut builder,
        &points,
        &links,
        &mut out_idx,
        0,
        false,
        p7(0.0, 1.0, 0.0),
        p7(9.0, 9.0, 9.0),
        10.0,
        0.5,
        0.001,
        0.0,
        0.0,
    );
    assert!(built);
    assert_eq!(builder.negative.len(), 1);
    assert_eq!(builder.all.len(), 1);
    assert_eq!(builder.negative[0].kind, 1);
    assert_eq!(builder.negative[0].radius, 5.0);
    assert_eq!(builder.negative[0].before, p7(0.0, 1.0, 0.0));
    assert_eq!(out_idx[0], 0);
}

#[test]
fn t_d7510() {
    // one edge, endpoints 1 and 2; start at origin: diff = v1 - v2, cross with v1 - start
    let edges = vec![Handle { mesh: 0, tri: 0, edge: 0 }];
    let prior = vec![Handle { mesh: 0, tri: 0, edge: 0 }];
    let mut lp = [0i32; 4];
    let mut rp = [0i32; 4];
    let (left, right) = v005d7510(
        &edges,
        &prior,
        p7(0.0, 0.0, 0.0),
        &mut lp,
        &mut rp,
        |_, _, _| (1, 2),
        |_, v| if v == 1 { p7(0.0, 1.0, 0.0) } else { p7(1.0, 0.0, 0.0) },
        |_, _, _| Handle { mesh: 0, tri: 0, edge: 0 },
        |_, _| {},
    );
    // diff = (-1, 1, 0); cross(diff, (0,1,0)) z = -1*... x*y' - y*x' -> z = (-1)(1) - (1)(0) = -1 -> not > 0
    // so left gets l (vertex 1), right gets e (vertex 2)
    assert_eq!(left.len(), 1);
    assert_eq!(right.len(), 1);
    assert_eq!(left[0].vertex, 1);
    assert_eq!(right[0].vertex, 2);
    assert_eq!(left[0].reference_index, 0);
    assert_eq!(right[0].reference_index, 1);
}

#[test]
fn t_d5ef0() {
    let mut segments = vec![Segment {
        a: Pair { x: 1.0, y: 0.0 },
        b: Pair { x: 1.0, y: 0.0 },
        p: p7(0.0, 0.0, 0.0),
        q: p7(10.0, 0.0, 0.0),
        start_id: 1,
        mid: 0,
        end_id: 2,
    }];
    let nodes = vec![
        NodeInfo { radius: 2.0, side: 0 },
        NodeInfo { radius: 3.0, side: 1 },
    ];
    let out = v005d5ef0(
        &mut segments,
        &nodes,
        false,
        false,
        false,
        false,
        0.0,
        |_, _| 0.0,
        |id| id,
        |_| false,
        |_, _, p, q| (p, q),
        |_| 0.0,
        |a| a,
    );
    assert_eq!(out.len(), 2);
    // start offset: perp of (1,0) side 0 = (0,1,0), scaled by radius 2 then 3 -> (0,6,0); sq 36 <= 100
    assert_eq!(out[0].2, p7(0.0, 6.0, 0.0));
    // end offset: perp side 1 = (0,-1,0), scaled by radius 3 then 3 -> (0,-9,0)
    assert_eq!(out[1].2, p7(0.0, -9.0, 0.0));
}

#[test]
fn t_d81b0() {
    let tris = vec![
        DriverTri { mesh: 0, tri: 0, center_z: 10.0, cell_present: true, blocked: false, form_value: 0 },
        DriverTri { mesh: 0, tri: 1, center_z: 10.0, cell_present: true, blocked: true, form_value: 77 },
    ];
    let (outcome, _edges, use_best) = v005d81b0(
        &tris,
        4,
        0,
        Some(3),
        p7(0.0, 0.0, 0.0),
        p7(3.0, 4.0, 0.0),
        false,
        None,
        &[],
        1.0,
        2.0,
        |_, _| 0.0,
        |_, _, p, _, _| p.z,
        || {},
        |_| {},
        || {},
        || true,
        || Some(9),
        |_| {},
        || {},
        None,
        || (2, (0, 0, 0)),
        |_| {},
        |_| {},
    );
    // centre z 10 < height 0 + 50 -> both ok
    assert!(outcome.start_ok && outcome.goal_ok && outcome.both_ok_flag);
    assert!(outcome.found);
    assert!(use_best);
    assert_eq!(outcome.capacities, [4, 4, 4, 4, 6, 16]);
    assert_eq!(outcome.seed_cost, 3.75);
    assert_eq!(outcome.solution_points, vec![77]);
}

#[test]
fn t_c7ee0() {
    let groups: Vec<Vec<(f32, fo3_gamebryo_core::reatk_b1_5c0000c::m07::Pt)>> =
        vec![vec![(1.0, p7(0.0, 0.0, 0.0))], vec![], vec![]];
    let (success, events, out, first, last) = v005c7ee0(
        false,
        p7(0.0, 0.0, 0.0),
        p7(3.0, 4.0, 0.0),
        &groups,
        &[(p7(1.0, 0.0, 0.0), 5, p7(2.0, 0.0, 0.0), 6)],
        &[(true, 42)],
        0.5,
        1.0,
        p7(0.0, 0.0, 0.0),
        None,
        || {},
        || true,
        |_| {},
        || true,
        || Some(3),
        |_| {},
        |_| {},
    );
    assert!(success);
    assert_eq!(events, vec![(0, 0, 0)]);
    assert_eq!(out.len(), 2);
    assert_eq!(first.kind, 3);
    assert_eq!(last.kind, 4);
    assert_eq!(first.id, 0xffff);
}

fn p8(x: f32, y: f32, z: f32) -> fo3_gamebryo_core::reatk_b1_5c0000c::m08::Pt {
    fo3_gamebryo_core::reatk_b1_5c0000c::m08::Pt::new(x, y, z)
}

#[test]
fn t_c8f20() {
    let entries = vec![(10, 100, 1), (20, 200, 3)];
    let out = v005c8f20(&entries, 20, None, |a, b| a == b);
    assert!(out.found);
    // set object, apply settings, update, erase; then scope-end release: refs 3+1-1 = 3, no destroy
    assert_eq!(out.events, vec![2, 3, 4, 5]);
    assert_eq!(out.current, Some((200, 4)));
    let miss = v005c8f20(&entries, 99, None, |a, b| a == b);
    assert!(!miss.found);
    assert!(miss.events.is_empty());
}

#[test]
fn t_d0a80() {
    let (point, flag, f) = v005d0a80(
        (2, 7),
        None,
        p8(9.0, 9.0, 9.0),
        p8(0.0, 0.0, 0.0),
        p8(5.0, 5.0, 5.0),
        1.5,
        0,
        |_, _| p8(3.0, 4.0, 0.0),
        |_, _| {},
        |_| 0,
        || 0,
        |_| {},
    );
    assert_eq!(point, p8(5.0, 5.0, 5.0));
    assert_eq!(flag, 0);
    assert_eq!(f, 1.5);
    // nonzero check -> finish seam + default point
    let (point2, _, _) = v005d0a80(
        (2, 7),
        Some((3, 1)),
        p8(9.0, 9.0, 9.0),
        p8(0.0, 0.0, 0.0),
        p8(5.0, 5.0, 5.0),
        1.5,
        0,
        |_, _| p8(3.0, 4.0, 0.0),
        |_, _| {},
        |_| 0,
        || 8,
        |_| {},
    );
    assert_eq!(point2, p8(9.0, 9.0, 9.0));
}

#[test]
fn t_d0f30() {
    // point straight above center: dir (0,0,10); all path checks pass; height 5
    let (ok, result, origin, _axis) = v005d0f30(
        p8(0.0, 0.0, 10.0),
        p8(0.0, 0.0, 0.0),
        1,
        2,
        10.0,
        2.0,
        0.0,
        p8(0.0, 0.0, 1.0),
        |_, _, _, _| true,
        |_, _| Some(3),
        |_, _| 5.0,
    );
    assert!(ok);
    // mid = center + dir * (10/10) = (0,0,10); z += 5
    assert_eq!(result, Some(p8(0.0, 0.0, 15.0)));
    // origin = center + dir * (12/10) = (0,0,12)
    assert_eq!(origin, p8(0.0, 0.0, 12.0));
    // failing first path check
    let (ok2, _, _, _) = v005d0f30(
        p8(0.0, 0.0, 10.0),
        p8(0.0, 0.0, 0.0),
        1,
        2,
        10.0,
        2.0,
        0.0,
        p8(0.0, 0.0, 1.0),
        |_, _, _, _| false,
        |_, _| Some(3),
        |_, _| 5.0,
    );
    assert!(!ok2);
}

#[test]
fn t_c1a20() {
    // single triangle, all edges boundary: each vertex gets 2 boundary records
    let vertices = vec![p8(0.0, 0.0, 0.0), p8(10.0, 0.0, 0.0), p8(0.0, 10.0, 0.0)];
    let triangles = vec![GridTri { vertex: [0, 1, 2], neighbor: [0xffff, 0xffff, 0xffff], flags: 0 }];
    let (map, closest, count) = v005c1a20(
        &vertices,
        &triangles,
        |_, e| match e {
            0 => (0, 1),
            1 => (1, 2),
            _ => (2, 0),
        },
        |_| p8(0.0, 0.0, 0.0),
    );
    assert_eq!(count, 3);
    // every vertex: the direction test fails (cross z = +0.707 or +1 with the dot/cross gates),
    // and boundary_count == 2 is not the single-boundary exception -> nothing is inserted
    assert_eq!(map.len(), 0);
    assert_eq!(closest.len(), 1);
    assert_eq!(closest[0], 0xffff);
}

fn p9(x: f32, y: f32, z: f32) -> fo3_gamebryo_core::reatk_b1_5c0000c::m09::Pt {
    fo3_gamebryo_core::reatk_b1_5c0000c::m09::Pt::new(x, y, z)
}

#[test]
fn t_d91a0() {
    let tris = vec![InfoTri { flags: 1, edges: [0, 0, 0], preferred: false }];
    let state = v005d91a0(
        42,
        false,
        false,
        &tris,
        &[true],
        &[7],
        &vec![true; 8],
        &vec![false; 8],
        &[p9(0.0, 0.0, 0.0), p9(3.0, 3.0, 3.0)],
        &[11, 12],
        p9(0.0, 0.0, 0.0),
        || 99,
        || None,
        || (0, 0),
        |_, _| 0,
    );
    assert_eq!(state.navmesh_id, 42);
    assert_eq!(state.parent_space_id, 99);
    assert_eq!(state.connected, vec![7]);
    assert_eq!(state.doors, vec![11, 12]);
    assert_eq!(state.position, p9(1.5, 1.5, 1.5));
    assert_eq!(state.stored, 0.0);
    assert_eq!(state.pathing_flags, 0);
}

#[test]
fn t_da410() {
    let chunks = vec![
        Chunk { tag: 0x5245_564e, size_field: 4, payload: vec![3, 0, 0, 0] },
        Chunk {
            tag: 0x494d_564e,
            size_field: 4,
            payload: vec![9, 0, 0, 0],
        },
    ];
    let out = v005da410(
        vec![],
        false,
        false,
        false,
        &chunks,
        |d| d,
        || 0x38,
        || {},
        || {},
        |_| {},
        |id| id,
        |_, _| {},
        |payload, _| LoadInfo {
            id: u32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]]),
            location: None,
            connected: vec![],
            preferred: vec![],
            doors: vec![],
        },
        |_, _| {},
    );
    assert!(out.ok);
    assert_eq!(out.version, 3);
    assert!(out.old_version);
    assert_eq!(out.infos.len(), 1);
    assert_eq!(out.infos[0].id, 9);
    assert_eq!(out.capacity, 0x9b0);
    // bad header -> false
    let bad = v005da410(
        vec![],
        false,
        false,
        false,
        &chunks,
        |d| d,
        || 0x37,
        || {},
        || {},
        |_| {},
        |id| id,
        |_, _| {},
        |_, _| LoadInfo { id: 0, location: None, connected: vec![], preferred: vec![], doors: vec![] },
        |_, _| {},
    );
    assert!(!bad.ok);
}

#[test]
fn t_da8c0() {
    let infos = vec![
        SweepInfo {
            id: 1,
            registered: true,
            has_parent_space: false,
            has_world_space: false,
            has_mesh: false,
            mesh_deleted: false,
            adjacent: vec![],
            preferred: vec![],
            connected_doors: vec![],
            edge_portals: vec![],
            door_portals: vec![],
        },
        SweepInfo {
            id: 2,
            registered: true,
            has_parent_space: true,
            has_world_space: false,
            has_mesh: true,
            mesh_deleted: false,
            adjacent: vec![None],
            preferred: vec![],
            connected_doors: vec![],
            edge_portals: vec![],
            door_portals: vec![],
        },
    ];
    let out = v005da8c0(&infos, |_| vec![], |_, _| 1, |_| {}, |_| {});
    assert_eq!(out.removed, vec![1]);
    // info 2: the None adjacency logs code 4 and is erased
    assert!(out.logs.contains(&(4, 2, 0)));
    assert_eq!(out.cleaned[1].0.len(), 0);
}

#[test]
fn t_c08a0() {
    // identity rotation, one cell, triangle overlapping via the first height seam
    let obstacle = Obstacle {
        world_min: p9(0.0, 0.0, 0.0),
        world_max: p9(10.0, 10.0, 10.0),
        local_min: p9(0.0, 0.0, 0.0),
        local_max: p9(10.0, 10.0, 10.0),
        translation: p9(0.0, 0.0, 0.0),
        rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    };
    let triangles = vec![OverlapTri { indices: [0, 1, 2], flags: 0 }];
    let vertices = vec![p9(0.0, 0.0, 0.0), p9(1.0, 0.0, 0.0), p9(0.0, 1.0, 0.0)];
    let cells = vec![vec![0u16]];
    let result = v005c08a0(
        1,
        100.0,
        100.0,
        p9(0.0, 0.0, 0.0),
        &cells,
        &obstacle,
        p9(0.0, 0.0, 0.0),
        &triangles,
        &vertices,
        |_, _, _, _| true,
        |_, _, _| true,
        |_, _| false,
        |_, _, _, _| false,
        |_| p9(0.0, 0.0, 0.0),
    );
    assert_eq!(result, vec![0]);
    // flag 0x20 skips
    let triangles2 = vec![OverlapTri { indices: [0, 1, 2], flags: 0x20 }];
    let result2 = v005c08a0(
        1,
        100.0,
        100.0,
        p9(0.0, 0.0, 0.0),
        &cells,
        &obstacle,
        p9(0.0, 0.0, 0.0),
        &triangles2,
        &vertices,
        |_, _, _, _| true,
        |_, _, _| true,
        |_, _| false,
        |_, _, _, _| false,
        |_| p9(0.0, 0.0, 0.0),
    );
    assert!(result2.is_empty());
}
