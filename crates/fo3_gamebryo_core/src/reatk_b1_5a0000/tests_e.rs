//! Tests for module group E. Expectations derived from the canon traces
//! (see MAPPING.md derivation table) before any test run.
use crate::reatk_b1_5a0000::measured_e_005a4b00::*;
use crate::reatk_b1_5a0000::measured_e_005ad900::*;
use crate::reatk_b1_5a0000::measured_e_005b3740::*;

#[derive(Default)]
struct ProcRec {
    current: usize,
    mode: i32,
    loc: usize,
    ref_: usize,
    in_obj: usize,
    in_proc: usize,
    proc_owner: usize,
    proc_target: usize,
}
impl ProcessSeams for ProcRec {
    fn current_process(&mut self) -> usize { self.current }
    fn process_mode(&mut self, _p: usize) -> i32 { self.mode }
    fn proc_location(&mut self, _p: usize) -> usize { self.loc }
    fn location_id(&mut self, _l: usize) -> i32 { 101 }
    fn proc_reference(&mut self, _p: usize) -> usize { self.ref_ }
    fn reference_id(&mut self, _r: usize) -> i32 { 102 }
    fn input_object(&mut self, _i: usize) -> usize { self.in_obj }
    fn object_id(&mut self, _o: usize) -> i32 { 103 }
    fn input_virtual_id(&mut self, _i: usize) -> i32 { 104 }
    fn input_process(&mut self, _i: usize) -> usize { self.in_proc }
    fn process_owner(&mut self, _p: usize) -> usize { self.proc_owner }
    fn process_target(&mut self, _p: usize) -> usize { self.proc_target }
    fn input_alt_id(&mut self, _i: usize) -> i32 { 105 }
}

#[test]
fn target_id_cases() {
    // no current process -> alt id
    let mut rec = ProcRec { current: 0, ..Default::default() };
    assert_eq!(current_target_id(1, 50, 999, 0, 0, &mut rec), 105);
    // mode 2 -> alt id
    let mut rec = ProcRec { current: 7, mode: 2, ..Default::default() };
    assert_eq!(current_target_id(1, 50, 999, 0, 0, &mut rec), 105);
    // mode 1 with location
    let mut rec = ProcRec { current: 7, mode: 1, loc: 8, ..Default::default() };
    assert_eq!(current_target_id(1, 50, 999, 0, 0, &mut rec), 101);
    // mode 1 without location -> 0
    let mut rec = ProcRec { current: 7, mode: 1, loc: 0, ..Default::default() };
    assert_eq!(current_target_id(1, 50, 999, 0, 0, &mut rec), 0);
    // mode 0 with reference
    let mut rec = ProcRec { current: 7, mode: 0, ref_: 8, ..Default::default() };
    assert_eq!(current_target_id(1, 50, 999, 0, 0, &mut rec), 102);
    // mode 3
    let mut rec = ProcRec { current: 7, mode: 3, ..Default::default() };
    assert_eq!(current_target_id(1, 50, 999, 0, 0, &mut rec), 104);
    // mode 4: process owned by this, target present -> object_id(target)=103
    let mut rec = ProcRec { current: 7, mode: 4, in_proc: 9, proc_owner: 1, proc_target: 12, ..Default::default() };
    assert_eq!(current_target_id(1, 50, 999, 0, 0, &mut rec), 103);
    // mode 4: not owned, input is player, flag 0x1c, field9c present -> 103
    let mut rec = ProcRec { current: 7, mode: 4, in_proc: 9, proc_owner: 2, proc_target: 0, ..Default::default() };
    assert_eq!(current_target_id(1, 999, 999, 0x1c, 55, &mut rec), 103);
    // mode 4: not owned, not player -> 0
    let mut rec = ProcRec { current: 7, mode: 5, in_proc: 9, proc_owner: 2, proc_target: 0, ..Default::default() };
    assert_eq!(current_target_id(1, 50, 999, 0x1c, 55, &mut rec), 0);
    // unknown mode -> 0
    let mut rec = ProcRec { current: 7, mode: 9, ..Default::default() };
    assert_eq!(current_target_id(1, 50, 999, 0, 0, &mut rec), 0);
}

