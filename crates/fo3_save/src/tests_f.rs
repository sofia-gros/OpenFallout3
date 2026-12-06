//! Tests for module F.
use crate::measured_f::*;
use crate::measured_f2::*;
use crate::measured_f3::*;
use crate::Rec;

struct Mock1490;
impl SeamD1490 for Mock1490 {
    fn read_u32(&mut self, _: &mut Rec) -> u32 { 0 }
    fn read_pos(&mut self, _: &mut Rec) -> P3 { P3::default() }
    fn lookup(&mut self, _: &mut Rec, id: u32) -> Option<u32> { Some(id) }
    fn call_a(&mut self, r: &mut Rec) { r.push("call_a".into()); }
    fn teleport(&mut self, r: &mut Rec, _: P3, c: u32, e: i32) { r.push(format!("tp {c} {e}")); }
    fn teleport_world(&mut self, r: &mut Rec, _: P3, w: u32, e: i32) { r.push(format!("tpw {w} {e}")); }
    fn teleport2(&mut self, r: &mut Rec, c: u32) { r.push(format!("tp2 {c}")); }
    fn set_world(&mut self, r: &mut Rec, w: u32) { r.push(format!("world {w}")); }
    fn set_origin(&mut self, r: &mut Rec, _: P3, w: u8) { r.push(format!("origin {w}")); }
    fn set_grid(&mut self, r: &mut Rec, x: i32, y: i32) { r.push(format!("grid {x} {y}")); }
    fn detach_player(&mut self, r: &mut Rec) { r.push("detach".into()); }
    fn flags_add(&mut self, r: &mut Rec, b: u32) { r.push(format!("f+{b:x}")); }
    fn flags_remove(&mut self, r: &mut Rec, b: u32) { r.push(format!("f-{b:x}")); }
    fn complete(&mut self, r: &mut Rec) { r.push("complete".into()); }
}
#[test]
fn t1490_cell_dest_grid_swap() {
    let mut m = Mock1490; let mut r = Rec::new();
    let inp = RestoreIn { world_form: Some(9), dest: Some((0x39, 77)), player_cell: Some(1), grid_y: 3, grid_x: 5,
        pos: P3::default(), world_contains: false, global_flag: false, cell_lookup: None, cell_ready: false,
        player_in_cell: false, default_ref: None, fallback_world: None, default_id_str: "0".into() };
    restore_position(&mut m, &mut r, &inp);
    assert_eq!(r.log, vec!["call_a", "tp 77 0", "world 9", "grid 3 5", "complete"]);
}

struct Mock5230 { files: Vec<FoundSave>, fi: usize, setting: u8 }
impl SeamD5230 for Mock5230 {
    fn setting_get(&mut self, _: &mut Rec) -> u8 { self.setting }
    fn setting_set(&mut self, r: &mut Rec, v: u8) { r.push(format!("set {v}")); self.setting = v; }
    fn finder_next(&mut self, _: &mut Rec) -> u8 { let f = if self.fi == 0 { 0 } else { 1 }; self.fi += 1; f }
    fn finder_current(&mut self, _: &mut Rec) -> Option<FoundSave> { self.files.first().cloned() }
    fn open_handle(&mut self, _: &mut Rec, _: &str) -> bool { true }
    fn query_size(&mut self, _: &mut Rec) -> u64 { 100 }
    fn read_handle(&mut self, _: &mut Rec) -> bool { true }
    fn print_msg(&mut self, r: &mut Rec, _: &str) { r.push("print".into()); }
    fn parse_header(&mut self, _: &mut Rec, _: &str) -> (Option<String>, String, i32, Option<String>, Option<String>, i32, i32, usize) { (None, "loc".into(), 1, None, None, 2, 3, 4) }
    fn set_entry_meta(&mut self, r: &mut Rec, _: &str) { r.push("meta".into()); }
    fn add_entry(&mut self, r: &mut Rec) { r.push("add".into()); }
    fn is_busy(&mut self, _: &mut Rec) -> i32 { 0 }
    fn error_msg(&mut self, r: &mut Rec, k: u8, _: &str) { r.push(format!("err {k}")); }
}
#[test]
fn t5230_one_file() {
    let mut m = Mock5230 { files: vec![FoundSave { name: "save1.fos".into(), is_file: 1 }], fi: 0, setting: 7 };
    let mut r = Rec::new();
    enumerate_saves(&mut m, &mut r, "Saves\\");
    assert_eq!(r.log, vec!["set 0", "print", "meta", "add", "set 7"]);
}

