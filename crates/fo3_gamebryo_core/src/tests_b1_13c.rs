use crate::g4_terrain::*;
use crate::g5_tree::*;

#[test]
fn terrain_init() {
    let mut o = TerrainOwner { enabled: true, initialized: false, entries: vec![TerrainEntry { capacity: 8, count: 3, node: None, count_bytes: 0 }], events: Vec::new(), next_node: 100, scene_updates: 0 };
    init_terrain_00613450(&mut o);
    assert_eq!(o.entries[0].count_bytes, 12);
    assert!(o.initialized);
    let mut o2 = TerrainOwner { enabled: true, initialized: true, entries: Vec::new(), events: Vec::new(), next_node: 0, scene_updates: 0 };
    init_terrain_00613450(&mut o2);
    assert!(o2.events.contains(&"refresh_all".to_string()));
    let mut o3 = TerrainOwner { enabled: false, initialized: false, entries: Vec::new(), events: Vec::new(), next_node: 0, scene_updates: 0 };
    init_terrain_00613450(&mut o3);
    assert_eq!(o3.events, vec!["scope37", "scope_restore"]);
}

#[test]
fn lod_ctor() {
    let s = construct_lod_006155c0("World", true, true, &[1, 2, 3, 640, 480, 5, 6, 7], true, false);
    assert!(s.loaded);
    assert_eq!(s.read_sizes, vec![4, 4, 4, 2, 2, 2, 2, 4]);
    assert_eq!(s.settings, Some((640, 480, 3)));
    assert_eq!(s.root_bound_radius, 1.0);
    assert_eq!(s.global_nodes_created, 2);
    let s2 = construct_lod_006155c0("World", false, false, &[0; 8], false, true);
    assert!(!s2.loaded);
    assert_eq!(s2.settings, None);
}

#[test]
fn record_create() {
    let mut r = CreateRecord { ready: true, created: false, has_resource: true, has_primary: true, owner_flags: (true, true), shapes: 0, events: Vec::new() };
    let mut counter = 0;
    create_record_00614780(&mut r, &mut counter);
    assert_eq!(counter, 1);
    assert_eq!(r.shapes, 2);
    assert!(r.created);
    assert_eq!(r.events.last().unwrap(), "detach_self");
    create_record_00614780(&mut r, &mut counter);
    assert_eq!(counter, 1);
}

#[test]
fn toggle_record_rebuild() {
    let mut r = ToggleRecord { tertiary: Some(5), secondary: None, group2: None, group: None, res3_deleted: false, res2_deleted: false, events: Vec::new() };
    toggle_record_00613a70(&mut r, false, false, &mut |_, _| Some(1), &mut |_| true);
    assert!(r.events.is_empty());
    toggle_record_00613a70(&mut r, false, true, &mut |id, flag| Some(id + flag as u32), &mut |_| true);
    assert_eq!(r.group2, Some(6));
    assert!(r.events.contains(&"activate_tertiary".to_string()));
}

#[test]
fn terrain_node_above() {
    let mut n = TerrainNode { level: 5, x: 0, y: 0, enabled: true, preserve: false, visible: 0, children_ready: 0, block: None, children: Vec::new(), has_second: false, has_third: false, has_parent: false };
    let mut seams = TerrainSeams { range_test: Box::new(|| false), preserve_flag: Box::new(|| false), children_ready: Box::new(|_, _| false), setting_value: Box::new(|| 200.0), parent_ready: Box::new(|| true), world_check: Box::new(|_| false), world_differs: Box::new(|| false), self_check: Box::new(|| false), root_flags: 0, events: Vec::new() };
    update_terrain_node_00616e70(&mut n, 3, false, false, &mut seams);
    assert_eq!(n.visible, 1);
    assert!(n.block.is_none());
}

#[test]
fn terrain_node_else_branch_lod() {
    let mut blk = BlockState { first: false, second: false, third: false, loaded: true, attached: false, lod_distance: 0.0, events: Vec::new() };
    let mut n = TerrainNode { level: 4, x: 0, y: 0, enabled: true, preserve: false, visible: 1, children_ready: 0, block: Some(blk), children: Vec::new(), has_second: false, has_third: false, has_parent: false };
    let mut seams = TerrainSeams { range_test: Box::new(|| false), preserve_flag: Box::new(|| false), children_ready: Box::new(|_, _| false), setting_value: Box::new(|| 200.0), parent_ready: Box::new(|| true), world_check: Box::new(|_| false), world_differs: Box::new(|| false), self_check: Box::new(|| false), root_flags: 0x2000, events: Vec::new() };
    update_terrain_node_00616e70(&mut n, 9, false, false, &mut seams);
    assert_eq!(n.visible, 0);
    assert_eq!(n.block.as_ref().unwrap().lod_distance, 200.0);
    assert_eq!(seams.root_flags & 0x2000, 0x2000);
}

#[test]
fn tree_build() {
    let mut counts = vec![1u32, 1].into_iter();
    let mut ev = Vec::new();
    let b = build_tree_006123e0(&mut move || counts.next().unwrap(), [4.0, 8.0, 0.0, 0.0, 1.0, 1.0], 0.0, &mut ev);
    assert_eq!(b.points.len(), 8);
    assert_eq!(b.points[4], V3 { x: 0.0, y: -2.0, z: 8.0 });
    // normals quirk: only index 0 written (normalized (0,1,1)), index 1 stays zero
    let inv = 1.0 / (2.0f32).sqrt();
    assert!((b.normals[0].y - inv).abs() < 1e-6);
    assert_eq!(b.normals[1], V3 { x: 0.0, y: 0.0, z: 0.0 });
    assert_eq!(b.indices, vec![0, 1, 2, 1, 3, 2, 4, 5, 6, 5, 7, 6]);
    assert_eq!(b.floats, vec![0.0; 8]);
}
