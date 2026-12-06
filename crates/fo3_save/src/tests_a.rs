//! Tests for module A — expectations derived from the canon traces (MAPPING.md).
use crate::measured_a::*;
use crate::Rec;

struct MockA { bytes: Vec<u8>, u32s: Vec<u32> }
impl SeamA7080 for MockA {
    fn save_byte(&mut self, r: &mut Rec, v: u8) { r.push(format!("byte {v}")); self.bytes.push(v); }
    fn save_u32(&mut self, r: &mut Rec, v: u32) { r.push(format!("u32 {v}")); self.u32s.push(v); }
    fn save_record(&mut self, r: &mut Rec) { r.push("record".into()); }
    fn key_of(&mut self, r: &mut Rec, k: u32) -> u16 { r.push(format!("key {k}")); 0x1234 }
}
fn node(has: bool, next: Option<Box<NodeA>>) -> Box<NodeA> { Box::new(NodeA { has_value: has, next }) }

#[test]
fn t7080_counts_and_slots() {
    let mut m = MockA { bytes: vec![], u32s: vec![] };
    let mut r = Rec::new();
    let o = OwnerA { first: Some(node(true, Some(node(true, Some(node(false, None)))))),
        slot08: None, slot0c: None, slot10: Some(7), slot14: None, slot18: None };
    let c = save_record_list(&mut m, &mut r, &o);
    assert_eq!(c, 2);
    assert_eq!(m.bytes, vec![0, 0xff]); // placeholder then 0xff for null key slot
    assert_eq!(m.u32s, vec![0, 7, 0, 0]);
    assert!(r.log.contains(&"backpatch_count=2".to_string()));
}

struct MockB { framed: bool, pos: i64 }
impl SeamB66e0 for MockB {
    fn framed(&mut self, _: &mut Rec) -> bool { self.framed }
    fn write(&mut self, r: &mut Rec, b: &[u8]) { r.push(format!("write {}", b.len())); self.pos += b.len() as i64; }
    fn pos(&mut self, _: &mut Rec) -> i64 { self.pos }
    fn save_item(&mut self, r: &mut Rec) { r.push("item".into()); self.pos += 10; }
    fn key_of(&mut self, r: &mut Rec, k: u32) -> i32 { r.push(format!("key {k}")); 42 }
    fn debug_log(&mut self, r: &mut Rec, sz: i64) { r.push(format!("dbg {sz}")); }
}
#[test]
fn t66e0_framed_two_items() {
    let mut m = MockB { framed: true, pos: 0 };
    let mut r = Rec::new();
    let o = OwnerB { first: Some(Box::new(NodeB { has_data: true, next: Some(Box::new(NodeB { has_data: true, next: Some(Box::new(NodeB { has_data: false, next: None })) })) })), cached: None };
    save_list_framed(&mut m, &mut r, &o, false, None);
    assert!(r.log.contains(&"backpatch_at=6 count=2".to_string()), "{:?}", r.log);
    // size backpatch: pos after all writes minus size slot pos (4)
    assert!(r.log.iter().any(|x| x.starts_with("backpatch_size_at=4")), "{:?}", r.log);
}

struct MockC { hits: std::collections::HashMap<u32, u32>, created: std::collections::HashMap<u32, Option<(bool, i32)>>, fill_v: u32 }
impl SeamC7b0 for MockC {
    fn create_list(&mut self, r: &mut Rec) { r.push("create_list".into()); }
    fn destroy_list(&mut self, r: &mut Rec) { r.push("destroy_list".into()); }
    fn lookup(&mut self, r: &mut Rec, k: u32) -> Option<u32> { r.push(format!("lookup {k}")); self.hits.get(&k).copied() }
    fn create_item(&mut self, r: &mut Rec, k: u32) -> Option<(bool, i32)> { r.push(format!("create_item {k}")); self.created.get(&k).copied().flatten() }
    fn fill(&mut self, r: &mut Rec, k: u32, res: i32) -> u32 { r.push(format!("fill {k} {res}")); self.fill_v }
    fn notify(&mut self, r: &mut Rec) { r.push("notify".into()); }
    fn release_item(&mut self, r: &mut Rec, k: u32) { r.push(format!("release {k}")); }
}
#[test]
fn t7b0_max_from_hits() {
    let mut hits = std::collections::HashMap::new(); hits.insert(1, 3); hits.insert(2, 9);
    let mut m = MockC { hits, created: Default::default(), fill_v: 0 };
    let mut r = Rec::new();
    let mut o = OwnerC { first: Some(Box::new(NodeC { key: 1, has_item: true, next: Some(Box::new(NodeC { key: 2, has_item: true, next: Some(Box::new(NodeC { key: 0, has_item: false, next: None })) })) })), f74: 9, f75: 9, f80: 9, f8c: 0 };
    recompute_max(&mut m, &mut r, &mut o);
    assert_eq!(o.f8c, 10);
    assert_eq!((o.f74, o.f75, o.f80), (0, 0x7d, 0x7d));
}
#[test]
fn t7b0_created_list_and_resolve() {
    let mut created = std::collections::HashMap::new(); created.insert(5, Some((true, 2)));
    let mut m = MockC { hits: Default::default(), created, fill_v: 7 };
    let mut r = Rec::new();
    let mut o = OwnerC { first: Some(Box::new(NodeC { key: 5, has_item: true, next: Some(Box::new(NodeC { key: 0, has_item: false, next: None })) })), f74: 0, f75: 0, f80: 0, f8c: 0 };
    recompute_max(&mut m, &mut r, &mut o);
    assert_eq!(o.f8c, 8);
    assert!(r.log.contains(&"fill 5 2".to_string()));
    assert!(r.log.contains(&"notify".to_string()));
}

