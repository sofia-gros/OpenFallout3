// Test expectations derived from canon traces BEFORE implementation.
use fo3_gamebryo_core::reatk_b1_e0000a::math::*;
use fo3_gamebryo_core::reatk_b1_e0000a::flags::*;
use fo3_gamebryo_core::reatk_b1_e0000a::extra::*;
use fo3_gamebryo_core::reatk_b1_e0000a::refops::*;
use fo3_gamebryo_core::reatk_b1_e0000a::refops2::*;

#[test]
fn identity_matrix_trace() {
    let mut m = [[9.0f32; 4]; 4];
    set_identity(&mut m);
    assert_eq!(m[0][0], 1.0); assert_eq!(m[1][1], 1.0); assert_eq!(m[2][2], 1.0);
    assert_eq!(m[0][1], 0.0); assert_eq!(m[3][3], 0.0); assert_eq!(m[3][0], 0.0);
}

#[test]
fn transpose_rows_trace() {
    let m = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];
    let rows = matrix_rows_transposed(&m);
    // row0 takes column0 top-to-bottom; w untouched (0 default in model)
    assert_eq!(rows[0], [1.0, 4.0, 7.0, 0.0]);
    assert_eq!(rows[1], [2.0, 5.0, 8.0, 0.0]);
    assert_eq!(rows[2], [3.0, 6.0, 9.0, 0.0]);
}

#[test]
fn convert_scales_xyz() {
    let out = convert_scaled([2.0, 3.0, 4.0], 10, || {});
    assert_eq!(out, [20.0, 30.0, 40.0, 0.0]); // w: canon reads uninit (UB, out of scope) -> 0
}

#[test]
fn type_map_trace() {
    assert_eq!(form_type_value(None), 0x3a);
    assert_eq!(form_type_value(Some((0x2a, 0))), 0x3b);
    assert_eq!(form_type_value(Some((0x2b, 0))), 0x3c);
    assert_eq!(form_type_value(Some((0x33, 0x10000))), 0x3d);
    assert_eq!(form_type_value(Some((0x33, 0x80000))), 0x40);
    assert_eq!(form_type_value(Some((0x33, 0x0))), 0x3a);
    assert_eq!(form_type_value(Some((0x10, 0))), 0x3a);
}

#[test]
fn container_offset_trace() {
    assert_eq!(container_offset(0x1b), Some(0x30));
    assert_eq!(container_offset(0x2a), Some(0x64));
    assert_eq!(container_offset(0x2b), Some(0x64));
    assert_eq!(container_offset(0x10), None);
}

#[test]
fn flag15_chain_trace() {
    // own bit15 set -> true; else parent bit15; else false
    assert!(flag15_or_parent(0x8000, None));
    assert!(flag15_or_parent(0, Some(0x8000)));
    assert!(!flag15_or_parent(0, Some(0)));
    assert!(!flag15_or_parent(0, None));
}

#[test]
fn quote_flag_trace() {
    // target byte == '"' (0x22) gates the flag 0x200 update
    assert_eq!(apply_quote_flag(0x22, 0, 1), 0x200);
    assert_eq!(apply_quote_flag(0x22, 0x200, 0), 0);
    assert_eq!(apply_quote_flag(0x21, 0, 1), 0);
}

#[test]
fn size_sum_trace() {
    // base 2; inactive manager -> 2; active: +1 +name_len +seq_extra per live sequence
    assert_eq!(sequence_total_size(None), 2);
    assert_eq!(sequence_total_size(Some((false, &[]))), 2);
    let seqs = [(true, 3usize, 10u16), (false, 5, 7), (true, 0, 1)];
    assert_eq!(sequence_total_size(Some((true, &seqs))), 2 + (1 + 3 + 10) + (1 + 0 + 1));
}

#[test]
fn counter_advance_trace() {
    // no advance: value clamped to >=1; advance wraps counter past limit to -other
    assert_eq!(advance_counter(0, 0, false, 0, 100, 5, || 7, || 9).0, 7);
    assert_eq!(advance_counter(1, 3, false, 0, 100, 5, || 7, || 9).0, 3);
    assert_eq!(advance_counter(2, 0, false, 0, 100, 5, || 7, || 9).0, 9);
    // advance past limit wraps counter to -other and adds it
    let (v, c) = advance_counter(1, 10, true, 100, 100, 5, || 7, || 9);
    assert_eq!(c, -5); assert_eq!(v, 5);
}

#[test]
fn distance_trace() {
    let d = distance([0.0, 0.0, 0.0], [3.0, 4.0, 0.0]);
    assert!((d - 5.0).abs() < 1e-6);
}

#[test]
fn cycle_check_trace() {
    // walk: self encountered -> false (0); chain ends -> true (1)
    assert_eq!(chain_has_no_cycle(0, &[None]), 1);
    assert_eq!(chain_has_no_cycle(0, &[Some(0)]), 0);
}

#[test]
fn gated_list_add_trace() {
    // add when item absent OR predicate true
    assert!(should_add_gated(true, false));
    assert!(should_add_gated(false, true));
    assert!(!should_add_gated(false, false));
}
