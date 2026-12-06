//! Tests for module group A. Expectations derived from the canon traces
//! (see MAPPING.md derivation table) before any test run.
use crate::reatk_b1_5a0000::measured_a_005a8440::*;
use crate::reatk_b1_5a0000::measured_a_005bdde0::*;
use crate::reatk_b1_5a0000::measured_a_005a1a10::*;
use crate::reatk_b1_5a0000::measured_a_005b8e40::*;
use crate::reatk_b1_5a0000::measured_a_005baf30::*;
use crate::reatk_b1_5a0000::measured_a_005b5d80::*;
use crate::reatk_b1_5a0000::measured_a_005be830::*;
use crate::reatk_b1_5a0000::measured_a_005af5a0::*;
use std::cell::Cell;

#[test]
fn construct_sets_type_init_tail() {
    let calls = Cell::new(0);
    let obj = construct_form_derived(|| calls.set(calls.get() + 1));
    assert_eq!(obj.type_byte, 0x49);
    assert_eq!(obj.tail, 0);
    assert_eq!(calls.get(), 1);
}

#[test]
fn query_any_cases() {
    assert!(!query_any_match(|| None::<Vec<u16>>, |_| true));
    assert!(!query_any_match(|| Some(vec![]), |_| true));
    let seen = Cell::new(0);
    let r = query_any_match(
        || Some(vec![10, 20, 30]),
        |id| {
            seen.set(seen.get() + 1);
            id == 20
        },
    );
    assert!(r);
    assert_eq!(seen.get(), 2); // stops at first match
    assert!(!query_any_match(|| Some(vec![1, 2]), |_| false));
}

#[test]
fn scaled_value_cases() {
    let flag_true = ScaleSeams { manager_flag: &|| true, manager_mode: 0, manager_magnitude: &|| 2.0 };
    let flag_false_mode2 = ScaleSeams { manager_flag: &|| false, manager_mode: 2, manager_magnitude: &|| 2.0 };
    let flag_false_mode1 = ScaleSeams { manager_flag: &|| false, manager_mode: 1, manager_magnitude: &|| 2.0 };
    // out of range index, b=0: only final *0.5
    assert_eq!(scaled_value(9, 10.0, 0, 0.0, 0, &flag_true), 5.0);
    // index 0, b=1: *5.0 branch, final switch b=1 no-op
    assert_eq!(scaled_value(0, 10.0, 1, 0.0, 0, &flag_true), 50.0);
    // index 3: v= (4/2)*2+10=14, d *2 =28, b=0 final *0.5 =14
    assert_eq!(scaled_value(3, 10.0, 0, 4.0, 1, &flag_true), 14.0);
    // mode==2 also enables the magnitude branch
    assert_eq!(scaled_value(3, 10.0, 0, 4.0, 1, &flag_false_mode2), 14.0);
    // neither flag nor mode 2: no magnitude branch; d *2 then *0.5
    assert_eq!(scaled_value(3, 10.0, 0, 4.0, 1, &flag_false_mode1), 10.0);
    // index 7, b=2: no factor applies anywhere
    assert_eq!(scaled_value(7, 10.0, 2, 0.0, 1, &flag_true), 10.0);
    // index 4, d branch *2.0, b=1 index branch none, final b=1 no-op
    assert_eq!(scaled_value(4, 3.0, 1, 0.0, 1, &flag_true), 6.0);
}

#[test]
fn entry_at_index() {
    let v = [10, 20, 30];
    assert_eq!(*entry_at(&v, 1), 20);
}

struct FlagRec {
    log: Vec<String>,
    file_check: Option<bool>,
}

impl FlagFormSeams for FlagRec {
    fn file_at(&mut self, _index: i32) -> Option<bool> {
        self.log.push("file_at".into());
        self.file_check
    }
    fn set_flag_value(&mut self, v: bool) { self.log.push(format!("set_flag:{v}")); }
    fn set_modified(&mut self, m: bool) { self.log.push(format!("set_mod:{m}")); }
    fn notify_global(&mut self, p: usize) { self.log.push(format!("notify:{p}")); }
    fn payload_source(&mut self) -> usize { 77 }
    fn manager_notify(&mut self, id: u32) { self.log.push(format!("mgr:{id}")); }
}

#[test]
fn set_flag5_no_file_means_unmodified_then_notify() {
    // file_at returns None (canon: file null) -> modified=false when value=true
    let form = FlagForm { flags: 0, ref_id: 42 };
    let mut rec = FlagRec { log: vec![], file_check: None };
    form.set_flag5(true, &mut rec);
    assert_eq!(rec.log, vec!["file_at", "set_flag:true", "set_mod:false", "notify:77", "mgr:42"]);
}

#[test]
fn set_flag5_file_check_true_keeps_modified() {
    let form = FlagForm { flags: 0, ref_id: 42 };
    let mut rec = FlagRec { log: vec![], file_check: Some(true) };
    form.set_flag5(true, &mut rec);
    assert_eq!(rec.log, vec!["file_at", "set_flag:true", "set_mod:true", "notify:77", "mgr:42"]);
    let mut rec2 = FlagRec { log: vec![], file_check: Some(false) };
    form.set_flag5(true, &mut rec2);
    assert_eq!(rec2.log, vec!["file_at", "set_flag:true", "set_mod:false", "notify:77", "mgr:42"]);
}

