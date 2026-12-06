//! REATK-R3 テスト: 期待値は原典トレースだけから作成（実装前）。
use fo3_gamebryo_core::reatk_r3_blk0050::*;
use fo3_gamebryo_core::reatk_r3_blk0056::*;
use fo3_gamebryo_core::reatk_r3_blk0060::*;
use fo3_gamebryo_core::reatk_r3_blk007a::*;
use fo3_gamebryo_core::reatk_r3_iso006d::*;
use std::cell::RefCell;

// ---------- blk0050 ----------
#[test]
fn t5130d0_writes_only_when_key_and_obj() {
    let calls = RefCell::new(0);
    let lookup = |k: i32| { *calls.borrow_mut() += 1; k * 3 };
    let mut r = -1.0;
    assert!(query_value(2, Some(&lookup), &mut r));
    assert_eq!(r, 6.0);
    assert_eq!(*calls.borrow(), 1);
    let mut r2 = -1.0;
    assert!(query_value(0, Some(&lookup), &mut r2));
    assert_eq!(r2, -1.0);
    assert!(query_value(5, None, &mut r2));
    assert_eq!(r2, -1.0);
    assert_eq!(*calls.borrow(), 1);
}
#[test]
fn t515da0_ctor_fields() {
    let g = GlobalValue::new_global();
    assert_eq!(g.value, 0.0);
    assert_eq!(g.format, b's');
    assert_eq!(g.type_tag, 6);
    assert_eq!(g.name_length, 0);
    assert_eq!(g.name_capacity, 0);
}

