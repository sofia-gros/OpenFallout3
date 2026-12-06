//! Tests for module E.
use crate::measured_e::*;
use crate::measured_e2::*;
use crate::Rec;

struct Mock8330;
impl SeamD8330 for Mock8330 {
    fn adjust(&mut self, _: &mut Rec, f: u32) -> u32 { f }
    fn convert(&mut self, _: &mut Rec, v: i32) -> u32 { v as u32 }
}
fn probe() -> FormProbeE {
    FormProbeE { is_cell: false, cell_no_save: false, interior: false, is_ref: true, extra_ok: false,
        actor: None, persistent: false, is_player: false, movable: false, editor_cell: None, world: None,
        parent_cell: None, parent_interior: false, ref_world: None, grid_cell: None, pos: (0.0, 0.0) }
}
#[test]
fn t8330_extra_clears_bit20() {
    let mut m = Mock8330; let mut r = Rec::new();
    let p = probe();
    assert_eq!(adjust_flags(&mut m, &mut r, &p, 0x20), 0);
    let mut p2 = probe(); p2.is_cell = true; p2.cell_no_save = true; p2.is_ref = false;
    assert_eq!(adjust_flags(&mut m, &mut r, &p2, 0x80000000), 0);
}

struct MockCfe;
impl SeamCfef0 for MockCfe {
    fn create_ctx(&mut self, r: &mut Rec) -> u32 { r.push("mkctx".into()); 9 }
    fn lookup(&mut self, _: &mut Rec, f: u32) -> bool { f == 1 }
    fn check_existing(&mut self, _: &mut Rec, _: u32) -> bool { true }
    fn add_form(&mut self, r: &mut Rec, f: u32) { r.push(format!("add {f}")); }
    fn ctx_do(&mut self, r: &mut Rec, f: u32) { r.push(format!("do {f}")); }
    fn fill_buffer(&mut self, r: &mut Rec, f: u32, _: u32) { r.push(format!("fill {f}")); }
    fn name_of(&mut self, _: &mut Rec, _: u32) -> Option<u32> { None }
    fn try_load(&mut self, _: &mut Rec, _: u32) -> bool { true }
    fn add_current(&mut self, r: &mut Rec, f: u32) { r.push(format!("addcur {f}")); }
    fn key_test(&mut self, _: &mut Rec, _: u32) -> bool { false }
    fn ctx_op(&mut self, r: &mut Rec, f: u32, u: u32) { r.push(format!("op {f} {u}")); }
    fn classify(&mut self, _: &mut Rec, _: u32, _: u8, _: u32) -> i32 { 0 }
    fn get_aux(&mut self, _: &mut Rec, _: u32) -> u32 { 0 }
    fn reconstruct(&mut self, _: &mut Rec, _: u32) -> Option<u32> { None }
    fn check_recon(&mut self, _: &mut Rec, _: u32) -> bool { false }
    fn add2(&mut self, r: &mut Rec, v: u32, f: u32) { r.push(format!("add2 {v} {f}")); }
    fn fin(&mut self, r: &mut Rec, w: u8) { r.push(format!("fin {w}")); }
    fn destroy_map(&mut self, r: &mut Rec) { r.push("destroy".into()); }
}
#[test]
fn tcfef0_check_hit_path() {
    let mut m = MockCfe; let mut r = Rec::new();
    let entries = vec![MapEntry { form: 1, key_flags: 0, key_unk00: 0, key_name: None, key_type: 0 }];
    let ctx = rebuild_changes(&mut m, &mut r, None, &entries, 0);
    assert_eq!(ctx, 9);
    assert_eq!(r.log, vec!["mkctx", "add 1", "do 1", "fin 1", "fin 2", "destroy"]);
}

