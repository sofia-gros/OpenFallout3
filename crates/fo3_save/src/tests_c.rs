//! Tests for module C.
use crate::measured_c::*;
use crate::measured_c2::*;
use crate::Rec;

struct PurgeMock;
impl PurgeSeam for PurgeMock {
    fn remove_from_main(&mut self, r: &mut Rec, id: u32) { r.push(format!("rm_main {id}")); }
    fn sound_stop(&mut self, r: &mut Rec, id: u32) { r.push(format!("stop {id}")); }
    fn sound_reset(&mut self, r: &mut Rec, id: u32) { r.push(format!("reset {id}")); }
    fn remove_from_sub(&mut self, r: &mut Rec, sub: usize, id: u32) -> bool { r.push(format!("rm_sub{sub} {id}")); true }
    fn free_item(&mut self, r: &mut Rec, id: u32) { r.push(format!("free {id}")); }
}
#[test]
fn purge_trace() {
    let mut m = PurgeMock; let mut r = Rec::new();
    let mut items = vec![
        PurgeItem { id: 1, skip_flag: true, active: true },
        PurgeItem { id: 2, skip_flag: false, active: false },
        PurgeItem { id: 3, skip_flag: false, active: false },
    ];
    let mut subs = vec![vec![2, 3], vec![3]];
    purge_list_impl(&mut m, &mut r, &mut items, &mut subs, false);
    assert_eq!(r.log, vec!["rm_main 2", "stop 2", "reset 2", "rm_sub0 2", "free 2",
        "rm_main 3", "stop 3", "reset 3", "rm_sub0 3", "stop 3", "reset 3", "rm_sub1 3", "free 3"]);
    assert_eq!(items.len(), 1);
}

struct Mock7e;
impl SeamD7e00 for Mock7e {
    fn emit(&mut self, r: &mut Rec, k: u32, f: u32, ty: u32, o: i32, l: i32, d: i32, off: u32, fl: u8) { r.push(format!("emit {k} {f} {ty} {o} {l} {d} {off} {fl}")); }
    fn type_of_index(&mut self, _: &mut Rec, idx: u8) -> u32 { 1000 + idx as u32 }
    fn lookup_form(&mut self, _: &mut Rec, k: u32) -> Option<(u8, u32)> { if k == 2 { Some((7, 22)) } else { None } }
    fn stream_header(&mut self, r: &mut Rec, a: u32, b: i32, c: u8) { r.push(format!("hdr {a} {b} {c}")); }
    fn stream_save_changes(&mut self, r: &mut Rec) { r.push("schanges".into()); }
    fn stream_form_save(&mut self, r: &mut Rec) { r.push("sform".into()); }
    fn stream_sizes(&mut self, _: &mut Rec) -> (u32, u32, i32, u8) { (50, 20, 99, 3) }
    fn section(&mut self, _: &mut Rec, i: u32) -> Option<(u32, u32)> { if i == 3 || i == 1000 { Some((40, 15)) } else { None } }
    fn section_name(&mut self, _: &mut Rec, i: u32) -> String { format!("sec{i}") }
    fn append_entry(&mut self, r: &mut Rec, n: &str, sz: u32, p: u32) { r.push(format!("append {n} {sz} {p}")); }
}
#[test]
fn t7e00_items_and_sections() {
    let mut m = Mock7e; let mut r = Rec::new();
    let items = vec![
        MapItem { key: 1, owner: 5, data: Some((0x41, 9, 30, 40)), form: None },
        MapItem { key: 2, owner: 6, data: None, form: None },
        MapItem { key: 3, owner: 7, data: None, form: None },
    ];
    save_all_changes(&mut m, &mut r, &items);
    assert_eq!(r.log, vec![
        "emit 1 0 1001 5 30 40 0 9", // index masked 0x41 & 0x3f = 1
        "hdr 22 6 7", "schanges", "sform", "emit 2 22 7 6 30 99 20 3",
        "append sec3 25 15", "append sec1000 25 15"]);
}

