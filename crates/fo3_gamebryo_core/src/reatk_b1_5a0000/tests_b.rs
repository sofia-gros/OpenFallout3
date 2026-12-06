//! Tests for module group B. Expectations derived from the canon traces
//! (see MAPPING.md derivation table) before any test run.
use crate::reatk_b1_5a0000::measured_b_005a2f20::*;
use crate::reatk_b1_5a0000::measured_b_005aa240::*;
use crate::reatk_b1_5a0000::measured_b_005ab640::*;
use crate::reatk_b1_5a0000::measured_b_005baec0::*;
use crate::reatk_b1_5a0000::measured_b_005b08c0::*;

#[test]
fn register_clamps_and_copies() {
    let mut reg: Vec<Option<ActorValueInfo>> = vec![None, None];
    let args: Vec<i32> = (0..20).collect();
    register_actor_value(&mut reg, 0, 3, 9, 11, 12, 13, 20, &args);
    let info = reg[0].clone().unwrap();
    assert_eq!(info.enum_count, 15);
    assert_eq!(info.values, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]);
    assert_eq!((info.section, info.flags, info.derived, info.mapping, info.callback), (3, 9, 11, 12, 13));
    // occupied slot: untouched
    register_actor_value(&mut reg, 0, 99, 99, 0, 0, 0, 1, &args);
    assert_eq!(reg[0].clone().unwrap().section, 3);
    // count 3
    register_actor_value(&mut reg, 1, 0, 0, 0, 0, 0, 3, &args);
    let i1 = reg[1].clone().unwrap();
    assert_eq!(i1.enum_count, 3);
    assert_eq!(&i1.values[..3], &[0, 1, 2]);
}

#[test]
fn register_negative_count() {
    let mut reg: Vec<Option<ActorValueInfo>> = vec![None];
    register_actor_value(&mut reg, 0, 0, 0, 0, 0, 0, -1, &[]);
    assert_eq!(reg[0].clone().unwrap().enum_count, -1);
}

#[derive(Default)]
struct TopicRec {
    written: u32,
    cast: usize,
    reports: Vec<(u32, u32, u32)>,
}
impl TopicRefSeams for TopicRec {
    fn write_id_through_file(&mut self, id: &mut u32, _f: usize) { *id = self.written; }
    fn file_of_owner(&mut self, _o: usize) -> usize { 1 }
    fn form_by_id(&mut self, _id: u32) -> usize { 55 }
    fn dynamic_cast_topic(&mut self, _f: usize) -> usize { self.cast }
    fn owner_name(&mut self, _o: usize) -> u32 { 1234 }
    fn report_bad_ref(&mut self, id: u32, name: u32, owner: u32) { self.reports.push((id, name, owner)); }
}

#[test]
fn topic_resolve_cases() {
    // cast succeeds
    let mut reference = 88usize;
    let mut rec = TopicRec { written: 88, cast: 900, reports: vec![] };
    resolve_topic_reference(&mut reference, 3, 66, &mut rec);
    assert_eq!(reference, 900);
    assert!(rec.reports.is_empty());
    // cast fails, written-back id nonzero -> report (id, name, owner_id)
    let mut reference2 = 88usize;
    let mut rec2 = TopicRec { written: 88, cast: 0, reports: vec![] };
    resolve_topic_reference(&mut reference2, 3, 66, &mut rec2);
    assert_eq!(reference2, 0);
    assert_eq!(rec2.reports, vec![(88, 1234, 66)]);
    // cast fails, written-back id zero -> no report
    let mut reference3 = 88usize;
    let mut rec3 = TopicRec { written: 0, cast: 0, reports: vec![] };
    resolve_topic_reference(&mut reference3, 3, 66, &mut rec3);
    assert!(rec3.reports.is_empty());
}

#[derive(Default)]
struct PkgRec {
    location: usize,
    check_zero: bool,
    reference: usize,
    object: usize,
    extra_target: usize,
    log: Vec<String>,
}
impl PackageSeams for PkgRec {
    fn item_location(&mut self, _i: usize) -> usize { self.location }
    fn location_check_zero(&mut self, _l: usize) -> bool { self.check_zero }
    fn location_reference(&mut self, _l: usize) -> usize { self.reference }
    fn reference_object(&mut self, _r: usize) -> usize { self.object }
    fn reference_extra_target(&mut self, _r: usize) -> usize { self.extra_target }
    fn make_target(&mut self) -> usize { self.log.push("make".into()); 500 }
    fn target_init_a(&mut self, _t: usize) { self.log.push("init_a".into()); }
    fn target_init_b(&mut self, _t: usize, _r: usize) { self.log.push("init_b".into()); }
    fn target_update(&mut self, _t: usize, _i: usize) { self.log.push("update".into()); }
    fn form_by_id(&mut self, _id: u32) -> usize { 60 }
    fn cast_weapon(&mut self, _f: usize) -> usize { 61 }
}

