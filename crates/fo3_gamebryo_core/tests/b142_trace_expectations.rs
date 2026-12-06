// Test expectations derived from the canon traces and canon bodies only,
// written before the implementation.
use fo3_gamebryo_core::b142_field_ops::*;
use fo3_gamebryo_core::b142_pack_ops::*;
use fo3_gamebryo_core::b142_seam_ops::*;
use std::cell::RefCell;

#[test]
fn pack_pair_packs_high_then_low() {
    // VA 00501240: (x << 16) | (unsigned short) y
    assert_eq!(pack_pair(0x1234i16, 0x5678i16), 0x1234_5678u32);
    assert_eq!(pack_pair(-1i16, -1i16), 0xffff_ffffu32);
    assert_eq!(pack_pair(0i16, 0i16), 0u32);
    assert_eq!(pack_pair(1i16, 0i16), 0x0001_0000u32);
}

#[test]
fn unpack_pair_splits_high_and_low() {
    // VA 00501330: *x = (short)(key >> 16); *y = (short) key
    let (mut x, mut y) = (0i16, 0i16);
    unpack_pair(0x1234_5678, &mut x, &mut y);
    assert_eq!((x, y), (0x1234i16, 0x5678i16));
    unpack_pair(0xffff_ffff, &mut x, &mut y);
    assert_eq!((x, y), (-1i16, -1i16));
    unpack_pair(0x0000_8000, &mut x, &mut y);
    assert_eq!((x, y), (0i16, -32768i16));
}

#[test]
fn record_reset_clears_pointers_and_sets_one() {
    // VA 00505ff0: value30 = 0; value34 = 0; value38 = 1
    let mut r = RecordReset { value30: 7, value34: 9, value38: 3 };
    r.reset();
    assert_eq!((r.value30, r.value34, r.value38), (0, 0, 1));
}

#[test]
fn record_clear_zeroes_three_fields() {
    // VA 00506380: value28 = 0; value30 = 0; value34 = 0
    let mut r = RecordClear { value28: 5, value30: 7, value34: 9 };
    r.clear();
    assert_eq!((r.value28, r.value30, r.value34), (0, 0, 0));
}

#[test]
fn flags_pair_true_only_when_both_clear() {
    // VA 005063a0: true iff flag0 == 0 and flag1 == 0
    assert!(flags_pair_clear(0));
    assert!(!flags_pair_clear(1));
    assert!(!flags_pair_clear(2));
    assert!(!flags_pair_clear(3));
    assert!(flags_pair_clear(0b1111_1100));
}

#[test]
fn stub_query_zeroes_result_and_returns_true() {
    // VA 00512350: *result = 0.0; return true
    let mut out = 9.5f64;
    assert!(stub_query(1, 2, 3, &mut out));
    assert_eq!(out, 0.0);
}

#[test]
fn copy_u32_copies_value() {
    // VA 005167a0: *output = *input
    let mut out = 0u32;
    copy_u32(&42, &mut out);
    assert_eq!(out, 42);
}

#[test]
fn flag_bit6_inverted_cases() {
    // VA 00501190: value = flags >> 6; value = ~value; value &= 1
    assert_eq!(flag_bit6_inverted(0), 1);
    assert_eq!(flag_bit6_inverted(0x40), 0);
    assert_eq!(flag_bit6_inverted(0xbf), 1);
    assert_eq!(flag_bit6_inverted(0xff), 0);
}

#[test]
fn parent_flag_rules() {
    // VA 005011a0: type <= 5 -> bit test; type > 5 -> true
    assert!(has_parent_flag(0x01, 0));
    assert!(!has_parent_flag(0x01, 1));
    assert!(has_parent_flag(0x20, 5));
    assert!(has_parent_flag(0x00, 6));
    assert!(has_parent_flag(0x00, 100));
}

