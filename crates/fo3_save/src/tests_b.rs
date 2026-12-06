//! Tests for module B.
use crate::measured_b::*;
use crate::Rec;

struct MockCe { names: Vec<String>, files: Vec<String>, ni: usize }
impl SeamCe380 for MockCe {
    fn file_count(&mut self, _: &mut Rec) -> u8 { self.files.len() as u8 }
    fn read_count(&mut self, _: &mut Rec) -> u8 { self.names.len() as u8 }
    fn read_name(&mut self, _: &mut Rec) -> String { let n = self.names[self.ni].clone(); self.ni += 1; n }
    fn file_name(&mut self, _: &mut Rec, idx: u32) -> String { self.files[idx as usize].clone() }
    fn warn(&mut self, r: &mut Rec, name: &str) { r.push(format!("warn {name}")); }
}
#[test]
fn tce380_maps() {
    let mut m = MockCe { names: vec!["a".into(), "B".into()], files: vec!["b".into()], ni: 0 };
    let mut r = Rec::new();
    let (s2l, l2s, ok) = build_index_maps(&mut m, &mut r);
    assert!(!ok);
    assert_eq!(s2l[0], 0xff);
    assert_eq!(s2l[1], 0);
    assert_eq!(l2s[0], 1);
    assert_eq!(r.log, vec!["warn a"]);
}

struct MockDf;
impl SeamDf130 for MockDf {
    fn cast_ref(&mut self, _: &mut Rec) -> Option<RefInfo> { Some(RefInfo { form_id: 9, pos: Vec3u { x: 1, y: 2, z: 3 }, rot: Vec3u::default(), cell: None, persistent: false, has_extras: true, mobile: Some(1) }) }
    fn cast_other(&mut self, r: &mut Rec) { r.push("other".into()); }
    fn remap(&mut self, _: &mut Rec, id: u32) -> u32 { id + 100 }
    fn warn(&mut self, r: &mut Rec, kind: u8, id: u32) { r.push(format!("warn{kind} {id}")); }
    fn write(&mut self, r: &mut Rec, b: &[u8]) { r.push(format!("write {}", b.len())); }
}
#[test]
fn tdf130_no_cell_warnings_and_write() {
    let mut m = MockDf; let mut r = Rec::new();
    write_ref_record(&mut m, &mut r, 2);
    assert_eq!(r.log, vec!["warn0 9", "warn3 9", "write 28"]); // record = 4 + 12 + 12 = 28 bytes
    let mut r2 = Rec::new();
    write_ref_record(&mut m, &mut r2, 0);
    assert_eq!(r2.log, vec!["warn0 9", "warn3 9"]); // flags&6 == 0 -> no write
}

struct Mock3450 { clock_v: i32 }
impl SeamC3450 for Mock3450 {
    fn find(&mut self, _: &mut Rec, list: &[Option<u32>], t: u32) -> Option<usize> { list.iter().position(|x| *x == Some(t)) }
    fn create(&mut self, r: &mut Rec, t: u32) -> Option<usize> { r.push(format!("create {t}")); Some(0) }
    fn alloc_arg(&mut self, r: &mut Rec) -> u32 { r.push("alloc_arg".into()); 77 }
    fn enter_cs(&mut self, r: &mut Rec) { r.push("enter".into()); }
    fn leave_cs(&mut self, r: &mut Rec) { r.push("leave".into()); }
    fn restart(&mut self, r: &mut Rec, i: usize) { r.push(format!("restart {i}")); }
    fn attach(&mut self, r: &mut Rec, i: usize, a: u32) { r.push(format!("attach {i} {a}")); }
    fn start1(&mut self, r: &mut Rec, i: usize) { r.push(format!("start1 {i}")); }
    fn start2(&mut self, r: &mut Rec, i: usize) { r.push(format!("start2 {i}")); }
    fn release_current(&mut self, r: &mut Rec, i: usize) { r.push(format!("rel {i}")); }
    fn free_current(&mut self, r: &mut Rec, i: usize) { r.push(format!("free {i}")); }
    fn special_current(&mut self, r: &mut Rec) { r.push("special".into()); }
    fn advance(&mut self, r: &mut Rec, i: usize) { r.push(format!("advance {i}")); }
    fn clock(&mut self, _: &mut Rec) -> i32 { self.clock_v }
}
#[test]
fn t3450_bit4_restart_and_finish() {
    let mut m = Mock3450 { clock_v: 1000 };
    let mut r = Rec::new();
    let mut recs = vec![ConvRec { ref_flags: 0, flags: 0x10 | 0x20, unk10: 0, time: 0, has_current: true, current_next: false }];
    start_conversation(&mut m, &mut r, false, &[Some(5)], &mut recs, 5, None, false, false);
    assert_eq!(r.log, vec!["alloc_arg", "enter", "restart 0", "attach 0 77", "start1 0", "start2 0", "rel 0", "free 0", "leave"]);
    assert_eq!(recs[0].time, 1050);
    assert_eq!(recs[0].flags & 0x80, 0x80);
    assert_eq!(recs[0].flags & 0x20, 0x20); // restored from old bit5
    assert_eq!(recs[0].unk10, 1);
}

