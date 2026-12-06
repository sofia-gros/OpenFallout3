//! Tests for module D.
use crate::measured_d::*;
use crate::measured_d2::*;
use crate::Rec;

struct Mock2ed { version: u8 }
impl SeamC2ed0 for Mock2ed {
    fn read_u32(&mut self, _: &mut Rec) -> u32 { 1 }
    fn read_byte(&mut self, _: &mut Rec) -> u8 { 2 }
    fn read_str(&mut self, r: &mut Rec) { r.push("str".into()); }
    fn read_count(&mut self, _: &mut Rec) -> u32 { 1 }
    fn read_id(&mut self, _: &mut Rec) -> u32 { 42 }
    fn load_state(&mut self, r: &mut Rec, id: u32) { r.push(format!("state {id}")); }
    fn lookup(&mut self, _: &mut Rec, id: u32) -> u32 { id + 1 }
    fn version(&mut self, _: &mut Rec) -> u8 { self.version }
}
#[test]
fn t2ed0_sections() {
    let mut m = Mock2ed { version: 9 };
    let mut r = Rec::new();
    let out = load_dialogue_globals(&mut m, &mut r);
    assert_eq!(out.records.len(), 1);
    assert_eq!(out.states.len(), 1);
    assert_eq!(out.cur1, 43);
    assert!(out.refs.is_empty()); // version < 10
}

struct MockDe;
impl SeamDe180 for MockDe { fn exists(&mut self, _: &mut Rec, p: &str) -> bool { p.contains("#2") } }
#[test]
fn tde180_name_and_sanitize() {
    let mut m = MockDe; let mut r = Rec::new();
    let p = PlayerDe180 { name: "He\"ro".into(), location: Some("Megaton".into()), cell_name: None, level: 5, save_id: 3, elapsed_ms: 3661000 };
    let name = build_save_name(&mut m, &mut r, &p, "Saves\\", "").unwrap();
    assert_eq!(name, "Save 3 - He'ro - Megaton, Level 5, Playing Time 01.01.01");
}

struct MockDf2 { sizes: std::collections::HashMap<String, u16> }
impl SeamDf2a0 for MockDf2 {
    fn write(&mut self, r: &mut Rec, b: &[u8]) { r.push(format!("write {}", b.len())); }
    fn log_section(&mut self, r: &mut Rec, sz: u16, l: &str) { r.push(format!("log {sz} {l}")); }
    fn fill_section(&mut self, r: &mut Rec, l: &str) { r.push(format!("fill {l}")); }
    fn save_special(&mut self, r: &mut Rec) { r.push("special".into()); }
    fn section_size(&mut self, _: &mut Rec, l: &str) -> u16 { self.sizes.get(l).copied().unwrap_or(0) }
}
#[test]
fn tdf2a0_order() {
    let mut sizes = std::collections::HashMap::new(); sizes.insert("TES Class".to_string(), 4u16);
    let mut m = MockDf2 { sizes };
    let mut r = Rec::new();
    write_global_sections(&mut m, &mut r, 1, 2, 3, 4, 5, [0; 12], true);
    // 5 fixed writes, call_a, TES(2+log+fill+buffer+free), Process(2), Sky(2), zero(4), special, HUD(2), Interface(2), Regions(2)
    assert_eq!(r.log[6], "call_a"); // index 5 is the 12-byte position write
    assert!(r.log.contains(&"log 4 TES Class".to_string()));
    assert!(r.log.contains(&"special".to_string()));
}

