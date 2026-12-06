//! d07 のトレース期待値（本体トレースだけから実装より先に記述）。
//! 対象: 0x00473c50, 0x00466b80。
use fo3_gamebryo_core::reatk_b1_460000d::d07::*;
use fo3_gamebryo_core::reatk_b1_460000d::d07b::*;

// ---------- 0x00473c50 ----------

#[derive(Default)]
struct FaceRec {
    log: Vec<String>,
    clone_result: Option<usize>,
    bone_index: usize,
    is_scene: bool,
    parent_of_clone: Option<usize>,
    threed: Option<usize>,
}

impl FaceSeams for FaceRec {
    fn player_check(&mut self, _holder: usize) -> bool { self.log.push("player_check".into()); true }
    fn bone_index(&mut self, _ae: i32) -> usize { self.bone_index }
    fn clone_part(&mut self, _node: usize, _ae: i32, _first: bool, _pipboy: bool, _face: usize) -> Option<usize> {
        self.log.push("clone_part".into());
        self.clone_result
    }
    fn attach(&mut self, _root: usize, _node: usize, _holder: usize, _ae: i32, _face: usize) { self.log.push("attach".into()); }
    fn biped_name(&mut self, _ae: i32) -> String { "head".into() }
    fn format_name(&mut self, _fmt: usize, name: &str, editor: &str, form_id: u32) -> String {
        format!("{name}:{editor}:{form_id}")
    }
    fn set_name(&mut self, node: usize, name: &str) { self.log.push(format!("set_name:{node}:{name}")); }
    fn apply_extra(&mut self, _node: usize, _clone: usize, _ae: i32, _actor: Option<usize>) { self.log.push("apply_extra".into()); }
    fn is_scene_node(&mut self, _node: usize) -> bool { self.is_scene }
    fn node_parent(&mut self, _node: usize) -> Option<usize> { self.parent_of_clone }
    fn add_object(&mut self, parent: usize, child: usize, _b: bool) { self.log.push(format!("add_object:{parent}:{child}")); }
    fn actor_3d_simple(&mut self, _actor: usize) -> Option<usize> { self.threed }
    fn update_world(&mut self, node: usize) { self.log.push(format!("world:{node}")); }
}

fn holder() -> Holder {
    let mut objects = vec![BipedObject::default(); 8];
    objects[2] = BipedObject { parent: Some(ParentInfo { editor_id: "EDID".into(), form_id: 0x1234 }), has_animation: false, scene_object: None };
    objects[6] = BipedObject { parent: Some(ParentInfo { editor_id: "PIP".into(), form_id: 1 }), has_animation: false, scene_object: None };
    Holder {
        actor: Some(PLAYER_TOKEN),
        root: 100,
        self_token: 200,
        objects,
        bones: vec![BoneSlot { parent: Some(300) }, BoneSlot { parent: None }],
    }
}

#[test]
fn face_clone_success_attaches_to_bone() {
    let mut h = holder();
    let mut rec = FaceRec { clone_result: Some(50), bone_index: 0, is_scene: true, threed: Some(60), ..Default::default() };
    attach_face_part(&mut h, Some(10), Some(20), 2, &mut rec);
    assert!(rec.log.contains(&"set_name:50:head:EDID:4660".to_string()), "{:?}", rec.log);
    assert!(rec.log.contains(&"add_object:300:50".to_string()));
    assert_eq!(h.objects[2].scene_object, Some(50));
    assert!(rec.log.contains(&"world:60".to_string()));
    // player_check は原典どおり2回呼ばれる
    assert_eq!(rec.log.iter().filter(|l| *l == "player_check").count(), 2);
}

#[test]
fn face_clone_failure_falls_back_to_attach() {
    let mut h = holder();
    let mut rec = FaceRec { clone_result: None, bone_index: 1, is_scene: false, ..Default::default() };
    attach_face_part(&mut h, Some(10), Some(20), 2, &mut rec);
    assert!(rec.log.contains(&"attach".to_string()));
    assert_eq!(h.objects[2].scene_object, Some(20));
}

#[test]
fn face_missing_args_only_updates_3d() {
    let mut h = holder();
    let mut rec = FaceRec { threed: Some(60), ..Default::default() };
    attach_face_part(&mut h, None, Some(20), 2, &mut rec);
    assert_eq!(rec.log, vec!["world:60"]);
}

// ---------- 0x00466b80 ----------

#[derive(Default)]
struct WaterRec {
    log: Vec<String>,
    terrain: Option<usize>,
    height: f32,
    data: Option<TerrainData>,
    built: Option<TerrainData>,
    world: Option<usize>,
    world_ok: bool,
    flag: i32,
    seg_results: Vec<(i32, WPoint)>,
}