struct Mock1a30 { payload_v: Option<PayloadInfo> }
impl SeamC1a30 for Mock1a30 {
    fn static_playing(&mut self, _: &mut Rec) -> bool { false }
    fn static_stop(&mut self, r: &mut Rec) { r.push("sstop".into()); }
    fn static_reset(&mut self, r: &mut Rec) { r.push("sreset".into()); }
    fn static_create(&mut self, r: &mut Rec, k: u8) { r.push(format!("screate {k}")); }
    fn static_set_vol(&mut self, r: &mut Rec, v: f32) { r.push(format!("svol {v}")); }
    fn static_set0(&mut self, r: &mut Rec) { r.push("sset0".into()); }
    fn lost_sequence(&mut self, r: &mut Rec, _: &str) { r.push("lost".into()); }
    fn sound_playing(&mut self, _: &mut Rec) -> bool { false }
    fn sound_pos(&mut self, _: &mut Rec) -> i32 { 0 }
    fn sound_stop(&mut self, r: &mut Rec) { r.push("stop".into()); }
    fn sound_reset(&mut self, r: &mut Rec) { r.push("reset".into()); }
    fn sound_create_file(&mut self, r: &mut Rec, p: &str, f: bool) { r.push(format!("create {p} {f}")); }
    fn sound_set_callback(&mut self, r: &mut Rec, v: u32) { r.push(format!("cb {v}")); }
    fn sound_set_vol(&mut self, r: &mut Rec, v: f32) { r.push(format!("vol {v}")); }
    fn sound_set0(&mut self, r: &mut Rec) { r.push("set0".into()); }
    fn sound_looping(&mut self, _: &mut Rec) -> bool { true }
    fn announce(&mut self, r: &mut Rec, n: &str) { r.push(format!("announce {n}")); }
    fn file_event(&mut self, r: &mut Rec, e: u32, _: &str) { r.push(format!("event {e}")); }
    fn timer_value(&mut self, _: &mut Rec) -> i32 { 0 }
    fn payload(&mut self, _: &mut Rec) -> Option<PayloadInfo> { self.payload_v.clone() }
    fn start_payload(&mut self, r: &mut Rec) { r.push("startp".into()); }
    fn audio_clock(&mut self, _: &mut Rec) -> u32 { 1000 }
    fn audio_level(&mut self, _: &mut Rec) -> f32 { 0.5 }
    fn alt_volume_mode(&mut self, _: &mut Rec) -> bool { false }
    fn global_bit1(&mut self, _: &mut Rec) -> bool { true }
    fn station_name(&mut self, _: &mut Rec) -> String { "St".into() }
}
#[test]
fn t1a30_lost_bit_returns() {
    let mut m = Mock1a30 { payload_v: None };
    let mut r = Rec::new();
    let mut st = RadioStateF { power: 50, flags18: 4, unk10: 0, unk0c: 0, has_payload: true };
    radio_tick_playback(&mut m, &mut r, Some(&mut st), false);
    assert_eq!(r.log, vec!["lost"]);
}
#[test]
fn t1a30_static_power() {
    let mut m = Mock1a30 { payload_v: None };
    let mut r = Rec::new();
    let mut st = RadioStateF { power: 0, flags18: 0, unk10: 1, unk0c: 0, has_payload: false };
    radio_tick_playback(&mut m, &mut r, Some(&mut st), false);
    // power 0 <100: static create; strength 1.0 -> power 1.0; then final volume set (not started): level 0.5 * volume 0.0 = 0
    assert!(r.log.contains(&"screate 0".to_string()), "{:?}", r.log);
    assert!(r.log.contains(&"svol 1".to_string()), "{:?}", r.log);
    assert!(r.log.contains(&"vol 0".to_string()), "{:?}", r.log);
}

struct MockEb;
impl SeamCebf0 for MockEb {
    fn warn(&mut self, r: &mut Rec, k: u8) { r.push(format!("warn {k}")); }
    fn buffer_setup(&mut self, r: &mut Rec) { r.push("setup".into()); }
    fn save_changes(&mut self, r: &mut Rec) { r.push("schanges".into()); }
    fn clear_flags(&mut self, _: &mut Rec, _: u32) -> bool { true }
    fn save_initial(&mut self, r: &mut Rec) -> i32 { r.push("initial".into()); 5 }
    fn save_game(&mut self, r: &mut Rec) { r.push("sgame".into()); }
    fn buffer_init(&mut self, r: &mut Rec) { r.push("binit".into()); }
    fn add_ref_cell(&mut self, r: &mut Rec) { r.push("refcell".into()); }
    fn add_ref_world(&mut self, r: &mut Rec) { r.push("refworld".into()); }
    fn add_moved(&mut self, r: &mut Rec) { r.push("moved".into()); }
}
#[test]
fn tebf0_clear_flags_returns() {
    let mut m = MockEb; let mut r = Rec::new();
    let i = UnloadIn { loading: false, force: false, clearing: false, should: true, has_changes: true, has_buffer: false, removed: 4, clear_ok: true, initial_type: 0, parent_interior: true, has_world: false };
    unload_form(&mut m, &mut r, &i);
    assert_eq!(r.log, vec!["setup", "schanges"]); // clear_flags true -> return before initial
    let mut r2 = Rec::new();
    let i2 = UnloadIn { has_buffer: true, ..UnloadIn { loading: false, force: false, clearing: false, should: true, has_changes: true, has_buffer: true, removed: 0, clear_ok: false, initial_type: 0, parent_interior: false, has_world: false } };
    unload_form(&mut m, &mut r2, &i2);
    assert_eq!(r2.log, vec!["warn 0"]);
}

