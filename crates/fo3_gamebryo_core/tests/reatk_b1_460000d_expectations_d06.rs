//! d06 のトレース期待値（本体トレースだけから実装より先に記述）。
//! 対象: 0x0046ad40, 0x00472310。
use fo3_gamebryo_core::reatk_b1_460000d::d06::*;
use fo3_gamebryo_core::reatk_b1_460000d::d06b::*;

// ---------- 0x0046ad40 ----------

#[derive(Default)]
struct DecalRec {
    log: Vec<String>,
    perf: bool,
    debug: bool,
    counters: Vec<i64>,
    count: u32,
    max: u32,
    pick_results: Vec<i32>,
    hit_obj: Option<ObjInfo>,
    hit_data: (Pt, Pt),
    owner: Option<usize>,
    owner_ok: bool,
}

impl DecalSeams for DecalRec {
    fn camera_pos(&mut self) -> Pt { Pt { x: 0.0, y: 0.0, z: 0.0 } }
    fn perf_enabled(&mut self) -> bool { self.perf }
    fn debug_enabled(&mut self) -> bool { self.debug }
    fn perf_frequency(&mut self) -> i64 { 2_000_000 }
    fn perf_counter(&mut self) -> i64 { self.counters.pop().unwrap_or(0) }
    fn perf_report(&mut self, ticks: i64, micros: f64) { self.log.push(format!("perf:{ticks}:{micros}")); }
    fn log(&mut self, msg: &str) { self.log.push(format!("log:{msg}")); }
    fn log_max(&mut self, limit: u32) { self.log.push(format!("log_max:{limit}")); }
    fn add_decal(&mut self, _req: &DecalRequest) { self.log.push("add_decal".into()); }
    fn add_skin(&mut self, _req: &DecalRequest) { self.log.push("add_skin".into()); }
    fn decal_count(&mut self) -> u32 { self.count }
    fn max_count(&mut self) -> u32 { self.max }
    fn get_3d(&mut self, _r: usize) -> Option<ObjInfo> { None }
    fn pick_size(&mut self, _h: f32, _w: f32) -> usize { 1 }
    fn create_picker(&mut self, _s: usize, _a: i32) -> usize { self.log.push("create_picker".into()); 88 }
    fn render_state(&mut self, a: i32, b: i32, _c: i32) { self.log.push(format!("render:{a}:{b}")); }
    fn picker_set_texture(&mut self, _p: usize, tex: usize) { self.log.push(format!("set_tex:{tex}")); }
    fn material_tex(&mut self, _m: usize) -> usize { 555 }
    fn picker_pick(&mut self, _p: usize, _f: &Pt, _t: &Pt, _r: f32) -> i32 { self.pick_results.pop().unwrap_or(0) }
    fn picker_hit_obj(&mut self, _p: usize, _i: i32) -> Option<ObjInfo> { self.hit_obj }
    fn picker_hit_data(&mut self, _p: usize, _i: i32) -> (Pt, Pt) { self.hit_data }
    fn get_owner(&mut self, _o: usize) -> Option<usize> { self.owner }
    fn check_owner(&mut self, _o: usize, _a: i32) -> bool { self.owner_ok }
}

fn globals() -> DecalGlobals {
    DecalGlobals { enabled_a: true, enabled_b: true, dist_limit_a: 100.0, dist_limit_b: 100.0, default_tex: 777, global_dir: Pt { x: 0.0, y: 0.0, z: 1.0 } }
}

fn geom_req() -> DecalRequest {
    let mut r = DecalRequest::default();
    r.geom = Some(GeomInfo { id: 5, app_culled: false, world_bound: Bound { center: Pt { x: 3.0, y: 4.0, z: 0.0 }, radius: 1.0 } });
    r.pos = Pt { x: 3.0, y: 4.0, z: 0.0 };
    r
}

#[test]
fn decal_type1_in_range_adds() {
    let mut mgr = DecalManager::default();
    let mut req = geom_req();
    let mut rec = DecalRec::default();
    add_decal_dispatch(&mut mgr, &mut req, 1, false, &globals(), &mut rec);
    assert_eq!(mgr.flag04, 1);
    assert!(rec.log.contains(&"add_decal".to_string()));
}