// ---------- blk0056 ----------
#[test]
fn t568780_order_and_color_args() {
    let log = RefCell::new(Vec::new());
    let mut slot = |id: usize, tp: bool| log.borrow_mut().push(format!("slot{id}:{tp}"));
    let mut reg = |id: usize, c: u32| log.borrow_mut().push(format!("reg{id}:{c}"));
    let mut col = |a: u8, b: u8, c: u8, d: u8| { assert_eq!((a, b, c, d), (255, 46, 46, 25)); log.borrow_mut().push("color".into()); 0x11223344u32 };
    let owner = DualDispatch { first: Some(1), second: Some(2) };
    dispatch_both(&owner, true, &mut slot, &mut reg, &mut col);
    assert_eq!(*log.borrow(), vec!["slot1:true", "color", "reg1:287454020", "slot2:true", "color", "reg2:287454020"]);
    log.borrow_mut().clear();
    let owner2 = DualDispatch { first: None, second: Some(9) };
    dispatch_both(&owner2, false, &mut slot, &mut reg, &mut col);
    assert_eq!(*log.borrow(), vec!["slot9:false"]);
}
#[test]
fn t56a3f0_child_before_counted_release() {
    let log = RefCell::new(Vec::new());
    let mut child = || log.borrow_mut().push("child");
    let mut destroy = || log.borrow_mut().push("destroy");
    let mut refs = 1i64;
    run_release_sequence(Some(&mut child), Some(&mut refs), &mut destroy);
    assert_eq!(*log.borrow(), vec!["child", "destroy"]);
    assert_eq!(refs, 0);
    log.borrow_mut().clear();
    let mut refs2 = 3i64;
    run_release_sequence(None, Some(&mut refs2), &mut destroy);
    assert_eq!(refs2, 2);
    assert!(log.borrow().is_empty());
}
#[test]
fn t56ad60_and_ada0_call_order() {
    let log: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let owner = PartOwner { unk00: 7, part: 42 };
    {
        let mut a = |_o: &PartOwner| log.borrow_mut().push("b60".to_string());
        let mut b = |p: Option<&u32>| log.borrow_mut().push(format!("ae0:{:?}", p));
        notify_ad60(&owner, true, &mut a, &mut b);
    }
    assert_eq!(*log.borrow(), vec!["b60", "ae0:Some(42)"]);
    log.borrow_mut().clear();
    {
        let mut a = |_o: &PartOwner| log.borrow_mut().push("b00".to_string());
        let mut b = |p: Option<&u32>| log.borrow_mut().push(format!("a60:{:?}", p));
        notify_ada0(&owner, true, &mut a, &mut b);
    }
    assert_eq!(*log.borrow(), vec!["b00", "a60:Some(42)"]);
    log.borrow_mut().clear();
    let mut a = |_o: &PartOwner| log.borrow_mut().push("x".to_string());
    let mut b = |_p: Option<&u32>| log.borrow_mut().push("y".to_string());
    notify_ad60(&owner, false, &mut a, &mut b);
    assert!(log.borrow().is_empty());
}
#[test]
fn split_name_ext_cases() {
    assert_eq!(split_name_ext("a/b/c.txt"), ("c".into(), ".txt".into()));
    assert_eq!(split_name_ext("file"), ("file".into(), "".into()));
    assert_eq!(split_name_ext("x\\y.tar.gz"), ("y.tar".into(), ".gz".into()));
}
#[test]
fn t56b7c0_hashes_joined_and_appends() {
    let seen = RefCell::new(String::new());
    let hash = |s: &str| { *seen.borrow_mut() = s.to_string(); s.len() as u32 };
    let mut grow_calls = 0;
    let mut grow = |a: &mut CodexArray| { grow_calls += 1; a.capacity += 8; };
    let mut owner = CodexOwner { array: CodexArray { data: Vec::new(), size: 0, capacity: 0 } };
    register_codex(&mut owner, "dir/item.dds", 9, &hash, &mut grow);
    assert_eq!(*seen.borrow(), "item.dds");
    assert_eq!(owner.array.size, 1);
    assert_eq!(owner.array.data[0], (8, 9));
    assert_eq!(grow_calls, 1);
}
#[test]
fn t56be60_filter() {
    let cmp = |a: &str, b: &str| if a == b { 0 } else { 1 };
    let f = FileFilter { entries: vec![("a.txt".into(), 3), ("b.bin".into(), 4)] };
    assert!(!passes_filter(&f, "x/a.txt", 3, &cmp));
    assert!(passes_filter(&f, "x/a.txt", 4, &cmp));
    assert!(passes_filter(&f, "x/c.txt", 3, &cmp));
    let empty = FileFilter { entries: vec![] };
    assert!(passes_filter(&empty, "x/a.txt", 3, &cmp));
}
#[test]
fn t572e10_local_lifecycle_order() {
    let log = RefCell::new(Vec::new());
    let mut create = |id: Option<u32>| log.borrow_mut().push(format!("create:{id:?}"));
    let mut remove = |id: Option<u32>| log.borrow_mut().push(format!("remove:{id:?}"));
    let mut drop = |id: Option<u32>| log.borrow_mut().push(format!("drop:{id:?}"));
    assert!(remove_relative(1, 100, &mut create, &mut remove, &mut drop));
    assert_eq!(*log.borrow(), vec!["create:Some(100)", "remove:Some(100)", "drop:Some(100)"]);
    log.borrow_mut().clear();
    assert!(remove_relative(2, 100, &mut create, &mut remove, &mut drop));
    assert_eq!(*log.borrow(), vec!["create:None", "remove:None", "drop:None"]);
}
#[test]
fn t5730d0_returns_false_and_adds() {
    let log = RefCell::new(Vec::new());
    let mut create = |id: Option<u32>| log.borrow_mut().push(format!("create:{id:?}"));
    let mut add = |id: Option<u32>| log.borrow_mut().push(format!("add:{id:?}"));
    let mut drop = |id: Option<u32>| log.borrow_mut().push(format!("drop:{id:?}"));
    assert!(!add_relative(1, 50, &mut create, &mut add, &mut drop));
    assert_eq!(*log.borrow(), vec!["create:Some(50)", "add:Some(50)", "drop:Some(50)"]);
}
#[test]
fn t57ffe0_three_lookups() {
    let calls = RefCell::new(0);
    let mut lk = |k: i32| { *calls.borrow_mut() += 1; assert_eq!(k, 3); Some(KindData { kind_flag: 0xc, value: 2.5 }) };
    assert_eq!(current_kind_value(&mut lk), 2.5);
    assert_eq!(*calls.borrow(), 3);
    let calls2 = RefCell::new(0);
    let mut lk2 = |_k: i32| { *calls2.borrow_mut() += 1; None::<KindData> };
    assert_eq!(current_kind_value(&mut lk2), 0.0);
    assert_eq!(*calls2.borrow(), 1);
    let mut lk3 = |_k: i32| Some(KindData { kind_flag: 1, value: 9.0 });
    assert_eq!(current_kind_value(&mut lk3), 0.0);
}

