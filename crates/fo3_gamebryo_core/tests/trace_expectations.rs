use fo3_gamebryo_core::reatk_b1_5c0000d::m01::*;
use fo3_gamebryo_core::reatk_b1_5c0000d::m02::*;
use fo3_gamebryo_core::reatk_b1_5c0000d::m03::*;
use fo3_gamebryo_core::reatk_b1_5c0000d::m04::{Loc, PovInput, SineCos, Tangent, Pt, DIR_CCW, DIR_CW};
use fo3_gamebryo_core::reatk_b1_5c0000d::m04::v005d66a0;
use fo3_gamebryo_core::reatk_b1_5c0000d::m05::{build_mesh, CoverStyle, MeshIn, TriIn};
use fo3_gamebryo_core::reatk_b1_5c0000d::m05::Pt as Pt5;
use fo3_gamebryo_core::reatk_b1_5c0000d::m06::v005c9bf0;

#[test]
fn cc4f0_event_order() {
    let mut ev = Vec::new();
    v005cc4f0(111, 222, &mut ev);
    assert_eq!(ev, vec!["set_table:111", "destroy_map", "set_table:222", "destroy_lock"]);
}

fn node(score: f32) -> SearchNode { SearchNode { score, parent: None, prev: None, next: None } }

#[test]
fn cc9d0_empty_pop() {
    let mut nodes = [node(1.0)];
    let out = v005cc9d0(&mut nodes, false, || None, || None, |_| false, |_, _| {}, |_| {}, || {});
    assert_eq!(out, StepOutcome { found: None, best: None, restored_current: None });
}

#[test]
fn cc9d0_goal_returns_immediately() {
    let mut nodes = [node(3.0), node(1.0)];
    let mut pops = vec![Some(1usize)].into_iter();
    let out = v005cc9d0(&mut nodes, false, || Some(0), || pops.next().flatten(), |_| true, |_, _| {}, |_| {}, || {});
    assert_eq!(out.found, Some(0));
    assert_eq!(out.best, Some(0));
}

#[test]
fn cc9d0_best_tracks_strictly_lower_and_restores() {
    // node0 expands to node1 (score 0.5 < 3): best becomes 1; then node1 pops,
    // expands to nothing; pop empty -> restored = 1, found None.
    let mut nodes = [node(3.0), node(0.5)];
    let mut pops = vec![Some(1usize), None].into_iter();
    let out = v005cc9d0(
        &mut nodes, false,
        || Some(0),
        || pops.next().flatten(),
        |_| false,
        |cur, list| { if cur == 0 { list.push(1); } },
        |_| {},
        || {},
    );
    assert_eq!(out.found, None);
    assert_eq!(out.best, Some(1));
    assert_eq!(out.restored_current, Some(1));
    assert_eq!(nodes[1].parent, Some(0));
}

#[test]
fn cc9d0_parent_cycle_returns_zero_after_unlink() {
    // node1's parent is node0; node0 expands to node1 -> early return None,
    // and node1's parent is NOT overwritten before the return.
    let mut nodes = [node(1.0), node(2.0)];
    nodes[0].parent = None;
    nodes[1].parent = Some(0);
    // current is node1? Original check: current->parent == neighbour.
    // Set current = node whose parent is the neighbour: use first pop = 1,
    // neighbour = 0, nodes[1].parent == Some(0) -> early return.
    let out = v005cc9d0(
        &mut nodes, false,
        || Some(1),
        || None,
        |_| false,
        |_, list| list.push(0),
        |_| {},
        || {},
    );
    assert_eq!(out.found, None);
    assert_eq!(nodes[0].parent, None);
}

#[test]
fn cc9d0_yield_every_50() {
    let mut nodes: Vec<SearchNode> = (0..60).map(|_| node(1.0)).collect();
    let mut queue: Vec<Option<usize>> = (1..60).map(Some).collect();
    queue.push(None);
    let mut q = queue.into_iter();
    let mut sleeps = 0;
    let out = v005cc9d0(
        &mut nodes, true,
        || Some(0),
        || q.next().flatten(),
        |_| false,
        |_, _| {},
        |_| {},
        || sleeps += 1,
    );
    assert_eq!(out.found, None);
    assert_eq!(sleeps, 1); // 60 iterations: one reset at 50
}

#[test]
fn cdad0_below_threshold_short_circuits() {
    let mut called = false;
    let r = v005cdad0(P3 { x: 0.0, y: 0.0, z: 0.0 }, P3 { x: 3.0, y: 4.0, z: 0.0 }, 10.0,
        |_| { called = true; true }, None);
    assert!(!r && !called); // planar dist 5 < 10
}