#[test]
fn parent_lookup_rules() {
    // VA 005011d0: parent absent -> parent; type<=5 and bit clear -> none
    assert_eq!(parent_lookup::<u32>(None, 0x01, 0), None);
    assert_eq!(parent_lookup(Some(77), 0x01, 0), Some(77));
    assert_eq!(parent_lookup(Some(77), 0x01, 1), None);
    assert_eq!(parent_lookup(Some(77), 0x00, 9), Some(77));
}

#[test]
fn owner_init_writes_fields() {
    // VA 00507740 assignment sequence
    let mut o = OwnerInit::default();
    o.init();
    assert_eq!(o.f50, 1.0f32);
    assert_eq!(o.f38, 2);
    assert_eq!(o.f3c, 2);
    assert_eq!(o.f48, 0.0f32);
    assert_eq!(o.f40, 0);
    assert_eq!(o.f4c, 0.0f32);
    assert_eq!(o.f44, 3);
    assert_eq!(o.f54, 0.0f32);
    assert_eq!(o.f58, 0.0f32);
    assert_eq!(o.f5c, 0.0f32);
}

#[test]
fn routine_init_writes_three_fields() {
    // VA 0050b050: value02C = 0; value038 = 1; value03C = 2
    let mut r = RoutineInit { value02c: 9, value038: 9, value03c: 9 };
    r.init();
    assert_eq!((r.value02c, r.value038, r.value03c), (0, 1, 2));
}

#[test]
fn pair_clear_zeroes_both() {
    // VA 0050c070: value018 = 0; value01C = 0
    let mut r = PairClear { value018: 4, value01c: 6 };
    r.clear_pair();
    assert_eq!((r.value018, r.value01c), (0, 0));
}

#[test]
fn scalar_at_bounds() {
    // VA 0051df00: index < count ? data[index] : 0.0
    let data = [1.5f32, -2.5, 3.25];
    assert_eq!(scalar_at(&data, 3, 0), 1.5f64);
    assert_eq!(scalar_at(&data, 3, 2), 3.25f64);
    assert_eq!(scalar_at(&data, 3, 3), 0.0f64);
    assert_eq!(scalar_at(&data, 2, 2), 0.0f64);
}

#[test]
fn enabled_gate_stores_result() {
    // VA 0051e050: result = enabled && input ? 1 : 0; state = (u8) result
    let mut o = EnabledGate { enabled: true, state: 9 };
    assert_eq!(o.gate(true), 1);
    assert_eq!(o.state, 1);
    assert_eq!(o.gate(false), 0);
    assert_eq!(o.state, 0);
    let mut p = EnabledGate { enabled: false, state: 9 };
    assert_eq!(p.gate(true), 0);
    assert_eq!(p.state, 0);
}

#[test]
fn byteswap_record_fields() {
    // VA 00500f00: swap u32 fields then u16 fields
    let mut r = SwapRecord { v00: 0x01020304, v04: 0xa0b0c0d0, v08: 0x1122, v0a: 0x3344, v0c: 0x5566, v0e: 0x7788 };
    r.swap_all();
    assert_eq!(r.v00, 0x04030201);
    assert_eq!(r.v04, 0xd0c0b0a0);
    assert_eq!((r.v08, r.v0a, r.v0c, r.v0e), (0x2211, 0x4433, 0x6655, 0x8877));
}

#[test]
fn byteswap_eight_words() {
    // VA 005076b0: every word byte-swapped
    let mut v = SwapEight { w: [0x01020304, 0x05060708, 0x090a0b0c, 0x0d0e0f10, 0x11121314, 0x15161718, 0x191a1b1c, 0x1d1e1f20] };
    v.swap_all();
    assert_eq!(v.w[0], 0x04030201);
    assert_eq!(v.w[4], 0x14131211);
    assert_eq!(v.w[7], 0x201f1e1d);
}

