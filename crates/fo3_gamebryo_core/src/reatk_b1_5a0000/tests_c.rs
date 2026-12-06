//! Tests for module group C. Expectations derived from the canon traces
//! (see MAPPING.md derivation table) before any test run.
use crate::reatk_b1_5a0000::measured_a_005a1a10::ScaleSeams;
use crate::reatk_b1_5a0000::measured_c_005a1b70::*;
use crate::reatk_b1_5a0000::measured_c_005b3d10::*;
use crate::reatk_b1_5a0000::measured_c_005b5070::*;
use crate::reatk_b1_5a0000::measured_c_005b3900::*;
use crate::reatk_b1_5a0000::measured_c_005a6f80::*;
use crate::reatk_b1_5a0000::measured_c_005b4ef0::*;
use crate::reatk_b1_5a0000::measured_c_005b3b10::*;

fn seams() -> ScaleSeams<'static> {
    ScaleSeams { manager_flag: &|| false, manager_mode: 1, manager_magnitude: &|| 1.0 }
}

#[test]
fn item_value_table_and_override() {
    // We cannot observe the inner scale result (canon discards it); the
    // observable trace is which seams fire. Use magnitude path: manager
    // flag/mode off, so only the table/kind seams matter — assert no panic
    // and correct index routing via a kind_index that records its input.
    use std::cell::Cell;
    let seen = Cell::new(999u32);
    let table: Vec<f32> = (0..16).map(|i| i as f32).collect();
    let item = ValueItem { kind: 7, flags: 0, override_value: 42.0, magnitude: -3.0 };
    item_scaled_value(Some(&item), 0, 0, &table, |k| { seen.set(k); k }, &seams());
    assert_eq!(seen.get(), 7);
    let seen2 = Cell::new(999u32);
    item_scaled_value(None, 0, 0, &table, |k| { seen2.set(k); k }, &seams());
    assert_eq!(seen2.get(), 0);
}

#[derive(Default)]
struct EffRec { base: bool, log: Vec<String> }
impl SharedRefSeams for EffRec {
    fn base_update(&mut self, _t: f32) -> bool { self.base }
    fn world_transform(&mut self, _l: &Transform) -> Transform {
        self.log.push("world".into());
        Transform { position: [1.0, 2.0, 3.0], rotation: [0.0; 4], scale: -2.5 }
    }
}

#[test]
fn effect_update_reset_and_output() {
    // refcount 1: reset happens, output not written (reference gone)
    let mut reference = SharedRef { present: true, refs: 1 };
    let mut fx = EffectOut { output: Some(Transform::default()), local: Transform::default() };
    let mut rec = EffRec { base: true, log: vec![] };
    assert!(effect_update(&mut reference, &mut fx, 0.0, &mut rec));
    assert!(!reference.present);
    assert!(rec.log.is_empty());
    // refcount 2: output written, scale = |−2.5| = 2.5
    let mut reference2 = SharedRef { present: true, refs: 2 };
    let mut fx2 = EffectOut { output: Some(Transform::default()), local: Transform::default() };
    let mut rec2 = EffRec { base: false, log: vec![] };
    assert!(!effect_update(&mut reference2, &mut fx2, 0.0, &mut rec2));
    let out = fx2.output.unwrap();
    assert_eq!(out.scale, 2.5);
    assert_eq!(out.position, [1.0, 2.0, 3.0]);
}

#[test]
fn helper_arg_order() {
    let f = HelperFields { fc4: 1, fd0: 2, fd8: 3, fe8: 4, fe0: 5, fc8: 6, ff0: 7 };
    let got = make_helper(&f, |args| {
        assert_eq!(args, [1, 2, 3, 4, 5, 1, 0, 6, 7]);
        55
    });
    assert_eq!(got, 55);
}

#[test]
fn attach_effect_ctor() {
    use std::cell::Cell;
    let order = Cell::new(0);
    let fx = construct_attach_effect(|| order.set(1), || order.set(2), 100, 200);
    assert_eq!(fx.self_ref, 0);
    assert_eq!(fx.other, 200);
    assert_eq!(fx.raw, 100);
    assert_eq!(fx.tail58, 0);
}

