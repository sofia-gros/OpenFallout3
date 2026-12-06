use fo3_script::containers::*;
use fo3_script::form_queries::*;
use fo3_script::saveload::*;
use fo3_script::script_queries::*;
use std::cell::Cell;

#[test]
fn optional_scalar_boundaries() {
    let mut e = Echo::new(true);
    let d = OptionalScalar { enabled: true, value: 0.0 };
    assert_eq!(optional_scalar_query(Some(&d), 2.5, &mut e), (true, 2.5)); // 0.0 -> fallback
    let d = OptionalScalar { enabled: true, value: 0.5 };
    assert_eq!(optional_scalar_query(Some(&d), 2.5, &mut e), (true, 0.5));
    let d = OptionalScalar { enabled: true, value: -0.5 };
    assert_eq!(optional_scalar_query(Some(&d), 2.5, &mut e), (true, 2.5));
    let d = OptionalScalar { enabled: false, value: 9.0 };
    assert_eq!(optional_scalar_query(Some(&d), 2.5, &mut e), (true, 2.5));
    assert_eq!(optional_scalar_query(None, 2.5, &mut e), (true, 2.5));
    assert_eq!(e.log.len(), 5);
    let mut e2 = Echo::new(false);
    optional_scalar_query(None, 1.0, &mut e2);
    assert!(e2.log.is_empty());
}

#[test]
fn zero_and_marker_queries() {
    let mut e = Echo::new(true);
    assert_eq!(zero_query_a(&mut e), (true, 0.0));
    assert_eq!(zero_query_b(&mut e), (true, 0.0));
    assert_eq!(form_marker_query(Some(0x2a), &mut e), (true, 0.0));
    assert_eq!(form_marker_query(Some(0x2b), &mut e), (true, 1.0));
    assert_eq!(form_marker_query(Some(0x2c), &mut e), (true, 0.0));
    assert_eq!(form_marker_query(None, &mut e), (true, 0.0));
    assert_eq!(byte_equals_one_query(0, &mut e), (true, 0.0));
    assert_eq!(byte_equals_one_query(1, &mut e), (true, 1.0));
    assert_eq!(byte_equals_one_query(2, &mut e), (true, 0.0));
}

#[test]
fn cached_actor() {
    let mut e = Echo::new(false);
    let mut c = ActorCache::default();
    assert_eq!(cached_actor_query(&mut c, Some(7), Some(0x29), Some(1), &mut e), (true, 0.0));
    assert_eq!(cached_actor_query(&mut c, Some(8), Some(0x2a), Some(1), &mut e), (true, 1.0));
    // cache hit: different inputs, same ref -> cached 1.0
    assert_eq!(cached_actor_query(&mut c, Some(8), Some(0x00), Some(0), &mut e), (true, 1.0));
    assert_eq!(cached_actor_query(&mut c, Some(9), Some(0x2a), Some(2), &mut e), (true, 0.0));
    assert_eq!(cached_actor_query(&mut c, None, None, None, &mut e), (true, 0.0));
}

#[test]
fn forwards_and_predicate() {
    let inner = |who: u64, a: u64, b: u64| (true, (who + a + b) as f64);
    assert_eq!(forward_player_query(100, 1, 2, &inner), (true, 103.0));
    let mut e = Echo::new(false);
    assert_eq!(predicate_query(Some(true), &mut e), (true, 1.0));
    assert_eq!(predicate_query(Some(false), &mut e), (true, 0.0));
    assert_eq!(predicate_query(None, &mut e), (true, 0.0));
}

#[test]
fn global_and_input_values() {
    let mut e = Echo::new(true);
    assert_eq!(global_value_query(Some(Some(3.25)), &mut e), (true, 3.25));
    assert_eq!(global_value_query(Some(None), &mut e), (false, 0.0));
    assert_eq!(global_value_query(None, &mut e), (false, 0.0));
    assert_eq!(e.log.len(), 1); // log only on success path
    let seam = |v: i32| v * 2;
    assert_eq!(input_value_query(Some(21), &seam, &mut e), (true, 42.0));
    assert_eq!(input_value_query(None, &seam, &mut e), (true, 0.0));
}

