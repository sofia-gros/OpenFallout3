// Expectations written from canon traces/bodies BEFORE implementation.
use fo3_script::nextwave_6e_b140::field_ops::*;
use fo3_script::nextwave_6e_b140::forward_ops::*;
use std::cell::Cell;

#[test] fn t_reset_six_zeroes_all() { let mut o = SixFields{a:9,b:8,c:7,d:6,e:5,f:4}; reset_six(&mut o); assert_eq!((o.a,o.b,o.c,o.d,o.e,o.f),(0,0,0,0,0,0)); }
#[test] fn t_set_three_assigns_in_order() { let mut o = ThreeValues{head:1,first:0,second:0,third:0}; set_three(&mut o,10,20,30); assert_eq!((o.first,o.second,o.third),(10,20,30)); }
#[test] fn t_difference_calls_only_when_nonzero() {
    let hits = Cell::new(0); let last = Cell::new(0);
    let f = |d:i32| { hits.set(hits.get()+1); last.set(d); };
    apply_difference(100, 30, &f); assert_eq!((hits.get(),last.get()),(1,70));
    apply_difference(50, 50, &f); assert_eq!(hits.get(),1);
}
#[test] fn t_forward_pair_uses_field() { let got = Cell::new((0,0)); forward_pair(7, 42, &|a,b| got.set((a,b))); assert_eq!(got.get(),(7,42)); }
#[test] fn t_lazy_cache_fills_only_when_flag_bit1() {
    let calls = Cell::new(0);
    let mut c = LazyCache{source:11, cached:None, flags:0b10};
    let r = lazy_get(&mut c, &|| { calls.set(calls.get()+1); 99 });
    assert_eq!((r, calls.get(), c.cached), (Some(99),1,Some(99)));
    let mut c2 = LazyCache{source:11, cached:None, flags:0};
    assert_eq!(lazy_get(&mut c2, &|| { calls.set(calls.get()+1); 99 }), None);
    assert_eq!(calls.get(),1);
    let mut c3 = LazyCache{source:11, cached:Some(5), flags:0b10};
    assert_eq!(lazy_get(&mut c3, &|| 99), Some(5));
}
#[test] fn t_bit_grid_index_math() {
    let mut words = [0u32; 32]; words[1] = 1<<3; // index 35 -> word1 bit3; index=(y<<4)+x => y=2,x=3
    assert!(bit_test(&words, 3, 2));
    assert!(!bit_test(&words, 4, 2));
    assert!(!bit_test(&words, 3, 1));
}
#[test] fn t_scaled_mod_seven() {
    assert_eq!(scaled_mod_seven(Some(13.9)), 6); // (unsigned)13.9=13, 13%7=6
    assert_eq!(scaled_mod_seven(None), 1); // 1.0 -> 1%7
    assert_eq!(scaled_mod_seven(Some(7.0)), 0);
}
#[test] fn t_active_and_positive() { assert!(active_and_positive(true,3)); assert!(!active_and_positive(true,0)); assert!(!active_and_positive(false,3)); }
// VV-143: count is unsigned in the original (jbe test); the high-bit pattern
// that a signed reading would call negative must count as positive.
#[test] fn t_active_and_positive_high_bit_count() { assert!(active_and_positive(true, 0x8000_0000)); assert!(active_and_positive(true, u32::MAX)); }
#[test] fn t_five_flags_all_set() { let mut f = FiveFlags{a:0,b:0,c:0,d:0,e:0}; set_five_flags(&mut f, 1); assert_eq!((f.a,f.b,f.c,f.d,f.e),(1,1,1,1,1)); }
#[test] fn t_quat_copy() { let mut q = Quat{x:0.0,y:0.0,z:0.0,w:0.0}; copy_quat(&mut q, &Quat{x:1.0,y:2.0,z:3.0,w:4.0}); assert_eq!((q.x,q.y,q.z,q.w),(1.0,2.0,3.0,4.0)); }
#[test] fn t_point_from_value() { let mut p = Point3{x:9.0,y:9.0,z:9.0}; write_point_z(&mut p, 2.5); assert_eq!((p.x,p.y,p.z),(0.0,0.0,2.5)); }
// VV-143: time is the stored float constant 5.0, not a supplied clock value.
#[test] fn t_stamp_input_stores_constant_time() { let mut s = Stamp{value:0, time:0.0}; stamp_input(&mut s, 77); assert_eq!((s.value,s.time),(77,5.0)); }
// VV-143: the three bodies previously flattened to an empty stub.
#[test] fn t_scaled_point_diff_writes_and_returns() {
    let order = Cell::new(0);
    let mut t = DiffTarget{value_a:0.0, value_b:0.0, flags:0};
    let v = scaled_point_diff(&|| { order.set(1); DiffPoint{first:0.0, second:7.5, third:0.0} }, &|| { order.set(2); DiffPoint{first:0.0, second:2.5, third:0.0} }, &|| 2.0, Some(&mut t));
    assert_eq!(v, 10.0); assert_eq!((t.value_a, t.flags), (10.0, 4)); assert_eq!(order.get(), 2);
    let v2 = scaled_point_diff(&|| DiffPoint{first:0.0, second:1.0, third:0.0}, &|| DiffPoint{first:0.0, second:4.0, third:0.0}, &|| 3.0, None);
    assert_eq!(v2, -9.0);
}
#[test] fn t_scaled_point_value_writes_and_returns() {
    let mut t = DiffTarget{value_a:0.0, value_b:0.0, flags:0};
    let v = scaled_point_value(&|| DiffPoint{first:0.0, second:3.0, third:0.0}, &|| 4.0, Some(&mut t));
    assert_eq!(v, 12.0); assert_eq!((t.value_b, t.flags), (12.0, 0x8000));
}
#[test] fn t_adjusted_embedded_value() {
    let seen = Cell::new(0);
    let v = adjusted_embedded_value(&|code| { seen.set(code); 2.0 }, &|mode, val: &mut f32| { assert_eq!(mode, 0x16); *val += 1.5; });
    assert_eq!(seen.get(), 0x0D); assert_eq!(v, 3.5);
}
#[test] fn t_timer_starts_once() {
    let mut t = Timer{pending:5, started:0}; start_timer(&mut t, &|| 4242); assert_eq!(t.started,4242);
    let mut t2 = Timer{pending:0, started:0}; start_timer(&mut t2, &|| 4242); assert_eq!(t2.started,0);
    let mut t3 = Timer{pending:5, started:9}; start_timer(&mut t3, &|| 4242); assert_eq!(t3.started,9);
}
#[test] fn t_copy_if_present() { let mut p = OptPair{dst:None, src:Some(8)}; copy_if_present(&mut p); assert_eq!(p.dst,Some(8)); let mut q = OptPair{dst:Some(1), src:None}; copy_if_present(&mut q); assert_eq!(q.dst,Some(1)); }
#[test] fn t_value_or_default_char() { assert_eq!(value_or_default(Some(300)), 44); assert_eq!(value_or_default(None), 7); } // (char)300 = 44
#[test] fn t_float_source_or_global() { assert_eq!(float_source_or_global(Some(2.0), 9.5), 2.0); assert_eq!(float_source_or_global(None, 9.5), 9.5); }
#[test] fn t_size_plus_nine() { assert_eq!(size_plus_nine(&|| 5), 14); }
#[test] fn t_stream_value_write_sequence() {
    // length=10: total=11; encoded seam adds 3 -> total=14; ensure(encoded=3); write(total=14, encoded=3, mode=1)
    let ensures = std::cell::RefCell::new(Vec::new());
    let writes = std::cell::RefCell::new(Vec::new());
    stream_value_write(10, &|_total, enc: &mut u32| { *enc = 3; 3 }, &mut |enc| ensures.borrow_mut().push(enc), &mut |total, enc, mode| writes.borrow_mut().push((total,enc,mode)));
    assert_eq!(*ensures.borrow(), vec![3]);
    assert_eq!(*writes.borrow(), vec![(14,3,1)]);
}
#[test] fn t_optional_forwards_and_defaults() {
    assert_eq!(forward_or_default(Some(3), &|v| v*10), 30);
    assert_eq!(forward_or_default(None::<i32>, &|v| v*10), 0);
    assert_eq!(forward_or_neg_one(None::<i32>, &|v| v), -1);
    assert!(forward_bool_or_false(Some(1), &|_| true));
    assert!(!forward_bool_or_false(None::<i32>, &|_| true));
}
#[test] fn t_guarded_calls() {
    let hits = Cell::new(0);
    guarded_call(true, &|| hits.set(hits.get()+1)); assert_eq!(hits.get(),0); // canon: if(!pred) call
    guarded_call(false, &|| hits.set(hits.get()+1)); assert_eq!(hits.get(),1);
}
#[test] fn t_drain_queue_counts() { let mut n = 0; let c = drain_queue(&mut || { n+=1; n<=3 }); assert_eq!(c,3); }
#[test] fn t_method_slot_calls() {
    assert_eq!(method_slot3(&|idx, arg| if idx==3 && arg==0x16 { 1.25 } else { 0.0 }), 1.25);
    assert_eq!(virt_as_float(&|code| if code==0x15 { 7 } else { 0 }), 7.0);
}
#[test] fn t_singleton_state() { let mut s: Option<u32> = None; assert_eq!(singleton_get(&mut s, &|| 55), 55); assert_eq!(singleton_get(&mut s, &|| 66), 55); }
#[test] fn t_global_state_is_one() { assert!(global_state_is_one(1)); assert!(!global_state_is_one(2)); }
#[test] fn t_self_not_global_calls() { let hits = Cell::new(0); call_if_not_global(5, 5, &|| hits.set(1)); assert_eq!(hits.get(),0); call_if_not_global(5, 6, &|| hits.set(1)); assert_eq!(hits.get(),1); }