struct Mock24;
impl SeamD24d0 for Mock24 {
    fn write_file(&mut self, r: &mut Rec, b: &[u8]) { r.push(format!("file {}", b.len())); }
    fn write_val(&mut self, r: &mut Rec, v: u32) { r.push(format!("val {v}")); }
    fn write_str(&mut self, r: &mut Rec, v: &str) { r.push(format!("str {v}")); }
    fn capture(&mut self, r: &mut Rec, h: i32, w: i32) -> bool { r.push(format!("capture {h} {w}")); true }
    fn flush_to_file(&mut self, r: &mut Rec) { r.push("flush".into()); }
}
#[test]
fn t24d0_wide_and_menu() {
    let inp = HeaderIn { version: 7, res_w: 1920, res_h: 1080, threshold: 1.9, make_path: false, menu_mode: false, number: 3, player_name: "Hero".into(), player_title: "Vault".into(), level: 5, location: "Megaton".into(), time: "01.00".into(), pixels_len: 0 };
    let mut m = Mock24; let mut r = Rec::new();
    write_save_header(&mut m, &mut r, "FO3SAVEGAME", &inp);
    assert!(r.log.contains(&"capture 512 512".to_string()));
    assert!(r.log.contains(&"write_pixels len=786432".to_string())); // 512*512*3
    let inp2 = HeaderIn { menu_mode: true, ..HeaderIn { version: 7, res_w: 1920, res_h: 1080, threshold: 1.9, make_path: false, menu_mode: true, number: 3, player_name: "Hero".into(), player_title: "Vault".into(), level: 5, location: "Megaton".into(), time: "01.00".into(), pixels_len: 0 } };
    let mut r2 = Rec::new();
    write_save_header(&mut m, &mut r2, "FO3SAVEGAME", &inp2);
    // width = (int)(512 * (float)(1920/1080)) = (int)(512*1.7777778f) = 910
    assert!(r2.log.contains(&"val 910".to_string()), "{:?}", r2.log);
}

struct Mock5750 { loadable: bool, can: bool, load: bool }
impl SeamD5750 for Mock5750 {
    fn copy_name(&mut self, r: &mut Rec, n: &str) { r.push(format!("copy {n}")); }
    fn make_path(&mut self, r: &mut Rec, n: &str) -> String { r.push(format!("path {n}")); format!("{n}.fos") }
    fn create_obj(&mut self, r: &mut Rec, p: &str) -> u32 { r.push(format!("create {p}")); 42 }
    fn obj_set_name(&mut self, r: &mut Rec, o: u32, n: &str) { r.push(format!("setname {o} {n}")); }
    fn obj_loadable(&mut self, r: &mut Rec, o: u32) -> bool { r.push(format!("loadable {o}")); self.loadable }
    fn pause_query(&mut self, r: &mut Rec) -> bool { r.push("pause?".into()); false }
    fn can_load(&mut self, r: &mut Rec, o: u32) -> bool { r.push(format!("can {o}")); self.can }
    fn do_load(&mut self, r: &mut Rec, o: u32, a4: bool) -> bool { r.push(format!("load {o} {a4}")); self.load }
    fn post_load(&mut self, r: &mut Rec) { r.push("post".into()); }
    fn store_failed(&mut self, r: &mut Rec, n: &str, a2: i32, a3: bool) { r.push(format!("store {n} {a2} {a3}")); }
    fn show_dialog(&mut self, r: &mut Rec) { r.push("dialog".into()); }
    fn dispose(&mut self, r: &mut Rec, o: u32) { r.push(format!("dispose {o}")); }
    fn delete_file(&mut self, r: &mut Rec, p: &str) { r.push(format!("delete {p}")); }
    fn resume(&mut self, r: &mut Rec) { r.push("resume".into()); }
    fn task_call(&mut self, r: &mut Rec) { r.push("task".into()); }
    fn register(&mut self, r: &mut Rec, p: &str, a2: i32) { r.push(format!("register {p} {a2}")); }
    fn ui_refresh(&mut self, r: &mut Rec) { r.push("ui".into()); }
}
#[test]
fn t5750_failure_path() {
    let mut m = Mock5750 { loadable: true, can: true, load: false };
    let mut r = Rec::new();
    let mgr = LoadMgr { member_obj: None };
    let ok = load_by_name(&mut m, &mut r, &mgr, Some("mysave"), 3, false, false, 1);
    assert!(!ok);
    assert_eq!(r.log, vec!["copy mysave", "path mysave", "create mysave.fos", "setname 42 mysave", "loadable 42", "pause?", "loadable 42", "can 42", "load 42 false", "store mysave 3 false", "dialog", "dispose 42", "ui"]);
}

