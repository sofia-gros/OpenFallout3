use fo3_gamebryo_core::reatk_b1_5c0000b::{m01::*, m02::*, m03::*, m04::*, m05::*, m06::*};
use std::cell::RefCell;

#[test] fn t9b60_all_flagged_passes() { assert!(v005d9b60(&[vec![true, true, false]])); }
#[test] fn t9b60_too_few_flagged_fails() { assert!(!v005d9b60(&[vec![true, false, false]])); }
#[test] fn t9b60_single_element_list_ignored() { assert!(v005d9b60(&[vec![false]])); }
#[test] fn t79d0_type0_miss_break() {
    let calls = RefCell::new(Vec::new());
    let ok = v005d79d0(0, 0, 0, 10, 0, 0, |k, i| { calls.borrow_mut().push((k, i)); false });
    assert!(ok);
    // self + 4 primary misses (break) ; secondary empty ; extras empty
    assert_eq!(calls.borrow().len(), 5);
}
#[test] fn t79d0_type2_starts_at_zero() {
    let calls = RefCell::new(Vec::new());
    v005d79d0(2, 5, 5, 0, 2, 1, |k, i| { calls.borrow_mut().push((k, i)); true });
    let c = calls.borrow(); assert_eq!(c[1], (1, 0)); assert_eq!(c[2], (1, 1)); assert_eq!(c[3], (2, 0));
}
#[test] fn t1d10_fields() { let (r, ok) = v005d1d10([1.0, 2.0, 3.0], 10.0, 5.0, 2.0, 3.0, |_| true); assert!(ok); assert_eq!((r.max_z, r.min_z, r.scratch_cap), (15.0, 12.0, 0x20)); }
#[test] fn t4250_no_steps_no_route() { assert!(v005d4250([0.0; 3], [9.0, 0.0, 0.0], [1.0, 0.0, 0.0], 2.0, false, &[]).is_empty()); }
#[test] fn t4250_pushes_when_all_distances_large() {
    let st = Step4250 { crossed: 0, has_next: true, mesh_changed: false, normal_dot: 0.5, seg_hit: true, hit: [100.0, 0.0, 1.0], back: Some([0.0, 100.0, 0.0]), height: 5.0, proj: [0.0; 3], ends: ([0.0; 3], [0.0; 3]) };
    let out = v005d4250([0.0; 3], [200.0, 0.0, 0.0], [1.0, 0.0, 0.0], 2.0, true, &[st]);
    assert_eq!(out, vec![([100.0, 0.0, 5.0], [2.0, 0.0, 0.0])]);
}
#[test] fn t9f90_full_removal_chain() { let (obj, key, a) = v005d9f90(None, 7, false, 9, true, true, 0, 1, 1); assert_eq!((obj, key), (7, 9)); assert_eq!(a.len(), 5); }
#[test] fn t9f90_cast_key_zero() { let (_, key, _) = v005d9f90(Some(3), 7, true, 9, false, false, -1, 0, 0); assert_eq!(key, 0); }
#[test] fn t9f90_index_minus1_stops() { assert!(v005d9f90(None, 7, false, 9, true, true, -1, 3, 3).2.is_empty()); }
#[test] fn t1610_outside_outer_bound() { assert_eq!(v005d1610([0.0; 3], 1.0, 1.0, 1.0, [0.0, 0.0, 1.0], [0.0; 3], [100.0, 0.0, 0.0], [101.0, 0.0, 0.0], [[0.0; 3]; 3], [0.0; 3], |_| None), None); }
#[test] fn t1610_point_hit_wins() { assert_eq!(v005d1610([0.0; 3], 0.0, 10.0, 1.0, [0.0, 0.0, 1.0], [0.0; 3], [0.0; 3], [1.0, 0.0, 0.0], [[0.0; 3]; 3], [5.0, 0.0, 0.0], |p| Some(p)), Some([5.0, 0.0, 0.0])); }
#[test] fn tfe10_no_component() { assert_eq!(v005cfe10(false, 1, 2, [0.0; 3], false, [0.0; 3], None, 0, true), None); }
#[test] fn tfe10_distance_and_depth() { let o = v005cfe10(true, 1, 2, [3.0, 4.0, 9.0], true, [0.0; 3], None, 0, true).unwrap(); assert_eq!(o.distance, 5.0); assert_eq!(o.depth, -1); assert!(o.dispatched); }
#[test] fn tfe10_no_data_not_dispatched() { let o = v005cfe10(true, 1, 2, [0.0; 3], false, [0.0; 3], None, -5, false).unwrap(); assert!(!o.dispatched); assert_eq!(o.depth, -4); }
#[test] fn t4880_goal_first() { let o = v005d4880(Some(0), &[1.0], |_| true, |_| vec![], || None, false); assert_eq!(o.result, Some(0)); }
#[test] fn t4880_none_initial() { let o = v005d4880(None, &[1.0], |_| false, |_| vec![], || None, false); assert_eq!(o.result, None); assert_eq!(o.best, None); }
#[test] fn t5f90_parent_cycle_returns_none() { let o = v005c5f90(Some(0), &[2.0, 1.0], |_| false, |c| if c == 0 { vec![1] } else { vec![0] }, || None, false); assert_eq!(o.result, None); }
#[test] fn tdbf60_best_updates() { let o = v005dbf60(Some(0), &[2.0, 1.0], |_| false, |c| if c == 0 { vec![1] } else { vec![] }, || None, false); assert_eq!(o.best, Some(1)); }
#[test] fn t5e80_insert_then_better_then_worse() { let mut b = Vec::new(); assert_eq!(v005c5e80(&mut b, 5, 10.0), 0); assert_eq!(v005c5e80(&mut b, 5, 4.0), 1); assert_eq!(v005c5e80(&mut b, 5, 9.0), 2); }
#[test] fn t5410_cap24_no_final() { let s = v005c5410([0.0; 3], 1.0, 0.0, 0, |_| true); assert_eq!(s.len(), 24); }
#[test] fn t5410_final_segment_when_contains_fails() { let s = v005c5410([0.0; 3], 1.0, 0.0, 1, |_| false); assert_eq!(s.len(), 1); }
#[test] fn te9e0_far_last_flips_result() { let o = v005ce9e0([100.0, 0.0, 0.0], None, 2.0, 2, false, Some([0.0; 3]), 50.0); assert!(o.result); assert!(!o.has_dest); }
#[test] fn te9e0_dest_when_bit_clear() { let o = v005ce9e0([0.0; 3], None, 2.0, 0, true, None, 50.0); assert!(o.has_dest); }
#[test] fn t32b0_plain_read() { let mut src = vec![0u8; 28 + 12 + 6]; src[0..4].copy_from_slice(&7u32.to_le_bytes()); src[24..26].copy_from_slice(&1u16.to_le_bytes()); src[26..28].copy_from_slice(&1u16.to_le_bytes()); let r = v005c32b0(&src, false); assert_eq!(r.v0[0], 7); assert_eq!(r.a28.len(), 12); assert_eq!(r.a18.len(), 6); }
#[test] fn t32b0_zero_count1_skips_arrays() { let src = vec![0u8; 64]; let r = v005c32b0(&src, false); assert!(r.a28.is_empty() && r.a18.is_empty()); }
#[test] fn tdb660_missing_and_processed() { let o = v005db660(&[(1, false, 0.0), (2, true, 0.0), (3, true, 99.0)], 10.0); assert_eq!(o.processed, vec![2]); assert_eq!(o.removed, vec![1, 3]); assert!(o.flag_set && o.final_called); }
#[test] fn t2e50_final_step_success() { let (ok, r, i) = v005d2e50(0, 0.1, 0.2, [1.0, 0.0], [0.0, 1.0], [0.0; 3], 2.0, |_, _, _| false, |_| (true, 42)); assert!(ok); assert_eq!(r, Some(42)); assert_eq!(i, 0); }
#[test] fn t13b0_last_index() { assert_eq!(v005c13b0(&[1], 0, false), vec![(b'A', 0), (b'B', 0), (b'R', 0)]); }
#[test] fn t13b0_check_fail_only_a() { assert_eq!(v005c13b0(&[1, 2], 0, false), vec![(b'A', 0)]); }
#[test] fn tdb860_flag_clear_noop() { assert_eq!(v005db860(0, 3, 5, &[]), (true, vec![])); }
#[test] fn tdb860_zero_count_clears() { let (_, a) = v005db860(2, 0, 2, &[]); assert_eq!(a, vec!["visit", "visit", "clear0"]); }
#[test] fn tdb860_activate_condition() { let (_, a) = v005db860(2, 1, 0, &[(true, 2), (true, 2 | 32)]); assert_eq!(a, vec!["bind", "activate", "bind", "final"]); }
#[test] fn tcf370_clamp_low() { let o = v005cf370([0.0; 3], None, [10.0, 0.0, 0.0], 3.0, 1, 2, 0, 0); assert_eq!(o.d, 0.0); assert_eq!(o.key, 65538); assert!(!o.result); }
#[test] fn tdc8d0_flag_and_fallback() { let o = v005dc8d0(Some(4), Some(4), [3.0, 4.0, 0.0], [0.0; 3], 2.0, 0, 9); assert!(o.flag); assert_eq!(o.r, 10.0); assert_eq!(o.chosen, 9); assert!(!o.result); assert!(o.dispatched); }
#[test] fn tdb4a0_hash_sizes() { assert_eq!(v005db4a0(true, 5, false, None, false, false).0, Some(1009)); assert_eq!(v005db4a0(false, 5, false, Some(true), false, false).0, Some(103)); assert_eq!(v005db4a0(false, 5, false, Some(false), false, true), (Some(1009), false)); }
#[test] fn t3dd0_gather_sort_dedup() { let cells = vec![vec![3u16, 1], vec![1u16, 2], vec![9u16], vec![9u16]]; let out = v005c3dd0([0.0, 0.0], [0.0, 0.0], [1.0, 1.0], 2, &cells); assert_eq!(out, vec![1, 3]); }
#[test] fn t3a70_zero_dimension() { let src = vec![0u8; 36]; assert_eq!(v005c3a70(&src, false, false), (false, vec![])); }
#[test] fn t3a70_one_cell() { let mut src = vec![0u8; 36]; src[0..4].copy_from_slice(&1u32.to_le_bytes()); src.extend_from_slice(&2u16.to_le_bytes()); src.extend_from_slice(&5u16.to_le_bytes()); src.extend_from_slice(&6u16.to_le_bytes()); assert_eq!(v005c3a70(&src, false, false), (true, vec![vec![5, 6]])); }
#[test] fn t89e0_groups() { let out = v005d89e0((1, &[Some(10)]), (0, &[]), (1, &[None]), false); assert_eq!(out, vec![Some(1), Some(10), Some(0), Some(1), Some(0)]); }
#[test] fn t8720_orders() { assert_eq!(v005c8720(true).0, vec!["enable", "options"]); assert_eq!(v005c8720(false).0.len(), 4); }
#[test] fn t2160_crossed_success() { let st = Step2160 { crossed: -1, cur: (1, 2, 3), next: (0, 0, 0), flag6: true, pass: false, edge_flag: false, link: 0, link_type: None, next_flag4: false, hit: [0.0; 3], mesh_changed: false, proj: [0.0; 3], ends: ([0.0; 3], [0.0; 3]), height: 7.0 }; let o = v005d2160([0.0, 0.0, 1.0], 1.0, 0.5, &[st]); assert!(o.success); assert_eq!(o.point[2], 7.0); assert_eq!(o.ratio, 1.0); }
#[test] fn t2160_blocked_by_link_type() { let st = Step2160 { crossed: 0, cur: (1, 2, 3), next: (0, 0, 0), flag6: false, pass: true, edge_flag: true, link: 3, link_type: Some(1), next_flag4: false, hit: [8.0, 0.0, 0.0], mesh_changed: false, proj: [0.0; 3], ends: ([0.0; 3], [0.0; 3]), height: 0.0 }; let o = v005d2160([0.0; 3], 1.0, 0.5, &[st]); assert!(!o.success); assert_eq!(o.point, [8.0, 0.0, 0.0]); }
#[test] fn t50a0_final_success() { let (ok, hit) = v005c50a0(1, [0.0; 3], 1.0, 0, 0.1, 0.2, 0.0, [1.0, 0.0, 0.0], |_| false, |_, _| (true, 9)); assert!(ok); assert_eq!(hit, 9); }
#[test] fn t7c70_debug_events() { let (inits, evs) = v005d7c70(true, [10.0, 0.0, 0.0], [0.0; 3], [0.0, 0.0, 1.0]); assert_eq!(inits.len(), 6); assert_eq!(evs.len(), 3); assert_eq!(evs[0].pos, [5.0, 0.0, 0.0]); assert_eq!(evs[0].radius, 4.0); }
#[test] fn t7c70_no_debug_no_events() { assert!(v005d7c70(false, [10.0, 0.0, 0.0], [0.0; 3], [0.0, 0.0, 1.0]).1.is_empty()); }
#[test] fn t7020_secondary_pair() { let out = v005c7020(&[(vec![], vec![0])], &[], false, 3.0, &[[100.0, 0.0, 0.0]]); assert_eq!(out[0].len(), 1); assert_eq!(out[0][0].radius, 10.0); assert_eq!(out[0][0].unk2c, 2.0); }
#[test] fn t5810_both_pairs() { let out = v005d5810([10.0, 0.0, 0.0], Some([0.0; 3]), [20.0, 0.0, 0.0], Some([10.0, 0.0, 0.0]), 1.0, [0.0, 0.0, 1.0]); assert_eq!(out.len(), 4); assert_eq!(out[0].ref_index, 0xffffffff); }
#[test] fn t5810_no_locate_no_points() { assert!(v005d5810([0.0; 3], None, [0.0; 3], None, 1.0, [0.0, 0.0, 1.0]).is_empty()); }
#[test] fn t3590_swap_and_lookup() { assert_eq!(v005c3590(&[0x01020304, 9], true, |rest| rest[0]), (0x04030201, 9)); }
#[test] fn tcc190_distance() { let (i, _, d) = v005cc190(0x1_0005, [3.0, 4.0, 0.0], [0.0; 3], 2.0); assert_eq!(i, 5); assert_eq!(d, 10.0); }