#[test]
fn byteswap_ten_words() {
    // VA 005076f0: every word byte-swapped
    let mut v = SwapTen { w: [0x01020304; 10] };
    v.w[9] = 0xaabbccdd;
    v.swap_all();
    assert_eq!(v.w[0], 0x04030201);
    assert_eq!(v.w[9], 0xddccbbaa);
}

#[test]
fn state_ctor_sets_minus_ones_then_zero() {
    // VA 0050d7d0: f504 = -1; f708 = -1; f000 = 0
    let mut s = StateCtor { f000: 5, f504: 5, f708: 5 };
    s.construct();
    assert_eq!((s.f000, s.f504, s.f708), (0, -1, -1));
}

#[test]
fn self_ptr_field() {
    // VA 0050c980: present receiver -> &value30; absent -> none
    let o = FieldPtr { value30: 123 };
    assert_eq!(field_ptr(Some(&o)), Some(&123u32));
    assert_eq!(field_ptr(None), None);
}

#[test]
fn forward_to_cell_only_when_present() {
    // VA 00501440: if cell present, forward value to it
    let log = RefCell::new(Vec::new());
    forward_to_cell(Some(3u32), 55, |cell, v| log.borrow_mut().push((cell, v)));
    assert_eq!(*log.borrow(), vec![(3, 55)]);
    forward_to_cell(None, 56, |cell, v| log.borrow_mut().push((cell, v)));
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn name_or_fallback_prefers_own_name() {
    // VA 00501720: name present -> name; else fallback string
    assert_eq!(name_or_fallback(Some("abc"), "fallback"), "abc");
    assert_eq!(name_or_fallback(None, "fallback"), "fallback");
}

#[test]
fn map_lookup_returns_result_only_on_hit() {
    // VA 00501d90: lookup fills result; hit -> result, miss -> none
    let hit = |key: u32, out: &mut Option<u32>| { *out = Some(key + 1); true };
    let miss = |_key: u32, _out: &mut Option<u32>| false;
    assert_eq!(map_lookup(10, hit), Some(11));
    assert_eq!(map_lookup(10, miss), None);
}

#[test]
fn form_type_check_special_and_fallback() {
    // VA 005028b0: low byte 57 or 68 -> true; else fallback predicate
    let no = |_t: u32| false;
    let yes = |_t: u32| true;
    assert!(form_type_check(57, no));
    assert!(form_type_check(68, no));
    assert!(form_type_check(0x100 + 57, no));
    assert!(!form_type_check(10, no));
    assert!(form_type_check(10, yes));
}

#[test]
fn set_name_returns_true_and_calls_seam() {
    // VA 00502d40: seam receives (text, 0); returns true
    let log = RefCell::new(Vec::new());
    let r = set_name("hello", |t: &str, z: u32| log.borrow_mut().push((t.to_string(), z)));
    assert!(r);
    assert_eq!(*log.borrow(), vec![("hello".to_string(), 0u32)]);
}

#[test]
fn cell_index_computation() {
    // VA 005032b0: bounds are floats truncated to int then >> 12
    let b = Bounds { min_x: 4096.0, min_y: 8192.0, max_x: 4096.0 * 4.0, max_y: 8192.0 * 3.0 };
    let seam = |_src: u32| Some(b);
    // min cell (1,2), max cell (4,6); index = (4-1+1)*(y-2) - 1 + x
    assert_eq!(cell_index(0, 1, 2, seam), 0);
    assert_eq!(cell_index(0, 4, 2, seam), 3);
    assert_eq!(cell_index(0, 1, 3, seam), 4);
    assert_eq!(cell_index(0, 0, 2, seam), -1);
    assert_eq!(cell_index(0, 5, 2, seam), -1);
    assert_eq!(cell_index(0, 1, 1, seam), -1);
    assert_eq!(cell_index(0, 1, 7, seam), -1);
    let none_seam = |_src: u32| None;
    assert_eq!(cell_index(0, 1, 2, none_seam), -1);
}

#[test]
fn copy_from_source_copies_then_calls_base() {
    // VA 00506280: copy sound, region, value in order, then base-copy seam
    let src = CopySource { sound: 11, region: 22, value: 33 };
    let mut dst = CopyDest { sound: 0, region: 0, value: 0 };
    let order = RefCell::new(Vec::new());
    copy_from_source(Some(&src), &mut dst, |s| order.borrow_mut().push(s.value));
    assert_eq!((dst.sound, dst.region, dst.value), (11, 22, 33));
    assert_eq!(*order.borrow(), vec![33]);
    let mut dst2 = CopyDest { sound: 1, region: 2, value: 3 };
    copy_from_source(None, &mut dst2, |s| order.borrow_mut().push(s.value));
    assert_eq!((dst2.sound, dst2.region, dst2.value), (1, 2, 3));
    assert_eq!(order.borrow().len(), 1);
}

#[test]
fn acoustic_ctor_defaults() {
    // VA 00506320: sound = 0; region = 0; type byte = 14; value = 1; vtable seam token stored
    let a = AcousticNew::construct(0xdead);
    assert_eq!((a.sound, a.region), (0, 0));
    assert_eq!(a.type_byte, 14);
    assert_eq!(a.value, 1);
    assert_eq!(a.vtable_token, 0xdead);
}

#[test]
fn clear_then_reset_calls_seam_after() {
    // VA 0050b8d0: value = 0 first, then seam call observes cleared value
    let mut o = ClearThenCall { value: 42 };
    let seen = RefCell::new(0u32);
    o.apply(|v| *seen.borrow_mut() = v);
    assert_eq!(o.value, 0);
    assert_eq!(*seen.borrow(), 0);
}

#[test]
fn global_active_query_cases() {
    // VA 00512ec0: out = 0; if !active then out = 1; return true
    let mut out = 9.0f64;
    assert!(global_active_query(false, &mut out));
    assert_eq!(out, 1.0);
    assert!(global_active_query(true, &mut out));
    assert_eq!(out, 0.0);
}

#[test]
fn command_exec_returns_true_after_call() {
    // VA 0051e9c0: seam called once; returns true
    let n = RefCell::new(0);
    assert!(command_exec(|| *n.borrow_mut() += 1));
    assert_eq!(*n.borrow(), 1);
}

#[test]
fn vtable_query_sets_one_only_on_truthy() {
    // VA 0050ef60: out = 0; object present and seam truthy -> out = 1
    let mut out = 9.0f64;
    assert!(vtable_query(Some(5u32), |_o| true, &mut out));
    assert_eq!(out, 1.0);
    let mut out2 = 9.0f64;
    assert!(vtable_query(Some(5u32), |_o| false, &mut out2));
    assert_eq!(out2, 0.0);
    let mut out3 = 9.0f64;
    assert!(vtable_query(None, |_o| true, &mut out3));
    assert_eq!(out3, 0.0);
}

#[test]
fn actor_query_requires_both_checks_in_order() {
    // VA 00512c00: out = 0; valid && second -> out = 1; second skipped if valid fails
    let calls = RefCell::new(Vec::new());
    let mut out = 9.0f64;
    assert!(actor_query(7u32, |_a| { calls.borrow_mut().push("v"); true }, |_a| { calls.borrow_mut().push("s"); true }, &mut out));
    assert_eq!(out, 1.0);
    assert_eq!(*calls.borrow(), vec!["v", "s"]);
    calls.borrow_mut().clear();
    let mut out2 = 9.0f64;
    assert!(actor_query(7u32, |_a| { calls.borrow_mut().push("v"); false }, |_a| { calls.borrow_mut().push("s"); true }, &mut out2));
    assert_eq!(out2, 0.0);
    assert_eq!(*calls.borrow(), vec!["v"]);
}

#[test]
fn form_value_query_matches_type_byte_and_value() {
    // VA 00512da0: out = 0; input present, form byte == 0x16 and seam(form) == value -> out = 1
    let form = QueryForm { type_byte: 0x16, id: 100 };
    let input = QueryInput { form: &form };
    let mut out = 9.0f64;
    assert!(form_value_query(Some(&input), 100, 0, |f| f.id, &mut out));
    assert_eq!(out, 1.0);
    let mut out2 = 9.0f64;
    assert!(form_value_query(Some(&input), 101, 0, |f| f.id, &mut out2));
    assert_eq!(out2, 0.0);
    let form2 = QueryForm { type_byte: 0x15, id: 100 };
    let input2 = QueryInput { form: &form2 };
    let mut out3 = 9.0f64;
    assert!(form_value_query(Some(&input2), 100, 0, |f| f.id, &mut out3));
    assert_eq!(out3, 0.0);
    let mut out4 = 9.0f64;
    assert!(form_value_query(None, 100, 0, |f| f.id, &mut out4));
    assert_eq!(out4, 0.0);
}

#[test]
fn manager_query_returns_manager_byte() {
    // VA 00513280: out = 0; object present and vtable check -> out = manager seam byte
    let mut out = 9.0f64;
    assert!(manager_query(Some(3u32), |_o| true, |_o| 7u8, &mut out));
    assert_eq!(out, 7.0);
    let mut out2 = 9.0f64;
    assert!(manager_query(Some(3u32), |_o| false, |_o| 7u8, &mut out2));
    assert_eq!(out2, 0.0);
    let mut out3 = 9.0f64;
    assert!(manager_query(None, |_o| true, |_o| 7u8, &mut out3));
    assert_eq!(out3, 0.0);
}

#[test]
fn forward_eight_args_reorders() {
    // VA 0051f410: seam receives (a, b, h, c, d, e, f, &mut value); result is seam bool
    let seen = RefCell::new(Vec::new());
    let r = forward_eight(1, 2, 3, 4, 5, 6, 7, 8, |a, b, h, c, d, e, f, v| {
        seen.borrow_mut().push(vec![a, b, h, c, d, e, f, *v]);
        true
    });
    assert!(r);
    assert_eq!(*seen.borrow(), vec![vec![1, 2, 8, 3, 4, 5, 6, 0]]);
    let r2 = forward_eight(1, 2, 3, 4, 5, 6, 7, 8, |_a, _b, _h, _c, _d, _e, _f, _v| false);
    assert!(!r2);
}

#[test]
fn owner_entry_calls_seam_twice() {
    // VA 00508e40: owner seam called for the enabled check, then again for the entry
    let calls = RefCell::new(0u32);
    let seam = || { *calls.borrow_mut() += 1; (true, 4242u32) };
    assert_eq!(owner_entry(5, seam), 4242);
    assert_eq!(*calls.borrow(), 2);
    let seam_off = || (false, 4242u32);
    assert_eq!(owner_entry(5, seam_off), 0);
}

#[test]
fn list_find_semantics() {
    // VA 0050a840: walk nodes; empty tail node (no next, no item) returns its index;
    // matching item returns its index; end of list returns -1
    let n3 = ListNode { item: 0, next: None };
    let n2 = ListNode { item: 30, next: Some(Box::new(n3)) };
    let n1 = ListNode { item: 20, next: Some(Box::new(n2)) };
    let head = ListNode { item: 10, next: Some(Box::new(n1)) };
    assert_eq!(list_find(&head, 10), 0);
    assert_eq!(list_find(&head, 30), 2);
    assert_eq!(list_find(&head, 99), 3);
    let single = ListNode { item: 5, next: None };
    assert_eq!(list_find(&single, 5), 0);
    assert_eq!(list_find(&single, 6), -1);
    let empty_tail = ListNode { item: 0, next: None };
    assert_eq!(list_find(&empty_tail, 6), 0);
}