struct MockD { framed: bool, pos: i64 }
impl SeamD7fc0 for MockD {
    fn framed(&mut self, _: &mut Rec) -> bool { self.framed }
    fn write(&mut self, r: &mut Rec, b: &[u8]) { r.push(format!("w {:?}", b)); self.pos += b.len() as i64; }
    fn write_id(&mut self, r: &mut Rec, v: u32) { r.push(format!("id {v}")); self.pos += 4; }
    fn pos(&mut self, _: &mut Rec) -> i64 { self.pos }
    fn debug_log(&mut self, r: &mut Rec, sz: i64) { r.push(format!("dbg {sz}")); }
}
#[test]
fn t7fc0_topic_bytes() {
    let mut m = MockD { framed: false, pos: 0 };
    let mut r = Rec::new();
    let t = TopicD { text: "AB".into(), f08: 1, f24: 2, f25: 3, f14: Some(11), f28: None, f18: Some(13) };
    save_menu_topic(&mut m, &mut r, &t, false, None);
    assert_eq!(r.log, vec!["w [2]", "w [65, 66]", "w [1]", "w [2]", "w [3]", "id 11", "id 0", "id 13"]);
}

struct MockE;
impl SeamE10e0 for MockE {
    fn enter_cs(&mut self, r: &mut Rec) { r.push("enter".into()); }
    fn leave_cs(&mut self, r: &mut Rec) { r.push("leave".into()); }
    fn set_enabled(&mut self, r: &mut Rec, e: bool) { r.push(format!("set_enabled {e}")); }
    fn sound_stop(&mut self, r: &mut Rec, w: &str) { r.push(format!("stop {w}")); }
    fn sound_reset(&mut self, r: &mut Rec, w: &str) { r.push(format!("reset {w}")); }
    fn payload_release(&mut self, r: &mut Rec) { r.push("release".into()); }
    fn payload_free(&mut self, r: &mut Rec) { r.push("free".into()); }
    fn global_stop(&mut self, r: &mut Rec) { r.push("gstop".into()); }
    fn global_reset(&mut self, r: &mut Rec) { r.push("greset".into()); }
    fn ui_clear(&mut self, r: &mut Rec) { r.push("uiclear".into()); }
    fn ui_event(&mut self, r: &mut Rec, a: i32, b: i32, c: i32) { r.push(format!("uievent {a} {b} {c}")); }
}
#[test]
fn t10e0_disable_broadcast() {
    let mut m = MockE; let mut r = Rec::new();
    let mut rec_e = RecE { flags: 0x20 | 0x10, has_payload: true, receivers: vec![true, false] };
    set_broadcast(&mut m, &mut r, false, Some(&mut rec_e), false, false, false);
    assert_eq!(r.log, vec!["enter", "set_enabled false", "stop recv0", "reset recv0", "release", "free", "leave"]);
    assert_eq!(rec_e.flags & 0x30, 0);
    assert!(!rec_e.has_payload);
}
#[test]
fn t10e0_disabled_global() {
    let mut m = MockE; let mut r = Rec::new();
    set_broadcast(&mut m, &mut r, true, None, false, false, true);
    assert!(r.log.is_empty());
}

struct MockF;
impl SeamF13c0 for MockF {
    fn write(&mut self, r: &mut Rec, b: &[u8], _: i32) { r.push(format!("write {:?}", b)); }
    fn write_str(&mut self, r: &mut Rec, _: i32) { r.push("write_str".into()); }
    fn write_form(&mut self, r: &mut Rec, f: Option<u32>, _: i32) { r.push(format!("form {:?}", f)); }
    fn tell(&mut self, r: &mut Rec) -> i32 { r.push("tell".into()); 100 }
    fn set_count(&mut self, r: &mut Rec, c: i32, p: i32) { r.push(format!("set_count {c} @{p}")); }
    fn save_sub(&mut self, r: &mut Rec, f: u32) { r.push(format!("sub {f}")); }
}
#[test]
fn t13c0_sections() {
    let mut m = MockF; let mut r = Rec::new();
    save_dialogue_globals(&mut m, &mut r, 3, 1,
        &[Some(EntryF1 { form: 10, bytes: [1, 2, 3, 4] }), None, Some(EntryF1 { form: 11, bytes: [5, 6, 7, 8] })],
        &[Some(EntryF2 { form: 20 })],
        &[Some(30), Some(31), Some(32)],
        Some(40), None);
    assert!(r.log.contains(&"set_count 2 @100".to_string()));
    assert!(r.log.contains(&"set_count 1 @100".to_string()));
    assert!(r.log.contains(&"set_count 3 @100".to_string()));
    assert!(r.log.contains(&"form None".to_string()));
}

#[test]
fn tda780_parse() {
    let p = parse_save_name("C:\\Saves\\Save 12 - Hero, Tenpenny Tower, Playing Time 01.02.03.ess", "> ").unwrap();
    assert_eq!(p.number, Some(12));
    assert_eq!(p.playing_time.as_deref(), Some("01:02:03"));
    // canon trace: start after 2nd-from-last comma +2, skip first word -> " Tower"
    assert_eq!(p.location.as_deref(), Some(">  Tower"));
    assert!(parse_save_name("Save X - no markers", "").is_none());
}