// ---------- blk0060 ----------
#[test]
fn t602ef0_sets_then_calls() {
    let mut o = FieldB0 { field_b0: 0 };
    let seen = RefCell::new(0);
    {
        let ptr = &o as *const FieldB0;
        let mut next = || *seen.borrow_mut() = unsafe { (*ptr).field_b0 };
        reset_field_b0(&mut o, &mut next);
    }
    assert_eq!(o.field_b0, 0xdc4dc0);
    assert_eq!(*seen.borrow(), 0xdc4dc0);
}
#[test]
fn t6078c0_pop_front() {
    let freed = RefCell::new(Vec::new());
    let mut free = |n: ListNode| freed.borrow_mut().push(n.value);
    let mut owner = PopOwner { head: Some(Box::new(ListNode { value: (1, 2), next: Some(Box::new(ListNode { value: (3, 4), next: None })) })) };
    let mut out = (0, 0);
    assert!(pop_front(&mut owner, &mut out, &mut free));
    assert_eq!(out, (1, 2));
    assert_eq!(owner.head.as_ref().unwrap().value, (3, 4));
    assert_eq!(*freed.borrow(), vec![(1, 2)]);
    let mut empty = PopOwner { head: None };
    assert!(!pop_front(&mut empty, &mut out, &mut free));
}
#[test]
fn t608080_append() {
    let mut owner = AppendOwner { head: None };
    let mut pool = |v: &mut Option<Box<AppendNode>>| { let _ = v; true };
    assert!(append_node(&mut owner, Some(Box::new(AppendNode { first: 5, second: 6, next: None })), Some(&mut pool)));
    assert!(append_node(&mut owner, Some(Box::new(AppendNode { first: 7, second: 8, next: None })), Some(&mut pool)));
    let vals: Vec<(i32, i32)> = {
        let mut v = Vec::new(); let mut cur = &owner.head;
        while let Some(n) = cur { v.push((n.first, n.second)); cur = &n.next; }
        v
    };
    assert_eq!(vals, vec![(5, 6), (7, 8)]);
    let mut owner2 = AppendOwner { head: None };
    assert!(!append_node(&mut owner2, Some(Box::new(AppendNode { first: 1, second: 2, next: None })), None));
    let mut fail = |_v: &mut Option<Box<AppendNode>>| false;
    assert!(!append_node(&mut owner2, Some(Box::new(AppendNode { first: 1, second: 2, next: None })), Some(&mut fail)));
}
#[test]
fn t60baf0_reindex() {
    let mut e = Entries { data: vec![IndexedItem { index: 99 }, IndexedItem { index: 98 }] };
    let mut ins = |en: &mut Entries, idx: usize, item: IndexedItem| en.data.insert(idx, item);
    insert_and_reindex(&mut e, 0, IndexedItem { index: 77 }, &mut ins);
    let idx: Vec<u32> = e.data.iter().map(|i| i.index).collect();
    assert_eq!(idx, vec![0, 1, 2]);
}
#[test]
fn t6187b0_and_619b30_args() {
    let seen = RefCell::new(0);
    let mut inner = |v: i32| *seen.borrow_mut() = v;
    call_inner_6187(&mut inner);
    assert_eq!(*seen.borrow(), 0xfa3);
    let mut lk = |v: i32| { assert_eq!(v, 0x41d); 5 };
    assert!(check_flag_619b(&mut lk));
    let mut lk0 = |_v: i32| 0;
    assert!(!check_flag_619b(&mut lk0));
}
#[test]
fn t61e040_click() {
    let log = RefCell::new(Vec::new());
    let mut owner = ModeOwner { mode: 0 };
    {
        let mut tile = |id: i32| { log.borrow_mut().push(format!("tile:{id:x}")); Some(11u32) };
        let mut menu = |_t: u32| { log.borrow_mut().push("menu".into()); Some(22u32) };
        let mut click = |_m: u32, id: i32, extra: i32| log.borrow_mut().push(format!("click:{id}:{extra}"));
        set_mode_61e(&mut owner, 3, &mut tile, &mut menu, &mut click);
    }
    assert_eq!(owner.mode, 3);
    assert_eq!(*log.borrow(), vec!["tile:3ff", "menu", "click:31:0"]);
}
#[test]
fn t61f160_packing() {
    let got = RefCell::new(0u32);
    let mut set = |v: u32| *got.borrow_mut() = v;
    pack_color_61f(1.0, 0.0, 0.5, &mut set);
    // r: round(255)=255, g:0, b: round(127.5)=128 (ratio-count=0.5 -> +1)
    assert_eq!(*got.borrow(), (255u32 << 24) | (128u32 << 8) | 0xff);
    pack_color_61f(0.1, 0.0, 0.0, &mut set);
    // 0.1*255=25.5 -> 26
    assert_eq!(*got.borrow(), (26u32 << 24) | 0xff);
}