#[test]
fn player_queries() {
    let mut e = Echo::new(true);
    assert_eq!(player_active_query(true, &mut e), (true, 1.0));
    assert_eq!(player_active_query(false, &mut e), (true, 0.0));
    assert_eq!(player_field_query(-7, &mut e), (true, -7.0));
    assert_eq!(destroyed_query(Some(0x7f_ffff), &mut e), (true, 0.0));
    assert_eq!(destroyed_query(Some(0x80_0000), &mut e), (true, 1.0));
    assert_eq!(destroyed_query(Some(0x80_0001), &mut e), (true, 1.0));
    assert_eq!(destroyed_query(None, &mut e), (true, 0.0));
    assert_eq!(vats_mode_query(-3, &mut e), (1, -3.0));
    let (ok, out) = player_count_query(5, &mut e);
    assert!(ok && out == 5.0);
    assert!(matches!(e.log.last(), Some(PrintEvent::IntValue { value: 5, .. })));
    let (_, out) = player_count_query(0, &mut e);
    assert_eq!(out, 0.0);
}

#[test]
fn target_owner_short_circuit() {
    let mut e = Echo::new(false);
    let calls = Cell::new(0);
    let ov = || { calls.set(calls.get() + 1); true };
    let tv = || { calls.set(calls.get() + 10); true };
    assert_eq!(target_owner_query(Some(&ov), Some(&tv), true, &mut e), (true, 1.0));
    assert_eq!(calls.get(), 11);
    calls.set(0);
    let ovf = || { calls.set(calls.get() + 1); false };
    assert_eq!(target_owner_query(Some(&ovf), Some(&tv), true, &mut e), (true, 0.0));
    assert_eq!(calls.get(), 1); // target check never called
    assert_eq!(target_owner_query(None, Some(&tv), true, &mut e), (true, 0.0));
}

#[test]
fn toggles_and_messages() {
    let mut log = Vec::new();
    assert!(removed_command_notice(&mut log));
    assert!(message_command_a(&mut log));
    assert!(message_command_b(&mut log));
    let mut s = false;
    assert!(toggle_command_bool(&mut s, "t", &mut log));
    assert!(s);
    assert!(matches!(log.last(), Some(PrintEvent::Toggle { on: true, .. })));
    assert!(toggle_command_bool(&mut s, "t", &mut log));
    assert!(!s);
    let mut b: u8 = 1;
    assert!(toggle_command_byte(&mut b, "v", &mut log));
    assert_eq!(b, 0);
    assert!(matches!(log.last(), Some(PrintEvent::Toggle { on: false, .. })));
    assert_eq!(toggle_command_byte_char(&mut b, "v", &mut log), 1);
    assert_eq!(b, 1);
}

#[test]
fn parse_flag() {
    let mut flag = false;
    // canon callee receives (a,b,h,c,d,e,f)
    let ok_parse = |a: i32, b: i32, h: i32, c: i32, _d: i32, _e: i32, _f: i32| {
        assert_eq!((a, b, h, c), (1, 2, 8, 3));
        Some(5)
    };
    assert!(parse_flag_command((1, 2, 3, 4, 5, 6, 8), &ok_parse, &mut flag));
    assert!(flag);
    let fail_parse = |_: i32, _: i32, _: i32, _: i32, _: i32, _: i32, _: i32| None;
    flag = true;
    assert!(!parse_flag_command((0, 0, 0, 0, 0, 0, 0), &fail_parse, &mut flag));
    assert!(flag); // untouched on failure
    let zero_parse = |_: i32, _: i32, _: i32, _: i32, _: i32, _: i32, _: i32| Some(0);
    assert!(parse_flag_command((0, 0, 0, 0, 0, 0, 0), &zero_parse, &mut flag));
    assert!(!flag);
}

