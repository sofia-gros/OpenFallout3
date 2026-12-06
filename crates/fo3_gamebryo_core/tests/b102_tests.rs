use fo3_gamebryo_core::{b102_anim_a::*, b102_anim_b::*, b102_anim_c::*, b102_anim_d::*, b102_anim_e::*, b102_anim_f::*, b102_anim_g::*};
use fo3_gamebryo_core::b102_anim_a::{V3, V4};
#[test] fn t_copy_float4() { let mut d = [0.0; 4]; copy_float4(&mut d, &[1.0, 2.0, 3.0, 4.0]); assert_eq!(d, [1.0, 2.0, 3.0, 4.0]); }
#[test] fn t_copy_float2_7() { let mut d = [0.0; 2]; copy_float2(&mut d, &[5.0, 6.0]); assert_eq!(d, [5.0, 6.0]); let mut d7 = [0.0; 7]; copy_float7(&mut d7, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]); assert_eq!(d7[6], 7.0); }
#[test] fn t_records_equal() { assert!(records_equal(true, 9, 9)); assert!(!records_equal(true, 9, 8)); assert!(!records_equal(false, 9, 9)); }
#[test] fn t_fixed_string_equals() { assert!(fixed_string_equals(Some(b"ab"), 1, Some(b"ab"), 2)); assert!(!fixed_string_equals(None, 1, Some(b"ab"), 2)); assert!(fixed_string_equals(None, 3, None, 3)); }
#[test] fn t_cubic() { let r = evaluate_cubic_key(2.0, V3::new(1.0, 0.0, 0.0), V3::new(0.0, 1.0, 0.0), V3::new(0.0, 0.0, 1.0), V3::new(1.0, 1.0, 1.0)); assert_eq!(r, V3::new(9.0, 10.0, 12.0)); }
#[test] fn t_cubic_poly() { let r = cubic_poly(2.0, V3::new(1.0, 0.0, 0.0), V3::new(0.0, 1.0, 0.0), V3::new(0.0, 0.0, 1.0), V3::new(1.0, 1.0, 1.0)); assert_eq!(r, V3::new(9.0, 10.0, 12.0)); }
#[test] fn t_lerp() { assert_eq!(lerp_v3(0.25, V3::new(0.0, 0.0, 0.0), V3::new(4.0, 8.0, 12.0)), V3::new(1.0, 2.0, 3.0)); }
#[test] fn t_quat_interp() { let r = interpolate_quaternion(0.5, V4::new(2.0, 0.0, 0.0, 0.0), V4::new(0.0, 4.0, 0.0, 0.0)); assert_eq!(r, V4::new(1.0, 2.0, 0.0, 0.0)); }
#[test] fn t_interp_position() { assert_eq!(interpolated_position(2.0, V3::new(1.0, 1.0, 1.0), V3::new(1.0, 0.0, 0.0), V3::new(0.0, 1.0, 0.0)), V3::new(5.0, 13.0, 1.0)); }
#[test] fn t_thresholds() { assert_eq!(select_byte_by_threshold(0.5, 7, 9), 7); assert_eq!(select_byte_by_threshold(1.0, 7, 9), 9); assert_eq!(select_float_by_threshold(0.99, 3.0, 4.0), 3.0); assert_eq!(select_key_vec(2.0, [1, 2, 3], [4, 5, 6]), [4, 5, 6]); assert_eq!(select_payload_by_threshold(0.0, 11, 22), 11); }
#[test] fn t_insert_float_key() { let mut k = vec![(0.0, 0.0), (2.0, 4.0)]; let ok = insert_float_key(&mut k, 1.0, &|_, _| Some(1), &|_, _| 2.0); assert!(ok); assert_eq!(k, vec![(0.0, 0.0), (1.0, 2.0), (2.0, 4.0)]); assert!(!insert_float_key(&mut k, 1.0, &|_, _| None, &|_, _| 0.0)); }
#[test] fn t_insert_bez_float() { let mut k = vec![BezFloatKey { time: 0.0, value: 0.0, in_tan: 0.0, out_tan: 0.0 }, BezFloatKey { time: 2.0, value: 4.0, in_tan: 0.0, out_tan: 0.0 }]; assert!(insert_bez_float_key(&mut k, 1.0, &|_, _| Some(1), &|_, _| 2.0, &|_, _, _| {})); assert_eq!(k.len(), 3); assert_eq!(k[1].value, 2.0); }
#[test] fn t_fix_rotation() { let mut xs = vec![-2.0, 0.5, 3.0]; let mut log = Vec::new(); fix_rotation_keys(&mut xs, &mut log); assert_eq!(xs, vec![-1.0, 0.5, 1.0]); assert_eq!(log, vec![0, 1]); }
#[test] fn t_sample_vec4() { let times = vec![1.0, 3.0]; let vals = vec![V4::new(1.0, 0.0, 0.0, 0.0), V4::new(0.0, 1.0, 0.0, 0.0)]; assert_eq!(sample_keyed_vec4(&times, &vals, 0.0, V4::default(), &|_, _, _| V4::new(9.0, 9.0, 9.0, 9.0)), vals[0]); assert_eq!(sample_keyed_vec4(&times, &vals, 5.0, V4::default(), &|_, _, _| V4::default()), vals[1]); assert_eq!(sample_keyed_vec4(&[], &[], 0.0, V4::new(7.0, 7.0, 7.0, 7.0), &|_, _, _| V4::default()), V4::new(7.0, 7.0, 7.0, 7.0)); }
#[test] fn t_sample_bool() { assert_eq!(sample_bool_key(&[1.0], &[42], 0.0, 7, &|_, _, _| 0), 42); assert_eq!(sample_bool_key(&[], &[], 0.0, 7, &|_, _, _| 0), 7); }
#[test] fn t_tcb_tangents_scalar() { let mut k = TcbScalarKey { value: 10.0, bias: 0.0, tension: 0.0, continuity: 0.0, ds: 0.0, dd: 0.0 }; tcb_tangents_scalar(&mut k, 0.0, 20.0, 1.0, 1.0, 0.5, 1.0); assert_eq!((k.ds, k.dd), (5.0, 5.0)); }
#[test] fn t_tcb_v3() { let (i, o) = tcb_tangents_v3(V3::new(1.0, 1.0, 1.0), V3::default(), V3::new(2.0, 2.0, 2.0), 0.0, 0.0, 0.0, 1.0, 1.0); assert_eq!(i, V3::new(1.0, 1.0, 1.0)); assert_eq!(o, V3::new(1.0, 1.0, 1.0)); }
#[test] fn t_find_index() { assert_eq!(find_key_index(&[1.0, 2.0, 3.0], 2.0), (true, 1)); assert_eq!(find_key_index(&[1.0, 3.0], 2.0), (false, 1)); assert!(floats_equal(&[1.0], &[1.0])); }
#[test] fn t_sample_length() { let r = sample_length(1, 2, 0.0, None, &|_, _, _| [3.0, 4.0, 0.0]); assert_eq!(r, 5.0); }
#[test] fn t_update_flagged() { let mut f = 1u16; let mut v = 0.0; update_if_flagged(&mut f, &mut v, &|| 42.0); assert_eq!((f, v), (0, 42.0)); let mut f2 = 0u16; update_if_flagged(&mut f2, &mut v, &|| 1.0); assert_eq!(v, 42.0); }
#[test] fn t_clear_quat() { let mut q = V4::new(1.0, 2.0, 3.0, 4.0); assert_eq!(clear_quat(&mut q), V4::default()); }
#[test] fn t_default_vec4() { assert_eq!(default_vec4(), V4::new(1.0, 0.0, 0.0, 0.0)); }
#[test] fn t_ptr_array() { let mut a = PtrArray { data: vec![None], max: 1, count: 0, sentinel_init_done: false }; ptr_array_set_at(&mut a, 0, Some(5), None, &mut || {}, &mut |_| false, &mut |_| {}, &mut |_| {}); assert_eq!(a.count, 1); assert_eq!(a.data[0], Some(5)); }
#[test] fn t_rot_tangents_build() { let q = vec![V4::new(1.0, 0.0, 0.0, 0.0), V4::new(0.0, 1.0, 0.0, 0.0)]; let out = build_rotation_tangents(&q, &|a, _, _| *a); assert_eq!(out[0], q[0]); assert_eq!(out[1], q[0]); }
#[test] fn t_compare_blocks() { assert!(compare_blocks([1; 3], [0; 3], [2; 3], [3; 3], [1; 3], [0; 3], [2; 3], [3; 3], &|_, x, y| x == y)); assert!(!compare_blocks([1; 3], [0; 3], [2; 3], [3; 3], [2; 3], [0; 3], [2; 3], [3; 3], &|_, _, _| true)); }
#[test] fn t_invert() { let (s, _, p) = invert_transform(2.0, 0.0, V3::new(1.0, 2.0, 3.0), 999.0, 777.0, &|| V3::new(9.0, 9.0, 9.0)); assert_eq!(s, 0.5); assert_eq!(p, V3::new(-1.0, -2.0, -3.0)); let (s2, _, _) = invert_transform(999.0, 0.0, V3::new(1.0, 0.0, 0.0), 999.0, 777.0, &|| V3::default()); assert_eq!(s2, 777.0); }
#[test] fn t_forward_v40() { assert_eq!(forward_v40(7, 8), (0, 7, 8, 1)); }
#[test] fn t_accumulate() { let mut acc = 10; let r = accumulate_anim_sink(&mut acc, &|a| a * 2); assert_eq!((r, acc), (8, 18)); }
#[test] fn t_compute_tcb_flat() { let mut flat = vec![0.0f32; 48]; flat[3 + 16] = 0.0; compute_tcb_tangents(&mut flat, 3, 1.0, 1.0); assert_eq!(flat.len(), 48); }
#[test] fn t_allocs() { assert_eq!(allocate_elem64_array(2).len(), 2); assert_eq!(allocate_arr8_array(3).len(), 3); assert_eq!(allocate_elem28_array(1)[0].len(), 28); assert_eq!(allocate_temp_array(4), vec![0, 0, 0, 0]); }