#[test]
fn package_builds_target_and_skips_update() {
    let mut data = PackageData { target: 0, weapon: 1234 };
    let mut rec = PkgRec { location: 1, check_zero: true, reference: 2, object: 777, extra_target: 3, log: vec![] };
    package_update(&mut data, 9, 777, 888, &mut rec);
    assert_eq!(data.target, 500);
    assert_eq!(rec.log, vec!["make", "init_a", "init_b"]);
    assert_eq!(data.weapon, 61);
}

#[test]
fn package_existing_target_updates() {
    let mut data = PackageData { target: 42, weapon: 0 };
    let mut rec = PkgRec { location: 1, check_zero: true, reference: 2, object: 777, extra_target: 3, log: vec![] };
    package_update(&mut data, 9, 777, 888, &mut rec);
    assert_eq!(rec.log, vec!["update"]);
}

#[test]
fn package_object_not_global_builds_nothing() {
    let mut data = PackageData { target: 0, weapon: 0 };
    let mut rec = PkgRec { location: 1, check_zero: true, reference: 2, object: 555, extra_target: 3, log: vec![] };
    package_update(&mut data, 9, 777, 888, &mut rec);
    assert_eq!(data.target, 0);
    assert!(rec.log.is_empty());
}

#[derive(Default)]
struct PropRec { log: Vec<String>, bit1: bool }
impl FlagPropSeams for PropRec {
    fn linked_object(&mut self) -> usize { 31 }
    fn set_flags_on(&mut self, o: usize, f: u32) { self.log.push(format!("setflags:{o}:{f:#x}")); }
    fn manager_test_bit1(&mut self) -> bool { self.log.push("testbit".into()); self.bit1 }
    fn reset_routine(&mut self, a: i32) { self.log.push(format!("reset:{a}")); }
    fn manager_set_flag(&mut self, v: bool) { self.log.push(format!("mgrset:{v}")); }
    fn alternate_routine(&mut self) { self.log.push("alt".into()); }
}

#[test]
fn propagate_cases() {
    let mut rec = PropRec { log: vec![], bit1: true };
    propagate_flags((1 << 11) | (1 << 5), &mut rec);
    assert_eq!(rec.log, vec!["setflags:31:0x10", "testbit", "reset:0", "mgrset:true"]);
    let mut rec2 = PropRec::default();
    propagate_flags(0, &mut rec2);
    assert_eq!(rec2.log, vec!["alt"]);
    let mut rec3 = PropRec::default();
    propagate_flags(1 << 11, &mut rec3);
    assert_eq!(rec3.log, vec!["setflags:31:0x10", "alt"]);
}

#[derive(Default)]
struct DecRec {
    base: bool,
    node: usize,
    parent: usize,
    children: u32,
    log: Vec<String>,
}
impl DecalSeams for DecRec {
    fn base_update(&mut self, _t: f32) -> bool { self.base }
    fn property_alpha_write(&mut self, a: f32) { self.log.push(format!("alpha:{a}")); }
    fn decal_node(&mut self) -> usize { self.node }
    fn detach_geometry(&mut self, _n: usize) { self.log.push("detach_geo".into()); }
    fn node_parent(&mut self, _n: usize) -> usize { self.parent }
    fn register_with_parent(&mut self, _p: usize) { self.log.push("register".into()); }
    fn node_child_count(&mut self, _n: usize) -> u32 { self.children }
    fn detach_node_from_parent(&mut self, _n: usize) { self.log.push("detach_node".into()); }
    fn decrement_global_counter(&mut self) { self.log.push("dec".into()); }
}

#[test]
fn decal_cases() {
    // finished short-circuit
    let mut fx = DecalEffect { finished: true, age: 0.0, lifetime: 1.0 };
    let mut rec = DecRec::default();
    assert!(!decal_update(&mut fx, 0.0, &mut rec));
    assert!(rec.log.is_empty());
    // within lifetime: alpha = age/lifetime, result passthrough
    let mut fx2 = DecalEffect { finished: false, age: 0.5, lifetime: 2.0 };
    let mut rec2 = DecRec { base: true, ..Default::default() };
    assert!(decal_update(&mut fx2, 0.0, &mut rec2));
    assert_eq!(rec2.log, vec!["alpha:0.25"]);
    assert!(!fx2.finished);
    // past lifetime, full chain
    let mut fx3 = DecalEffect { finished: false, age: 3.0, lifetime: 2.0 };
    let mut rec3 = DecRec { base: false, node: 10, parent: 20, children: 0, log: vec![] };
    assert!(!decal_update(&mut fx3, 0.0, &mut rec3));
    assert_eq!(rec3.log, vec!["alpha:1.5", "detach_geo", "register", "detach_node", "dec"]);
    assert!(fx3.finished);
    // past lifetime, no parent: no register/detach_node, still finished
    let mut fx4 = DecalEffect { finished: false, age: 3.0, lifetime: 2.0 };
    let mut rec4 = DecRec { base: true, node: 10, parent: 0, children: 0, log: vec![] };
    assert!(decal_update(&mut fx4, 0.0, &mut rec4));
    assert_eq!(rec4.log, vec!["alpha:1.5", "detach_geo"]);
    assert!(fx4.finished);
}