struct MockDf8 { systime: [u8; 16] }
impl SeamDf8d0 for MockDf8 {
    fn write(&mut self, r: &mut Rec, b: &[u8]) { r.push(format!("w {}", b.len())); }
    fn system_time(&mut self, _: &mut Rec) -> [u8; 16] { self.systime }
    fn local_time(&mut self, _: &mut Rec) -> [u8; 16] { [1; 16] }
    fn capture(&mut self, r: &mut Rec) { r.push("lock+capture".into()); }
    fn unlock(&mut self, r: &mut Rec) { r.push("unlock".into()); }
    fn write_image(&mut self, r: &mut Rec, w: u32, h: u32, sz: usize) { r.push(format!("img {w} {h} {sz}")); }
    fn delete_image(&mut self, r: &mut Rec) { r.push("delimg".into()); }
    fn log(&mut self, r: &mut Rec, l: u32) { r.push(format!("log {l}")); }
}
#[test]
fn tdf8d0_quick_save_zero_number() {
    let mut m = MockDf8 { systime: [2; 16] };
    let mut r = Rec::new();
    let mut st = HeaderState { version: 9, revision: 9, unk80: 9, unka8: 0, unk8c: 5 };
    let a = HeaderArgs { magic: "FO3SAVEGAME".into(), player_name: "Hero".into(), level: 3,
        location: Some("Megaton".into()), cell_name: None, elapsed_a: 43200.0, elapsed_b: 10, divisor: 86400.0,
        ticks: 12345, image: None, filename: Some("quicksave1".into()), quick_a: "quick".into(), quick_b: "auto".into(), next_save: 8, has_log: true };
    write_header_stream(&mut m, &mut r, &mut st, &a);
    assert_eq!(st.unka8, 125);
    assert_eq!(st.unk8c, 5); // quick -> no increment
    // length = 5 (name+1) + 8 (place+1) + 0 + 36 = 49
    assert!(r.log.contains(&"log 49".to_string()), "{:?}", r.log);
}

struct MockCe8 { tell_v: u32 }
impl SeamCe8a0 for MockCe8 {
    fn get_names(&mut self, r: &mut Rec) { r.push("names".into()); }
    fn log(&mut self, r: &mut Rec, k: u8) { r.push(format!("log {k}")); }
    fn write_version(&mut self, r: &mut Rec) { r.push("ver".into()); }
    fn call_a(&mut self, r: &mut Rec) { r.push("call_a".into()); }
    fn tell(&mut self, _: &mut Rec) -> u32 { self.tell_v }
    fn write_header_placeholder(&mut self, r: &mut Rec) { r.push("placeholder".into()); }
    fn section(&mut self, r: &mut Rec, a: i32, b: i32) -> u32 { r.push(format!("section {a} {b}")); 33 }
    fn write_change(&mut self, r: &mut Rec, f: u32, fl: u32) { r.push(format!("wchange {f} {fl}")); }
    fn buffer_header(&mut self, r: &mut Rec, f: u32, fl: u32) { r.push(format!("bhdr {f} {fl}")); }
    fn find_changes(&mut self, r: &mut Rec, f: u32) { r.push(format!("find {f}")); }
    fn add_flags(&mut self, r: &mut Rec, f: u32, a: u32) { r.push(format!("addf {f} {a:x}")); }
    fn remove_flags(&mut self, _: &mut Rec, _: u32, _: u32) -> bool { false }
    fn save_initial(&mut self, r: &mut Rec, f: u32, fl: u32) { r.push(format!("initial {f} {fl}")); }
    fn form_save(&mut self, r: &mut Rec, f: u32) { r.push(format!("fsave {f}")); }
    fn flush_buffer(&mut self, r: &mut Rec) { r.push("flush".into()); }
    fn sub_save(&mut self, r: &mut Rec, w: u8) { r.push(format!("sub {w}")); }
    fn seek(&mut self, r: &mut Rec, p: u32) { r.push(format!("seek {p}")); }
    fn write_header(&mut self, r: &mut Rec) { r.push("whdr".into()); }
}
#[test]
fn tce8a0_mixed_entries() {
    let mut m = MockCe8 { tell_v: 500 };
    let mut r = Rec::new();
    let entries = vec![
        ChangeEntry { form: 1, has_data: true, flags: 4, form_found: false, buffer_flags: 0 },
        ChangeEntry { form: 2, has_data: false, flags: 0b110, form_found: true, buffer_flags: 0b101 },
        ChangeEntry { form: 3, has_data: false, flags: 0, form_found: false, buffer_flags: 0 },
    ];
    let h = save_game_body(&mut m, &mut r, &entries);
    assert_eq!(h.count, 2);
    // entry2: added = ~110 & 101 = 001 -> addf; removed = ~101 & 110 = 010 -> remove fails(false) -> save path
    assert!(r.log.contains(&"addf 2 1".to_string()), "{:?}", r.log);
    assert!(r.log.contains(&"initial 2 6".to_string()));
    assert!(r.log.contains(&"log 2".to_string())); // missing form error log
}