struct Mock4e { files: Vec<FoundFile>, fi: usize, reads: Vec<u32>, ri: usize }
impl SeamD4e80 for Mock4e {
    fn save_dir(&mut self, _: &mut Rec) -> String { "D:\\".into() }
    fn find_first(&mut self, _: &mut Rec, _: &str) -> Option<FoundFile> { self.fi = 0; self.files.first().cloned() }
    fn find_next(&mut self, _: &mut Rec) -> Option<FoundFile> { self.fi += 1; self.files.get(self.fi).cloned() }
    fn find_close(&mut self, r: &mut Rec) { r.push("close".into()); }
    fn open_in(&mut self, r: &mut Rec, p: &str) { r.push(format!("in {p}")); }
    fn open_out(&mut self, r: &mut Rec, p: &str) { r.push(format!("out {p}")); }
    fn read(&mut self, _: &mut Rec, _: u32) -> u32 { let v = self.reads[self.ri]; self.ri += 1; v }
    fn write(&mut self, r: &mut Rec, n: u32) { r.push(format!("w {n}")); }
    fn seek(&mut self, r: &mut Rec, o: i32, org: u8) { r.push(format!("seek {o} {org}")); }
    fn release(&mut self, r: &mut Rec, w: u8) { r.push(format!("rel {w}")); }
    fn alloc(&mut self, r: &mut Rec, n: u32) { r.push(format!("alloc {n:x}")); }
    fn free(&mut self, r: &mut Rec) { r.push("free".into()); }
    fn delete(&mut self, r: &mut Rec, p: &str) { r.push(format!("del {p}")); }
}
#[test]
fn td4e80_one_chunk() {
    let size = 0xd000 + 0xa9000 + 0x4000;
    let mut m = Mock4e { files: vec![FoundFile { name: "a.fxs".into(), size }, FoundFile { name: "b.fxs".into(), size: 0 }], fi: 0, reads: vec![0xa9000], ri: 0 };
    let mut r = Rec::new();
    convert_xbox_saves(&mut m, &mut r);
    assert_eq!(r.log, vec!["in XBoxSaves\\a.fxs", "out D:\\a.fos", "alloc aa000", "seek 53248 0", "w 692224", "seek 16384 1", "rel 1", "rel 0", "free", "del XBoxSaves\\a.fxs", "close"]);
}

struct MockAe;
impl SeamDae50 for MockAe {
    fn archive_exists(&mut self, _: &mut Rec, _: &str) -> bool { false }
    fn open_external(&mut self, r: &mut Rec, p: &str) { r.push(format!("ext {p}")); }
    fn open_report(&mut self, _: &mut Rec, _: &str) -> bool { false }
    fn print(&mut self, r: &mut Rec, l: &str) { r.push(l.to_string()); }
    fn describe(&mut self, _: &mut Rec, _: &ReportRecord) -> String { "desc".into() }
    fn type_name(&mut self, _: &mut Rec, _: u8) -> String { "Quest".into() }
}
#[test]
fn tdae50_totals() {
    let mut m = MockAe; let mut r = Rec::new();
    let groups = vec![ReportGroup { ty: 0, records: vec![
        ReportRecord { id: 1, size: 10, flags: 0, version: 1, form: Some((false, Some("Name".into()), "ED".into())) },
        ReportRecord { id: 2, size: 30, flags: 0, version: 1, form: None },
    ] } ];
    let t = write_report(&mut m, &mut r, "rep", &groups, &[(5, "extra".into())]).unwrap();
    assert_eq!((t.count, t.size, t.min, t.max), (2, 45, 10, 30)); // size includes extra 5, count does not
    assert!(r.log.iter().any(|x| x.contains("NOT LOADED")));
    assert!(r.log.iter().any(|x| x.contains("Average Form Size: 20.00")), "{:?}", r.log);
}

struct MockCf;
impl SeamCf2b0 for MockCf {
    fn resolve(&mut self, _: &mut Rec, _: usize, _: u8) -> Option<ItemCf> { Some(ItemCf { res: true, res3: true, flag_bit: false, rv64: false, has60: false, has3c: false }) }
    fn notify25(&mut self, r: &mut Rec, i: usize) { r.push(format!("n25 {i}")); }
    fn notify33(&mut self, r: &mut Rec, i: usize) { r.push(format!("n33 {i}")); }
    fn set_global5(&mut self, r: &mut Rec) { r.push("g5".into()); }
    fn ui_call(&mut self, r: &mut Rec, w: u8) { r.push(format!("ui {w}")); }
    fn render_call(&mut self, r: &mut Rec, a: Option<i32>) { r.push(format!("render {:?}", a)); }
    fn player_chain(&mut self, _: &mut Rec) -> Option<bool> { None }
    fn global_obj(&mut self, _: &mut Rec) -> bool { false }
    fn chain_call(&mut self, r: &mut Rec) { r.push("chain".into()); }
    fn mark(&mut self, r: &mut Rec, i: usize, f: u32) { r.push(format!("mark {i} {f}")); }
    fn call145(&mut self, r: &mut Rec, i: usize) { r.push(format!("c145 {i}")); }
    fn unload_call(&mut self, r: &mut Rec, i: usize) { r.push(format!("unload {i}")); }
    fn detach_call(&mut self, r: &mut Rec, i: usize) { r.push(format!("detach {i}")); }
    fn free_res(&mut self, r: &mut Rec, i: usize) { r.push(format!("freeres {i}")); }
    fn dispose_item(&mut self, r: &mut Rec, i: usize) { r.push(format!("dispose {i}")); }
    fn free_item(&mut self, r: &mut Rec, i: usize) { r.push(format!("free {i}")); }
    fn clear_flags_bit(&mut self, r: &mut Rec, i: usize) { r.push(format!("clr {i}")); }
    fn unk14_call(&mut self, r: &mut Rec) { r.push("u14".into()); }
    fn array_free(&mut self, r: &mut Rec) { r.push("afree".into()); }
    fn unk18_call(&mut self, r: &mut Rec) { r.push("u18".into()); }
}
#[test]
fn tcf2b0_passes() {
    let mut m = MockCf; let mut r = Rec::new();
    let out = unload_all(&mut m, &mut r, 1, &[true], false);
    assert_eq!(out, 0);
    assert_eq!(r.log, vec!["n25 0", "u14", "n33 0", "clr 0", "dispose 0", "free 0", "afree", "u18"]);
}