struct MockDfdf { can: bool }
impl SeamDfdf0 for MockDfdf {
    fn can_load(&mut self, _: &mut Rec) -> bool { self.can }
    fn ui_message(&mut self, r: &mut Rec) { r.push("ui".into()); }
    fn renderer(&mut self, r: &mut Rec, u: bool) { r.push(format!("rend {u}")); }
    fn prepare(&mut self, r: &mut Rec) { r.push("prep".into()); }
    fn open_stream(&mut self, r: &mut Rec) -> u32 { r.push("open".into()); 1 }
    fn write_header(&mut self, r: &mut Rec) { r.push("hdr".into()); }
    fn call_b(&mut self, r: &mut Rec) { r.push("callb".into()); }
    fn tell(&mut self, _: &mut Rec) -> i32 { 100 }
    fn write(&mut self, r: &mut Rec, b: &[u8]) { r.push(format!("w {}", b.len())); }
    fn call_c(&mut self, r: &mut Rec) { r.push("callc".into()); }
    fn load_header_word(&mut self, _: &mut Rec) -> (u8, u8, u16) { (1, 2, 10) }
    fn adjust(&mut self, _: &mut Rec, _: u32, f: u32) -> u32 { f }
    fn form_save_size(&mut self, _: &mut Rec, _: u32, _: u32) -> u16 { 5 }
    fn extra_size(&mut self, _: &mut Rec, _: u32, _: u32) -> u16 { 2 }
    fn write_record_call(&mut self, r: &mut Rec, f: u32, _: u32) { r.push(format!("wrec {f}")); }
    fn form_save(&mut self, r: &mut Rec, f: u32, _: u32) { r.push(format!("fsave {f}")); }
    fn index_add(&mut self, r: &mut Rec, id: u32, sz: u16) { r.push(format!("idx {id} {sz}")); }
    fn index_report(&mut self, r: &mut Rec) { r.push("report".into()); }
    fn call_d(&mut self, r: &mut Rec) { r.push("calld".into()); }
    fn call_e(&mut self, r: &mut Rec) { r.push("calle".into()); }
    fn seek(&mut self, r: &mut Rec, p: i32) { r.push(format!("seek {p}")); }
    fn close_stream(&mut self, r: &mut Rec) { r.push("close".into()); }
    fn release_stream(&mut self, r: &mut Rec) { r.push("release".into()); }
}
#[test]
fn tdfdf0_autosave_bypass_and_flow() {
    let mut m = MockDfdf { can: false };
    let mut r = Rec::new();
    assert!(!save_game_top(&mut m, &mut r, Some("other"), false, &[]));
    assert_eq!(r.log, vec!["ui"]);
    let mut r2 = Rec::new();
    let entries = vec![ChangedEntry { id: 5, has_value: true, has_buffer: false, header_ty: 0, header_ver: 0, header_size: 0, form_found: true, form_ty: 1, save_size: 0, extra_size: 0 }];
    assert!(save_game_top(&mut m, &mut r2, Some("autosave"), true, &entries));
    assert!(r2.log.contains(&"wrec 5".to_string()));
    assert!(r2.log.contains(&"idx 5 7".to_string())); // size 5 + 2
    assert!(r2.log.contains(&"report".to_string()));
}