struct MockDd { probes: std::collections::HashMap<u32, FormProbe> }
impl SeamDd2e0 for MockDd {
    fn lookup(&mut self, _: &mut Rec, id: u32) -> Option<FormProbe> { self.probes.get(&id).cloned() }
    fn write(&mut self, r: &mut Rec, b: &[u8]) { r.push(format!("write {:?}", b)); }
    fn save_form(&mut self, r: &mut Rec, id: u32) { r.push(format!("save {id}")); }
    fn save_buffer(&mut self, r: &mut Rec, id: u32) -> u32 { r.push(format!("buf {id}")); 12 }
    fn header_log(&mut self, r: &mut Rec, t: u8, id: u32, sz: u16) { r.push(format!("hlog {t} {id} {sz}")); }
    fn form_type(&mut self, _: &mut Rec, _: u32) -> u8 { 7 }
    fn clear_form(&mut self, r: &mut Rec, id: u32) { r.push(format!("clear {id}")); }
    fn warn_no_enchant(&mut self, r: &mut Rec, id: u32) { r.push(format!("warn {id}")); }
}
#[test]
fn tdd2e0_counts() {
    let mut probes = std::collections::HashMap::new();
    probes.insert(1, FormProbe { bound: true, spell: false, enchantable: None, created: false });
    probes.insert(2, FormProbe { bound: true, spell: false, enchantable: Some(Some(50)), created: true });
    probes.insert(3, FormProbe { bound: false, spell: false, enchantable: Some(None), created: false });
    let mut m = MockDd { probes };
    let mut r = Rec::new();
    save_special_forms(&mut m, &mut r, &[1, 2, 3], false);
    // count: id1 bound +1; id2 enchant-created +1 and bound +1; id3 skipped -> 3
    assert_eq!(r.log[0], "write [3, 0, 0, 0]");
    assert!(r.log.contains(&"save 50".to_string()));
    assert!(r.log.contains(&"save 2".to_string()));
}

struct Mock73 { bytes: Vec<u8>, bi: usize, ids: Vec<u32>, ii: usize, next_resp: u32 }
impl SeamC73c0 for Mock73 {
    fn read_byte(&mut self, _: &mut Rec) -> u8 { let v = self.bytes[self.bi]; self.bi += 1; v }
    fn read_i8(&mut self, _: &mut Rec) -> i8 { let v = self.bytes[self.bi] as i8; self.bi += 1; v }
    fn read_id(&mut self, _: &mut Rec) -> u32 { let v = self.ids[self.ii]; self.ii += 1; v }
    fn read_u32(&mut self, _: &mut Rec) -> u32 { 77 }
    fn new_response(&mut self, r: &mut Rec) -> u32 { r.push("new".into()); self.next_resp += 1; self.next_resp }
    fn load_response(&mut self, r: &mut Rec, v: u32) { r.push(format!("load {v}")); }
    fn lookup(&mut self, _: &mut Rec, id: u32) -> u32 { id + 1000 }
}
#[test]
fn t73c0_load_list() {
    let mut m = Mock73 { bytes: vec![2, 1], bi: 0, ids: vec![0, 55, 0], ii: 0, next_resp: 100 };
    let mut r = Rec::new();
    let out = load_response_list(&mut m, &mut r);
    assert_eq!(out.items.len(), 2);
    assert_eq!(out.selected, Some(1));
    assert_eq!(out.info, 0);
    assert_eq!(out.topic, 1055);
    assert_eq!(out.state, 77);
}

