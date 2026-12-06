//! 期待値は各原典本体のトレースだけから書いた (実装前)。
use fo3_gamebryo_core::reatk_r5_blk0066::*;
use fo3_gamebryo_core::reatk_r5_blk0066b::*;
use fo3_gamebryo_core::reatk_r5_blk006e::*;
use fo3_gamebryo_core::reatk_r5_blk007a::*;
use fo3_gamebryo_core::reatk_r5_blk00bc::*;

fn clamp_id(v: f32, _l: f32) -> f32 { v }
fn menu_on() -> MenuState { MenuState { present: true, flags: 1 << 5 } }
fn menu_off() -> MenuState { MenuState { present: false, flags: 0 } }

#[test]
fn t79cb0_active_writes_global() {
    let mut g = G79cb0 { lo: 0.0, hi: 10.0, current: 0.0, secondary: 5.0 };
    let mut d = SliderRec { v14: 1, v18: 0, count: 3 };
    sync_79cb0(&menu_on(), &mut g, &mut d, &mut clamp_id);
    assert_eq!(g.current, 5.0);
}
#[test]
fn t79cb0_inactive_writes_fields() {
    let mut g = G79cb0 { lo: 0.0, hi: 10.0, current: 5.0, secondary: 10.0 };
    let mut d = SliderRec { v14: 0, v18: 0, count: 3 };
    sync_79cb0(&menu_off(), &mut g, &mut d, &mut clamp_id);
    assert_eq!(d.v14, 1); // (5/10)*2
    assert_eq!(d.v18, 2); // (10/10)*2
}
#[test]
fn t79dd0_active() {
    let mut g = G79dd0 { lo: 0.0, hi: 4.0, value: 0.0, out2: 0.0, out3: 0.0, add: 1.0, other: 4.0 };
    let mut d = SliderRec { v14: 1, v18: 0, count: 3 };
    sync_79dd0(&menu_on(), &mut g, &mut d, &mut clamp_id);
    assert_eq!((g.value, g.out2, g.out3), (2.0, 2.0, 3.0));
}
#[test]
fn t79f10_active() {
    let mut g = G79f10 { min: 0.0, max: 8.0, value: 0.0, out2: 0.0, out3: 0.0, add: 2.0, other: 8.0 };
    let mut d = SliderRec { v14: 1, v18: 0, count: 3 };
    sync_79f10(&menu_on(), &mut g, &mut d, &mut clamp_id);
    assert_eq!((g.value, g.out2, g.out3), (4.0, 4.0, 6.0));
}
#[test]
fn ta050_active() {
    let mut g = GA050 { low: 0.0, high: 8.0, value: 0.0, out2: 0.0, out3: 0.0, add: 1.0, other: 0.0 };
    let mut d = SliderRec { v14: 1, v18: 0, count: 3 };
    sync_a050(&menu_on(), &mut g, &mut d, &mut |v, _| v as i32);
    assert_eq!((g.value, g.out2, g.out3), (4.0, 4.0, 5.0));
}
#[test]
fn ta190_active() {
    let mut g = GA190 { a: 2.0, b: 6.0, current: 0.0, other: 6.0 };
    let mut d = SliderRec { v14: 1, v18: 0, count: 3 };
    sync_a190(&menu_on(), &mut g, &mut d, &mut |v, _| v as i32);
    assert_eq!(g.current, 4.0);
}
#[test]
fn ta2b0_inactive() {
    let mut g = GA2b0 { lo: 0.0, hi: 10.0, current: 5.0, step_src: 10.0 };
    let mut d = SliderRec { v14: 0, v18: 0, count: 3 };
    sync_a2b0(&menu_off(), &mut g, &mut d, &mut clamp_id);
    assert_eq!((d.v14, d.v18), (1, 2));
}
#[test]
fn ta3d0_active() {
    let mut g = GA3d0 { value: 0.0 };
    let mut d = SliderRec { v14: 1, v18: 0, count: 3 };
    sync_a3d0(&menu_on(), &mut g, &mut d, &mut clamp_id);
    // fraction 0.5 * 0.0095 + 0.0005 = 0.00525
    assert!((g.value - 0.00525).abs() < 1e-6, "{}", g.value);
}
#[test]
fn ta920_trait() {
    assert!(trait_selected(-1, true, &mut |_| true));
    assert!(!trait_selected(0, true, &mut |_| true));
    assert!(!trait_selected(3, false, &mut |_| true));
    assert!(!trait_selected(3, true, &mut |_| false));
}
#[test]
fn tb2e0_active_sets_flag() {
    let mut g = GB2e0 { value: 0.0 };
    let mut m = menu_on();
    let mut o = OptionRec { current_value: 1, pending_value: 0, count: 3 };
    sync_b2e0(&mut m, &mut g, &mut o, &mut clamp_id);
    assert_eq!(g.value, 0.5);
    assert_eq!(m.flags & 0x40, 0x40);
}
#[test]
fn tb400_active() {
    let mut g = GB400 { min: 0.0, max: 8.0, value: 0.0, out2: 0.0, other: 8.0 };
    let mut d = SliderRec { v14: 1, v18: 0, count: 3 };
    sync_b400(&menu_on(), &mut g, &mut d, &mut clamp_id);
    assert_eq!((g.value, g.out2), (4.0, 4.0));
}
#[test]
fn tb530_active() {
    let mut g = GB530 { lo: 0.0, hi: 8.0, value: 0.0, out2: 0.0, other: 8.0 };
    let mut d = SliderRec { v14: 1, v18: 0, count: 3 };
    sync_b530(&menu_on(), &mut g, &mut d, &mut clamp_id);
    assert_eq!((g.value, g.out2), (4.0, 4.0));
}
#[test]
fn tb660_active() {
    let mut g = GB660 { min: 0.0, max: 8.0, value: 0.0, out2: 0.0, other: 8.0 };
    let mut d = SliderRec { v14: 1, v18: 0, count: 3 };
    sync_b660(&menu_on(), &mut g, &mut d, &mut clamp_id);
    assert_eq!((g.value, g.out2), (4.0, 4.0));
}
#[test]
fn t74eb0_child_range() {
    // child type 7..=11 のときだけ activate が入る
    let get = |_: Option<&str>| 10usize;
    let ok = |_: usize| Some((20usize, 7i32));
    let c = construct_74eb0(1, Some("a"), None, 42, &get, &ok);
    assert_eq!((c.update, c.value, c.obj_primary, c.activate), (1, 42, 10, Some(20)));
    let ng = |_: usize| Some((20usize, 12i32));
    let c2 = construct_74eb0(1, Some("a"), Some("b"), 42, &get, &ng);
    assert_eq!(c2.activate, None);
    assert_eq!(c2.obj_secondary, 10);
}
#[test]
fn t75c10_child() {
    let get = |_: Option<&str>| 10usize;
    let ok = |_: usize| Some((20usize, 11i32));
    let c = construct_75c10(1, 2, Some("a"), &get, &ok);
    assert_eq!((c.update, c.activate_cb, c.node, c.child), (1, 2, 10, Some(20)));
}
#[test]
fn t66a430_text() {
    let w = |_: usize, c: u8| if c == b' ' { Some(0.0) } else { Some(1.0) };
    assert_eq!(text_visible(Some(b"ab"), &mut |c| c, &w), 1);
    assert_eq!(text_visible(Some(b"a\\"), &mut |c| c, &w), 0); // backslash invalid
    assert_eq!(text_visible(Some(b" "), &mut |c| c, &w), 0); // space only stays invisible
    assert_eq!(text_visible(None, &mut |c| c, &w), 0);
}
#[test]
fn t6e2da0_remove() {
    let mut g = GcArray { slots: vec![5, 7, 5], count: 3, aux: 2 };
    let ev = std::cell::RefCell::new(Vec::<String>::new());
    locked_remove(&mut g, 7, &mut |n| ev.borrow_mut().push(n.to_string()), &mut || ev.borrow_mut().push("rel".to_string()));
    assert_eq!(g.count, 2);
    assert_eq!(g.slots[1], 5); // last element moved in
    assert_eq!(g.aux, 1);
    assert_eq!(ev.borrow()[0], REMOVE_NAME);
}
#[test]
fn t6e63d0_scope_restores() {
    let mut slot = 9i32;
    let mut seen = 0i32;
    dispatch_6e63d0(77, 3, &mut slot, &mut |w, a| { seen = w as i32 + a; });
    assert_eq!(seen, 80);
    assert_eq!(slot, 9);
}
#[test]
fn t6e6580_present_only() {
    let mut counters = (5i32, 6i32);
    let log = std::cell::RefCell::new(Vec::new());
    startup_6e6580(false, 1, true, 99, 55, &mut counters, &mut |k, b| log.borrow_mut().push((k, b)), &mut |k, b| log.borrow_mut().push((k + 100, b)), &mut |_, _, _, _, _, _| log.borrow_mut().push((999, true)));
    assert!(log.borrow().is_empty());
    assert_eq!(counters, (5, 6));
}
#[test]
fn t6e85e0_enqueue() {
    let mut q = MsgQueue::default();
    let mut flags_seen = 0u32;
    let ok = enqueue_6e85e0(&mut q, [1, 2, 3, 4, 5, 6, 7, 8], &mut |_, f| flags_seen = f);
    assert!(ok);
    assert_eq!(flags_seen, 4);
    assert_eq!(q.nodes, vec![[1, 2, 3, 4, 5, 6, 7, 8]]);
}
#[test]
fn t6f0ee0_ctor() {
    let s = construct_6f0ee0(&mut || 123);
    assert_eq!((s.allocator_result, s.f04, s.f08, s.f0c), (123, 0, 0, 0));
}
#[test]
fn t7a2e20_append() {
    let mut e: Vec<Entry7a> = vec![Entry7a::default(); 2];
    append_7a2e20(&mut e, &mut || 1usize, (1, 2, 3, 4), 2.5, 9, 3.25);
    assert_eq!(e[1].s, (1, 2, 3, 4));
    assert_eq!(e[1].t, 3.25);
    assert_eq!((e[1].n, e[1].f), (9, 2.5));
}
#[test]
fn t7a9c90_drain() {
    let n = std::cell::Cell::new(3i32);
    let pops = std::cell::Cell::new(0i32);
    drain_7a9c90(&mut || n.get() > 0, &mut || { n.set(n.get() - 1); pops.set(pops.get() + 1); });
    assert_eq!(pops.get(), 3);
}
#[test]
fn t7aa200_ctor() {
    let a = construct_7aa200(&mut || 55usize);
    assert_eq!((a.allocator, a.size, a.capacity, a.has_data), (55, 0, 0, false));
    let b = construct_7aa390(&mut || 56usize);
    assert_eq!(b.allocator, 56);
    let c = construct_7aa320(&mut || 57i32);
    assert_eq!((c.allocator_result, c.a, c.b, c.c), (57, 0, 0, 0));
}
#[test]
fn t7ad680_range() {
    let pts = [(3000.0f32, 0.0, 0.0), (1.0, 0.0, 0.0)]; // 3000^2=9,000,000 > 4,194,304
    assert!(any_in_range_7ad680((0.0, 0.0, 0.0), &pts, &mut |_| true));
    assert!(!any_in_range_7ad680((0.0, 0.0, 0.0), &pts[..1], &mut |_| true));
}
#[test]
fn t7bbdb0_gate() {
    let calls = std::cell::Cell::new(0i32);
    maybe_apply_7bbdb0(1, 2.5, &mut || { calls.set(calls.get() + 1); Some(7usize) }, &mut |_, _, _| calls.set(calls.get() + 10));
    assert_eq!(calls.get(), 0); // unk3c != 0
    let mut got = None;
    maybe_apply_7bbdb0(0, 2.5, &mut || Some(7usize), &mut |i, amt, fl| got = Some((i, amt, fl)));
    assert_eq!(got, Some((7, 2.5, [true, false, false, false, false])));
}
#[test]
fn t7bbf30_scale() {
    assert_eq!(scaled_7bbf30(3.0, 1, 10.0), 3.0);
    assert_eq!(scaled_7bbf30(3.0, 0, 10.0), 30.0);
    assert_eq!(scaled_7bbf30(3.0, 2, 10.0), 30.0);
}
#[test]
fn t7bdac0_free_gate() {
    let mut freed = None;
    free_7bdac0(0x8000_0000, 100, &mut |_| 9usize, &mut |h, cap, tag| freed = Some((h, cap, tag)));
    assert_eq!(freed, None);
    free_7bdac0(4, 100, &mut |_| 9usize, &mut |h, cap, tag| freed = Some((h, cap, tag)));
    assert_eq!(freed, Some((9, 32, 23)));
}
#[test]
fn tbc6f80_destroy() {
    let mut o = DestroyObj { table: 0, first: 11, second: 22, borrowed: false };
    let mut rel = Vec::new();
    destroy_bc6f80(&mut o, &mut |v| rel.push(v));
    assert_eq!(rel, vec![11, 22]);
    assert_eq!(o.table, TABLE_BC6F80_B);
    let mut o2 = DestroyObj { table: 0, first: 11, second: 22, borrowed: true };
    let mut rel2 = Vec::new();
    destroy_bc6f80(&mut o2, &mut |v| rel2.push(v));
    assert!(rel2.is_empty());
}
#[test]
fn tbceca0_and_bd7cc0_ctor() {
    let mut t = 0usize;
    let mut init = false;
    construct_bceca0(&mut t, &mut || init = true);
    assert_eq!(t, TABLE_BCECA0);
    assert!(init);
    let mut t2 = 0usize;
    let mut init2 = false;
    construct_bd7cc0(&mut t2, &mut || init2 = true);
    assert_eq!(t2, TABLE_BD7CC0);
    assert!(init2);
}
#[test]
fn tbd3d60_duplicate_returns() {
    let mut c = AudioCache::default();
    c.sounds.push(Sound { hash: 5, dir_hash: 0, size: 10, flags: 0 });
    let mut g = AudioGlobals { enabled: 1, budget_k: 1024, limit_k: 1024 };
    let s = Sound { hash: 5, dir_hash: 0, size: 10, flags: 0 };
    let mut deleted = 0;
    cache_sound_bd3d60(&mut c, &mut g, Some(&s), &mut || {}, &mut |_| deleted += 1, &mut || Sound::default(), &mut |d, _| *d = Sound::default());
    assert_eq!(c.sounds.len(), 1);
    assert_eq!(deleted, 0);
}
#[test]
fn tbd3d60_disabled_drains() {
    let mut c = AudioCache::default();
    c.sounds.push(Sound { hash: 5, dir_hash: 0, size: 10, flags: 0 });
    let mut g = AudioGlobals { enabled: 0, budget_k: 1024, limit_k: 1024 };
    let mut deleted = 0;
    cache_sound_bd3d60(&mut c, &mut g, None, &mut || {}, &mut |_| deleted += 1, &mut || Sound::default(), &mut |d, _| *d = Sound::default());
    assert_eq!(c.sounds.len(), 0);
    assert_eq!(deleted, 1);
}
#[test]
fn tbd3d60_adds_copy() {
    let mut c = AudioCache::default();
    let mut g = AudioGlobals { enabled: 1, budget_k: 1024, limit_k: 1024 };
    let s = Sound { hash: 5, dir_hash: 0, size: 10, flags: 0 };
    cache_sound_bd3d60(&mut c, &mut g, Some(&s), &mut || {}, &mut |_| {}, &mut || Sound::default(), &mut |d, src| { d.hash = src.hash; d.size = src.size; });
    assert_eq!(c.sounds.len(), 1);
    assert_eq!(c.sounds[0].flags, 0x8000);
    assert_eq!(c.total_size, 10);
}