struct Mock69 { framed: bool, pos: u32 }
impl SeamC69d0 for Mock69 {
    fn framed(&mut self, _: &mut Rec) -> bool { self.framed }
    fn read(&mut self, _: &mut Rec, n: usize) -> Vec<u8> { self.pos += n as u32; vec![0; n] }
    fn pos(&mut self, _: &mut Rec) -> u32 { self.pos }
    fn record_info(&mut self, _: &mut Rec) -> Option<(u32, String, u8, u32)> { None }
    fn version(&mut self, _: &mut Rec) -> u32 { 1 }
    fn log(&mut self, r: &mut Rec, k: u8, a: u32) { r.push(format!("log {k} {a}")); }
    fn new_value(&mut self, r: &mut Rec) -> u32 { r.push("new".into()); 1 }
    fn load_value(&mut self, r: &mut Rec, v: u32) { r.push(format!("load {v}")); }
    fn append(&mut self, r: &mut Rec, v: u32) { r.push(format!("append {v}")); }
    fn at(&mut self, r: &mut Rec, i: i16) -> u32 { r.push(format!("at {i}")); 1 }
    fn find(&mut self, r: &mut Rec, v: u32) { r.push(format!("find {v}")); }
}
#[test]
fn t69d0_empty() {
    // reads return zeros: tag=0 != BLOK but record null -> no log; count=0; index=0 -> at(0)
    let mut m = Mock69 { framed: true, pos: 0 };
    let mut r = Rec::new();
    let cur = load_topic_list(&mut m, &mut r);
    assert_eq!(cur, Some(1));
    // end check: pos 10 > start 4 + size 0, no record -> version overrun log kind 3, amount 6
    assert_eq!(r.log, vec!["at 0", "find 1", "log 3 6"]);
}

struct Mock3210 { v40: Vec<bool>, vi: usize }
impl SeamC3210 for Mock3210 {
    fn alloc_rec(&mut self, r: &mut Rec) { r.push("alloc".into()); }
    fn vcall40(&mut self, _: &mut Rec, _: u8) -> bool { let v = self.v40[self.vi]; self.vi += 1; v }
    fn find_form(&mut self, _: &mut Rec, _: u32, rf: u32) -> Option<u32> { Some(rf + 1) }
    fn values_clear(&mut self, r: &mut Rec) { r.push("vclear".into()); }
    fn free_rec(&mut self, r: &mut Rec) { r.push("free".into()); }
    fn clock(&mut self, _: &mut Rec) -> i32 { 5000 }
    fn rand(&mut self, _: &mut Rec, _: i32) -> i32 { 2000 }
    fn base_flag(&mut self, _: &mut Rec) -> bool { true }
    fn prepend(&mut self, r: &mut Rec) { r.push("prepend".into()); }
}
#[test]
fn t3210_create_ok_type() {
    let mut m = Mock3210 { v40: vec![false], vi: 0 };
    let mut r = Rec::new();
    let out = create_record(&mut m, &mut r, Some((0x15, Some(88), 9)), None).unwrap();
    assert_eq!(out.found, 10);
    assert_eq!(out.time, 3000);
    assert_eq!(out.flags, 0x20 | 0x10 | 2); // base flag sets 0x20, self-copy sets 0x10, |= 2
    assert_eq!(out.percent, [100, 100]);
}
#[test]
fn t3210_special_rescue() {
    let mut m = Mock3210 { v40: vec![], vi: 0 };
    let mut r = Rec::new();
    let out = create_record(&mut m, &mut r, Some((0x16, None, 9)), None).unwrap();
    assert_eq!(out.found, 9); // found = ref itself
}
#[test]
fn t3210_fail_clears() {
    let mut m = Mock3210 { v40: vec![false], vi: 0 };
    let mut r = Rec::new();
    let out = create_record(&mut m, &mut r, Some((0x15, None, 9)), None);
    assert!(out.is_none());
    assert_eq!(r.log, vec!["alloc", "vclear", "free"]);
}