struct Mock6250 { info: Option<IVec>, valid: bool }
impl SeamC6250 for Mock6250 {
    fn get_info(&mut self, r: &mut Rec, _: u8) -> Option<IVec> { r.push("vcall".into()); self.info }
    fn validate(&mut self, r: &mut Rec, n: u8, _: IVec) -> bool { r.push(format!("validate {n}")); self.valid }
    fn create_sound(&mut self, r: &mut Rec, t: u32, mode: i32, n: u8) -> (i32, u8, i32) { r.push(format!("create {t} {mode:x} {n}")); (1, 2, 3) }
    fn set_info(&mut self, r: &mut Rec, i: IVec) { r.push(format!("setinfo {}", i.x)); }
    fn set_vol(&mut self, r: &mut Rec, v: i32) { r.push(format!("vol {v}")); }
    fn set_pos(&mut self, r: &mut Rec, x: f32, y: f32, z: f32) { r.push(format!("pos {x} {y} {z}")); }
    fn set_scale(&mut self, r: &mut Rec, v: f32) { r.push(format!("scale {v}")); }
    fn set_zero(&mut self, r: &mut Rec, v: i32) { r.push(format!("zero {v}")); }
}
#[test]
fn t6250_a1_null_tail_only() {
    let mut m = Mock6250 { info: None, valid: true };
    let mut r = Rec::new();
    let n = Node6250 { info: None, unk34: None };
    play_node_sound(&mut m, &mut r, None, None, None, false, true, IVec::default(), &n, &n, &n);
    assert_eq!(r.log, vec!["vcall", "vol 1", "pos 0 0 0", "scale 1", "zero 0"]);
}
#[test]
fn t6250_validate_fail_returns() {
    let mut m = Mock6250 { info: Some(IVec { x: 1065353216, y: 0, z: 0 }), valid: false };
    let mut r = Rec::new();
    let n = Node6250 { info: None, unk34: Some(3) };
    play_node_sound(&mut m, &mut r, Some((8, None)), None, None, false, true, IVec::default(), &n, &n, &n);
    assert!(!r.log.iter().any(|x| x.starts_with("vol")), "{:?}", r.log);
}

struct Mock41 { purge: PurgeMock }
impl PurgeSeam for Mock41 {
    fn remove_from_main(&mut self, r: &mut Rec, id: u32) { self.purge.remove_from_main(r, id); }
    fn sound_stop(&mut self, r: &mut Rec, id: u32) { self.purge.sound_stop(r, id); }
    fn sound_reset(&mut self, r: &mut Rec, id: u32) { self.purge.sound_reset(r, id); }
    fn remove_from_sub(&mut self, r: &mut Rec, s: usize, id: u32) -> bool { self.purge.remove_from_sub(r, s, id) }
    fn free_item(&mut self, r: &mut Rec, id: u32) { self.purge.free_item(r, id); }
}
impl SeamC41f0 for Mock41 {
    fn check_active(&mut self, r: &mut Rec) -> bool { r.push("check".into()); true }
    fn player_flag(&mut self, _: &mut Rec) -> Option<bool> { None }
    fn lookup_sound(&mut self, r: &mut Rec, n: &str) -> u32 { r.push(format!("lookup {n}")); 55 }
    fn update_signals(&mut self, r: &mut Rec, f: bool) { r.push(format!("update {f}")); }
}
#[test]
fn t41f0_force() {
    let mut m = Mock41 { purge: PurgeMock };
    let mut r = Rec::new();
    let mut st = RadioTick { last: 10, now: 20, limit: 100, disabled: false, d0: 1, d4: 0, d8: 0 };
    let ok = radio_tick(&mut m, &mut r, &mut st, true, &[], &[]);
    assert!(ok);
    assert_eq!(st.d4, 0); // set during tick then cleared at end
    assert_eq!(st.d8, 55);
    assert_eq!(r.log, vec!["lookup AMLRadio", "update true"]);
}

