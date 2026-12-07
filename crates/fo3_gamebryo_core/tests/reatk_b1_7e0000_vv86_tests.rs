use fo3_gamebryo_core::reatk_b1_7e0000::m01::*;
use fo3_gamebryo_core::reatk_b1_7e0000::m02::*;
use fo3_gamebryo_core::reatk_b1_7e0000::m03::*;
use fo3_gamebryo_core::reatk_b1_7e0000::m04::*;
use fo3_gamebryo_core::reatk_b1_7e0000::m05::*;
use fo3_gamebryo_core::reatk_b1_7e0000::m06::*;
use fo3_gamebryo_core::reatk_b1_7e0000::m07::*;
use fo3_gamebryo_core::reatk_b1_7e0000::m08::*;
use fo3_gamebryo_core::reatk_b1_7e0000::m09::*;
use fo3_gamebryo_core::reatk_b1_7e0000::m10::*;
use fo3_gamebryo_core::reatk_b1_7e0000::m11::*;
use fo3_gamebryo_core::reatk_b1_7e0000::Stream;

#[test]
fn vv86_0ae0_adopt_and_delete() {
    let mut st = 0; let mut log = Vec::new();
    let r = v007e0ae0(0, false, 1, 10, 20, 5, true, &mut st, &mut log);
    assert!(r.is_some());
    let ia = log.iter().position(|x| x == "adopt_old").unwrap();
    let id = log.iter().position(|x| x == "delete_old").unwrap();
    assert!(ia < id);
    let mut st = 0; let mut log = Vec::new();
    let _ = v007e0ae0(1, true, 1, 10, 20, 5, true, &mut st, &mut log);
    // flag=false branch (phase>0, ready): delete comes before create_b
    let id = log.iter().position(|x| x == "delete_old").unwrap();
    let ic = log.iter().position(|x| x == "create_b").unwrap();
    assert!(id < ic);
}

#[test]
fn vv86_1730_position_print_and_detect_format() {
    let mut pr = Vec::new();
    let (_a, b) = v007e1730(2, true, false, 1, 0.5, [1.0, 2.0, 3.0], &mut pr);
    assert_eq!(pr[0], "DetailedPathHandler: Actor's Position 1 2 3");
    assert!(b.contains(" :detect 0.500000"), "{}", b);
    assert_eq!(pr.len(), 3);
}

#[test]
fn vv86_2440_scaled_value_reaches_seam() {
    let mut seam = |v: f32| [v, 0.0, 0.0];
    let out = v007e2440(0, true, true, 0x200, 3.0, 5.0, 2.0, [9.0; 3], &mut seam);
    assert_eq!(out[0], 6.0);
}

#[test]
fn vv86_2fa0_point_and_b4_elements() {
    let mut log = Vec::new();
    let r = v007e2fa0(0xff03, Some(1), None, &mut log);
    assert_eq!(r, (0xff00, 0.0, 1, 5, 0));
    assert_eq!(log[0], "point_zero");
}

#[test]
fn vv86_3220_distance_and_last_tether() {
    let mut state = (0.5f32, 0usize, [0.0f32; 3], 0u32, 0.0f32, [9.0f32; 3]);
    v007e3220(5, 0, 0, [1.0, 0.0, 0.0], 0.0, 0.5, &|t| [t, 0.0, 0.0], [10.0, 0.0, 0.0], &|d| d, &|t| t * 3.0, &mut state);
    assert_eq!(state.4, 1.5);
    assert_eq!(state.5, [0.0; 3]);
}

#[test]
fn vv86_41e0_value_zero_and_state3() {
    let mut log = Vec::new(); let mut value = 7.5f32;
    let r = v007e41e0(true, false, false, 2, false, 0, 10.0, 1.0, 1.0, 0.5, true, &mut value, &mut log);
    assert_eq!(value, 0.0);
    assert_eq!(r, 3);
}

#[test]
fn vv86_4ac0_end_update_from_head_flags() {
    let mut state = true; let mut mi = 0u16;
    let r = v007e4ac0(true, 3, 5, true, 2, false, false, false, &mut state, 0, 42, &mut mi);
    assert_eq!(r, 0); assert!(!state); assert_eq!(mi, 42);
    let mut state = false; let mut mi = 0u16;
    let _ = v007e4ac0(true, 3, 5, true, 3, false, false, false, &mut state, 4, 7, &mut mi);
    assert!(state); assert_eq!(mi, 7);
}

#[test]
fn vv86_50d0_twenty_six_fields() {
    let mut s = Stream::default(); let mut refs = Vec::new(); let mut patches = Vec::new();
    v007e50d0(&mut s, &[], &mut refs, &mut patches);
    let total: usize = s.sizes.iter().sum();
    assert_eq!(total, 5 * 12 + 26 * 4 + 9 + 4 + 12 + 4);
}