#[test]
fn manager_commands_and_gate() {
    let hits = Cell::new(0);
    let seam = || hits.set(hits.get() + 1);
    assert!(manager_call_command(&seam));
    let mut busy = false;
    let busy_seam = || { assert!(true); hits.set(hits.get() + 1); };
    assert!(manager_call_command_busy(&mut busy, &busy_seam));
    assert!(!busy);
    let pair = Cell::new((0u32, 0u32));
    assert!(manager_flush_command(&|x: u32, y: u32| pair.set((x, y))));
    assert_eq!(pair.get(), (0, 0));
    let gate = Cell::new((0i32, 0i32));
    gated_call(Some(true), &|x: i32, y: i32| gate.set((x, y)));
    assert_eq!(gate.get(), (1, 1));
    gated_call(Some(false), &|x: i32, y: i32| gate.set((x, y)));
    gated_call(None, &|x: i32, y: i32| gate.set((x, y)));
    assert_eq!(gate.get(), (1, 1));
    assert_eq!(hits.get(), 2);
}

#[test]
fn dump_entries_order() {
    let items = vec![
        DumpItem { name: "a".into(), label: "la".into(), x: 1.0, y: 2.0, w: 3.0, h: 4.0, left: 5.0, top: 6.0, gw: 7.0, gh: 8.0 },
        DumpItem { name: "b".into(), label: "lb".into(), x: 9.0, y: 10.0, w: 11.0, h: 12.0, left: 13.0, top: 14.0, gw: 15.0, gh: 16.0 },
    ];
    let mut log = Vec::new();
    dump_entries(&items, &mut log);
    assert_eq!(log.len(), 1 + 2 * 3 + 1);
    assert!(matches!(log[0], PrintEvent::DumpHeader));
    assert!(matches!(log[7], PrintEvent::DumpFooter));
    let mut empty = Vec::new();
    dump_entries(&[], &mut empty);
    assert_eq!(empty.len(), 2);
}

#[test]
fn cleanup_containers() {
    let mut c = Container { elements: vec![10, 20, 30], capacity: 4, has_storage: true };
    let mut order = Vec::new();
    let mut freed = Vec::new();
    cleanup_container(&mut c, false, &mut |e| order.push(e), &mut |s| freed.push(s.to_vec()));
    assert_eq!(order, vec![10, 20, 30]);
    assert!(freed.is_empty());
    assert!(c.elements.is_empty() && c.has_storage && c.capacity == 4);
    let mut c2 = Container { elements: vec![1], capacity: 2, has_storage: true };
    cleanup_container(&mut c2, true, &mut |_| {}, &mut |s| freed.push(s.to_vec()));
    assert_eq!(freed, vec![vec![1]]);
    assert!(!c2.has_storage && c2.capacity == 0);
    let mut c3 = Container { elements: vec![], capacity: 0, has_storage: false };
    cleanup_container(&mut c3, true, &mut |_| panic!("no reset without storage"), &mut |_| panic!("no free"));
    let mut o = OwnerArray { array: Container { elements: vec![7, 8], capacity: 2, has_storage: true }, field18: 5, field1c: 6 };
    let mut order2 = Vec::new();
    clear_owner_array(&mut o, &mut |e| order2.push(e), &mut |_| {});
    assert_eq!(order2, vec![7, 8]);
    assert_eq!((o.field18, o.field1c), (-1, -1));
    let mut a = Array6060 { table_id: 0, array: Container { elements: vec![3], capacity: 1, has_storage: true } };
    cleanup_array_6060(&mut a, &mut |_| {}, &mut |_| {});
    assert_eq!(a.table_id, FIXED_TABLE_ID);
    assert!(!a.array.has_storage);
}