#[test]
fn decal_type1_out_of_range_skips() {
    let mut mgr = DecalManager::default();
    let mut req = geom_req();
    req.pos = Pt { x: 300.0, y: 400.0, z: 0.0 };
    let mut rec = DecalRec::default();
    add_decal_dispatch(&mut mgr, &mut req, 1, false, &globals(), &mut rec);
    assert!(!rec.log.contains(&"add_decal".to_string()));
}

#[test]
fn decal_type1_perf_report_uses_counter_diff() {
    let mut mgr = DecalManager::default();
    let mut req = geom_req();
    // counter は pop 順: end=3000, start=1000
    let mut rec = DecalRec { perf: true, counters: vec![3000, 1000], ..Default::default() };
    add_decal_dispatch(&mut mgr, &mut req, 1, false, &globals(), &mut rec);
    // dFreq = 2_000_000 * 1e-6 = 2.0 → micros = 2000/2 = 1000
    assert!(rec.log.contains(&"perf:2000:1000".to_string()), "{:?}", rec.log);
}

#[test]
fn decal_type4_sets_flag_and_adds() {
    let mut mgr = DecalManager::default();
    let mut req = geom_req();
    let mut rec = DecalRec::default();
    add_decal_dispatch(&mut mgr, &mut req, 4, false, &globals(), &mut rec);
    assert_eq!(req.flag71, 1);
    assert!(rec.log.contains(&"add_decal".to_string()));
}

#[test]
fn decal_type2_primary_adds_skin() {
    let mut mgr = DecalManager::default();
    let mut req = geom_req();
    let mut rec = DecalRec { count: 2, max: 5, ..Default::default() };
    add_decal_dispatch(&mut mgr, &mut req, 2, false, &globals(), &mut rec);
    assert!(rec.log.contains(&"add_skin".to_string()));
}

#[test]
fn decal_type2_over_limit_logs() {
    let mut mgr = DecalManager::default();
    let mut req = geom_req();
    req.geom.as_mut().unwrap().world_bound.center = Pt { x: 300.0, y: 0.0, z: 0.0 };
    let mut rec = DecalRec { count: 5, max: 5, debug: true, ..Default::default() };
    add_decal_dispatch(&mut mgr, &mut req, 2, false, &globals(), &mut rec);
    assert!(rec.log.contains(&"log_max:5".to_string()));
    assert!(!rec.log.contains(&"add_skin".to_string()));
}

#[test]
fn decal_type2_fallback_picker_hit_adds() {
    let mut mgr = DecalManager::default();
    let mut req = DecalRequest::default();
    req.dir = Pt { x: 0.0, y: 3.0, z: 0.0 };
    req.material = Some(MaterialInfo { id: 9, flags24: 1 });
    let mut g = globals();
    g.enabled_b = false;
    let hit = ObjInfo { id: 42, app_culled: false, is_geometry: None, world_bound: Bound::default() };
    let mut rec = DecalRec {
        pick_results: vec![1],
        hit_obj: Some(hit),
        hit_data: (Pt { x: 1.0, y: 1.0, z: 1.0 }, Pt { x: 0.0, y: 1.0, z: 0.0 }),
        owner: Some(7),
        owner_ok: true,
        ..Default::default()
    };
    add_decal_dispatch(&mut mgr, &mut req, 2, false, &g, &mut rec);
    assert_eq!(mgr.picker, Some(88));
    assert!(rec.log.contains(&"set_tex:555".to_string()));
    assert!(rec.log.contains(&"add_decal".to_string()));
    assert_eq!(req.geom.as_ref().unwrap().id, 42);
    // dir は正規化された法線に置き換わる
    assert_eq!((req.dir.x, req.dir.y, req.dir.z), (0.0, 1.0, 0.0));
}

#[test]
fn decal_unknown_type_does_nothing() {
    let mut mgr = DecalManager::default();
    let mut req = geom_req();
    let mut rec = DecalRec::default();
    add_decal_dispatch(&mut mgr, &mut req, 3, false, &globals(), &mut rec);
    assert!(rec.log.is_empty());
    assert_eq!(mgr.flag04, 1);
}

// ---------- 0x00472310 ----------

#[derive(Default)]
struct CleanRec {
    log: Vec<String>,
    new_path: bool,
    backpack: Option<SceneInfo>,
    special: usize,
}