#[test]
fn cdad0_check_and_probe_paths() {
    let p = P3 { x: 0.0, y: 0.0, z: 0.0 };
    let s = P3 { x: 3.0, y: 4.0, z: 0.0 };
    assert!(!v005cdad0(p, s, 5.0, |_| false, None)); // dist == threshold: not <, check fails
    assert!(v005cdad0(p, s, 5.0, |_| true, None));
    let mut below = |_: P3| false;
    assert!(!v005cdad0(p, s, 5.0, |_| true, Some(&mut below)));
    let mut below2 = |_: P3| true;
    assert!(v005cdad0(p, s, 5.0, |_| true, Some(&mut below2)));
}

fn req() -> Request {
    Request { max_distance: 0.0, destination: Pt3 { x: 0.0, y: 0.0, z: 0.0 }, no_doors: false,
        ignore_locks: false, radius: 0.0, allow_crouch: true, prefer_crouch: false,
        use_direction: false, has_avoid: false, source_id: 7 }
}
fn adj() -> Adj {
    Adj { mesh: 2, tri: 5, edge: 0, flags: TriFlags(0), center: Pt3 { x: 3.0, y: 4.0, z: 0.0 },
        edge_type: None, door_form: None, static_weights: None,
        edge_a: Pt3 { x: 0.0, y: 0.0, z: 0.0 }, edge_b: Pt3 { x: 512.0, y: 0.0, z: 0.0 } }
}

#[test]
fn ccc70_base_cost_and_kept_code() {
    let mut costs = Vec::new();
    let mut conns = Vec::new();
    let ok = v005ccc70(1, 2, TriFlags(0), Pt3 { x: 0.0, y: 0.0, z: 0.0 }, 10.0, &req(), None, &[],
        100.0, 1.0, Pt3 { x: 0.0, y: 0.0, z: 0.0 }, Pt3 { x: 0.0, y: 0.0, z: 0.0 },
        |_| 0, |e| if e == 0 { Some(adj()) } else { None },
        |_, _| None, |_| 0.0, |_| 0.0,
        |_, c| { costs.push(c); (2, 99) }, |_, _, _| {}, &mut conns);
    assert!(ok);
    // planar 5, width 512 -> narrow 0 -> *0.5 = 2.5, + cur 10 = 12.5
    assert_eq!(costs, vec![12.5]);
    assert!(conns.is_empty());
}

#[test]
fn ccc70_created_fallthrough_adds_connection() {
    let mut conns = Vec::new();
    let mut inits = Vec::new();
    v005ccc70(1, 2, TriFlags(0), Pt3 { x: 0.0, y: 0.0, z: 0.0 }, 0.0, &req(), None, &[],
        100.0, 1.0, Pt3 { x: 0.0, y: 0.0, z: 0.0 }, Pt3 { x: 0.0, y: 0.0, z: 0.0 },
        |_| 0, |e| if e == 0 { Some(adj()) } else { None },
        |_, _| None, |_| 0.0, |_| 0.0,
        |_, _| (0, 42), |id, m, t| inits.push((id, m, t)), &mut conns);
    assert_eq!(inits, vec![(42, 2, 5)]);
    assert_eq!(conns, vec![(42, 1, 2, 0)]);
}

#[test]
fn ccc70_portal_gate_and_type1_skip() {
    let mut lookups = 0;
    let mut conns = Vec::new();
    // edge0: portal 9 not in allowed [1] -> skip. edge1: type 1 -> skip. edge2: none.
    v005ccc70(1, 2, TriFlags(0b001), Pt3 { x: 0.0, y: 0.0, z: 0.0 }, 0.0, &req(), Some(&[1]), &[],
        100.0, 1.0, Pt3 { x: 0.0, y: 0.0, z: 0.0 }, Pt3 { x: 0.0, y: 0.0, z: 0.0 },
        |_| 9,
        |e| match e { 0 => Some(adj()), 1 => Some(Adj { edge_type: Some(1), ..adj() }), _ => None },
        |_, _| None, |_| 0.0, |_| 0.0,
        |_, _| { lookups += 1; (2, 0) }, |_, _, _| {}, &mut conns);
    assert_eq!(lookups, 0);
}