#[derive(Default)]
struct ResRec {
    cast: usize,
    raw: usize,
    file: usize,
    flag: bool,
    reports: Vec<(u32, u32, u32)>,
}
impl ResolveRefSeams for ResRec {
    fn write_id_through_file(&mut self, _id: &mut u32, _f: usize) {}
    fn owner_file(&mut self, _o: usize) -> usize { self.file }
    fn form_by_id(&mut self, _id: u32) -> usize { self.raw }
    fn dynamic_cast_form(&mut self, _f: usize) -> usize { self.cast }
    fn file_flag(&mut self, _f: usize) -> bool { self.flag }
    fn file_vf_name(&mut self, _f: usize) -> u32 { 1000 }
    fn file_name(&mut self, _f: usize) -> u32 { 2000 }
    fn report(&mut self, v: u32, id: u32, name: u32) { self.reports.push((v, id, name)); }
}

#[test]
fn resolve_ref_variants() {
    // type 0 success
    let mut rec = ResRec { cast: 77, raw: 66, file: 5, ..Default::default() };
    assert_eq!(resolve_stored_reference(10, 0, 1, &mut rec), 77);
    assert!(rec.reports.is_empty());
    // type 0 fail, file+flag -> variant 0 with vf name
    let mut rec = ResRec { cast: 0, raw: 66, file: 5, flag: true, ..Default::default() };
    assert_eq!(resolve_stored_reference(10, 0, 1, &mut rec), 0);
    assert_eq!(rec.reports, vec![(0, 10, 1000)]);
    // type 0 fail, file no flag -> variant 1
    let mut rec = ResRec { cast: 0, raw: 66, file: 5, flag: false, ..Default::default() };
    resolve_stored_reference(10, 0, 1, &mut rec);
    assert_eq!(rec.reports, vec![(1, 10, 2000)]);
    // type 0 fail, no file -> variant 2
    let mut rec = ResRec { cast: 0, raw: 66, file: 0, ..Default::default() };
    resolve_stored_reference(10, 0, 1, &mut rec);
    assert_eq!(rec.reports, vec![(2, 10, 0)]);
    // type 1 fail, no file -> variant 5; type 1 uses raw form directly
    let mut rec = ResRec { raw: 0, file: 0, ..Default::default() };
    resolve_stored_reference(10, 1, 1, &mut rec);
    assert_eq!(rec.reports, vec![(5, 10, 0)]);
    let mut rec = ResRec { raw: 44, file: 0, ..Default::default() };
    assert_eq!(resolve_stored_reference(10, 1, 1, &mut rec), 44);
    // other type: no resolution, no report
    let mut rec = ResRec::default();
    assert_eq!(resolve_stored_reference(10, 7, 1, &mut rec), 0);
    assert!(rec.reports.is_empty());
}

#[derive(Default)]
struct PairRec { check: usize, valid: bool, log: Vec<String> }
impl PairSeams for PairRec {
    fn link_check(&mut self, _f: usize) -> usize { self.check }
    fn check_valid(&mut self, _c: usize) -> bool { self.valid }
    fn run_valid_path(&mut self) { self.log.push("valid".into()); }
    fn run_invalid_path(&mut self) { self.log.push("invalid".into()); }
}

#[test]
fn pair_validate_cases() {
    let mut owner = PairOwner { first: 1, first_refs: 2, first_field_bc: 1, second: 2, second_refs: 3, done: false };
    let mut rec = PairRec { check: 9, valid: true, log: vec![] };
    pair_validate_once(&mut owner, &mut rec);
    assert_eq!(rec.log, vec!["valid"]);
    assert!(owner.done && owner.first == 0 && owner.second == 0);
    // check null -> invalid path
    let mut owner2 = PairOwner { first: 1, first_refs: 2, first_field_bc: 1, second: 2, second_refs: 3, done: false };
    let mut rec2 = PairRec { check: 0, valid: true, log: vec![] };
    pair_validate_once(&mut owner2, &mut rec2);
    assert_eq!(rec2.log, vec!["invalid"]);
    // refcount 1 -> no path run, still done + released
    let mut owner3 = PairOwner { first: 1, first_refs: 1, first_field_bc: 1, second: 2, second_refs: 3, done: false };
    let mut rec3 = PairRec { check: 9, valid: true, log: vec![] };
    pair_validate_once(&mut owner3, &mut rec3);
    assert!(rec3.log.is_empty());
    assert!(owner3.done && owner3.first == 0);
    // field_bc 0 -> nothing at all
    let mut owner4 = PairOwner { first: 1, first_refs: 2, first_field_bc: 0, second: 2, second_refs: 3, done: false };
    let mut rec4 = PairRec::default();
    pair_validate_once(&mut owner4, &mut rec4);
    assert!(!owner4.done && owner4.first == 1);
}