#[test]
fn remove_at_normal_and_resize() {
    // normal path
    let mut c = Container { elements: vec![1, 2, 3], capacity: 16, has_storage: true };
    let mut ev = Vec::new();
    remove_at(&mut c, 0, false, &mut ev);
    assert_eq!(c.elements, vec![2, 3]);
    assert_eq!(ev, vec![RemoveEvent::Reset(1), RemoveEvent::Move { dst: 0, src: 1, count: 2 }]);
    // shrink but len > cap/4 -> normal
    let mut c = Container { elements: vec![1, 2, 3], capacity: 8, has_storage: true };
    let mut ev = Vec::new();
    remove_at(&mut c, 2, true, &mut ev);
    assert_eq!(c.elements, vec![1, 2]);
    assert_eq!(c.capacity, 8);
    // resize: cap 8 (<=0x400), len 2 <= 8/4=2 -> newcap 4
    let mut c = Container { elements: vec![1, 2], capacity: 8, has_storage: true };
    let mut ev = Vec::new();
    remove_at(&mut c, 0, true, &mut ev);
    assert_eq!(c.elements, vec![2]);
    assert_eq!(c.capacity, 4);
    assert_eq!(ev[0], RemoveEvent::Alloc { capacity: 4 });
    assert_eq!(ev[2], RemoveEvent::Move { dst: 0, src: 1, count: 1 }); // canon count arg len-1
    // resize large cap: cap 0x900, len 0x100 <= 0x900-0x800=0x100 -> newcap 0x500
    let mut big: Vec<u64> = (0..0x100).collect();
    let mut c = Container { elements: big.clone(), capacity: 0x900, has_storage: true };
    let mut ev = Vec::new();
    remove_at(&mut c, 5, true, &mut ev);
    big.remove(5);
    assert_eq!(c.elements, big);
    assert_eq!(c.capacity, 0x500);
    // wrapping case: cap 0x500 (>0x400, <0x800): cap-0x800 wraps huge,
    // but len <= huge is TRUE in unsigned arithmetic... canon:
    // unk08 <= unk0C-0x800 with unsigned wrap -> len <= huge -> resize.
    let mut c = Container { elements: vec![1, 2, 3], capacity: 0x500, has_storage: true };
    let mut ev = Vec::new();
    remove_at(&mut c, 1, true, &mut ev);
    assert_eq!(c.capacity, 0x500 / 2); // cap not > 0x800 -> cap/2
    assert_eq!(c.elements, vec![1, 3]);
}

#[test]
fn read_encoded() {
    let dec = |t: [u8; 3]| (t[0] as i32) + (t[1] as i32) * 10;
    let mut r = Reader::new(vec![1, 2, 3, b'|', 9]);
    assert_eq!(read_encoded_a(&mut r, &dec), 21);
    assert_eq!(r.position, 4);
    assert!(r.errors.is_empty());
    let mut r = Reader::new(vec![0, 0, 0, b'x']);
    let (out, flag) = read_encoded_b(&mut r, &dec);
    assert_eq!((out, flag), (0, 0));
    assert_eq!(r.errors.len(), 1);
    let mut r = Reader::new(vec![5, 0, 0, b'|']);
    let (_o, flag) = read_encoded_b(&mut r, &|_| 0);
    assert_eq!(flag, 1); // nonzero triplet, zero decode
    let mut r = Reader::new(vec![5, 0, 0, b'|']);
    let (_o, flag) = read_encoded_b(&mut r, &|_| 7);
    assert_eq!(flag, 0);
}

#[test]
fn read_block_and_record() {
    let mut r = Reader::new(vec![10, 20, 30, b'|', 99]);
    assert_eq!(read_block(&mut r, 3), vec![10, 20, 30]);
    assert_eq!(r.position, 4);
    // LE enumeration: bytes 01 02 03 04 -> 0x04030201
    let mut data = vec![0x01, 0x02, 0x03, 0x04];
    data.extend_from_slice(&[0u8; 12]);
    data.push(b'|');
    let mut r = Reader::new(data);
    let rec = read_record(&mut r);
    assert_eq!(rec[0], 0x0403_0201);
    assert_eq!(r.position, 17);
    assert!(r.errors.is_empty());
    let mut data = vec![0u8; 16];
    data.push(b'x');
    let mut r = Reader::new(data);
    read_record(&mut r);
    assert_eq!(r.errors.len(), 1);
}