#[test]
fn t45f0_table() {
    let t = SoundThresholds { stone_small: 10.0, stone_med: 20.0, earth_small: 1.0, earth_med: 2.0, impulse: 100.0, metal_small: 5.0, metal_med: 15.0, wood_small: 5.0, wood_med: 15.0, skin_small: 5.0, skin_med: 15.0 };
    let mut lk = |n: &str| Some(n.to_string());
    assert_eq!(impact_sound_name(0, 0.0, 0.0, &t, &mut lk).as_deref(), Some("CStoneStatic"));
    assert_eq!(impact_sound_name(0, 10.0, 0.0, &t, &mut lk).as_deref(), Some("CStoneMedium")); // at threshold -> next tier
    assert_eq!(impact_sound_name(4, 6.0, 0.0, &t, &mut lk).as_deref(), Some("CGrassMedium"));
    assert_eq!(impact_sound_name(5, 1.0, 200.0, &t, &mut lk).as_deref(), Some("PHYGenericMetalSmallH"));
    assert_eq!(impact_sound_name(18, 1.0, 1.0, &t, &mut lk), None);
    assert_eq!(impact_sound_name(99, 1.0, 1.0, &t, &mut lk), None);
    assert_eq!(impact_sound_name(14, 1.0, 1.0, &t, &mut lk).as_deref(), Some("PHYBottlecaps"));
}

struct MockCf4;
impl SeamCf4b0 for MockCf4 {
    fn read_initial(&mut self, _: &mut Rec, _: i32) -> u32 { 12 }
    fn clear_form(&mut self, r: &mut Rec) { r.push("clear".into()); }
    fn delete_form(&mut self, r: &mut Rec) { r.push("delete".into()); }
    fn create_form(&mut self, _: &mut Rec) -> bool { true }
    fn reconstruct_cell(&mut self, r: &mut Rec, c: u32) { r.push(format!("recon {c}")); }
    fn reconstruct_world(&mut self, r: &mut Rec, w: u32) { r.push(format!("reconw {w}")); }
    fn forward_cell(&mut self, r: &mut Rec) { r.push("fwdcell".into()); }
    fn forward_world(&mut self, r: &mut Rec) { r.push("fwdworld".into()); }
    fn set_at_key(&mut self, r: &mut Rec) { r.push("setkey".into()); }
    fn detach(&mut self, r: &mut Rec) { r.push("detach".into()); }
    fn log_skip(&mut self, r: &mut Rec, c: bool) { r.push(format!("skip {c}")); }
    fn unload_call(&mut self, r: &mut Rec) { r.push("unload".into()); }
    fn parent_cell(&mut self, _: &mut Rec) -> bool { false }
    fn interior(&mut self, _: &mut Rec, _: u32) -> bool { true }
}
#[test]
fn tcf4b0_type6_reconstruct() {
    let mut m = MockCf4; let mut r = Rec::new();
    let i = LoadFormIn { ty: 6, old_ty: 0, form: None, base_mismatch: false, cell: Some(31), world: None, cell_loaded: true, ref_flags: 0, unrevertible: false, created: false, unloaded_valid: false, persistent: false, start_pos_ok: false, space_ty: 0, space_cell: None, initial_size: 0 };
    let mut buf = LoadBuf { form: None, flags: 0, failed: false, reconstructed: false, combined: false };
    let loaded = load_one_form(&mut m, &mut r, &i, &mut buf, false);
    assert_eq!(loaded, 12);
    assert_eq!(r.log, vec!["recon 31"]);
    assert!(buf.reconstructed && buf.combined);
}

struct Mock36;
impl SeamD36e0 for Mock36 {
    fn classify(&mut self, _: &mut Rec, _: u32, _: u8, _: u32) -> i32 { 5 }
    fn remap_world(&mut self, _: &mut Rec, id: u32) -> u32 { id }
    fn write(&mut self, r: &mut Rec, b: &[u8]) { r.push(format!("w {}", b.len())); }
    fn write_id_block(&mut self, r: &mut Rec, id: u32) { r.push(format!("idblk {id}")); }
    fn log_editor(&mut self, r: &mut Rec, a: u32, b: u32) { r.push(format!("loged {a} {b}")); }
    fn tell(&mut self, _: &mut Rec) -> u32 { 10 }
    fn offset(&mut self, _: &mut Rec) -> u32 { 20 }
    fn write_changes(&mut self, r: &mut Rec) { r.push("wchanges".into()); }
    fn set_count(&mut self, r: &mut Rec, n: u32, b: u32) { r.push(format!("setcount {n} {b}")); }
    fn write_extra(&mut self, r: &mut Rec) { r.push("wextra".into()); }
}
#[test]
fn t36e0_created_with_leveled() {
    let mut m = Mock36; let mut r = Rec::new();
    let f = FormD36 { id: 1, ty: 1, is_ref: false, is_actor: true, is_mobile: true, mobile_byte: true,
        world_id: Some(50), parent_id: None, cell_x: 0, cell_y: 0, detach: 0, pos: [0.0; 3], rot: [0.0; 3],
        base_id: 60, leveled: Some(61), persistent: true, editor: None, temporary: false, has_extra_data: false };
    let ty = write_initial_data(&mut m, &mut r, &f, 1 << 18);
    assert_eq!(ty, 5);
    assert_eq!(r.log, vec!["idblk 50", "idblk 61", "write_created flags=7 len=0x1f"]); // 1|2|4
}

