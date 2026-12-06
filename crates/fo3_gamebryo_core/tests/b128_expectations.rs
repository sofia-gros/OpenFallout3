// Expectations written from canon traces only, before implementation.
use fo3_gamebryo_core::b128_bits::*;
use fo3_gamebryo_core::b128_loops::*;
use fo3_gamebryo_core::b128_mathrows::*;
use fo3_gamebryo_core::b128_records::*;
use fo3_gamebryo_core::b128_search::*;

#[test]
fn held_getter_indexed_global() {
    // trace: return table[idx]
    let table = [10, 20, 30];
    assert_eq!(indexed_global_value(&table, 1), 20);
}

#[test]
fn held_getter_pointer_field() {
    // trace: return p->v
    let cell = ValueCell { v: -7 };
    assert_eq!(pointed_value(&cell), -7);
    assert_eq!(pointed_value2(&cell), -7);
}

#[test]
fn find_counter_inc_dec_only_when_found() {
    let mut rec = Record::default();
    rec.counter = 5;
    let mut store = vec![(1u32, rec)];
    bump_counter(&mut store, 1);
    assert_eq!(store[0].1.counter, 6);
    drop_counter(&mut store, 1);
    drop_counter(&mut store, 1);
    assert_eq!(store[0].1.counter, 4);
    bump_counter(&mut store, 99); // not found: no change, no panic
    assert_eq!(store.len(), 1);
}

#[test]
fn find_value_or_default() {
    let mut rec = Record::default();
    rec.value = 2.5;
    let store = vec![(3u32, rec)];
    assert_eq!(lookup_value(&store, 3, 9.25).value, 2.5);
    assert_eq!(lookup_value(&store, 4, 9.25).value, 9.25);
}

#[test]
fn find_output_copy_requires_flag() {
    let mut rec = Record::default();
    rec.output = Output { w: 0, data: 42 };
    let store = vec![(1u32, rec)];
    let mut out = Output::default();
    assert!(!copy_output(&store, 1, &mut out));
    let mut rec2 = Record::default();
    rec2.output = Output { w: 1, data: 42 };
    let store2 = vec![(1u32, rec2)];
    assert!(copy_output(&store2, 1, &mut out));
    assert_eq!(out.data, 42);
}

#[test]
fn find_fields_or_zero() {
    let mut rec = Record::default();
    rec.flag = 7;
    rec.unk04 = 11;
    rec.result = 13;
    let store = vec![(2u32, rec)];
    assert_eq!(lookup_flag(&store, 2), 7);
    assert_eq!(lookup_flag(&store, 9), 0);
    assert_eq!(lookup_unk04(&store, 2), 11);
    assert_eq!(lookup_unk04(&store, 9), 0);
    assert_eq!(lookup_result(&store, 2), 13);
    assert_eq!(lookup_result(&store, 9), 0);
}

#[test]
fn cached_provider_check() {
    // cached==-1: cached = (provider()!=0); return cached==1
    let mut o = CachedCheck { cached: -1 };
    assert!(o.check(|| 5));
    assert_eq!(o.cached, 1);
    // second call must not re-query provider
    assert!(o.check(|| panic!("provider re-queried")));
    let mut o2 = CachedCheck { cached: -1 };
    assert!(!o2.check(|| 0));
    assert_eq!(o2.cached, 0);
    assert!(!o2.check(|| panic!("provider re-queried")));
}

#[test]
fn mode_predicates_use_fixed_modes() {
    // modes 2,3,4 in order; nonzero (or truthy) result passes through
    assert_eq!(mode_check_2(|m| { assert_eq!(m, 2); 1 }), 1);
    assert_eq!(mode_check_2(|_| 0), 0);
    assert!(mode_check_3(|m| { assert_eq!(m, 3); -2 }));
    assert!(!mode_check_3(|_| 0));
    assert_eq!(mode_check_4(|m| { assert_eq!(m, 4); 9 }), 1);
}

#[test]
fn swapped_forwarders() {
    // trace: return callee(b, a)
    let seen = std::cell::Cell::new((0, 0));
    let r = forward_swapped_a(3, 10, |x, y| { seen.set((x, y)); 77 });
    assert_eq!(r, 77);
    assert_eq!(seen.get(), (10, 3));
    let seen2 = std::cell::Cell::new((0, 0));
    forward_swapped_b(1, 2, |x, y| { seen2.set((x, y)); 0 });
    assert_eq!(seen2.get(), (2, 1));
}