struct MockDbd { reads: Vec<Vec<u8>>, ri: usize }
impl SeamDbd30 for MockDbd {
    fn read(&mut self, _: &mut Rec, _: usize) -> Vec<u8> { let v = self.reads[self.ri].clone(); self.ri += 1; v }
    fn seek(&mut self, r: &mut Rec, o: i32, org: u8) { r.push(format!("seek {o} {org}")); }
    fn read_id_block(&mut self, _: &mut Rec, n: usize) -> Vec<u8> { vec![0xabu8; n] }
    fn confirm(&mut self, r: &mut Rec, msg: &str) -> i32 { r.push(format!("confirm {msg}")); 1 }
}
#[test]
fn tdbd30_con_prefix() {
    let mut magic = b"FO3SAVEGAME".to_vec();
    let mut first = b"CON ".to_vec(); first.extend_from_slice(&[0; 7]);
    let mut m = MockDbd { reads: vec![first, magic.clone(), vec![0], vec![0x7d], vec![42, 0, 0, 0]], ri: 0 };
    magic.clear();
    let mut r = Rec::new();
    let (size, out) = read_save_header(&mut m, &mut r, "FO3SAVEGAME", 0x40, false);
    assert_eq!(size, 42);
    assert_eq!(out.file_offset, 0xd000);
    assert_eq!(out.minor, 0x7d);
}
#[test]
fn tdbd30_version_warn_decline() {
    let first = b"FO3SAVEGAME".to_vec();
    let mut m = MockDbd { reads: vec![first, vec![1], vec![0x10], vec![9, 0, 0, 0]], ri: 0 };
    let mut r = Rec::new();
    // confirm returns 1 here -> not declined; use major=1 triggers warn
    let (size, _) = read_save_header(&mut m, &mut r, "FO3SAVEGAME", 0x40, true);
    assert_eq!(size, 9);
    assert!(r.log.iter().any(|x| x.starts_with("confirm Save game version is 1.16")), "{:?}", r.log);
}

struct Mock35 { resolved: std::collections::HashSet<u32> }
impl SeamC35e0 for Mock35 {
    fn resolve(&mut self, _: &mut Rec, id: u32) -> bool { self.resolved.contains(&id) }
    fn values_load(&mut self, r: &mut Rec, id: u32) { r.push(format!("vload {id}")); }
    fn values_clear(&mut self, r: &mut Rec, id: u32) { r.push(format!("vclear {id}")); }
    fn free(&mut self, r: &mut Rec, id: u32) { r.push(format!("free {id}")); }
    fn find_owner(&mut self, _: &mut Rec, k: u32) -> u32 { k + 500 }
    fn version(&mut self, _: &mut Rec) -> u8 { 9 }
}
#[test]
fn t35e0_unresolved_removed() {
    let mut m = Mock35 { resolved: [1u32].into_iter().collect() };
    let mut r = Rec::new();
    let mut records = vec![Some(OwnerRec { id: 1, resolved: false }), Some(OwnerRec { id: 2, resolved: false })];
    let mut owners = vec![Some(OwnerRec { id: 1, resolved: false }), Some(OwnerRec { id: 2, resolved: false })];
    let mut refs = vec![Some(1u32)];
    let (h1, _) = resolve_records(&mut m, &mut r, &mut records, &mut owners, &mut refs, Some(7), None);
    assert_eq!(h1, Some(507));
    assert_eq!(owners.len(), 1);
    assert_eq!(records.len(), 1);
    assert_eq!(refs.len(), 1); // version 9 < 10 -> refs untouched... canon returns before ref pass
}