struct MockDb9;
impl SeamDb9b0 for MockDb9 {
    fn stream_stamp(&mut self, _: &mut Rec) -> [u8; 16] { [7; 16] }
    fn default_string(&mut self, _: &mut Rec) -> Vec<u8> { b"default".to_vec() }
    fn make_image(&mut self, r: &mut Rec, w: u32, h: u32, b: usize) { r.push(format!("img {w} {h} {b}")); }
}
#[test]
fn tdb9b0_old_version() {
    // version 0x30: a3 zeroed (no read), len/a4 read, s=0 (no read, <0x34),
    // a6 empty -> default string, f read, n read (>=0x1d), stamp from stream, dataSize 0
    let mut data: Vec<u8> = vec![];
    data.push(3); data.extend_from_slice(b"abc"); // len + a4
    data.push(0); // len2 = 0
    data.extend_from_slice(&1.5f32.to_le_bytes());
    data.extend_from_slice(&77i32.to_le_bytes());
    data.extend_from_slice(&0i32.to_le_bytes()); // dataSize
    let mut cur = Cursor { data: &data, pos: 0 };
    let mut m = MockDb9; let mut r = Rec::new();
    let out = load_header_block(&mut m, &mut r, &mut cur, 0x30, (true, true, true, true, true, true, false));
    assert_eq!(out.a3, Some(0));
    assert_eq!(out.a4.as_deref(), Some(b"abc".as_slice()));
    assert_eq!(out.a5, Some(0));
    assert_eq!(out.a6.as_deref(), Some(b"default".as_slice()));
    assert_eq!(out.a7, Some(1.5));
    assert_eq!(out.a9, Some(77));
    assert_eq!(out.stamp, [7; 16]);
    assert_eq!(cur.pos, data.len());
}

#[test]
fn t9510_table() {
    assert_eq!(change_flag_name(1, 999, true), "Flags");
    assert_eq!(change_flag_name(1, 999, false), "CHANGE_FORM_FLAGS");
    assert_eq!(change_flag_name(0x2, 59, true), "Moved");
    assert_eq!(change_flag_name(0x400, 59, false), "CHANGE_ACTOR_LIFESTATE");
    assert_eq!(change_flag_name(0x400, 58, false), "CHANGE_OBJECT_EXTRA_ITEM_DATA");
    assert_eq!(change_flag_name(0x20000, 28, true), "Bad Flag Name"); // canon: teleport branch sits inside the 58..=64 group, unreachable for type 28
    assert_eq!(change_flag_name(0x800000, 58, true), "Open State");
    assert_eq!(change_flag_name(0x200, 43, true), "Creature Skills");
    assert_eq!(change_flag_name(0x400, 42, true), "Class");
    assert_eq!(change_flag_name(0x800000, 22, false), "CHANGE_TALKING_ACTIVATOR_SPEAKER");
    assert_eq!(change_flag_name(0x400, 22, true), "Bad Flag Name");
    assert_eq!(change_flag_name(0x20, 25, true), "Teaches Skill");
    assert_eq!(change_flag_name(0x123, 999, true), "Bad Flag Name");
    assert_eq!(change_flag_name(i32::MIN, 71, true), "Quest Stages");
}