// ---------- blk007a ----------
#[test]
fn t7aba60_copy_skips_f3() {
    let mut dst = CopyObj { f0: false, f1: false, f2: 0, f3: 77, f4: 0, f8: (0, 0, 0), f14: [0; 21], f68: 0, f6c: 0, f70: (0, 0, 0) };
    let src = CopyObj { f0: true, f1: true, f2: 9, f3: 55, f4: 4, f8: (1, 2, 3), f14: [7; 21], f68: 68, f6c: 6, f70: (5, 6, 7) };
    let mut cp = |s: &[i32; 21], d: &mut [i32; 21]| *d = *s;
    copy_obj_7aba(&mut dst, &src, &mut cp);
    assert!(dst.f0 && dst.f1);
    assert_eq!(dst.f2, 9);
    assert_eq!(dst.f3, 77);
    assert_eq!(dst.f8, (1, 2, 3));
    assert_eq!(dst.f14, [7; 21]);
    assert_eq!(dst.f70, (5, 6, 7));
}
#[test]
fn t7ac9b0_gate_and_adjust() {
    let conv = |v: u8| v as f32;
    let mut c = conv;
    let o = GateObj { threshold: 10.0, code: 20, adjust: 5.0, node_gate: 1 };
    assert!(is_below_7ac9(&o, &mut c));
    let o2 = GateObj { node_gate: 0, ..o };
    assert!(!is_below_7ac9(&o2, &mut c));
    let o3 = GateObj { threshold: 16.0, ..o };
    assert!(!is_below_7ac9(&o3, &mut c));
    // value<=0: no subtraction
    let o4 = GateObj { threshold: -1.0, code: 0, adjust: 5.0, node_gate: 1 };
    assert!(is_below_7ac9(&o4, &mut c));
}
#[test]
fn t7acb30_directional_copy() {
    let log = RefCell::new(Vec::new());
    let mut buf = vec![0u8; 0x14 * 4];
    for i in 0..4 { buf[i * 0x14] = i as u8; }
    let base = buf.as_mut_ptr();
    unsafe {
        let mut cp = |d: *mut u8, s: *const u8| {
            log.borrow_mut().push(((s as usize - base as usize) / 0x14, (d as usize - base as usize) / 0x14));
            std::ptr::copy_nonoverlapping(s, d, 0x14);
        };
        // dest < source: forward
        copy_elements_7acb(base, base.add(0x14), 2, &mut cp);
        assert_eq!(*log.borrow(), vec![(1, 0), (2, 1)]);
        log.borrow_mut().clear();
        // dest > source: backward
        copy_elements_7acb(base.add(0x14), base, 2, &mut cp);
        assert_eq!(*log.borrow(), vec![(1, 2), (0, 1)]);
        log.borrow_mut().clear();
        copy_elements_7acb(base, base, 2, &mut cp);
        assert!(log.borrow().is_empty());
        copy_elements_7acb(base, base.add(0x14), 0, &mut cp);
        assert!(log.borrow().is_empty());
    }
}
#[test]
fn t7bb320_construct() {
    let src = Record672 { block: [3u8; 0x50], first: 1, second: 2, third: 3 };
    let mut dst = Class672 { block: [0u8; 0x50], first: 0, second: 0, third: 0 };
    let mut cp = |d: &mut [u8; 0x50], s: &[u8; 0x50]| *d = *s;
    let p = construct_7bb3(&mut dst, &src, &mut cp);
    assert_eq!(p, &dst as *const Class672);
    assert_eq!(dst.block, [3u8; 0x50]);
    assert_eq!((dst.first, dst.second, dst.third), (1, 2, 3));
}
#[test]
fn t7bc2a0_ref_slot() {
    let rel = RefCell::new(Vec::new());
    let mut release = |id: usize| rel.borrow_mut().push(id);
    let mut counts = [0i64; 4];
    let mut slot = RefSlot { current: None };
    set_ref_7bc2(&mut slot, Some(1), &mut counts, &mut release);
    assert_eq!(counts[1], 1);
    set_ref_7bc2(&mut slot, Some(1), &mut counts, &mut release);
    assert_eq!(counts[1], 1);
    assert!(rel.borrow().is_empty());
    set_ref_7bc2(&mut slot, Some(2), &mut counts, &mut release);
    assert_eq!(*rel.borrow(), vec![1]);
    assert_eq!(counts[2], 1);
    set_ref_7bc2(&mut slot, None, &mut counts, &mut release);
    assert_eq!(*rel.borrow(), vec![1, 2]);
}

// ---------- iso006d ----------
#[test]
fn t6d3130_decode_exterior() {
    let order = RefCell::new(Vec::new());
    let decode = |b: &[u8; 3]| { order.borrow_mut().push(b[0]); (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32 };
    let mut pos = [0u8; 12]; pos[0..4].copy_from_slice(&1.5f32.to_le_bytes());
    let ext = ExteriorRec { ref_id: [1, 0, 0], pos, rot: [0u8; 12], world_id: [2, 0, 0], x: -3, y: 7 };
    let mut dec = DecodedRec::default();
    decode_exterior(&mut dec, &ext, &decode);
    assert_eq!(dec.ref_id, 0x010000);
    assert_eq!(dec.cell, 0);
    assert_eq!(dec.world, 0x020000);
    assert_eq!((dec.x, dec.y), (-3, 7));
    assert_eq!(dec.pos[0], 1.5);
    assert_eq!(dec.flag, 0);
    assert_eq!(*order.borrow(), vec![1, 2]);
}