#[test]
fn ccc70_door_factor_100_and_locked_skip() {
    let door_adj = Adj { flags: TriFlags(1 << 12), door_form: Some(77), ..adj() };
    let mut costs = Vec::new();
    let mut conns = Vec::new();
    v005ccc70(1, 2, TriFlags(0), Pt3 { x: 0.0, y: 0.0, z: 0.0 }, 0.0, &req(), None, &[],
        100.0, 1.0, Pt3 { x: 0.0, y: 0.0, z: 0.0 }, Pt3 { x: 0.0, y: 0.0, z: 0.0 },
        |_| 0, |e| if e == 0 { Some(door_adj) } else { None },
        |_, _| Some(DoorInfo { locked: false, access_ok: true, base_is_openable: true }),
        |_| 0.0, |_| 0.0, |_, c| { costs.push(c); (2, 0) }, |_, _, _| {}, &mut conns);
    assert_eq!(costs, vec![250.0]); // 2.5 * 100
    let mut costs2 = Vec::new();
    v005ccc70(1, 2, TriFlags(0), Pt3 { x: 0.0, y: 0.0, z: 0.0 }, 0.0, &req(), None, &[],
        100.0, 1.0, Pt3 { x: 0.0, y: 0.0, z: 0.0 }, Pt3 { x: 0.0, y: 0.0, z: 0.0 },
        |_| 0, |e| if e == 0 { Some(door_adj) } else { None },
        |_, _| Some(DoorInfo { locked: true, access_ok: true, base_is_openable: true }),
        |_| 0.0, |_| 0.0, |_, c| { costs2.push(c); (2, 0) }, |_, _, _| {}, &mut conns);
    assert!(costs2.is_empty());
}

#[test]
fn wrap_range_behaviour() {
    let mut v = 4.0f32; wrap_range(&mut v, -3.14159274, 3.14159274); assert!((v - (4.0 - 2.0 * 3.14159274)).abs() < 1e-5);
    let mut v2 = 1.0f32; wrap_range(&mut v2, -3.14159274, 3.14159274); assert_eq!(v2, 1.0);
    let mut v3 = 9.0f32; wrap_range(&mut v3, 5.0, 5.0); assert_eq!(v3, 9.0); // upper !> lower: untouched
}

fn pov_input() -> PovInput {
    PovInput { pov_id: 10, current_avoid_id: 20, prev: None, underwater: false,
        current_center: Pt { x: 0.0, y: 0.0, z: 0.0 }, current_radius: 2.0, current_dir: DIR_CCW,
        current_type: 0, pov_center: Pt { x: 10.0, y: 0.0, z: 0.0 }, pov_radius: 2.0, pov_type: 2,
        pov_weight: 1.0, node_cost: 3.0, pov_key_base: 100, first_mesh: 1, first_tri: 4,
        path_start: Pt { x: 0.0, y: 0.0, z: 0.0 },
        incoming_end_point: Loc { mesh: 1, tri: 4, edge: 0, pos: Pt { x: 0.0, y: 0.0, z: 0.0 } },
        incoming_end_angle: SineCos { cos: 1.0, sin: 0.0 } }
}
fn tan(dir: i32) -> Tangent { Tangent { dir, start: SineCos { cos: 1.0, sin: 0.0 }, end: SineCos { cos: 0.0, sin: 1.0 } } }
fn loc() -> Loc { Loc { mesh: 1, tri: 4, edge: 0, pos: Pt { x: 1.0, y: 0.0, z: 0.0 } } }

#[test]
fn d66a0_identity_and_height_early_true() {
    let mut conns = Vec::new();
    let mut inp = pov_input(); inp.pov_id = 20;
    assert!(v005d66a0(&inp, || vec![tan(0)], |_, _, _| 0.0, |_| Some(loc()), |_, _, _, _| Some((loc(), 0.0)),
        |_| true, |_, _| Some(1.0), |_| 0.0, |_| 0.0, |_| 0.0, |_, _| (2, 0), |_, _| {}, &mut conns));
    let mut inp2 = pov_input(); inp2.pov_center.z = 100.0; // height^2 >> xy^2 * 1.44
    assert!(v005d66a0(&inp2, || vec![tan(0)], |_, _, _| 0.0, |_| Some(loc()), |_, _, _, _| Some((loc(), 0.0)),
        |_| true, |_, _| Some(1.0), |_| 0.0, |_| 0.0, |_| 0.0, |_, _| (2, 0), |_, _| {}, &mut conns));
    assert!(conns.is_empty());
}

#[test]
fn d66a0_zero_tangents_and_type_filter() {
    let mut conns = Vec::new();
    assert!(v005d66a0(&pov_input(), || vec![], |_, _, _| 0.0, |_| Some(loc()), |_, _, _, _| Some((loc(), 0.0)),
        |_| true, |_, _| Some(1.0), |_| 0.0, |_| 0.0, |_| 0.0, |_, _| (2, 0), |_, _| {}, &mut conns));
    let mut inp = pov_input(); inp.pov_type = 0; // CW skipped -> tested 0 -> true
    assert!(v005d66a0(&inp, || vec![tan(DIR_CW)], |_, _, _| 0.0, |_| Some(loc()), |_, _, _, _| Some((loc(), 0.0)),
        |_| true, |_, _| Some(1.0), |_| 0.0, |_| 0.0, |_| 0.0, |_, _| (2, 0), |_, _| {}, &mut conns));
}