struct Mock9f;
impl SeamC9f40 for Mock9f {
    fn set_scale(&mut self, r: &mut Rec, v: f32) { r.push(format!("scale {v}")); }
    fn world_update(&mut self, r: &mut Rec, w: u32) { r.push(format!("world {w}")); }
    fn process_run(&mut self, r: &mut Rec) { r.push("prun".into()); }
    fn delete_process(&mut self, r: &mut Rec) { r.push("pdel".into()); }
    fn create_process(&mut self, r: &mut Rec) { r.push("pnew".into()); }
    fn init_mobile(&mut self, r: &mut Rec) { r.push("init".into()); }
    fn register_actor(&mut self, r: &mut Rec) { r.push("reg".into()); }
    fn base_build(&mut self, r: &mut Rec, c: bool) { r.push(format!("build {c}")); }
    fn reset_secondary(&mut self, r: &mut Rec) { r.push("reset".into()); }
    fn nav_set(&mut self, r: &mut Rec, v: bool) { r.push(format!("nav {v}")); }
}
#[test]
fn t9f40_mobile_process_delete() {
    let mut m = Mock9f; let mut r = Rec::new();
    let mut f = ChangeForm { is_ref: true, node_float: None, scale: 1.0, has8: true, base_persistent: false, flagged: false, world: None,
        is_mobile: true, mobile_flags: 0x820, has_process: true, is_actor: false, has_scene: false, is_creature: false, is_secondary: false, ty: 0, nav: false };
    apply_change(&mut m, &mut r, &mut f);
    assert_eq!(r.log, vec!["prun", "pdel"]);
    assert!(!f.has_process);
}

struct Mock4ed { now_v: u32 }
impl SeamC4ed0 for Mock4ed {
    fn impact_sound(&mut self, _: &mut Rec, _: i32, _: f32, _: f32) -> Option<String> { Some("snd".into()) }
    fn lookup_sound(&mut self, _: &mut Rec, n: &str) -> Option<String> { Some(n.to_string()) }
    fn audible(&mut self, _: &mut Rec, s: &Option<String>) -> bool { s.is_some() }
    fn approx(&mut self, _: &mut Rec, _: f32, _: f32, _: f32) -> bool { false }
    fn map_get(&mut self, _: &mut Rec, _: u32) -> Option<u32> { None }
    fn map_set(&mut self, r: &mut Rec, k: u32, v: u32) { r.push(format!("mapset {k} {v}")); }
    fn play(&mut self, r: &mut Rec, n: &str, f: u32) { r.push(format!("play {n} {f:x}")); }
    fn handle_calls(&mut self, r: &mut Rec, w: u8, _: (f32, f32, f32)) { r.push(format!("handle {w}")); }
    fn sweep(&mut self, _: &mut Rec, _: u32, _: i64) -> Vec<(u32, i32)> { vec![] }
    fn map_remove(&mut self, r: &mut Rec, k: u32) { r.push(format!("maprm {k}")); }
    fn map_clear(&mut self, r: &mut Rec) { r.push("mapclear".into()); }
    fn now(&mut self, _: &mut Rec) -> u32 { self.now_v }
    fn interval(&mut self, _: &mut Rec) -> u32 { 100 }
}
#[test]
fn t4ed0_same_object_early_return() {
    let mut m = Mock4ed { now_v: 1000 };
    let mut r = Rec::new();
    let im = Impact { a: Some(5), b: Some(5), type_a: 0, type_b: 0, mass_a: None, mass_b: None, mat_a: 0, mat_b: 0, impulse: 1.0, key: 1, pos: (0.0, 0.0, 0.0) };
    impact_sound(&mut m, &mut r, &im);
    assert_eq!(r.log, vec!["guard_ctx"]); // returns before lock
}
#[test]
fn t4ed0_casing_rifle() {
    let mut m = Mock4ed { now_v: 1000 };
    let mut r = Rec::new();
    let im = Impact { a: Some(5), b: Some(6), type_a: 0x19, type_b: 0, mass_a: Some(3.0), mass_b: Some(1.0), mat_a: 0, mat_b: 0, impulse: 1.0, key: 1, pos: (0.0, 0.0, 0.0) };
    impact_sound(&mut m, &mut r, &im);
    assert!(r.log.contains(&"play PHYCasingRifle 4182".to_string()), "{:?}", r.log); // 0x80|2|0x100|0x4000 = 0x4182
}