impl CleanupSeams for CleanRec {
    fn release_scene(&mut self, s: usize) { self.log.push(format!("release:{s}")); }
    fn use_new_path(&mut self) -> bool { self.new_path }
    fn detach_scene_a(&mut self, s: usize) { self.log.push(format!("detach_a:{s}")); }
    fn detach_new(&mut self, s: usize) { self.log.push(format!("detach_new:{s}")); }
    fn model_path(&mut self, m: Option<usize>) -> String { format!("path:{m:?}") }
    fn registry_unload(&mut self, path: &str, _a: bool, _b: bool) { self.log.push(format!("unload:{path}")); }
    fn detach_scene_b(&mut self, s: usize) { self.log.push(format!("detach_b:{s}")); }
    fn singleton_unregister(&mut self, s: usize) { self.log.push(format!("unregister:{s}")); }
    fn notify_two(&mut self, s: usize, _a: i32, _b: i32) { self.log.push(format!("notify_two:{s}")); }
    fn on_changed(&mut self, owner: usize, s: usize) { self.log.push(format!("changed:{owner}:{s}")); }
    fn process_action(&mut self, _p: usize, a: i32) { self.log.push(format!("action:{a}")); }
    fn special_node(&mut self, _a: i32) -> usize { self.special }
    fn find_backpack(&mut self, _root: usize) -> Option<SceneInfo> { self.backpack }
}

fn entry(key: Option<usize>, scene: Option<SceneInfo>, model: Option<usize>) -> CleanEntry {
    CleanEntry { key, scene, model }
}

#[test]
fn cleanup_clears_flag_bit_and_key_group() {
    let mut st = CleanupState::default();
    st.unk7c_scene = Some(SceneInfo { id: 60, flags100: 0x10, owner18: None });
    st.unka4_field30 = Some(0b101);
    st.entries[5] = entry(Some(9), None, None);
    st.entries[2] = entry(Some(9), Some(SceneInfo { id: 61, flags100: 0, owner18: None }), Some(62));
    st.entries[3] = entry(Some(8), None, None);
    let mut rec = CleanRec::default();
    cleanup_actor(&mut st, false, &mut rec);
    assert_eq!(st.unka4_field30, Some(0b100));
    assert_eq!(st.entries[2].key, None);
    assert_eq!(st.entries[2].scene, None);
    assert_eq!(st.entries[5].key, None);
    assert_eq!(st.entries[3].key, Some(8));
    assert!(rec.log.contains(&"release:61".to_string()));
    assert!(rec.log.contains(&"detach_a:61".to_string()));
    assert!(rec.log.contains(&"unload:path:Some(62)".to_string()));
}

#[test]
fn cleanup_unk84_owner_notification() {
    let mut st = CleanupState::default();
    st.unk84 = Some(SceneInfo { id: 70, flags100: 0, owner18: Some(71) });
    st.unk80_model = Some(72);
    let mut rec = CleanRec::default();
    cleanup_actor(&mut st, false, &mut rec);
    assert!(rec.log.contains(&"detach_b:70".to_string()));
    assert!(rec.log.contains(&"unregister:70".to_string()));
    assert!(rec.log.contains(&"notify_two:70".to_string()));
    assert!(rec.log.contains(&"changed:71:70".to_string()));
    assert!(rec.log.contains(&"unload:path:Some(72)".to_string()));
    assert_eq!(st.unk84, None);
}

#[test]
fn cleanup_process_action_and_backpack() {
    let mut st = CleanupState::default();
    st.unk2b0 = ProcessInfo { check: true, field60: true, id: 80 };
    st.self_token = 1234;
    let mut rec = CleanRec {
        backpack: Some(SceneInfo { id: 90, flags100: 0, owner18: Some(91) }),
        special: 555,
        ..Default::default()
    };
    cleanup_actor(&mut st, false, &mut rec);
    assert!(rec.log.contains(&"action:0".to_string()));
    assert!(rec.log.contains(&"changed:91:90".to_string()));
    // 全域フラグが真なら action は呼ばれない
    let mut rec2 = CleanRec { special: 555, ..Default::default() };
    cleanup_actor(&mut st, true, &mut rec2);
    assert!(!rec2.log.contains(&"action:0".to_string()));
}