#[test]
fn d66a0_entry_failure_counts_and_success_connects() {
    let mut conns = Vec::new();
    let fail = v005d66a0(&pov_input(), || vec![tan(DIR_CCW)], |_, _, _| 0.0, |_| Some(loc()),
        |_, _, _, _| None, |_| true, |_, _| Some(1.0), |_| 0.0, |_| 0.0, |_| 0.0, |_, _| (2, 0), |_, _| {}, &mut conns);
    assert!(!fail); // tested 1, failed 1
    let mut costs = Vec::new();
    let ok = v005d66a0(&pov_input(), || vec![tan(DIR_CCW)], |_, _, _| 0.0, |_| Some(loc()),
        |_, _, _, _| Some((loc(), 0.5)), |_| true, |_, _| Some(2.0), |_| 0.0, |_| -1.0, |_| 0.0,
        |_, c| { costs.push(c); (1, 55) }, |_, _| {}, &mut conns);
    assert!(ok);
    assert_eq!(conns.len(), 1);
    // discount 0.5*0.9=0.45 (clamped), cost = 3 + 2*1*(1-0.45) = 4.1 (no prev: no arc term)
    assert!((costs[0] - 4.1).abs() < 1e-5);
}

fn tri() -> TriIn {
    TriIn { verts: [0, 1, 2], neighbors: [0xffff, 0xffff, 0xffff], flag20: false,
        extra: [false; 3], color: 0, cover: [(0, false, false); 3], peer: [None, None, None] }
}
fn mesh() -> MeshIn {
    MeshIn { vertices: vec![Pt5 { x: 0.0, y: 0.0, z: 0.0 }, Pt5 { x: 1.0, y: 0.0, z: 0.0 }, Pt5 { x: 0.0, y: 1.0, z: 0.0 }],
        tris: vec![tri()], disabled: false }
}
const STYLE: CoverStyle = CoverStyle { main_extent: 1.0, side_extent: 2.0, side_raise: 0.5, dir_scale: 3.0 };

#[test]
fn c9bf0_per_mesh_edges_and_cover_colours() {
    let out = build_mesh(&mesh(), false, false, STYLE, |_| 7.0);
    assert_eq!(out.indices, vec![0, 1, 2]);
    assert_eq!(out.tri_colors, vec![0, 0, 0]);
    // all neighbours 0xffff and > tri 0: 3 edges, cover 0 -> colour 6
    assert_eq!(out.edges.len(), 3);
    assert!(out.edges.iter().all(|e| e.2 == 6 && e.3 == 6));
}

#[test]
fn c9bf0_disabled_and_coloured() {
    let mut m = mesh(); m.disabled = true;
    let out = build_mesh(&m, false, false, STYLE, |_| 7.0);
    assert_eq!(out.tri_colors, vec![10, 10, 10]);
    assert_eq!(out.indices, vec![0, 1, 2]);
    let mut m2 = mesh(); m2.tris[0].color = 4;
    let out2 = build_mesh(&m2, false, false, STYLE, |_| 7.0);
    assert_eq!(out2.indices, vec![3, 4, 5]);
    assert_eq!(out2.tri_vertices.len(), 6);
    assert_eq!(out2.tri_colors[3], 4);
}

#[test]
fn c9bf0_flag20_skips_triangle() {
    let mut m = mesh(); m.tris[0].flag20 = true;
    let out = build_mesh(&m, false, false, STYLE, |_| 7.0);
    assert!(out.indices.is_empty() && out.edges.is_empty());
}

#[test]
fn c9bf0_assembly_gates() {
    let mut ev = Vec::new();
    v005c9bf0(false, Some(vec![mesh()]), false, true, false, false, STYLE, &[], |_| 7.0, &mut ev);
    assert!(ev.is_empty());
    v005c9bf0(true, Some(vec![mesh()]), true, true, false, false, STYLE, &[], |_| 7.0, &mut ev);
    assert_eq!(ev, vec!["map_lookup"]);
    let mut ev2 = Vec::new();
    v005c9bf0(true, Some(vec![mesh()]), false, true, false, false, STYLE, &[], |_| 7.0, &mut ev2);
    assert_eq!(ev2[0], "map_lookup");
    assert_eq!(ev2[1], "create_node:2");
    assert_eq!(ev2[ev2.len() - 2], "root_update:0:false:false");
    assert_eq!(ev2[ev2.len() - 1], "root_update2");
    assert!(ev2.contains(&"attach:lines".to_string()));
    assert!(ev2.contains(&"attach:triangles".to_string()));
    assert!(!ev2.contains(&"attach:connections".to_string()));
}