struct Mock3dd { setting_v: f32 }
impl SeamC3dd0 for Mock3dd {
    fn collect(&mut self, _: &mut Rec) -> Vec<StationHit> { vec![StationHit { form: 10, distance: 0.0, radius: 100.0, static_pct: 0.0, kind: 0, disabled: false, name: "S".into() }] }
    fn collect_distances(&mut self, _: &mut Rec) -> Vec<f32> { vec![90.0] }
    fn is_known(&mut self, _: &mut Rec, _: u32) -> bool { true }
    fn add_known(&mut self, r: &mut Rec, f: u32) { r.push(format!("known {f}")); }
    fn override_check(&mut self, _: &mut Rec, _: u32) -> bool { false }
    fn alert(&mut self, r: &mut Rec, n: &str) { r.push(format!("alert {n}")); }
    fn enable_radio(&mut self, r: &mut Rec) { r.push("enable".into()); }
    fn activate(&mut self, r: &mut Rec, f: u32) { r.push(format!("activate {f}")); }
    fn update_station(&mut self, r: &mut Rec, id: u32) { r.push(format!("upd {id}")); }
    fn setting(&mut self, _: &mut Rec) -> f32 { self.setting_v }
}
#[test]
fn t3dd0_power_falloff() {
    // setting 0.5 -> static_distance 0.5; ratio 90/100 = 0.9 > 0.5
    // canon float trace: (0.9f - 0.5f) / 0.5f * 100.0 = 79.999... -> (u8) 79
    // power = 100 - 79 = 21 (exact-arithmetic 20 would be wrong)
    let mut m = Mock3dd { setting_v: 0.5 };
    let mut r = Rec::new();
    let mut stations = vec![StationStateE { id: 1, form: 10, lost: true, power: 0 }];
    let mut saved = None;
    let mut suppress = false;
    radio_signal_update(&mut m, &mut r, false, true, &mut stations, &mut saved, &mut suppress);
    assert_eq!(stations[0].power, 21);
    assert!(!stations[0].lost);
}

struct Mock899 { chance_v: i32, roll: u32 }
impl SeamC8990 for Mock899 {
    fn is_challenge(&mut self, _: &mut Rec) -> bool { true }
    fn chance(&mut self, _: &mut Rec, _: i32, _: f32, _: i32) -> i32 { self.chance_v }
    fn is_actor(&mut self, _: &mut Rec) -> bool { false }
    fn disposition(&mut self, _: &mut Rec) -> f32 { 0.0 }
    fn rng(&mut self, _: &mut Rec) -> u32 { self.roll }
    fn fail_topic(&mut self, _: &mut Rec) -> Option<u32> { Some(3) }
    fn build_topic(&mut self, r: &mut Rec) -> u32 { r.push("build".into()); 8 }
    fn first_response(&mut self, r: &mut Rec, _: u32) { r.push("first".into()); }
    fn mark_info(&mut self, r: &mut Rec) { r.push("mark".into()); }
    fn say_once(&mut self, _: &mut Rec) -> (bool, bool) { (false, false) }
    fn is_mobile(&mut self, _: &mut Rec) -> bool { false }
    fn record_say_once(&mut self, r: &mut Rec) { r.push("rec".into()); }
    fn remove_topic(&mut self, r: &mut Rec) { r.push("remove".into()); }
    fn greeting(&mut self, r: &mut Rec) -> u32 { r.push("greet".into()); 4 }
    fn append_list(&mut self, r: &mut Rec, t: u32) { r.push(format!("append {t}")); }
    fn push_list(&mut self, r: &mut Rec) { r.push("push".into()); }
    fn first_topic(&mut self, r: &mut Rec, _: bool) { r.push("firsttopic".into()); }
    fn mod_disposition(&mut self, r: &mut Rec, c: i32) { r.push(format!("moddisp {c}")); }
    fn xp(&mut self, _: &mut Rec, _: i32, _: i32) -> i32 { 42 }
    fn difficulty(&mut self, _: &mut Rec) -> i32 { 3 }
}
#[test]
fn t8990_roll_equal_is_loss() {
    let mut m = Mock899 { chance_v: 50, roll: 150 }; // 150 % 100 = 50 >= 50
    let mut r = Rec::new();
    let mut st = SpeechState { loss: false, last_xp: 0 };
    assert!(speech_challenge(&mut m, &mut r, &mut st, true));
    let mut m2 = Mock899 { chance_v: 50, roll: 49 };
    let mut r2 = Rec::new();
    let mut st2 = SpeechState { loss: false, last_xp: 0 };
    assert!(!speech_challenge(&mut m2, &mut r2, &mut st2, true));
    assert_eq!(st2.last_xp, 42);
}