struct MockCc { count_cell: u32 }
impl SeamCc0c0 for MockCc {
    fn details(&mut self, _: &mut Rec) -> Option<(FVec, bool)> { None }
    fn resolve_cells(&mut self, r: &mut Rec) { r.push("resolve".into()); }
    fn world_of(&mut self, _: &mut Rec) -> Option<u32> { None }
    fn pos_of(&mut self, _: &mut Rec) -> FVec { FVec::default() }
    fn parent_cell(&mut self, _: &mut Rec) -> Option<u32> { Some(31) }
    fn grid_call(&mut self, r: &mut Rec, w: u32, x: i32, y: i32, a: u32) { r.push(format!("grid {w} {x} {y} {a}")); }
    fn cell_call(&mut self, r: &mut Rec, c: u32, a: u32) { r.push(format!("cell {c} {a}")); }
    fn cell_of_ref(&mut self, _: &mut Rec) -> Option<(u32, Option<u32>, i32, i32)> { None }
    fn table_key(&mut self, _: &mut Rec, _: u8) -> u32 { 12 }
    fn map_find(&mut self, _: &mut Rec, _: u32) -> bool { false }
    fn map_add(&mut self, r: &mut Rec, k: u32) { r.push(format!("add {k}")); }
    fn entry_call(&mut self, r: &mut Rec, a: u32) { r.push(format!("entry {a}")); }
}
#[test]
fn tcc0c0_type41_noop_and_other() {
    let mut m = MockCc { count_cell: 0 };
    let mut r = Rec::new();
    let mut cnt = 0;
    place_form(&mut m, &mut r, 0x41, false, 3, &mut cnt);
    assert!(r.log.is_empty());
    assert_eq!(cnt, 0);
    place_form(&mut m, &mut r, 0x10, false, 3, &mut cnt);
    assert_eq!(r.log, vec!["add 12", "entry 3"]);
    assert_eq!(cnt, 1);
    let mut r2 = Rec::new();
    place_form(&mut m, &mut r2, 0x39, true, 3, &mut cnt);
    assert_eq!(r2.log, vec!["cell 31 3"]);
}

struct Mock8440 { framed: bool, reads: Vec<Vec<u8>>, ri: usize, off: u32 }
impl SeamC8440 for Mock8440 {
    fn framed(&mut self, _: &mut Rec) -> bool { self.framed }
    fn read(&mut self, _: &mut Rec, _: usize) -> Vec<u8> { let v = self.reads[self.ri].clone(); self.ri += 1; self.off += v.len() as u32; v }
    fn offset(&mut self, _: &mut Rec) -> u32 { self.off }
    fn header_info(&mut self, _: &mut Rec) -> Option<(u32, String, i32, u32)> { None }
    fn version(&mut self, _: &mut Rec) -> u32 { 1 }
    fn log(&mut self, r: &mut Rec, k: u8, a: u32, l: u32) { r.push(format!("log {k} {a} {l:x}")); }
    fn set_name(&mut self, r: &mut Rec, t: &str) { r.push(format!("name {t}")); }
    fn read_id(&mut self, _: &mut Rec) -> u32 { 10 }
    fn lookup(&mut self, _: &mut Rec, id: u32) -> u32 { id + 1 }
}
#[test]
fn t8440_load() {
    let mut m = Mock8440 { framed: false, reads: vec![vec![0], vec![8], vec![9], vec![10]], ri: 0, off: 0 };
    let mut r = Rec::new();
    let out = load_menu_topic(&mut m, &mut r);
    assert!(!out.name_set);
    assert_eq!((out.b08, out.b24, out.b25), (8, 9, 10));
    assert_eq!(out.quest, 11);
}