#[test]
fn linear_search_first_match() {
    let items = [None, Some(Keyed { key: 4, tag: 1 }), Some(Keyed { key: 4, tag: 2 }), Some(Keyed { key: 9, tag: 3 })];
    assert_eq!(find_keyed(&items, 4).map(|k| k.tag), Some(1));
    assert_eq!(find_keyed(&items, 7).map(|k| k.tag), None);
}

#[test]
fn collection_contains_row() {
    let vals = [5u32, 6, 7];
    assert!(collection_contains(&vals, 6));
    assert!(!collection_contains(&vals, 8));
}

#[test]
fn inner_zero_check() {
    assert_eq!(inner_is_zero(&Outer { inner: Inner { unkdc: 0 } }), 1);
    assert_eq!(inner_is_zero(&Outer { inner: Inner { unkdc: 3 } }), 0);
}

#[test]
fn init_stores() {
    let s = init_values(123);
    assert_eq!((s.value00, s.value04, s.value08, s.value0c, s.value10, s.value14), (0, 0, 0, 0, -1, 123));
}

#[test]
fn mask_with_neighbors_row() {
    // count seam = 1: neighbors at index-1 and index+1 also set
    let wrap = |index: i8, delta: i32| -> i8 { (index as i32 + delta) as i8 };
    let flags = mask_with_neighbors(0, 5, 1, wrap);
    assert_eq!(flags, (1 << 5) | (1 << 4) | (1 << 6));
    // count seam = 0: only the index itself
    assert_eq!(mask_with_neighbors(0, 5, 0, wrap), 1 << 5);
}

#[test]
fn mask_blocked_check() {
    let wrap = |index: i8, delta: i32| -> i8 { (index as i32 + delta) as i8 };
    assert_eq!(mask_blocked(1 << 5, 5, 1, wrap), 1);
    assert_eq!(mask_blocked(1 << 4, 5, 1, wrap), 1); // neighbor -1
    assert_eq!(mask_blocked(1 << 6, 5, 1, wrap), 1); // neighbor +1
    assert_eq!(mask_blocked(1 << 9, 5, 1, wrap), 0);
}

#[test]
fn first_free_direction_row() {
    // i=0: a=dir blocked, b=dir blocked; i=1: a=dir+1=4 free -> returns 4
    let blocked = |bit: i8| -> bool { bit == 3 };
    assert_eq!(first_free_direction(3, 8, blocked), 4);
}

#[test]
fn first_free_direction_values_row() {
    let blocked = |bit: i8| -> bool { bit == 3 || bit == 4 };
    // i=0: a=3 blocked, b=3 blocked; i=1: a=4 blocked, b=2 free -> 2
    assert_eq!(first_free_direction(3, 8, blocked), 2);
    let all = |_bit: i8| -> bool { true };
    assert_eq!(first_free_direction(3, 8, all), -1);
    // wrap: dir=0, i=1: a=1 blocked?, use blocked={0,1}: i=0 a=0 blocked b=0 blocked; i=1 a=1 blocked, b=-1+8=7 free -> 7
    let b2 = |bit: i8| -> bool { bit == 0 || bit == 1 };
    assert_eq!(first_free_direction(0, 8, b2), 7);
}

#[test]
fn map_flag_set_and_clear() {
    let mut map = FlagMap::default();
    // set: missing key treated as flags=0; bit not set -> store flags|mask
    set_flag(&mut map, 1, 3);
    assert_eq!(map.get(1), Some(1 << 3));
    // set again: already set -> no store (value unchanged)
    set_flag(&mut map, 1, 3);
    assert_eq!(map.get(1), Some(1 << 3));
    set_flag(&mut map, 1, 4);
    assert_eq!(map.get(1), Some((1 << 3) | (1 << 4)));
    // clear: only when key exists and bit set
    clear_flag(&mut map, 1, 3);
    assert_eq!(map.get(1), Some(1 << 4));
    clear_flag(&mut map, 99, 3); // missing key: nothing
    assert_eq!(map.get(99), None);
}

