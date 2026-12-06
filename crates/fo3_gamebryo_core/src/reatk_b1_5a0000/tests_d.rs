//! Tests for module group D. Expectations derived from the canon traces
//! (see MAPPING.md derivation table) before any test run.
use crate::reatk_b1_5a0000::measured_d_005b05f0::*;
use crate::reatk_b1_5a0000::measured_d_005a0210::*;
use crate::reatk_b1_5a0000::measured_d_005b3be0::*;
use crate::reatk_b1_5a0000::measured_d_005aca90::*;

#[test]
fn decal_ctor_assignment_order() {
    let args = DecalCtorArgs {
        a3_field18: 111, a4: 4, a5: 5, a6: 6, a7: 7, a8: 8, a9: 9,
        a10: 1.5, a11: 2.5, a12: 12, a2_field30: 222,
    };
    let o = construct_decal_effect(|| {}, 333, &args);
    assert_eq!(o.ptr2c, 333);
    assert_eq!(o.field30, 111);
    assert_eq!((o.unk38, o.unk3c, o.unk40, o.unk44, o.unk48, o.unk4c), (4, 5, 6, 7, 8, 9));
    assert_eq!((o.unk50, o.unk54), (1.5, 2.5));
    assert_eq!(o.unk60, 12);
    assert_eq!(o.unk5c, 0);
    assert_eq!(o.unk58, 222);
    assert_eq!((o.flag28, o.ptr1c, o.unk24), (0, 0, 0));
}

struct ChainRec { holder: Option<(bool, usize)>, looked: Vec<usize> }
impl ChainSeams for ChainRec {
    fn holder(&mut self) -> Option<(bool, usize)> { self.holder }
    fn map_lookup(&mut self, item: usize) -> usize { self.looked.push(item); 4242 }
}

#[test]
fn chained_lookup_cases() {
    let mut rec = ChainRec { holder: Some((true, 88)), looked: vec![] };
    assert_eq!(chained_lookup(&mut rec), 4242);
    assert_eq!(rec.looked, vec![88]);
    let mut rec2 = ChainRec { holder: Some((false, 88)), looked: vec![] };
    assert_eq!(chained_lookup(&mut rec2), 0);
    let mut rec3 = ChainRec { holder: None, looked: vec![] };
    assert_eq!(chained_lookup(&mut rec3), 0);
}

#[derive(Default)]
struct SeqRec { manager: usize, seq: usize, len: f32, log: Vec<String> }
impl SequenceSeams for SeqRec {
    fn cast_manager(&mut self) -> usize { self.manager }
    fn get_sequence(&mut self, _m: usize, _n: &str) -> usize { self.seq }
    fn activate(&mut self, _s: usize) { self.log.push("activate".into()); }
    fn sequence_length(&mut self, _s: usize) -> f32 { self.len }
}

#[test]
fn sequence_cases() {
    let mut owner = AnimOwner { max_length: 1.0 };
    let mut rec = SeqRec { manager: 0, seq: 5, len: 9.0, log: vec![] };
    play_named_sequence(&mut owner, "x", &mut rec);
    assert_eq!(owner.max_length, 1.0);
    assert!(rec.log.is_empty());
    let mut rec2 = SeqRec { manager: 3, seq: 0, len: 9.0, log: vec![] };
    play_named_sequence(&mut owner, "x", &mut rec2);
    assert!(rec2.log.is_empty());
    let mut rec3 = SeqRec { manager: 3, seq: 5, len: 2.5, log: vec![] };
    play_named_sequence(&mut owner, "x", &mut rec3);
    assert_eq!(rec3.log, vec!["activate"]);
    assert_eq!(owner.max_length, 2.5);
    // shorter sequence does not lower the max
    let mut rec4 = SeqRec { manager: 3, seq: 5, len: 1.5, log: vec![] };
    play_named_sequence(&mut owner, "x", &mut rec4);
    assert_eq!(owner.max_length, 2.5);
}

#[derive(Default)]
struct PkgListRec {
    forms: std::collections::HashMap<u32, usize>,
    casts: std::collections::HashMap<usize, usize>,
    warnings: Vec<(u32, String)>,
    remaps: Vec<u32>,
}
impl PackageListSeams for PkgListRec {
    fn owner_file(&mut self, _o: usize) -> usize { 9 }
    fn remap_id_for_file(&mut self, id: u32, _f: usize) { self.remaps.push(id); }
    fn form_by_id(&mut self, id: u32) -> usize { self.forms.get(&id).copied().unwrap_or(0) }
    fn cast_package(&mut self, form: usize) -> usize { self.casts.get(&form).copied().unwrap_or(0) }
    fn owner_detailed_string(&mut self, _o: usize) -> String { "OWNER".into() }
    fn warning(&mut self, id: u32, text: &str) { self.warnings.push((id, text.to_string())); }
}

#[test]
fn remap_list_cases() {
    // items 100 (ok -> cast 500), 200 (missing), 300 (ok -> 501)
    let mut items = vec![100u32, 200, 300];
    let mut rec = PkgListRec {
        forms: [(100, 1000), (300, 1002)].into_iter().collect(),
        casts: [(1000, 500), (1002, 501)].into_iter().collect(),
        ..Default::default()
    };
    remap_package_list(&mut items, &|_| false, 1, &mut rec);
    assert_eq!(items, vec![500, 501]);
    assert_eq!(rec.warnings, vec![(200, "OWNER".to_string())]);
    assert_eq!(rec.remaps, vec![100, 200, 300]);
    // missing head with no owner: "UNKNOWN form", head removal
    let mut items2 = vec![200u32, 100];
    let mut rec2 = PkgListRec {
        forms: [(100, 1000)].into_iter().collect(),
        casts: [(1000, 500)].into_iter().collect(),
        ..Default::default()
    };
    remap_package_list(&mut items2, &|_| false, 0, &mut rec2);
    assert_eq!(items2, vec![500]);
    assert_eq!(rec2.warnings, vec![(200, "UNKNOWN form".to_string())]);
    assert!(rec2.remaps.is_empty());
}