#[test]
fn vv86_5cd0_current_cleared() {
    let mut st = 1; let mut log = Vec::new(); let mut cur = Some(7u32);
    let r = v007e5cd0(&mut st, Some(1), false, false, false, &mut cur, &mut log);
    assert_eq!(r, 0); assert_eq!(cur, None); assert_eq!(st, 0);
}

#[test]
fn vv86_5df0_version18_reads_12() {
    let mut s = Stream::new(vec![0; 256]);
    let _ = v007e5df0(&mut s, 18, &[]);
    let n = s.sizes.len();
    assert_eq!(s.sizes[n - 3], 12);
    assert_eq!(s.sizes[n - 2], 4);
}

#[test]
fn vv86_6990_shifted_element_skipped() {
    let mut slots = (None, None); let mut array = vec![5u32, 5, 5]; let mut list = Vec::new();
    let mut state = (0i32, 0.0f32, 0.0f32); let mut log = Vec::new();
    v007e6990(&mut slots, &mut array, &mut list, true, 5, &mut state, &mut log);
    assert_eq!(array, vec![5]);
}

#[test]
fn vv86_92d0_position_overwritten() {
    let mut idx = 0usize; let mut log = Vec::new(); let mut pos = [9.0f32; 3];
    let r = v007e92d0(false, None, &mut idx, 5, 0.0, false, false, false, [4.0, 5.0, 6.0], &mut pos, &mut log);
    assert_eq!(r, 0); assert_eq!(pos, [4.0, 5.0, 6.0]);
}

#[test]
fn vv86_9750_fdelta_branches() {
    let mut idx = 0usize; let mut v16 = 0.0f32; let mut log = Vec::new();
    let r = v007e9750(false, true, false, None, 4.0, 10.0, 0.0, 2.0, &mut idx, 1, 2.0, 1.0, &[[100.0, 0.0, 0.0]], &[false], &[0], [0.0; 3], false, 0.0, &mut v16, &mut log);
    assert_eq!(r, 0);
    // fdelta = 10/4 = 2.5; travel = speed 2 * 2.5 = 5 -> moved length 5.
    assert!((v16 - 5.0).abs() < 1e-4, "{}", v16);
}

#[test]
fn vv86_9f80_debug_report() {
    let mut rep = Vec::new();
    let sz = v007e9f80(true, &[true, false, true], true, true, 111, 222, 333, &mut rep);
    assert_eq!(sz, 48);
    assert_eq!(rep, vec![(48u16, 111, 222, 333, 0xf5)]);
}

#[test]
fn vv86_ea3c0_base_called() {
    let mut rep = Vec::new(); let mut called = false;
    let mut base = || called = true;
    let _ = v007ea3c0(true, false, false, 0, &mut rep, &mut base);
    assert!(called);
}

#[test]
fn vv86_ea4f0_classify_two_args() {
    let mut s = Stream::default(); let mut footer = Vec::new();
    v007ea4f0(&[Some((3, 10))], 77, &|f, v| (f as u16) + (v as u16), &mut s, &mut footer);
    assert_eq!(s.data, vec![3, 13, 0]);
    assert_eq!(footer, vec![(1, 77)]);
}

#[test]
fn vv86_ab40_extra_refs_resolved() {
    let mut log = Vec::new();
    let resolve = |id: u32| if id == 100 { Some(200) } else { None };
    let ((head, r0c, r24), _list) = v007eab40(Some(100), [Some(100), Some(300)], vec![], &resolve, &mut log);
    assert_eq!(head, Some(200)); assert_eq!(r0c, Some(200)); assert_eq!(r24, None);
}

#[test]
fn vv86_eaf40_full_init() {
    let mut log = Vec::new();
    let r = v007eaf40(true, 1234, true, false, &mut log);
    assert_eq!(r.14, 50);
    assert_eq!(r.15, 1234);
    assert!(r.10); // unkBC = true
    assert!(r.18); // unkCC = true
    assert!(r.5);  // arg BD stored
    assert!(!r.16); // arg A0 = false
}

#[test]
fn vv86_eb0e0_debug_report() {
    let mut rep = Vec::new();
    let sz = v007eb0e0(100, true, 0x6a, Some(10), true, true, &mut rep);
    assert_eq!(sz, 143);
    assert_eq!(rep, vec![(43u16, 0x1cf)]);
}

#[test]
fn vv86_eb3f0_raw_values_kept() {
    let mut log = Vec::new();
    let r = v007eb3f0(false, true, false, 0x10, 3, -1, 7, 0, 0, 0, &mut log);
    assert_eq!(r, (Some(-1), Some(7)));
}