struct Mock87;
impl SeamC87d0 for Mock87 {
    fn general_topic(&mut self, r: &mut Rec) -> Option<u32> { r.push("general".into()); Some(1) }
    fn build_responses(&mut self, r: &mut Rec) { r.push("build".into()); }
    fn set_text_prompt(&mut self, r: &mut Rec, v: &str) { r.push(format!("prompt {v}")); }
    fn set_text_name(&mut self, r: &mut Rec, v: &str) { r.push(format!("name {v}")); }
}
#[test]
fn t87d0_general_replaces() {
    let mut m = Mock87; let mut r = Rec::new();
    let info = TopicInfoIn { unk22: 0, goodbye: false, prompt: "".into(), conditions: Some((0, 5)) };
    let out = build_topic(&mut m, &mut r, Some(&info), true, Some("TopicName"), false, 0xfd);
    assert!(out.no_choice);
    assert!(out.unk09);
    assert!(out.info_replaced);
    assert_eq!(out.text, "TopicName");
    assert_eq!(out.unk08, 1);
    assert!(out.unk0a);
}

struct Mock5ee0 { disk: bool, opened: Option<u32> }
impl SeamD5ee0 for Mock5ee0 {
    fn disk_ok(&mut self, _: &mut Rec, _: bool) -> bool { self.disk }
    fn ui_message(&mut self, r: &mut Rec, k: u8) { r.push(format!("ui {k}")); }
    fn init_numbers(&mut self, r: &mut Rec) { r.push("init".into()); }
    fn gen_name(&mut self, r: &mut Rec) -> String { r.push("gen".into()); "generated".into() }
    fn reset_game(&mut self, r: &mut Rec) { r.push("reset".into()); }
    fn prep(&mut self, r: &mut Rec) { r.push("prep".into()); }
    fn open_file(&mut self, r: &mut Rec, n: &str) -> Option<u32> { r.push(format!("open {n}")); self.opened }
    fn finish(&mut self, r: &mut Rec) { r.push("finish".into()); }
    fn write_header(&mut self, r: &mut Rec, f: u32) { r.push(format!("header {f}")); }
    fn write_body(&mut self, r: &mut Rec, f: u32) { r.push(format!("body {f}")); }
    fn close_file(&mut self, r: &mut Rec, f: u32) { r.push(format!("close {f}")); }
    fn remove_temp(&mut self, r: &mut Rec, n: &str) { r.push(format!("remove {n}")); }
    fn delete_items(&mut self, r: &mut Rec, f: u32) { r.push(format!("del_items {f}")); }
    fn register_list(&mut self, r: &mut Rec, n: &str, mo: i32, num: i32) { r.push(format!("reglist {n} {mo} {num}")); }
    fn register(&mut self, r: &mut Rec, n: &str, mo: i32) { r.push(format!("reg {n} {mo}")); }
}
#[test]
fn t5ee0_autosave_flow() {
    let mut m = Mock5ee0 { disk: true, opened: Some(9) };
    let mut r = Rec::new();
    let mut mgr = SaveMgrIn { force_queued: false, current_number: 4, member_file: None, has_list: true, ref_flags: 0x55 };
    let ok = save_game(&mut m, &mut r, &mut mgr, Some("autosave"), 2, false);
    assert!(ok);
    assert_eq!(mgr.current_number, 4); // autosave does not increment
    assert_eq!(r.log, vec!["reset", "prep", "open autosave", "ui 1", "game_flags|=4", "header 9", "body 9", "finish", "close 9", "del_items 85", "reglist autosave 2 4", "reg autosave 2"]);
}
#[test]
fn t5ee0_disk_fail_silent_for_autosave() {
    let mut m = Mock5ee0 { disk: false, opened: None };
    let mut r = Rec::new();
    let mut mgr = SaveMgrIn { force_queued: false, current_number: 4, member_file: None, has_list: false, ref_flags: 0 };
    assert!(!save_game(&mut m, &mut r, &mut mgr, Some("autosave"), 0, false));
    assert!(r.log.is_empty()); // eb true -> no failure message
}
