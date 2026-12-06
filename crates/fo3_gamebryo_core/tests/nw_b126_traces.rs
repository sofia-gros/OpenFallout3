// 期待値は原典セクションの計算トレースだけから導出した（実装前にトレースを精読して記述）。
use fo3_gamebryo_core::nw_b126_pure_fns::*;
use fo3_gamebryo_core::nw_b126_getters::*;
use fo3_gamebryo_core::nw_b126_lists::*;
use fo3_gamebryo_core::nw_b126_wrappers::*;
use std::cell::RefCell;

#[test]
fn sign_cases() {
    assert_eq!(sign_f32(2.5), 1.0);
    assert_eq!(sign_f32(-0.1), -1.0);
    assert_eq!(sign_f32(0.0), 0.0);
    assert_eq!(sign_f32(f32::NAN), 0.0);
}
#[test]
fn fab0_cases() {
    assert_eq!(kind_pred_fab0(5), 1);
    assert_eq!(kind_pred_fab0(6), 0);
    assert_eq!(kind_pred_fab0(8), 1);
    assert_eq!(kind_pred_fab0(7), 0);
    assert_eq!(kind_pred_fab0(-3), 1);
}
#[test]
fn a330_cases() {
    assert_eq!(type_flags_a330(8), 1);
    assert_eq!(type_flags_a330(29), 1);
    assert_eq!(type_flags_a330(8 | 128), 1);
    assert_eq!(type_flags_a330(9), 0);
}
#[test]
fn holder_null() {
    assert_eq!(holder_f8(None), 0);
    assert_eq!(holder_f8(Some(&Holder68660 { f0: 1, f4: 2, f8: 42 })), 42);
}
#[test]
fn vec_scale() {
    assert_eq!(vec_scaled(Vec3 { x: 1.0, y: -2.0, z: 0.5 }, 3.0), Vec3 { x: 3.0, y: -6.0, z: 1.5 });
}
#[test]
fn rand_range_endpoints() {
    // random=0 -> minimum=-range; random はシーム
    assert_eq!(rand_range_4060(2.0, &mut || 0), -2.0);
    let v = rand_range_4060(2.0, &mut || u32::MAX);
    // トレースどおり f32 丸めで u32::MAX は 4294967296.0 になり、結果は 2.0 を僅かに超え得る
    assert!(v > 1.9 && v < 2.1);
}
#[test]
fn rand_unit() {
    assert_eq!(rand_unit_7f40(5, 10.0, 1.0), 0.0);
    assert_eq!(rand_unit_7f40(15, 10.0, 1.0), 2.0);
}
#[test]
fn piecewise_cases() {
    let k = PiecewiseConsts { c_aec: 1.0, c_af8: 2.0, c_b04: 3.0, c_b10: 10.0, c_b1c: 20.0, c_b28: 30.0, c_b34: 0.5, c_b40: 2.0, c_b4c: 4.0 };
    assert_eq!(piecewise_fd20(0.5, 5.0, &k), 0.0); // a->0
    assert_eq!(piecewise_fd20(1.5, 5.0, &k), 10.0 * (5.0 * 2.0 + 0.5));
    assert_eq!(piecewise_fd20(2.5, 3.0, &k), 0.0); // b<=4 -> 0
    assert_eq!(piecewise_fd20(9.0, 5.0, &k), 30.0 * 10.5);
}
#[test]
fn scaled_forward() {
    let got = RefCell::new(Vec::new());
    scaled_forward_0a30(7, &[1.0, 2.0, 3.0], 9, &mut |a, v, c| got.borrow_mut().push((a, v, c)));
    let g = got.borrow();
    assert_eq!(g[0].0, 7);
    assert_eq!(g[0].2, 9);
    assert!((g[0].1[0] - 0.14287673).abs() < 1e-6);
}
#[test]
fn sentinel_getter() {
    assert_eq!(field_or_sentinel(None, ""), "");
    assert_eq!(field_or_sentinel(Some("abc"), ""), "abc");
}
#[test]
fn clear_string_order() {
    let mut h = StringHolder2d30 { ptr: 55, len16: 3, cap16: 9 };
    let mut freed = Vec::new();
    clear_string_2d30(&mut h, &mut |p| freed.push(p));
    assert_eq!(freed, vec![55]);
    assert_eq!((h.ptr, h.len16, h.cap16), (0, 0, 0));
    let mut h2 = StringHolder2d30 { ptr: 0, len16: 1, cap16: 1 };
    clear_string_2d30(&mut h2, &mut |p| freed.push(p));
    assert_eq!(freed.len(), 1); // null では解放しない
}
#[test]
fn holder2ca0_defaults() {
    let h = Holder2ca0::new(&mut |_| panic!("no dealloc on fresh"));
    assert_eq!(h.f04, 0x32);
    assert_eq!(h.b14, 1);
    assert_eq!(h.f00, 0);
}
#[test]
fn copy62c40_sentinel() {
    let src = Copy62c40 { f00: 1, f04: 2, f08: 3, f0c: 4, f10: 5, f14: 6, string_field: None, f20: 7, f24: 8 };
    let mut dst = Copy62c40 { f00: 0, f04: 0, f08: 0, f0c: 0, f10: 0, f14: 0, string_field: Some(1), f20: 0, f24: 0 };
    let mut set = Vec::new();
    copy_from_62c40(&mut dst, &src, 999, &mut |v| set.push(v));
    assert_eq!(set, vec![999]);
    assert_eq!(dst.f24, 8);
}
#[test]
fn join2d60() {
    let mut out = String::new();
    let r = join_name_2d60(["a", "b", "c", "d", "e"], "/", ":", &mut |s| out.push_str(s));
    assert!(r);
    assert_eq!(out, "a/b/c/d:e");
}
fn node<T>(v: T, key: u32) -> Node<T> { Node { value: v, next: None, prev: None, key } }
#[test]
fn table_lookup_bounds() {
    let counts = [2];
    let tables = vec![vec![Some(10), Some(20)]];
    assert_eq!(table_lookup_3cf0(&counts, &tables, 0, -1), None);
    assert_eq!(table_lookup_3cf0(&counts, &tables, 0, 2), None);
    assert_eq!(table_lookup_3cf0(&counts, &tables, 0, 1), Some(20));
}
#[test]
fn clear_table() {
    let counts = [2, 0, 1, 0, 0, 0, 0, 0];
    let mut tables: [Vec<u32>; 8] = [vec![5, 6], vec![], vec![7], vec![], vec![], vec![], vec![], vec![]];
    clear_table_3cb0(&counts, &mut tables);
    assert_eq!(tables[0], vec![0, 0]);
    assert_eq!(tables[2], vec![0]);
}
#[test]
fn append_and_unlink() {
    let mut arena = vec![node(1, 0), node(2, 0), node(3, 0)];
    let mut head = None;
    append_node_5970(&mut arena, &mut head, 0);
    append_node_5970(&mut arena, &mut head, 1);
    append_node_5970(&mut arena, &mut head, 2);
    assert_eq!(arena[0].next, Some(1));
    assert_eq!(arena[1].next, Some(2));
    // head を外すと next が返る
    assert_eq!(unlink_node_7e40(&mut arena, head, 0), Some(1));
    // 中間を外す
    let mut arena2 = vec![node(1, 0), node(2, 0), node(3, 0)];
    arena2[0].next = Some(1); arena2[1].next = Some(2);
    assert_eq!(unlink_node_7e40(&mut arena2, Some(0), 1), Some(0));
    assert_eq!(arena2[0].next, Some(2));
}
#[test]
fn contains_key() {
    let arena = vec![node(0, 5), node(0, 9)];
    let mut a = arena.clone(); a[0].next = Some(1);
    assert!(contains_key_0f80(&a, Some(0), 9));
    assert!(!contains_key_0f80(&a, Some(0), 7));
}
#[test]
fn prepend_node() {
    let mut arena = vec![node(0u32, 0), node(0, 0)];
    let (mut head, mut tail, mut count) = (None, None, 0u32);
    let mut next_slot = 0usize;
    let p = prepend_node_3030(&mut arena, &mut head, &mut tail, &mut count, 77, &mut || { let s = next_slot; next_slot += 1; s });
    assert_eq!(p, 0);
    assert_eq!(tail, Some(0));
    assert_eq!(count, 1);
    assert_eq!(arena[0].value, 77);
}
#[test]
fn clear_list_order() {
    let mut arena = vec![node(0, 0), node(0, 0)];
    arena[0].next = Some(1);
    let mut head = Some(0);
    let log = RefCell::new(Vec::new());
    clear_list_5db0(&arena, &mut head, &mut |i| log.borrow_mut().push(('d', i)), &mut |i| log.borrow_mut().push(('f', i)));
    assert_eq!(*log.borrow(), vec![('d', 0), ('f', 0), ('d', 1), ('f', 1)]);
    assert_eq!(head, None);
}
#[test]
fn hash_iter() {
    let mut arena = vec![node(11u16, 3), node(22, 4)];
    arena[0].next = Some(1);
    let buckets = vec![None, None];
    let mut it = Some(0);
    let (k, v) = hash_iter_next_b00(&arena, &buckets, 2, &mut it, &|_| 0);
    assert_eq!((k, v), (3, 11));
    assert_eq!(it, Some(1));
    let (k2, v2) = hash_iter_next_b00(&arena, &buckets, 2, &mut it, &|_| 5);
    assert_eq!((k2, v2), (4, 22));
    assert_eq!(it, None);
}
#[test]
fn queue_pop() {
    let mut arena = vec![node(10, 0), node(20, 0)];
    arena[0].next = Some(1); arena[1].prev = Some(0);
    let (mut head, mut tail, mut count) = (Some(0), Some(1), 2u32);
    let mut released = Vec::new();
    assert_eq!(queue_pop_0e90(&mut arena, &mut head, &mut tail, &mut count, &mut |i| released.push(i)), Some(10));
    assert_eq!(head, Some(1));
    assert_eq!(arena[1].prev, None);
    assert_eq!(count, 1);
    let (mut h2, mut t2, mut c2) = (None, None, 0u32);
    assert_eq!(queue_pop_0e90(&mut arena, &mut h2, &mut t2, &mut c2, &mut |_| {}), None);
}
#[test]
fn log_wrappers() {
    let mut calls = Vec::new();
    log_bde0(42, &mut |a, b| calls.push((a, b)));
    assert_eq!(calls, vec![(4, 42)]);
    let mut args = Vec::new();
    log_reorder(0, 1, 2, 3, 4, 5, 77, &mut |k, t, d, e, a, c| { args.push((k, t, d, e, a, c)); 0 });
    assert_eq!(args, vec![(0, 77, 4, 5, 1, 3)]);
}
#[test]
fn insert_grow() {
    let o = Growable3f60 { count: 2, growth: 5 };
    let mut grown = Vec::new(); let mut set = Vec::new();
    assert_eq!(insert_3f60(&o, 3, 88, &mut |v| grown.push(v), &mut |i, v| set.push((i, v))), 3);
    assert_eq!(grown, vec![8]);
    assert_eq!(set, vec![(3, 88)]);
    let mut grown2 = Vec::new();
    insert_3f60(&o, 1, 1, &mut |v| grown2.push(v), &mut |_, _| {});
    assert!(grown2.is_empty());
}
#[test]
fn flag_wrappers() {
    let mut it = FlagItem { state: 9 };
    set_then_flag_b80(&mut it, 0x8000_0000, 0, &mut |_, _| {});
    assert_eq!(it.state, 1);
    let mut it2 = FlagItem { state: 9 };
    set_then_flag_b80(&mut it2, 1, 0, &mut |_, _| {});
    assert_eq!(it2.state, 9);
    let mut it3 = FlagItem { state: 9 };
    set_then_clear_ba0(&mut it3, -1, &mut |_| {});
    assert_eq!(it3.state, 0);
}
#[test]
fn dispatch_cases() {
    let mut out = Vec::new();
    dispatch_9c20(0, &mut |a, b, c| out.push((a, b, c)));
    dispatch_9c20(1, &mut |a, b, c| out.push((a, b, c)));
    dispatch_9c20(5, &mut |a, b, c| out.push((a, b, c)));
    assert_eq!(out, vec![(0x27, 0x26636, 0), (0x27, 0x20000100, 0)]);
}
#[test]
fn misc_wrappers() {
    assert!(target_bool_b540(None) == false);
    assert_eq!(child_call_b4f0(false, 1, 2, &mut |_, _| panic!()), 1);
    assert_eq!(obj_call_b3d0(false, &mut || 5), -1);
    let mut f = 0b1010; set_flags_cc60(&mut f, 0b0101, true); assert_eq!(f, 0b1111);
    set_flags_cc60(&mut f, 0b0101, false); assert_eq!(f, 0b1010);
    assert!(hash_absent_be30(3, &mut |_, _| 0));
    assert!(!hash_absent_be30(3, &mut |_, _| 2));
}
#[test]
fn kind_delegate() {
    assert!(kind_delegate_3590(Some(22), 1, 2, 3, 4, &mut |_, _, _, _| true));
    assert!(kind_delegate_3590(Some(43), 1, 2, 3, 4, &mut |_, _, _, _| true));
    assert!(!kind_delegate_3590(Some(44), 1, 2, 3, 4, &mut |_, _, _, _| panic!()));
    assert!(!kind_delegate_3590(None, 1, 2, 3, 4, &mut |_, _, _, _| panic!()));
}
#[test]
fn pair_ctor() {
    let p = pair_new_7ef0(10, 20, 555);
    assert_eq!((p.first, p.second, p.vtable, p.f14), (10, 20, 555, 0));
    assert!(pair_alloc_8030(1, 2, 3, &mut |_| None).is_none());
}
#[test]
fn timer_cases() {
    let mut t = TimerA650 { deadline: 100 };
    assert!(timer_check_a650(&mut t, 50, &|| 200));
    assert_eq!(t.deadline, 250);
    let mut t2 = TimerA650 { deadline: 100 };
    assert!(!timer_check_a650(&mut t2, 50, &|| 50));
}
#[test]
fn cache_a510() {
    let mut o = CacheA510 { flags: 0x800, child_byte: Some(50) };
    let mut cache = 1.0f32;
    assert_eq!(cached_float_a510(&mut o, &mut cache, 100.0), 0.5);
    assert_eq!(o.flags & 0x800, 0);
    let mut o2 = CacheA510 { flags: 0, child_byte: Some(50) };
    assert_eq!(cached_float_a510(&mut o2, &mut cache, 100.0), 0.5);
}
#[test]
fn forward_and_chain() {
    let mut got = Vec::new();
    forward_1d70(None, &mut |v| got.push(v));
    forward_1d70(Some(7), &mut |v| got.push(v));
    assert_eq!(got, vec![0, 7]);
    assert_eq!(resolve_chain_fbf0(None, &mut |_| panic!(), &mut |v| v), 0);
    assert_eq!(resolve_chain_fbf0(Some(3), &mut |v| Some(v + 1), &mut |v| v * 10), 40);
    assert_eq!(resolve_chain_fbf0(Some(3), &mut |_| None, &mut |v| v), 0);
}
#[test]
fn register_order() {
    let mut steps = Vec::new();
    register_3bd0(1234, &mut |s, v| steps.push((s, v)));
    assert_eq!(steps, vec![(0, 0), (1, 1234), (2, 0x58444958), (3, 0)]);
}
#[test]
fn release4_and_flag() {
    let mut e = [Some(1), None, Some(3), Some(4)];
    let mut destroyed = Vec::new();
    release4_5df0(&mut e, &mut |p| if p == 3 { 1 } else { 0 }, &mut |p| destroyed.push(p));
    assert_eq!(destroyed, vec![1, 4]);
    assert_eq!(e, [None, None, None, None]);
    let mut flag = 0u8;
    set_flag_ffc0(&mut flag, true, &mut || {});
    assert_eq!(flag, 1);
}
#[test]
fn dispose_globals() {
    let (mut g1, mut g2) = (Some(11), None);
    let mut disposed = Vec::new();
    dispose_globals_a290(&mut g1, &mut g2, &mut |v| disposed.push(v));
    assert_eq!(disposed, vec![11]);
    assert_eq!((g1, g2), (None, None));
}
#[test]
fn skip_seps() {
    // find はアドレスモデル: 現在位置+10 に見つかる、2回目は見つからない
    let mut n = 0;
    let r = skip_seps_be00(100, &[65, 66], &mut |t, _| { n += 1; if n == 1 { Some(t + 10) } else { None } });
    assert_eq!(r, 0);
    let r2 = skip_seps_be00(100, &[65, 66], &mut |t, _| Some(t + 1));
    assert_eq!(r2, 104); // 100→(find 101)→102→(find 103)→104
}
#[test]
fn map_remove() {
    assert!(map_remove_7940(9, true, &mut || true, &mut |f| assert_eq!(f, 9)));
    let mut called = false;
    assert!(map_remove_7940(9, false, &mut || true, &mut |_| called = true));
    assert!(!called);
}
#[test]
fn nested_field() {
    assert_eq!(nested_field_42b0(false, &mut || panic!()), 0);
    assert_eq!(nested_field_42b0(true, &mut || None), 0);
    assert_eq!(nested_field_42b0(true, &mut || Some(31)), 31);
}
