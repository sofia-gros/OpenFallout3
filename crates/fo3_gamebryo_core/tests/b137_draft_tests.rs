//! B137 下書きのテスト。期待値は台帳トレースのみから先に書いた。
use fo3_gamebryo_core::b137_inits::*;
use fo3_gamebryo_core::b137_loops::*;
use fo3_gamebryo_core::b137_values::*;

#[test]
fn bounds_init_order_values() {
    let s = bounds_data_init();
    assert_eq!(s.field_0x3c, 15);
    assert_eq!(s.field_0x38, 0);
    assert_eq!(s.field_0x28, 0);
}
#[test]
fn params_init_values() {
    let p = params_init();
    assert_eq!(p, [0.5, 1.0, 0.0, 0.12, 0.12, 0.0, 10.0, 10.0, 0.0]);
}
#[test]
fn config_init_values() {
    let c = config_init();
    assert_eq!(c.field_0x1c, 1100.0);
    assert_eq!(c.field_0x24, 1200);
    assert_eq!(c.field_0x20, 100.0);
    assert_eq!(c.field_0x30, 444);
    assert_eq!(c.field_0x28, 50.0);
    assert_eq!(c.field_0x2c, 0.0);
}
#[test]
fn minmax_init_values() {
    let (min, max) = bounds_minmax_init();
    assert_eq!(min, [f32::MAX; 3]);
    assert_eq!(max, [-f32::MAX; 3]);
}
#[test]
fn values_init_values() {
    assert_eq!(values_5af0_init(), [0.5, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0]);
}
#[test]
fn state6580_init() {
    let s = state_6580_init(0x1234, 1.0, 2.0, 3.0);
    assert_eq!(s, State6580 { first: 1.0, unk04: 0, second: 2.0, unk08: 0, unk0c: 0, third: 3.0, value: 0x1234 });
}
#[test]
fn result6f60_init() {
    assert_eq!(result_6f60_init(), Result6f60 { value: 0.0, kind: 4 });
}
#[test]
fn state7000_init() {
    assert_eq!(state_7000_init(), State7000 { value: 0.0, flags: 0 });
}
#[test]
fn out7020_init() {
    assert_eq!(out_7020_init(), Out7020 { extra: 0, value: 1.0 });
}
#[test]
fn stub8760_init() {
    assert_eq!(stub_8760_init(), Stub8760 { unk08: 0, unk0c: 0 });
}
#[test]
fn dtor0960_clears() {
    assert_eq!(cleared_0960(), Cleared0960 { unk000: 0, unk004: 0.0, unk008: 0.0, unk00c: 0, unk010: 0, unk014: 0 });
}
#[test]
fn obj07f0_clears() {
    let s = obj_07f0_init();
    assert_eq!(s.floats, [0.0; 4]);
    assert_eq!(s.ints, [0; 6]);
}
#[test]
fn objceb0_init() {
    let s = obj_ceb0_init();
    assert_eq!(s.unk00, 0x415342);
    assert_eq!(s.unk04, 0x68);
    assert_eq!(s.unk08, 0x24);
    assert_eq!(s.unk0c, 0);
    assert_eq!(s.rest, [0; 6]);
}
#[test]
fn test_sound_init() {
    let s = sound_init(true);
    assert!(!s.playing && s.muted && !s.looping && !s.unk0c);
    assert_eq!(s.zeros, [0; 8]);
}
#[test]
fn record1340_init() {
    let s = record_1340_init(1, 2, 3, 4, 0x99, 1.5, 2.5, 3.5);
    assert_eq!(s, Record1340 { unk00: 1, unk04: 2, unk08: 3, unk0c: 4, ref10: 0x99, unk14: 1.5, unk18: 2.5, unk1c: 3.5 });
}
#[test]
fn job1590_init() {
    let s = job_1590_init(1, 2, 3, 4, 0x77, [7.0, 8.0, 9.0]);
    assert_eq!(s, Job1590 { a1: 1, a2: 2, a3: 3, a4: 4, ptr: 0x77, x: 7.0, y: 8.0, z: 9.0 });
}
#[test]
fn owner1a0_init() {
    let s = owner_1a0_init(|v| (v * 10) as usize, 5, 2, 3, 9);
    assert_eq!(s, Owner1a0 { unk00: 50, unk04: 2, unk08: 3, unk0c: 9 });
}
#[test]
fn billboard_pos_only() {
    assert_eq!(billboard_5370_init([1.0, 2.0, 3.0]), [1.0, 2.0, 3.0]);
}
#[test]
fn pv4ac0_store() {
    let mut p = Pv4ac0 { v: 0, z: 9 };
    pv_4ac0_init(&mut p, 0xdead);
    assert_eq!(p, Pv4ac0 { v: 0xdead, z: 0 });
}
#[test]
fn pair4ae0_init() {
    assert_eq!(pair_4ae0_init(0x55), Pair4ae0 { value: 0x55, extra: 0 });
}
#[test]
fn state7720_init() {
    let s = state_7720_init(|| 12345);
    assert_eq!(s, State7720 { value: 0, interval: 600000, timestamp: 12345 });
}
#[test]
fn copy_backward_works() {
    let src = [1, 2, 3];
    let mut dst = [0; 5];
    let end = copy_backward_e50(&src, &mut dst, 5);
    assert_eq!(end, 2);
    assert_eq!(dst, [0, 0, 1, 2, 3]);
    let mut dst2 = [0; 5];
    assert_eq!(copy_backward_2900(&src, &mut dst2, 5), 2);
    assert_eq!(dst2, [0, 0, 1, 2, 3]);
}
#[test]
fn fill_assign_works() {
    let mut a = [0; 3];
    fill_assign_2130(&mut a, 7);
    assert_eq!(a, [7; 3]);
    let mut b = [0; 2];
    fill_assign_ded90(&mut b, -1);
    assert_eq!(b, [-1; 2]);
}
#[test]
fn construct_loops_count() {
    let mut log = Vec::new();
    construct_n_2930(3, 42, &mut |v| log.push(v));
    assert_eq!(log, [42, 42, 42]);
    let mut log2 = Vec::new();
    construct_n_dedc0(0, 1, &mut |v| log2.push(v));
    assert!(log2.is_empty());
}
#[test]
fn fill_call_loop() {
    let mut log = Vec::new();
    fill_call_ce0(3, 8, &mut |v| log.push(v));
    assert_eq!(log, [8, 8, 8]);
}
#[test]
fn placement_copy_loop() {
    let mut log = Vec::new();
    let end = placement_copy_ff70(&[10, 20], 100, &mut |v| log.push(v));
    assert_eq!(log, [10, 20]);
    // The advanced destination position is returned.
    assert_eq!(end, 102);
}
#[test]
fn leftmost_walks() {
    // node: (left_index, left_is_nil)
    let nodes = [(1, false), (2, false), (0, true)];
    assert_eq!(leftmost_2060(&nodes, 0), 2);
    let single = [(0, true)];
    assert_eq!(leftmost_2060(&single, 0), 0);
}
#[test]
fn list_walk_2080() {
    // node: (next_index, next_flag2d)
    let nodes = [(1, false), (2, false), (0, true)];
    assert_eq!(list_last_2080(&nodes, 0), 1);
}
#[test]
fn test_range_len_fe40() {
    assert_eq!(range_len_fe40(None, 10, 13), 0);
    assert_eq!(range_len_fe40(Some(10), 10, 13), 3);
}
#[test]
fn buffer_index_fea0() {
    let mut buf = [0u8; 4];
    *buffer_at_fea0(&mut buf, 2) = 9;
    assert_eq!(buf[2], 9);
}
#[test]
fn skip_scan_1e30() {
    let text = b"  hello world";
    let (consumed, word) = scan_token_1e30(text);
    assert_eq!(word, b"hello".to_vec());
    assert_eq!(consumed, 2 + 5);
    let (c2, w2) = scan_token_1e30(b"x");
    assert_eq!((c2, w2), (1, b"x".to_vec()));
}
#[test]
fn test_random_range_4b40() {
    assert_eq!(random_range_4b40(10.0, 20.0, 0.25), 12.5);
    assert_eq!(random_range_4b40(2.0, 2.0, 0.9), 2.0);
}
#[test]
fn test_color_5520() {
    assert_eq!(color_5520(255, 0, 128), [1.0, 0.0, 128.0 / 255.0]);
}
#[test]
fn projection_04d0() {
    // start==end -> start
    assert_eq!(project_04d0([1.0, 2.0, 3.0], [1.0, 2.0, 3.0], [9.0, 9.0, 9.0]), [1.0, 2.0, 3.0]);
    // segment along x, point beyond middle
    let r = project_04d0([0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [3.0, 5.0, 0.0]);
    assert!((r[0] - 3.0).abs() < 1e-5 && r[1].abs() < 1e-5 && r[2].abs() < 1e-5);
}
#[test]
fn projection_04d0_normalise_precision() {
    // VV-84: 正規化は逆数乗算（f32 二乗和 → f64 平方根 → f32 逆数）。
    // 成分除算の旧形では各成分が 1 ulp ずれて返るケース。
    let r = project_04d0(
        [0.0, 0.0, 0.0],
        [-3.5233447551727295, -6.983016490936279, 3.0186893939971924],
        [-8.551274299621582, 0.7176401019096375, -2.6862215995788574],
    );
    assert_eq!(r, [-0.8525991439819336, -1.6897903680801392, 0.7304797172546387]);
}
#[test]
fn predicates() {
    assert!(state_nonzero_8fa0(3));
    assert!(!state_nonzero_8fa0(0));
    assert!(flag_pred_0a00(0x10));
    assert!(flag_pred_0a00(0x0200_0000));
    assert!(!flag_pred_0a00(0x08));
    assert!(flag_pred_7890(0x0800_0001));
    assert!(!flag_pred_7890(0x1));
    assert!(flag_pred_8890(0x0400_0000));
    assert!(!flag_pred_8890(0x1));
    assert!(key_less_7c70(1, 2) && !key_less_7c70(2, 1));
    assert_eq!(key_less_7c90(1, 2), 1);
    assert_eq!(key_less_7c90(2, 1), 0);
}
#[test]
fn seam_returns() {
    assert_eq!(delete_file_d140(|_| true, "a.txt"), 0);
    assert_eq!(delete_file_d140(|_| false, "a.txt"), 4);
    assert_eq!(create_dir_e0e0(|_, _| true, "dir"), 0);
    assert_eq!(create_dir_e0e0(|_, _| false, "dir"), 4);
    assert!(forward_bool_b4a0(|_, _| 7, "p", 1));
    assert!(!forward_bool_b4a0(|_, _| 0, "p", 1));
    assert_eq!(dispatch_580(3, |a, b| a + b, 4, 5), 9);
    assert_eq!(forward_6510(|a, b, c| a + b + c, 1, 2, 3), 6);
    assert_eq!(stream_open_8120(|_, _, _, d| d, "p", 0, 0xffff), 0xffff);
    assert_eq!(scale_arg_ce60(|v| v * 2.0, 4.0), 0.5);
    assert_eq!(singleton_6800(0xabc), 0xabc);
    assert_eq!(singleton_cee0(0xdef), 0xdef);
}
#[test]
fn seam_arguments_forwarded() {
    // The path and mode arguments must reach the seams unchanged;
    // the pre-fix drafts substituted "" and 0.
    let seen = std::cell::RefCell::new(Vec::new());
    delete_file_d140(|p| { seen.borrow_mut().push(p.to_string()); true }, "data\\x.txt");
    create_dir_e0e0(|p, sec| { seen.borrow_mut().push(format!("{p}:{sec}")); true }, "data\\y");
    forward_bool_b4a0(|p, m| { seen.borrow_mut().push(format!("{p}:{m}")); 1 }, "data\\z", 3);
    stream_open_8120(|p, m, b, t| { seen.borrow_mut().push(format!("{p}:{m}:{b}:{t:x}")); 0 }, "data\\w", 2, 64);
    assert_eq!(
        seen.borrow().as_slice(),
        ["data\\x.txt", "data\\y:0", "data\\z:3", "data\\w:2:64:ffff"],
    );
}
#[test]
fn global_stores() {
    let mut g = [0usize; 3];
    store_globals_85e0(&mut g, 1, 2, 3);
    assert_eq!(g, [1, 2, 3]);
    let mut h = [0u32; 2];
    store_globals_e5f0(&mut h, 10, 20);
    assert_eq!(h, [10, 20]);
    let mut single = 0u32;
    store_const_8600(&mut single);
    assert_eq!(single, 0x20000);
}
#[test]
fn held_getters_setters() {
    assert_eq!(global_float_f720(|| 1.25), 1.25);
    assert_eq!(global_float_f730(|| 2.5), 2.5);
    assert_eq!(global_float_f740(|| 3.75), 3.75);
    assert_eq!(global_float_f750(|| 4.0), 4.0);
    assert_eq!(global_float_f760(|| 5.0), 5.0);
    assert_eq!(global_float_f770(|| 6.0), 6.0);
    assert!(global_flag_f840(|| true));
    let mut v = 0;
    set_arg_8200(&mut v, 42);
    assert_eq!(v, 42);
    let mut buf = [1u8; 0x31];
    assert_eq!(clear_byte_1a60(&mut buf, 0x1000), 0x1000);
    assert_eq!(buf[0x30], 0);
}
#[test]
fn test_compare_2830() {
    // capacity <16 -> buffer data used; compare seam returns -1 -> true.
    // The seam receives (left token, 0, left length, right data,
    // right length) — the pre-fix draft dropped the left length.
    let right = StrView2830 { length: 3, capacity: 3, heap: 0x1, buffer: 0x2 };
    let seen = std::cell::RefCell::new(Vec::new());
    let r = compare_2830(0xaa, 5, &right, |left, pos, llen, data, rlen| {
        seen.borrow_mut().push((left, pos, llen, data, rlen));
        -1
    });
    assert!(r);
    assert_eq!(seen.borrow().as_slice(), [(0xaa, 0, 5, 0x2, 3)]);
    let right2 = StrView2830 { length: 3, capacity: 20, heap: 0x1, buffer: 0x2 };
    let seen2 = std::cell::Cell::new(0usize);
    assert!(!compare_2830(0xaa, 5, &right2, |_, _, _, data, _| { seen2.set(data); 1 }));
    assert_eq!(seen2.get(), 0x1);
}
#[test]
fn test_attenuation_8580() {
    let s = attenuation_8580(0, 100, 1000, 100, 0);
    assert_eq!(s[0], 5000);
    assert_eq!(s[1], 0);
    assert_eq!(s[2], 63536); // -2000 wrapped to u16
    assert_eq!(s[3], 0);
    assert_eq!(s[4], 5000);
    // The -2000.0 multiply is double precision: for input 9977 the
    // float multiply gives 61538 while the canon double multiply
    // gives 61539.
    assert_eq!(attenuation_8580(9977, 0, 0, 0, 0)[0], 61539);
}
#[test]
fn test_stores_8140() {
    let s = stores_8140([10, 11, 12], [20, 21, 22]);
    assert_eq!(s, Stores8140 { unk4c: 20, unk50: 21, unk54: 22, unk58: 10, unk5c: 11, unk60: 12 });
}
#[test]
fn test_position_f540() {
    assert_eq!(position_f540(None, [9.0, 9.0, 9.0]), [9.0, 9.0, 9.0]);
    assert_eq!(position_f540(Some([1.0, 2.0, 3.0]), [9.0, 9.0, 9.0]), [1.0, 2.0, 3.0]);
}
#[test]
fn test_saved_0550() {
    assert_eq!(saved_0550(2.5, 77), Saved0550 { ratio: 2.5, value: 77 });
}