#[test]
fn vv86_eb9c0_base_first() {
    let mut s = Stream::default(); let mut refs = Vec::new();
    let mut base = |st: &mut Stream| { assert!(st.sizes.is_empty()); st.write(0, 4); };
    v007eb9c0(&mut s, 1, [0; 10], [0; 2], false, None, None, &mut refs, &mut base);
    assert_eq!(s.sizes[0], 4);
}

#[test]
fn vv86_ebbd0_read_column_21() {
    let mut s = Stream::new(vec![0; 128]); let mut log = Vec::new();
    let _ = v007ebbd0(&mut s, 0, false, 0, 0, &mut log);
    let total: usize = s.sizes.iter().sum();
    assert_eq!(total, 5 * 4 + 4 + 21 + 1);
}

#[test]
fn vv86_ed0d0_a9_value_and_report() {
    let mut log = Vec::new();
    let (out, count) = v007ed0d0(true, &[11], None, None, [1, 2, 3, 4], 0xab, true, true, &mut log);
    assert_eq!(count, 1);
    assert!(out.contains(&0xab));
    assert!(log.iter().any(|x| x == "debug_report:0x26a"));
    assert_eq!(log[0], "base");
}

#[test]
fn vv86_ed2d0_edc30_edd50_base() {
    let mut s = Stream::default(); let mut refs = Vec::new(); let mut patches = Vec::new();
    let mut base = |st: &mut Stream| { assert!(st.sizes.is_empty()); st.write(0, 2); };
    v007ed2d0(&mut s, [0; 2], [0; 5], &[], &mut refs, &mut patches, &mut base);
    assert_eq!(s.sizes[0], 2);
    let mut log = Vec::new();
    let _ = v007edc30([None, None], vec![], &|x| Some(x), &mut log);
    assert_eq!(log[0], "base");
    let mut log = Vec::new();
    let _ = v007edd50([None, None], vec![], &|x| Some(x), &mut log);
    assert_eq!(log[0], "base");
}

#[test]
fn vv86_ed640_unconditional_head_and_fields() {
    let mut log = Vec::new(); let mut fields = [0u32; 2];
    let refs = v007ed640(false, true, false, &[0, 5], 0x71, 0, 0, 0, 44, 55, &mut fields, &mut log);
    assert_eq!(refs, vec![5, 0]);
    assert_eq!(fields, [44, 55]);
    let i1 = log.iter().position(|x| x == "read_fa4").unwrap();
    let i2 = log.iter().position(|x| x == "read_field_block").unwrap();
    let i3 = log.iter().position(|x| x == "read_fa9").unwrap();
    assert!(i1 < i2 && i2 < i3);
}

#[test]
fn vv86_ed950_base_called() {
    let mut s = Stream::new(vec![0; 64]); let mut called = false;
    let mut base = |_st: &mut Stream| called = true;
    let _ = v007ed950(&mut s, &[5], &mut base);
    assert!(called);
}

#[test]
fn vv86_ee690_swap_remove_and_lazy_unk18() {
    let mut idx = 0usize; let mut log = Vec::new(); let mut unk18 = None;
    let resolve = |id: u32| if id == 99 { None } else { Some(id) };
    let refs = v007ee690(vec![Some(99), Some(1), Some(2)], &resolve, &mut idx, true, &mut unk18, 777, true, false, &mut log);
    assert_eq!(refs, vec![2, 1]); // swap removal moves the tail into the gap
    assert_eq!(unk18, Some(777));
    assert!(log.iter().any(|x| x == "init_unk18"));
}

#[test]
fn vv86_eeb40_register_per_node() {
    let mut st = (false, 0i32); let mut log = Vec::new();
    let nodes = v007eeb40(Some(1), false, &|x| if x == 1 { Some(2) } else { None }, &mut st, &mut log);
    assert_eq!(nodes, vec![1, 2]);
    assert_eq!(log, vec!["register:1".to_string(), "register:2".into()]);
}

#[test]
fn vv86_efa30_resolve_two_state_and_f64() {
    // resolve turns the only target into None -> removable -> removed, reset.
    let mut log = Vec::new();
    let (targets, reset, next) = v007efa30(vec![(Some(5), true)], &|_| None, false, false, false, false, 0, None, 0, 1.0, &mut log);
    assert!(targets.is_empty()); assert!(reset); assert_eq!(next, 0);
    // location extra present but no time: next change is 0, not the sentinel.
    let mut log = Vec::new();
    let (_t, _r, next) = v007efa30(vec![], &|x| Some(x), true, false, false, true, 0, None, 100, 1.0, &mut log);
    assert_eq!(next, 0);
    // f64 multiply: f32 scale would round to 1.0.
    let mut log = Vec::new();
    let (_t, _r, next) = v007efa30(vec![], &|x| Some(x), true, false, false, true, 0, Some(16_777_216.0), 100_000_000, 0.9999999999, &mut log);
    assert_eq!(next, 100_000_000 - 16_777_215);
}