#[test]
fn set_flag5_same_value_still_notifies() {
    let form = FlagForm { flags: 1 << 5, ref_id: 7 };
    let mut rec = FlagRec { log: vec![], file_check: None };
    form.set_flag5(true, &mut rec);
    assert_eq!(rec.log, vec!["notify:77", "mgr:7"]);
}

#[test]
fn set_flag5_clear_no_notify() {
    let form = FlagForm { flags: 1 << 5, ref_id: 7 };
    let mut rec = FlagRec { log: vec![], file_check: None };
    form.set_flag5(false, &mut rec);
    assert_eq!(rec.log, vec!["file_at", "set_flag:false", "set_mod:true"]);
}

#[derive(Default)]
struct RelRec {
    pool: Vec<usize>,
    global: Vec<usize>,
    heap: Vec<usize>,
    cleared: bool,
}
impl ReleaseSeams for RelRec {
    fn pool_free(&mut self, i: usize) { self.pool.push(i); }
    fn global_free(&mut self, i: usize) { self.global.push(i); }
    fn heap_free(&mut self, i: usize) { self.heap.push(i); }
    fn array_clear(&mut self) { self.cleared = true; }
}

#[test]
fn release_buffers_order_and_zeroing() {
    let mut o = BufferOwner { flag: false, a: 1, b: 0, c: 3, d: 0, e: 5, f: 6, array: vec![7, 0, 8] };
    let mut rec = RelRec::default();
    release_buffers(&mut o, &mut rec);
    assert_eq!(rec.pool, vec![1, 3, 5]);
    assert_eq!(rec.global, vec![6]);
    assert_eq!(rec.heap, vec![7, 8]);
    assert!(rec.cleared);
    assert_eq!((o.a, o.b, o.c, o.d, o.e, o.f), (0, 0, 0, 0, 0, 0));
    assert_eq!(o.array, vec![0, 0, 0]);
}

#[test]
fn release_buffers_flag_skips_pool_but_clears_array() {
    let mut o = BufferOwner { flag: true, a: 1, b: 2, c: 3, d: 4, e: 5, f: 6, array: vec![9] };
    let mut rec = RelRec::default();
    release_buffers(&mut o, &mut rec);
    assert!(rec.pool.is_empty() && rec.global.is_empty());
    assert_eq!(rec.heap, vec![9]);
    assert_eq!(o.a, 1);
}

#[derive(Default)]
struct GridRec {
    cells: Vec<(u32, u32)>,
}
impl GridSeams for GridRec {
    fn locate(&mut self, p: &Point3) -> (u32, u32) {
        // folded minimum is (0,0,0), folded maximum is (5,5,0)
        if p.x < 2.5 { (0, 0) } else { (1, 1) }
    }
    fn cell_find(&mut self, row: u32, column: u32, _t: u32) -> i32 {
        self.cells.push((row, column));
        0
    }
    fn cell_remove_fast(&mut self, _r: u32, _c: u32, _i: i32, _n: i32) {}
}

#[test]
fn remove_triangle_range_visits_all_cells() {
    let tris = [TriangleIdx { a: 0, b: 1, c: 2 }];
    let verts = [
        Point3 { x: 0.0, y: 0.0, z: 0.0 },
        Point3 { x: 5.0, y: 0.0, z: 0.0 },
        Point3 { x: 0.0, y: 5.0, z: 0.0 },
    ];
    let mut rec = GridRec::default();
    assert!(remove_triangle_range(&tris, &verts, 0, 0, &mut rec));
    assert_eq!(rec.cells, vec![(0, 0), (0, 1), (1, 0), (1, 1)]);
    let mut rec2 = GridRec::default();
    assert!(remove_triangle_range(&tris, &verts, 3, 1, &mut rec2));
    assert!(rec2.cells.is_empty());
}

#[derive(Default)]
struct DebRec {
    base: bool,
    node: Option<usize>,
    inner: Option<usize>,
    applied: Vec<(usize, f32)>,
}
impl DebrisSeams for DebRec {
    fn base_update(&mut self, _a: f32) -> bool { self.base }
    fn debris_node(&mut self) -> Option<usize> { self.node }
    fn node_of(&mut self, _o: usize) -> Option<usize> { self.inner }
    fn apply_fade(&mut self, n: usize, r: f32) { self.applied.push((n, r)); }
}

#[test]
fn debris_cases() {
    let d = Debris { field08: 3.0, field10: 1.0, flag21: false };
    let mut rec = DebRec { base: true, node: Some(5), inner: Some(9), applied: vec![] };
    assert!(debris_update(&d, 0.0, 4.0, &mut rec));
    assert_eq!(rec.applied, vec![(9, 0.5)]); // (3-1)/4
    // flag21 forces false after base ran
    let d2 = Debris { flag21: true, ..d };
    let mut rec2 = DebRec { base: true, node: Some(5), inner: Some(9), applied: vec![] };
    assert!(!debris_update(&d2, 0.0, 4.0, &mut rec2));
    assert!(rec2.applied.is_empty());
    // out of range: no apply, result still true
    let d3 = Debris { field08: 10.0, field10: 1.0, flag21: false };
    let mut rec3 = DebRec { base: true, node: Some(5), inner: Some(9), applied: vec![] };
    assert!(debris_update(&d3, 0.0, 4.0, &mut rec3));
    assert!(rec3.applied.is_empty());
    // base false: no apply
    let mut rec4 = DebRec { base: false, node: Some(5), inner: Some(9), applied: vec![] };
    assert!(!debris_update(&d, 0.0, 4.0, &mut rec4));
    assert!(rec4.applied.is_empty());
}