#[derive(Default)]
struct LoadRec {
    accept: bool,
    bflags: u32,
    flag30: bool,
    log: Vec<String>,
}
impl LoadSeams for LoadRec {
    fn manager_accepts(&mut self, _id: i32) -> bool { self.accept }
    fn buffer_flags(&mut self) -> u32 { self.bflags }
    fn buffer_flag30(&mut self) -> bool { self.flag30 }
    fn read_flag_block(&mut self) -> [u8; 12] { self.log.push("block".into()); [8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] }
    fn read_u8(&mut self) -> u8 { self.log.push("mask".into()); 0b101 }
    fn read_u32(&mut self) -> u32 { self.log.push("u32".into()); 77 }
    fn make_part_a(&mut self) -> usize { self.log.push("make_a".into()); 10 }
    fn load_part_a(&mut self, _p: usize) { self.log.push("load_a".into()); }
    fn make_part_b(&mut self) -> usize { self.log.push("make_b".into()); 11 }
    fn load_part_b(&mut self, _p: usize) { self.log.push("load_b".into()); }
    fn loader_load(&mut self) { self.log.push("loader".into()); }
}

fn fresh_obj() -> SaveObject {
    SaveObject { id: 5, flags: 0, flag_block: [0; 12], part_a: 0, part_b: 0, field18: 0 }
}

#[test]
fn load_rejected_merges_flags_only() {
    let mut obj = fresh_obj();
    let mut rec = LoadRec { accept: false, bflags: 0x8000_0000, flag30: true, log: vec![] };
    save_object_load(&mut obj, &mut rec);
    assert_eq!(obj.flags, 0x8000 | 0x10000);
    assert!(rec.log.is_empty());
    let mut obj2 = fresh_obj();
    let mut rec2 = LoadRec { accept: false, bflags: 0, flag30: false, log: vec![] };
    save_object_load(&mut obj2, &mut rec2);
    assert_eq!(obj2.flags, 0);
}

#[test]
fn load_accepted_mask_order() {
    // mask 0b101: part A (bit0), loader (bit2), no part B; then field18 read
    let mut obj = fresh_obj();
    let mut rec = LoadRec { accept: true, bflags: 0, flag30: false, log: vec![] };
    save_object_load(&mut obj, &mut rec);
    assert_eq!(rec.log, vec!["block", "mask", "make_a", "load_a", "loader", "u32"]);
    assert_eq!(obj.flags, 8);
    assert_eq!(obj.part_a, 10);
    assert_eq!(obj.part_b, 0);
    assert_eq!(obj.field18, 77);
}

#[derive(Default)]
struct FacRec { log: Vec<String>, form: usize }
impl FactorySeams for FacRec {
    fn make_effect(&mut self, _r: usize, _f: f32, _a: i32, _b: i32) -> usize { self.log.push("make".into()); 90 }
    fn ref_form(&mut self, _r: usize) -> usize { self.form }
    fn form_attachment(&mut self, _f: usize) -> usize { self.log.push("attach_of".into()); 33 }
    fn attach(&mut self, _o: usize, at: usize, _s: u32, _t: u32, _g: f32, _c: i32) { self.log.push(format!("attach:{at}")); }
    fn registry_register(&mut self, _o: usize) { self.log.push("register".into()); }
}

#[test]
fn factory_cases() {
    let mut rec = FacRec { log: vec![], form: 12 };
    assert_eq!(attach_effect_factory(5, 1.0, 2, 3, 4, 5.0, 6, 7, &mut rec), 90);
    assert_eq!(rec.log, vec!["make", "attach_of", "attach:33", "register"]);
    // no form: attachment 0, no form_attachment call
    let mut rec2 = FacRec { log: vec![], form: 0 };
    assert_eq!(attach_effect_factory(5, 1.0, 2, 3, 4, 5.0, 6, 7, &mut rec2), 90);
    assert_eq!(rec2.log, vec!["make", "attach:0", "register"]);
    // null ref
    let mut rec3 = FacRec::default();
    assert_eq!(attach_effect_factory(0, 1.0, 2, 3, 4, 5.0, 6, 7, &mut rec3), 0);
    assert!(rec3.log.is_empty());
}

#[test]
fn max_span_cases() {
    let leaf = SpanNode { chain: vec![(1.0, 4.0)], subs: vec![] };
    assert_eq!(max_span(&leaf), 3.0);
    let root = SpanNode {
        chain: vec![(0.0, 2.0), (5.0, 6.0)],
        subs: vec![None, Some(SpanNode { chain: vec![(0.0, 10.0)], subs: vec![] })],
    };
    assert_eq!(max_span(&root), 10.0);
    let empty = SpanNode { chain: vec![], subs: vec![] };
    assert_eq!(max_span(&empty), -1.0);
    // descending chain: !(best > d) fold keeps the last when equal-smaller
    let n = SpanNode { chain: vec![(0.0, 5.0), (0.0, 3.0)], subs: vec![] };
    assert_eq!(max_span(&n), 5.0);
}