#[test]
fn encode_value_boundaries() {
    let mut ev = Vec::new();
    encode_value(63, &mut ev);
    assert_eq!(ev, vec![WriteEvent::Byte(0xfc)]);
    ev.clear(); encode_value(64, &mut ev);
    assert_eq!(ev, vec![WriteEvent::Word([0x01, 0x01])]); // (64<<2)|1 = 0x0101 LE
    ev.clear(); encode_value(16383, &mut ev);
    assert_eq!(ev, vec![WriteEvent::Word([0xfd, 0xff])]); // (16383<<2)|1 = 0xfffd, LE bytes
    ev.clear(); encode_value(16384, &mut ev);
    assert_eq!(ev, vec![WriteEvent::Dword([0x02, 0x00, 0x01, 0x00])]); // 0x00010002 LE
    ev.clear(); encode_value(0x3fff_ffff, &mut ev);
    assert!(matches!(ev[0], WriteEvent::Dword(_)));
    ev.clear(); encode_value(0x4000_0000, &mut ev);
    assert_eq!(ev, vec![WriteEvent::Error(0x4000_0000)]);
    ev.clear(); encode_value(0, &mut ev);
    assert_eq!(ev, vec![WriteEvent::Byte(0)]);
}

#[test]
fn form_queries_tests() {
    assert!(form_type_is_24(Some(24)));
    assert!(!form_type_is_24(Some(23)));
    assert!(!form_type_is_24(Some(25)));
    assert!(!form_type_is_24(None));
    let table = vec![vec![12, 13, 14]];
    assert!(model_flag_query(Some((0, 1)), 0, &table)); // flags bit -> true, no table read needed
    assert!(model_flag_query(Some((0, 0)), 1, &table)); // 13 -> true
    assert!(!model_flag_query(Some((0, 0)), 0, &table)); // 12
    assert!(!model_flag_query(Some((0, 0)), 2, &table)); // 14
    assert!(!model_flag_query(Some((-1, 1)), 1, &table));
    assert!(!model_flag_query(None, 1, &table));
    // actor_ready: threshold equal -> not false path
    assert!(actor_ready_query(false, 2.0, 2.0, None));
    assert!(!actor_ready_query(false, 2.5, 2.0, None));
    assert!(actor_ready_query(false, 1.0, 2.0, Some((1 << 12, 1)))); // flags23 bit0 set -> stays true
    assert!(!actor_ready_query(false, 1.0, 2.0, Some((1 << 12, 0))));
    assert!(actor_ready_query(false, 1.0, 2.0, Some((0, 0))));
    assert!(!actor_ready_query(true, 0.0, 2.0, None));
}

#[test]
fn item_stack_count_tests() {
    let mut calls = 0;
    let mut kind = || { calls += 1; 0 };
    assert_eq!(item_stack_count(true, &mut kind, &|| 9, 0), 1);
    assert_eq!(calls, 1); // short-circuit: second call skipped
    let mut seq = vec![5, 3].into_iter();
    let mut kind2 = move || seq.next().unwrap();
    assert_eq!(item_stack_count(true, &mut kind2, &|| 9, 0), 1); // second call == 3
    let mut kind3 = || 5;
    assert_eq!(item_stack_count(true, &mut kind3, &|| 7, 0), 7);
    assert_eq!(item_stack_count(true, &mut kind3, &|| 0, 0x1c), 1);
    assert_eq!(item_stack_count(true, &mut kind3, &|| -1, 2), i32::MAX);
    assert_eq!(item_stack_count(true, &mut kind3, &|| 0, 3), i32::MAX);
    assert_eq!(item_stack_count(true, &mut kind3, &|| 0, 0x1a), i32::MAX);
    assert_eq!(item_stack_count(true, &mut kind3, &|| 0, 9), 0);
    assert_eq!(item_stack_count(false, &mut kind3, &|| 7, 2), 0);
}