struct Mock7120;
impl SeamD7120 for Mock7120 {
    fn write(&mut self, r: &mut Rec, l: &str) { r.push(l.to_string()); }
    fn measure(&mut self, _: &mut Rec, f: u32) -> i32 { if f == 0 { 10 } else { 14 } }
    fn flag_name(&mut self, _: &mut Rec, f: u32, _: u32) -> String { format!("F{f:x}") }
    fn describe(&mut self, _: &mut Rec) -> String { "d".into() }
    fn type_name(&mut self, _: &mut Rec, t: u32) -> String { format!("T{t}") }
}
#[test]
fn t7120_dump() {
    let mut m = Mock7120; let mut r = Rec::new();
    let groups = vec![(3u32, vec![ChangeNode { form: Some((false, None)), flags: 0x2, size: 5, ver: 1, add: (10, 1, 2) }])];
    stats_dump(&mut m, &mut r, &groups, &[], &[">> in".to_string(), "<< out".to_string()]);
    assert!(r.log.contains(&"flag_line F2 4".to_string()), "{:?}", r.log); // delta 14-10
    assert!(r.log.contains(&"total_summary count=1 total=13 avg=13.00".to_string()), "{:?}", r.log);
}

struct Mock3bf { op: i32 }
impl SeamD3bf0 for Mock3bf {
    fn classify(&mut self, _: &mut Rec, _: u32, _: i32, _: u32) -> i32 { self.op }
    fn table_parent(&mut self, _: &mut Rec, _: i32) -> bool { false }
    fn table_movement(&mut self, _: &mut Rec, _: i32) -> bool { true }
    fn parent_data(&mut self, _: &mut Rec, _: i32) -> u32 { 0 }
    fn set_parent(&mut self, r: &mut Rec, p: u32) { r.push(format!("parent {p}")); }
    fn move_data(&mut self, _: &mut Rec, _: i32) -> MoveData { MoveData { pos: [0.0; 3], rot: [0.0; 3], cell: None, world: None, object: 0, data_flags: 0, pending: 0, data_id: 0 } }
    fn skip_move(&mut self, _: &mut Rec) -> bool { true }
    fn set_rot(&mut self, r: &mut Rec) { r.push("rot".into()); }
    fn set_pos(&mut self, r: &mut Rec) { r.push("pos".into()); }
    fn update_lists(&mut self, r: &mut Rec) { r.push("upd".into()); }
    fn cell_loaded(&mut self, _: &mut Rec, _: u32) -> bool { false }
    fn move_ref(&mut self, r: &mut Rec, _: Option<u32>, _: Option<u32>) { r.push("move".into()); }
    fn log(&mut self, r: &mut Rec, k: u8) { r.push(format!("log {k}")); }
    fn notify(&mut self, r: &mut Rec) { r.push("notify".into()); }
    fn register_actor(&mut self, r: &mut Rec) { r.push("reg".into()); }
    fn lookup(&mut self, _: &mut Rec, id: u32) -> u32 { id }
    fn set_cell(&mut self, r: &mut Rec, c: u32) { r.push(format!("setcell {c}")); }
    fn extra_world(&mut self, r: &mut Rec, w: u32) { r.push(format!("extra {w}")); }
    fn place(&mut self, r: &mut Rec) { r.push("place".into()); }
    fn remove_ref(&mut self, r: &mut Rec) { r.push("remove".into()); }
    fn update(&mut self, r: &mut Rec) { r.push("update".into()); }
    fn has_update(&mut self, _: &mut Rec, _: u32) -> bool { false }
}
#[test]
fn t3bf0_player_skip_move() {
    let mut m = Mock3bf { op: 4 };
    let mut r = Rec::new();
    let mut rf = RefD3bf0 { id: 1, ty: 1, is_player: true, parent_cell: None, persistent: false, is_actor: false, special: false, needs_notify: false };
    let mut cf = 0u32; let mut u24 = 0i32;
    let op = apply_loaded_change(&mut m, &mut r, &mut rf, 0, &mut cf, &mut u24);
    assert_eq!(op, 4);
    // skip_move true -> no rot/pos, but update_lists and player log still run
    assert_eq!(r.log, vec!["upd", "log 1"]);
}