#[test]
fn hash_map_set_insert_and_replace() {
    let mut m = HashMap128::new(8);
    m.set(10, 100);
    assert_eq!(m.count, 1);
    assert_eq!(m.get(10), Some(100));
    m.set(10, 200); // same key: replace, count unchanged
    assert_eq!(m.count, 1);
    assert_eq!(m.get(10), Some(200));
    m.set(18, 300); // 18 % 8 == 10 % 8 == 2: same bucket chain
    assert_eq!(m.count, 2);
    assert_eq!(m.get(18), Some(300));
    assert_eq!(m.get(10), Some(200));
}

#[test]
fn linked_find_row() {
    let nodes = vec![
        ListNode { data: Some(ListData { key: 1, value: 10 }), next: Some(1) },
        ListNode { data: None, next: Some(2) },
        ListNode { data: Some(ListData { key: 3, value: 30 }), next: None },
    ];
    let mut out = 0;
    assert!(linked_find(&nodes, Some(0), 3, &mut out));
    assert_eq!(out, 30);
    assert!(!linked_find(&nodes, Some(0), 9, &mut out));
}

#[test]
fn list_value_match() {
    let mk = |key: u32, value: i32| ListEntry { key, value };
    let entries = [Some(mk(1, 5)), None, Some(mk(2, -1))];
    assert!(list_matches(&entries, 1, 5));
    assert!(list_matches(&entries, 1, -1)); // value -1 matches any
    assert!(list_matches(&entries, 2, 7)); // candidate -1 matches any
    assert!(!list_matches(&entries, 1, 6));
    assert!(!list_matches(&entries, 3, 5));
}

#[test]
fn table_step() {
    // node with unk20 link: key/out set, cursor advances to link, true
    let mut t = Table::default();
    t.nodes = vec![
        TableNode { unk1c: 4, unk20: Some(1) },
        TableNode { unk1c: 9, unk20: None },
    ];
    t.slots = vec![None; 2039];
    let mut cursor = Some(0usize);
    let mut key = 0u32;
    let mut out = None;
    assert!(t.step(&mut cursor, &mut key, &mut out));
    assert_eq!(key, 4);
    assert_eq!(out, Some(0));
    assert_eq!(cursor, Some(1));
    // node without link: scan slots from unk1c % 0x7f7 + 1
    let mut cursor2 = Some(1usize);
    assert!(!t.step(&mut cursor2, &mut key, &mut out));
    assert_eq!(cursor2, None);
    // empty cursor: false immediately
    let mut none_cursor = None;
    assert!(!t.step(&mut none_cursor, &mut key, &mut out));
}

#[test]
fn queue_pop_scans_twenty_slots() {
    let mut q = SlotQueue::default();
    q.slots[3] = Some(0);
    q.nodes = vec![QNode { m14: 9, m18: None }];
    let popped = q.pop();
    assert_eq!(popped, Some(0));
    assert_eq!(q.slots[3], None);
    assert_eq!(q.nodes[0].m14, 0);
    assert_eq!(q.nodes[0].m18, None);
    assert_eq!(q.pop(), None);
}

#[test]
fn projectile_angle_cases() {
    // disc <= 0 -> default angle constant from trace
    assert_eq!(projectile_angle(1.0, 100.0, 1.0, 10.0, true), 0.785398185f32);
    // boundary: x=10,y=0,v=10,g=10 -> v^2=100, disc=100^2-10*(10*10*10+0)=0, not >0 -> default
    assert_eq!(projectile_angle(10.0, 0.0, 10.0, 10.0, true), 0.785398185f32);
    // x=10,y=0,v=20,g=10 -> v^2=400, disc=400^2-10*(1000+0)=150000, s=sqrt(150000)
    // r1=(400-s)/100, r2=(400+s)/100; high picks max(r1,r2), low picks min
    let s = 150000.0f32.sqrt();
    let hi = projectile_angle(10.0, 0.0, 20.0, 10.0, true);
    assert!((hi - ((400.0 + s) / 100.0).atan()).abs() < 1e-6);
    let lo = projectile_angle(10.0, 0.0, 20.0, 10.0, false);
    assert!((lo - ((400.0 - s) / 100.0).atan()).abs() < 1e-6);
}