impl WaterSeams for WaterRec {
    fn terrain_id(&mut self, _cell: usize) -> Option<usize> { self.terrain }
    fn water_height(&mut self, _cell: usize) -> f32 { self.height }
    fn terrain_data(&mut self, _t: usize) -> Option<TerrainData> { self.data.clone() }
    fn terrain_build(&mut self, _t: usize, _a: i32) -> Option<TerrainData> { self.log.push("build".into()); self.built.clone() }
    fn terrain_release(&mut self, _t: usize) { self.log.push("release".into()); }
    fn world_of(&mut self, _cell: usize) -> Option<usize> { self.world }
    fn world_check(&mut self, _w: usize) -> bool { self.world_ok }
    fn point_flag(&mut self, _cell: usize, _p: &WPoint) -> i32 { self.flag }
    fn segment_plane(&mut self, _a: &WPoint, _b: &WPoint, _water: f32) -> (i32, WPoint) {
        self.seg_results.pop().unwrap_or((0, WPoint { x: 0.0, y: 0.0, z: 0.0 }))
    }
    fn find_with_comparator(&mut self, _g: &[WPoint], _p: &WPoint) -> i32 { -1 }
    fn sort_group(&mut self, side: usize, _g: &mut Vec<WPoint>, _a: bool) { self.log.push(format!("sort:{side}")); }
}

fn wp(x: f32, y: f32, z: f32) -> WPoint { WPoint { x, y, z } }

fn table_with_first(a: u16, b: u16, c: u16) -> Vec<u16> {
    let mut t = vec![0u16; 1021];
    t[0] = a;
    t[1] = b;
    t[2] = c;
    t
}

#[test]
fn water_no_terrain_returns_after_init() {
    let mut rec = WaterRec { terrain: None, ..Default::default() };
    let mut points: Option<Vec<WPoint>> = None;
    extract_water_boundaries(1, &mut points, &table_with_first(0, 0, 0), &mut rec);
    assert_eq!(points, Some(vec![]));
}

#[test]
fn water_degenerate_triangles_produce_nothing() {
    let groups = [vec![wp(1.0, 1.0, 1.0)], vec![wp(1.0, 1.0, 1.0)], vec![wp(1.0, 1.0, 1.0)], vec![wp(1.0, 1.0, 1.0)]];
    let mut rec = WaterRec {
        terrain: Some(5),
        height: 2.0,
        data: Some(TerrainData { vertices: Some(groups), height_offset: 0.0 }),
        ..Default::default()
    };
    let mut points: Option<Vec<WPoint>> = None;
    extract_water_boundaries(1, &mut points, &table_with_first(0, 0, 0), &mut rec);
    assert_eq!(points, Some(vec![]));
    assert_eq!(rec.log.iter().filter(|l| l.starts_with("sort")).count(), 4);
}

#[test]
fn water_all_coplanar_keeps_last_edge_pair() {
    let a = wp(0.0, 0.0, 0.0);
    let b = wp(10.0, 0.0, 0.0);
    let c = wp(0.0, 10.0, 0.0);
    let groups = [vec![a, b, c], vec![a, b, c], vec![a, b, c], vec![a, b, c]];
    // segment_plane は pop 順: 辺3, 辺2, 辺1 の順に消費される → 全部 -1 なら順序不問
    let mut rec = WaterRec {
        terrain: Some(5),
        height: 0.0,
        data: Some(TerrainData { vertices: Some(groups), height_offset: 0.0 }),
        seg_results: vec![(-1, a), (-1, a), (-1, a)],
        ..Default::default()
    };
    let mut points: Option<Vec<WPoint>> = None;
    extract_water_boundaries(1, &mut points, &table_with_first(0, 1, 2), &mut rec);
    assert_eq!(points, Some(vec![b, c]));
}

#[test]
fn water_missing_data_builds_and_releases() {
    let groups = [vec![wp(1.0, 1.0, 1.0)], vec![wp(1.0, 1.0, 1.0)], vec![wp(1.0, 1.0, 1.0)], vec![wp(1.0, 1.0, 1.0)]];
    let mut rec = WaterRec {
        terrain: Some(5),
        data: None,
        built: Some(TerrainData { vertices: Some(groups), height_offset: 0.0 }),
        ..Default::default()
    };
    let mut points: Option<Vec<WPoint>> = None;
    extract_water_boundaries(1, &mut points, &table_with_first(0, 0, 0), &mut rec);
    assert!(rec.log.contains(&"build".to_string()));
    assert!(rec.log.contains(&"release".to_string()));
}