#[test]
fn vv86_eff10_start_day_stored() {
    let mut data = vec![0u8; 128];
    data[41] = 30; // stamp field after the first 14 reads (41 bytes)
    let mut s = Stream::new(data); let mut log = Vec::new(); let mut start_day = 0u32;
    let _ = v007eff10(&mut s, 100, 0, &mut log, &mut start_day);
    assert_eq!(start_day, 70);
}

#[test]
fn vv86_f0470_cell_radius() {
    let mut log = Vec::new();
    let (_items, _flags, radius) = v007f0470(Some((0, 42, 7, [1.0, 2.0, 3.0])), None, (5, [0.0; 3]), false, 3.0, &mut log);
    assert_eq!(radius, 42.0);
}

#[test]
fn vv86_f1830_radius_formula() {
    let entries = [(Some([3.0f32, 0.0, 0.0]), Some([-3.0, 0.0, 0.0]))];
    let (mid, radius) = v007f1830(&entries).unwrap();
    assert_eq!(mid, [0.0; 3]);
    assert_eq!(radius, (9.0f64).sqrt() as f32);
}

#[test]
fn vv86_f24d0_f32b0_base_first() {
    let mut s = Stream::default(); let mut elems = Vec::new();
    let mut base = |st: &mut Stream| { assert!(st.sizes.is_empty()); st.write(0, 8); };
    v007f24d0(&mut s, 50, 80, 1, 2, 3, 4, [5, 6, 7], 0, &mut elems, &mut base);
    assert_eq!(s.sizes[0], 8);
    let mut s = Stream::default(); let mut ids = Vec::new(); let mut called = false;
    let mut base2 = || called = true;
    v007f32b0(&mut s, [1, 2, 3, 4, 5], 0x6b, None, None, &mut ids, &mut base2);
    assert!(called);
}

#[test]
fn vv86_f26b0_swap_remove_order() {
    let mut entries = vec![(1u32, 0u32, 0u8), (2, 0, 0), (3, 0, 0)];
    v007f26b0(&mut entries, 1);
    assert_eq!(entries, vec![(3, 0, 0), (2, 0, 0)]);
}

#[test]
fn vv86_f2960_capacity_zero_on_release_clear() {
    let mut st = (5u32, 9u32); let mut ev = Vec::new();
    v007f2960(&mut st, 0, true, &mut ev);
    assert_eq!(st, (0, 0));
    let mut st = (5u32, 9u32); let mut ev = Vec::new();
    v007f2960(&mut st, 0, false, &mut ev);
    assert_eq!(st, (0, 9));
}

#[test]
fn vv86_f93f0_byte_truncation() {
    let mut log = Vec::new();
    let path = "é".repeat(100); // 200 bytes, 100 chars
    let stored = v007f93f0(Some(&path), &mut log);
    assert_eq!(stored.chars().count(), 64); // 63 full chars + replacement char for the split trailing byte
    assert!(stored.len() <= 130);
}

#[test]
fn vv86_fa220_tiles_generated() {
    let mut log = Vec::new();
    let (header, tiles, next, row) = v007fa220(100, 50, 4, 32, 7, 3, true, &mut log).unwrap();
    assert_eq!(header[0], 7);
    assert_eq!(header[1], 8);
    assert_eq!(header[13], 3);
    assert_eq!(tiles.len(), 8);
    assert_eq!(tiles[0], (32, 32));
    assert!(next >= 400 && row >= 50);
}

#[test]
fn vv86_fa6c0_failure_sets_state_zero() {
    let mut log = Vec::new(); let mut state = 5i32;
    let (ok, _f, _p) = v007fa6c0("x", true, false, false, None, None, 0, false, false, &mut state, &mut log);
    assert!(!ok); assert_eq!(state, 0);
}

#[test]
fn vv86_fb3a0_signal_on_managed_flag() {
    let mut log = Vec::new(); let mut sig = true;
    // A token registers successfully, yet the managed signal flag is still
    // clear, so the signal must fire (the old draft keyed on registration).
    let (_b, _c, signalled) = v007fb3a0(&["a.dds"], false, true, &|t| t.ends_with(".dds"), true, false, &mut sig, &mut log);
    assert!(signalled); assert!(sig);
}