#[test]
fn weapon_base_value() {
    // no weapon: unarmed * base
    assert_eq!(weapon_value(2.0, None, 3.0, |s| s * 10.0), 6.0);
    // weapon type > 2: base * 128
    let w = Weapon { kind: 3, skill: 5.0 };
    assert_eq!(weapon_value(2.0, Some(&w), 3.0, |s| s * 10.0), 256.0);
    // weapon type <= 2: skill curve * base
    let w2 = Weapon { kind: 2, skill: 5.0 };
    assert_eq!(weapon_value(2.0, Some(&w2), 3.0, |s| s * 10.0), 100.0);
}

#[test]
fn amount_pipeline() {
    // amount != -1: amount*scale + base, clamped to >= 0
    let v = scaled_amount(4.0, 10.0, |_| 0.0, 0.5);
    assert_eq!(v, 12.0);
    // negative result clamps to 0
    let v2 = scaled_amount(-100.0, 10.0, |_| 0.0, 0.5);
    assert_eq!(v2, 0.0);
    // amount == -1: fallback seam supplies the amount
    let v3 = scaled_amount(-1.0, 10.0, |_| 4.0, 0.5);
    assert_eq!(v3, 12.0);
}

#[test]
fn path_check_two_row() {
    let mut p = PathState { count: 1, m20: 0, state: 0, value14: 0.0, cached: -1 };
    assert!(!path_check_two(&mut p, |_, _| true, || 1.0, || 0));
    let mut p2 = PathState { count: 2, m20: 0, state: 0, value14: 0.2, cached: -1 };
    assert!(path_check_two(&mut p2, |mode, _tag| mode == 0, || 1.0, || 0));
    // value14 == 0 is filled from target seam, then compared > 0.33
    let mut p3 = PathState { count: 2, m20: 0, state: 0, value14: 0.0, cached: -1 };
    assert!(!path_check_two(&mut p3, |_, _| true, || 0.5, || 0));
    assert_eq!(p3.value14, 0.5);
}

#[test]
fn clamp_store_row() {
    let mut thing = Thing { count: 0, value: 0.0 };
    let mut slot = Some(&mut thing);
    clamp_store(slot.as_deref_mut(), 1.0, 4.0, |x, _y| x.min(0.25), |x| x.max(0.0));
    // v = clamp_low(clamp_high(1, 1-(1*2)/4 = 0.5)) = clamp_low(0.25) = 0.25
    assert_eq!(slot.unwrap().value, 0.25);
}

#[test]
fn timed_scan_removes_old() {
    let mut items = vec![
        TimedItem { key: 1, value: 0.0 },
        TimedItem { key: 2, value: 95.0 },
    ];
    // clock 100: first item age 100 > 10 removed; second age 5, key mismatch
    assert!(!timed_contains(&mut items, 3, 100.0));
    assert_eq!(items.len(), 1);
    assert!(timed_contains(&mut items, 2, 100.0));
}

#[test]
fn copy_loops() {
    let src = [10i32, 20, 30];
    let mut dst = GrowArray::default();
    copy_values(&src, &mut dst);
    assert_eq!(dst.buffer, vec![10, 20, 30]);
    let src2 = [1usize, 2];
    let mut dst2 = PtrGrowArray::default();
    copy_items(&src2, &mut dst2);
    assert_eq!(dst2.data, vec![1, 2]);
    assert!(dst2.zero_filled_flag);
}

#[test]
fn descendant_count() {
    // children seam: item 1 -> [2,3], item 2 -> [], item 3 -> [4], item 4 -> []
    let collect = |item: i32, out: &mut Vec<i32>| match item {
        1 => out.extend([2, 3]),
        3 => out.extend([4]),
        _ => {}
    };
    assert_eq!(count_descendants(1, &collect), 2 + 0 + (1 + 0));
}

#[test]
fn name_lookup() {
    let names = ["alpha", "beta", "gamma", "delta"];
    let values = [11, 22, 33, 44];
    let lower = |c: char| c.to_ascii_lowercase();
    assert_eq!(lookup_name("BETA", &names, &values, lower), 22);
    assert_eq!(lookup_name("omega", &names, &values, lower), 0);
}