struct Mock8e { actor_ok: bool }
impl SeamC8e30 for Mock8e {
    fn actor_check(&mut self, _: &mut Rec) -> bool { self.actor_ok }
    fn saved_topic(&mut self, r: &mut Rec) -> Option<u32> { r.push("saved".into()); Some(90) }
    fn select_first(&mut self, _: &mut Rec, _: u32) -> bool { true }
    fn list_contains(&mut self, _: &mut Rec, _: u32) -> bool { false }
    fn list_append(&mut self, r: &mut Rec, t: u32) { r.push(format!("append {t}")); }
    fn pick_info(&mut self, _: &mut Rec, _: u32) -> Option<u32> { Some(5) }
    fn quest_of(&mut self, _: &mut Rec, _: u32) -> u32 { 6 }
    fn new_topic(&mut self, r: &mut Rec, _: u32, t: u32, _: u32) -> u32 { r.push(format!("new {t}")); 70 }
    fn release_topic(&mut self, r: &mut Rec, t: u32) { r.push(format!("release {t}")); }
    fn topic_flag2(&mut self, _: &mut Rec, _: u32) -> bool { false }
    fn store_saved(&mut self, r: &mut Rec, t: u32) { r.push(format!("store {t}")); }
    fn mark_changed(&mut self, r: &mut Rec, f: u32) { r.push(format!("mark {f:x}")); }
    fn sort_list(&mut self, r: &mut Rec) { r.push("sort".into()); }
}
#[test]
fn t8e30_greeting_filter_and_save() {
    let mut m = Mock8e { actor_ok: false };
    let mut r = Rec::new();
    let topics = vec![
        TopicSrc { id: 0xfd, flags: 0, info: None },
        TopicSrc { id: 20, flags: 1, info: None },
    ];
    build_topic_list(&mut m, &mut r, &topics, false, false);
    // greeting skipped (greetings=false); topic 20: saved topic added (added=true),
    // so the info path sets create=false: no new topic, no store (canon trace)
    assert_eq!(r.log, vec!["saved", "append 90", "sort"]);
}

struct Mock3bb { purge: PurgeMock }
impl PurgeSeam for Mock3bb {
    fn remove_from_main(&mut self, r: &mut Rec, id: u32) { self.purge.remove_from_main(r, id); }
    fn sound_stop(&mut self, r: &mut Rec, id: u32) { self.purge.sound_stop(r, id); }
    fn sound_reset(&mut self, r: &mut Rec, id: u32) { self.purge.sound_reset(r, id); }
    fn remove_from_sub(&mut self, r: &mut Rec, s: usize, id: u32) -> bool { self.purge.remove_from_sub(r, s, id) }
    fn free_item(&mut self, r: &mut Rec, id: u32) { self.purge.free_item(r, id); }
}
impl SeamC3bb0 for Mock3bb {
    fn find_entry(&mut self, _: &mut Rec, _: u32) -> Option<usize> { None }
    fn find_station(&mut self, _: &mut Rec, _: u32) -> Option<usize> { Some(0) }
    fn create_station(&mut self, r: &mut Rec, _: u32) -> Option<usize> { r.push("mkstation".into()); Some(0) }
    fn create_entry(&mut self, r: &mut Rec) -> usize { r.push("mkentry".into()); 0 }
    fn prepend_main(&mut self, r: &mut Rec, e: usize) { r.push(format!("pre_main {e}")); }
    fn prepend_station(&mut self, r: &mut Rec, st: usize, e: usize) { r.push(format!("pre_st {st} {e}")); }
    fn timer_stop(&mut self, r: &mut Rec, e: usize, w: u8) { r.push(format!("tstop {e} {w}")); }
    fn timer_reset(&mut self, r: &mut Rec, e: usize, w: u8) { r.push(format!("treset {e} {w}")); }
    fn clock(&mut self, _: &mut Rec) -> i32 { 1000 }
}
#[test]
fn t3bb0_enable_new_entry() {
    let mut m = Mock3bb { purge: PurgeMock };
    let mut r = Rec::new();
    let mut entries: Vec<EntryState> = vec![EntryState { active: false, owner: 0 }];
    let mut stations = vec![Station { id: 1, flags: 0x100, unk0c: 0 }];
    set_listener(&mut m, &mut r, false, Some((0x15, Some(77))), &mut entries, &mut stations, &[], &[], true);
    assert_eq!(r.log, vec!["mkentry", "pre_main 0", "pre_st 0 0"]);
    assert!(entries[0].active);
    assert_eq!(stations[0].flags & 1, 1);
    assert_eq!(stations[0].flags & 0x100, 0); // bit8 cleared
    assert_eq!(stations[0].unk0c, 1050);
}
