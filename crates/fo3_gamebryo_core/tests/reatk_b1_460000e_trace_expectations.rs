use fo3_gamebryo_core::reatk_b1_460000e::m01::*;
use fo3_gamebryo_core::reatk_b1_460000e::m03::*;
use fo3_gamebryo_core::reatk_b1_460000e::m04::*;
use fo3_gamebryo_core::reatk_b1_460000e::m05::*;
use fo3_gamebryo_core::reatk_b1_460000e::m07::*;
use fo3_gamebryo_core::reatk_b1_460000e::m09::*;

#[test]
fn unitize_threshold_and_scale() {
    let mut v = Vec3::new(3.0, 4.0, 0.0);
    v.unitize();
    assert!((v.x - 0.6).abs() < 1e-6 && (v.y - 0.8).abs() < 1e-6);
    let mut tiny = Vec3::new(1e-7, 0.0, 0.0);
    tiny.unitize();
    assert_eq!(tiny, Vec3::new(0.0, 0.0, 0.0));
}

#[test]
fn camera_calc_values() {
    // direction (0,0,2) unitizes to (0,0,1), scaled by 50, origin = pos + dir
    let rot = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let c = compute_camera(Vec3::new(0.0, 0.0, 2.0), Vec3::new(1.0, 2.0, 3.0), 0.0, rot, 10.0, 6.0, 2.0, 100.0);
    assert_eq!(c.origin, Vec3::new(1.0, 2.0, 53.0));
    assert_eq!(c.far, 150.0);
    assert_eq!(c.width, 2.5); // (10/2)*(1/2)
    assert_eq!(c.height, 1.5);
    assert_eq!(c.left, -2.5);
    assert_eq!(c.top, 1.5);
    assert_eq!(c.near, 0.1);
}

#[test]
fn dtor_order() {
    let mut log = Vec::new();
    destroy_bbc0(&mut log);
    assert_eq!(log, vec!["clear_a", "clear_b", "free_data"]);
}

#[test]
fn decal_gate_max_and_names() {
    let mut st = DecalGate { count: 5, max: 5, debug: false, lod_global: false, uc_flag: 0, created: Vec::new(), added: Vec::new() };
    let req = Request::default();
    assert!(!process_request(&mut st, &mut req.clone()));
    // name prefix short-circuit returns true without counting
    let mut st2 = DecalGate { count: 0, max: 5, debug: false, lod_global: false, uc_flag: 0, created: Vec::new(), added: Vec::new() };
    let mut r2 = Request::default();
    r2.node = Some(NodeInfo { name: Some("Bip01 Neck".into()), ..Default::default() });
    assert!(process_request(&mut st2, &mut r2));
    assert_eq!(st2.count, 0);
}

#[test]
fn decal_gate_overlap_rejects() {
    let mut st = DecalGate { count: 0, max: 10, debug: false, lod_global: false, uc_flag: 0, created: Vec::new(), added: Vec::new() };
    let mut parent = ParentInfo::default();
    parent.children = vec![NodeInfo { is_kind_b: true, targets: vec![Target { pos: [0.0, 0.0, 0.0], radius: 1.0 }], ..Default::default() }];
    let mut req = Request { dist_scale: 1.0, width: 2.0, height: 1.0, pos: [0.5, 0.0, 0.0], ..Default::default() };
    req.node = Some(NodeInfo { is_kind_a: true, parent: Some(parent), ..Default::default() });
    // delta^2 sum = 0.25 <= (2+1)^2 / 1 = 9 -> return false
    assert!(!process_request(&mut st, &mut req));
    assert_eq!(st.count, 0);
}

#[test]
fn bounds_first_vertex_and_extremes() {
    let verts = vec![Vec3::new(1.0, 2.0, 3.0), Vec3::new(-1.0, 5.0, 0.0), Vec3::new(4.0, -2.0, 3.0)];
    let b = compute_bounds(&verts);
    assert_eq!(b.min, Vec3::new(-1.0, -2.0, 0.0));
    assert_eq!(b.max, Vec3::new(4.0, 5.0, 3.0));
    assert_eq!(b.half, Vec3::new(2.5, 3.5, 1.5));
    // center offset = max - half
    assert_eq!(b.center_offset, Vec3::new(1.5, 1.5, 1.5));
}

#[test]
fn grid_positions_and_no_cells_branch() {
    let mut g = GridState::default();
    g.global_present = true;
    g.dim = 2;
    g.renderer_present = true;
    // all cells empty -> no property, positions advance, no_cells stays false (source sets noCells=false in !property branch)
    let cells = vec![vec![None, None], vec![None, None]];
    let out = build_grid(&mut g, &cells);
    // source: !property branch sets noCells=false but noTextures stays true -> NoTextures branch
    assert_eq!(out.branch, GridBranch::NoTextures);
    assert!(out.strips.is_empty());
    // dim 0 -> early texture clear branch
    let mut g2 = GridState::default();
    g2.global_present = true;
    g2.dim = 0;
    g2.renderer_present = true;
    let out2 = build_grid(&mut g2, &[]);
    assert_eq!(out2.branch, GridBranch::ClearedNoDim);
    // global absent -> immediate return
    let mut g3 = GridState::default();
    assert_eq!(build_grid(&mut g3, &[]).branch, GridBranch::NoGlobal);
}

#[test]
fn grid_strip_position() {
    let mut g = GridState::default();
    g.global_present = true;
    g.dim = 2;
    g.renderer_present = true;
    let cell = CellInfo { result: 1, has_texture: true, has_info: true, dirty: false };
    let cells = vec![vec![Some(cell), None], vec![None, None]];
    let out = build_grid(&mut g, &cells);
    // half = 1.0, first strip at (-1,-1,0)
    assert_eq!(out.strips, vec![Vec3::new(-1.0, -1.0, 0.0)]);
}

#[test]
fn stats_geometry_counters() {
    let mut own = [0i32; 16];
    let mut obj = StatObj::default();
    obj.kind = ObjKind::Geometry;
    obj.triangles = 10;
    obj.vertex_count = 4;
    obj.has_positions = true;
    obj.has_colors = true;
    collect_statistics(&mut own, None, &obj, false, false, &mut Vec::new());
    assert_eq!(own[6], 1);
    assert_eq!(own[7], 10);
    assert_eq!(own[9], 4 * 12 + 4 * 16);
}

#[test]
fn stats_value_node_skips_counters_0_to_3() {
    let mut own = [0i32; 16];
    let mut table = [[0i32; 16]; 1];
    for i in 0..16 { table[0][i] = 2; }
    let mut obj = StatObj::default();
    obj.kind = ObjKind::Node;
    obj.value_index = Some(0);
    obj.value_table = table.to_vec();
    obj.value_limit = 1;
    obj.global_limit = 100;
    collect_statistics(&mut own, None, &obj, false, false, &mut Vec::new());
    assert_eq!(own[0], 0);
    assert_eq!(own[4], 2);
    assert_eq!(own[15], 2);
}

#[test]
fn impact_no_parent_cell_finishes() {
    let mut s = ImpactState::default();
    s.remaining = 3;
    update_impact(&mut s, &mut Vec::new(), &mut |_, _| 0.0);
    assert!(s.finished);
}

#[test]
fn impact_color_channels() {
    let d = decal_color(0x00FF8040u32);
    assert!((d.x - 64.0 / 255.0).abs() < 1e-6);
    assert!((d.y - 128.0 / 255.0).abs() < 1e-6);
    assert!((d.z - 1.0).abs() < 1e-6);
}
