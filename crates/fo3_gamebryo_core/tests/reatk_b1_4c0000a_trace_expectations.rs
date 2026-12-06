//! Trace-first expectations: written from the recovered bodies only,
//! before the implementation. Event seams record into a shared log so
//! call order and counts are asserted exactly.
use fo3_gamebryo_core::reatk_b1_4c0000a::m01::*;
use fo3_gamebryo_core::reatk_b1_4c0000a::m02::*;
use fo3_gamebryo_core::reatk_b1_4c0000a::m03::*;
use fo3_gamebryo_core::reatk_b1_4c0000a::m04::*;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

struct FetchStep { task: Option<TaskInfo>, flags_after: u8 }
fn log() -> Log { Rc::new(RefCell::new(Vec::new())) }
fn take(l: &Log) -> Vec<String> { l.borrow().clone() }

// ---- m01 ----

#[test]
fn pair_construct_sets_fields_and_member_zeroes() {
    let l = log(); let lc = l.clone();
    let o = pair_construct(0x1111, 0x2222, move |_| lc.borrow_mut().push("init_body".into()));
    assert_eq!(o.first, 0x1111);
    assert_eq!(o.gap04, 0);
    assert_eq!(o.second, 0x2222);
    assert_eq!(o.member_a, 0); assert_eq!(o.member_b, 0); assert_eq!(o.member_flag, 0);
    assert_eq!(take(&l), vec!["init_body".to_string()]);
}

#[test]
fn blend_construct_maps_args_and_zeroes() {
    let l = log(); let lc = l.clone();
    let o = blend_construct(7, 2.5, 3.5, 0x99, move |p| lc.borrow_mut().push(format!("incref:{p:#x}")));
    assert_eq!(o.flag08, 0);
    assert_eq!(o.base_c, 3.5); // mid ctor receives c
    assert_eq!(o.base_ptr, 0x99);
    assert_eq!(o.base_d, 2.5); // mid ctor receives b as d
    assert_eq!(o.field1c, 7);
    assert_eq!(o.field20, 0); assert_eq!(o.field24, 0.0); assert_eq!(o.ptr28, 0); assert_eq!(o.field2c, 0.0);
    assert_eq!(take(&l), vec!["incref:0x99".to_string()]);
    // null pointer: no incref event
    let l2 = log(); let lc2 = l2.clone();
    let _ = blend_construct(1, 0.0, 0.0, 0, move |p| lc2.borrow_mut().push(format!("incref:{p:#x}")));
    assert!(take(&l2).is_empty());
}

#[test]
fn clear_block_zeroes_all_0x98_bytes() {
    let mut data = [0xaau8; 0x98];
    clear_data_block(&mut data);
    assert!(data.iter().all(|&b| b == 0));
}

#[test]
fn scaled_dispatch_scales_restores_tls_and_orders() {
    let mut tls: i32 = 0x777;
    let l = log(); let lc = l.clone();
    scaled_dispatch([1.0, 2.0, -4.0], &mut tls, move |v, t| {
        lc.borrow_mut().push(format!("call:{v:?}:tls={t:#x}"));
    });
    // scale factor 0.1428767293691635 applied in double, truncated to f32
    let k = 0.1428767293691635f64;
    let expect = format!("call:{:?}:tls=0x10", [(1.0f64 * k) as f32, (2.0f64 * k) as f32, (-4.0f64 * k) as f32]);
    assert_eq!(take(&l), vec![expect]);
    assert_eq!(tls, 0x777); // guard restored the saved word
}

// ---- m02 ----

#[test]
fn resolve_form_branches() {
    // no parent -> 0, lookup never called
    let l = log(); let lc = l.clone();
    let r = resolve_form(None, 0.0, 0.0, |v| v as i32, move |_, _| { lc.borrow_mut().push("lookup".into()); 55 });
    assert_eq!(r, 0); assert!(take(&l).is_empty());
    // cell type 0x39 -> parent itself
    let r = resolve_form(Some((0x39, 42)), 1.0, 2.0, |v| v as i32, |_, _| 55);
    assert_eq!(r, 42);
    // worldspace 0x41 -> lookup with (fti(x)>>12, fti(y)>>12)
    let l2 = log(); let lc2 = l2.clone();
    let r = resolve_form(Some((0x41, 42)), 8192.9, -4096.9, |v| v as i32, move |cx, cy| {
        lc2.borrow_mut().push(format!("lookup:{cx}:{cy}")); 77 });
    assert_eq!(r, 77);
    assert_eq!(take(&l2), vec!["lookup:2:-1".to_string()]); // 8192>>12=2, -4096>>12=-1
    // other type -> 0
    let r = resolve_form(Some((0x10, 42)), 0.0, 0.0, |v| v as i32, |_, _| 55);
    assert_eq!(r, 0);
}

#[test]
fn forward_pair_call_order() {
    let l = log(); let lc = l.clone(); let ld = l.clone();
    forward_pair(0xabc, 0x55, move |a, b, c| lc.borrow_mut().push(format!("setup:{a:#x}:{b}:{c}")),
                 move |a, b| ld.borrow_mut().push(format!("apply:{a}:{b}")));
    assert_eq!(take(&l), vec!["setup:0xabc:12:0".to_string(), "apply:85:0".to_string()]);
}

#[test]
fn forward_item_returns_one_after_call() {
    let l = log(); let lc = l.clone();
    let r = forward_item(11, 22, 33, move |a, b, c| lc.borrow_mut().push(format!("call:{a}:{b}:{c}")));
    assert_eq!(r, 1);
    assert_eq!(take(&l), vec!["call:11:22:33".to_string()]);
}

#[test]
fn resolve_value_fallback_and_hit_paths() {
    // fetch fails, no source -> -2048, false; interp not called
    let l = log(); let lc = l.clone();
    let (ok, out) = resolve_value(5,
        move |_, _| false,
        move || None,
        move |_| { lc.borrow_mut().push("interp".into()); (true, 9.0) });
    assert!(!ok); assert_eq!(out, -2048.0); assert!(take(&l).is_empty());
    // fetch fails, source yields value -> that value, false
    let (ok, out) = resolve_value(5, |_, _| false, || Some(3.25), |_| (true, 9.0));
    assert!(!ok); assert_eq!(out, 3.25);
    // fetch succeeds -> interp result verbatim
    let (ok, out) = resolve_value(5, |_, _| true, || None, |_| (true, 9.5));
    assert!(ok); assert_eq!(out, 9.5);
}

#[test]
fn pick_name_calls_name_seam_twice_when_present() {
    let calls = Rc::new(RefCell::new(0usize)); let cc = calls.clone();
    let r = pick_name(move || { *cc.borrow_mut() += 1; Some("named") }, 0, "global", "flagged");
    assert_eq!(r, "named");
    assert_eq!(*calls.borrow(), 2); // condition + return, as in the body
    // absent name -> global unless flag bit0 -> flagged string
    assert_eq!(pick_name(|| None, 0, "global", "flagged"), "global");
    assert_eq!(pick_name(|| None, 1, "global", "flagged"), "flagged");
    assert_eq!(pick_name(|| None, 0xfe, "global", "flagged"), "global");
}

#[test]
fn bit_flag_check_gates() {
    assert!(!bit_flag_check(1, 0, Some(-1))); // flag bit0 set -> false
    assert!(!bit_flag_check(0, 0, None)); // no node -> false
    assert!(bit_flag_check(0, 3, Some(0x08)));
    assert!(!bit_flag_check(0, 3, Some(0x04)));
    // signed byte: 0x80 sign-extends; (1<<7) & (-128) != 0
    assert!(bit_flag_check(0, 7, Some(-128)));
    assert!(!bit_flag_check(0, 0, Some(-128)));
}

// ---- m03 ----

#[test]
fn push_node_releases_old_link_and_flushes_at_capacity() {
    let mut pool = vec![
        RefNode { link: Some(1), refcount: 5 }, // node 0, linked to node 1
        RefNode { link: None, refcount: 1 },    // node 1: decremented to 0 -> deleted
        RefNode { link: None, refcount: 3 },
    ];
    let mut list = HeadState { head: Some(2), count: 1, capacity: 2 };
    let l = log(); let lc = l.clone(); let ld = l.clone();
    push_node(&mut pool, &mut list, 0,
        move |p| lc.borrow_mut().push(format!("delete:{p}")),
        move || ld.borrow_mut().push("flush".into()));
    assert_eq!(pool[1].refcount, 0);
    assert_eq!(pool[0].link, Some(2)); // old head
    assert_eq!(list.head, Some(0));
    assert_eq!(list.count, 2);
    assert_eq!(take(&l), vec!["delete:1".to_string(), "flush".to_string()]); // count==capacity -> flush after link
    // no old link -> no delete; count 3 != capacity -> no flush
    let l2 = log(); let lc2 = l2.clone(); let ld2 = l2.clone();
    push_node(&mut pool, &mut list, 1,
        move |p| lc2.borrow_mut().push(format!("delete:{p}")),
        move || ld2.borrow_mut().push("flush".into()));
    assert_eq!(pool[1].link, Some(0));
    assert_eq!(list.count, 3);
    assert!(take(&l2).is_empty());
}

#[test]
fn remove_matching_rechecks_same_node() {
    // nodes: 0:(item 9,next 1), 1:(item 7,next 2), 2:(item 7,next none)
    let mut nodes = vec![
        ChainNode { item: 9, next: Some(1) },
        ChainNode { item: 7, next: Some(2) },
        ChainNode { item: 7, next: None },
    ];
    let l = log(); let lc = l.clone();
    remove_matching(&mut nodes, Some(0), 7, move |slot| {
        lc.borrow_mut().push(format!("destroy:{}", *slot));
        *slot = 0; // DeleteThis invalidates the entry; the body re-reads the same node
    });
    // node0 skipped (advance), node1 destroyed then re-read (item 0 -> advance), node2 destroyed then re-read -> advance to none
    assert_eq!(take(&l), vec!["destroy:7".to_string(), "destroy:7".to_string()]);
    assert_eq!(nodes[1].item, 0); assert_eq!(nodes[2].item, 0);
}

#[test]
fn drain_tasks_waits_and_drops() {
    // fetch sequence: task1 (state polls 3,5,1 -> two sleeps), task2 (poll 1 -> no sleep),
    // then a false fetch whose iterator flags gain bit1 (value 2) and end the do-while.
    let states = Rc::new(RefCell::new(vec![
        FetchStep { task: Some(TaskInfo { id: 1, refcount: 1 }), flags_after: 0 },
        FetchStep { task: Some(TaskInfo { id: 2, refcount: 2 }), flags_after: 0 },
        FetchStep { task: None, flags_after: 2 },
    ]));
    let polls = Rc::new(RefCell::new(vec![3, 5, 1, 1]));
    let l = log(); let lc = l.clone(); let ld = l.clone(); let le = l.clone();
    let st = states.clone(); let pl = polls.clone();
    drain_tasks(
        move |it| { let mut s = st.borrow_mut(); let step = s.remove(0); it.flags = step.flags_after; step.task },
        move |_id| pl.borrow_mut().remove(0),
        move || lc.borrow_mut().push("sleep:0".into()),
        move |t| { let n = t.refcount - 1; ld.borrow_mut().push(format!("decref:{n}")); n },
        move || le.borrow_mut().push("delete_task".into()));
    assert_eq!(take(&l), vec![
        "sleep:0".to_string(), "sleep:0".to_string(),
        "decref:0".to_string(), "delete_task".to_string(),
        "decref:1".to_string(),
    ]);
}

#[test]
fn cell_ref_notify_order_and_unlock() {
    let mut lock = RefLock { owning: 1234, count: 1 };
    let l = log(); let lc = l.clone(); let ld = l.clone(); let le = l.clone();
    cell_ref_notify(&mut lock, true, &[Some(10), None, Some(30)],
        move |n| lc.borrow_mut().push(format!("lock:{n}")),
        move |id, a| ld.borrow_mut().push(format!("on:{id}:{a}")),
        move |id, a| le.borrow_mut().push(format!("off:{id}:{a}")));
    assert_eq!(take(&l), vec![
        "lock:TESObjectCELL::CellRefLockEnter()".to_string(), "on:10:0".to_string(), "on:30:0".to_string()]);
    assert_eq!(lock.count, 0); assert_eq!(lock.owning, 0); // --count==0 -> CAS clears owner
    // flag=false -> off calls; count 2 -> unlock leaves owner
    let mut lock2 = RefLock { owning: 55, count: 2 };
    let l2 = log(); let lc2 = l2.clone(); let ld2 = l2.clone(); let le2 = l2.clone();
    cell_ref_notify(&mut lock2, false, &[Some(1)],
        move |n| lc2.borrow_mut().push(format!("lock:{n}")),
        move |id, a| ld2.borrow_mut().push(format!("on:{id}:{a}")),
        move |id, a| le2.borrow_mut().push(format!("off:{id}:{a}")));
    assert_eq!(take(&l2), vec!["lock:TESObjectCELL::CellRefLockEnter()".to_string(), "off:1:0".to_string()]);
    assert_eq!(lock2.count, 1); assert_eq!(lock2.owning, 55);
}

#[test]
fn locked_find_skips_and_unlocks() {
    let nodes: Vec<Option<LockedData>> = vec![
        Some(LockedData { flags: 0, key: 5 }),
        Some(LockedData { flags: 1 << 5, key: 7 }),
        Some(LockedData { flags: 0, key: 7 }),
        None,
    ];
    let l = log(); let lc = l.clone(); let ld = l.clone();
    // key 0 -> immediate None, no lock
    let r = locked_find(&nodes, 0, false, move |n| lc.borrow_mut().push(format!("lock:{n}")), move || ld.borrow_mut().push("unlock".into()));
    assert!(r.is_none()); assert!(take(&l).is_empty());
    // skip=true: flag5 entry with key 7 is skipped, plain key-7 entry wins
    let l2 = log(); let lc2 = l2.clone(); let ld2 = l2.clone();
    let r = locked_find(&nodes, 7, true, move |_n| lc2.borrow_mut().push("lock".into()), move || ld2.borrow_mut().push("unlock".into()));
    assert_eq!(r, Some(2));
    assert_eq!(take(&l2), vec!["lock".to_string(), "unlock".to_string()]);
    // not found -> walks to the empty tail node and stops, unlocks, None
    let r = locked_find(&nodes, 99, false, |_| {}, || {});
    assert!(r.is_none());
    // skip=false: first key-7 entry (index 1) wins
    let r = locked_find(&nodes, 7, false, |_| {}, || {});
    assert_eq!(r, Some(1));
}

// ---- m04 ----

#[test]
fn climate_copy_order_and_gates() {
    let src = ClimateState { base_token: 1, text_token: 2, textures: [3, 4], model_token: 5, value50: 0xaa, value54: 0xbb };
    let mut dst = ClimateState { base_token: 0, text_token: 0, textures: [0, 0], model_token: 0, value50: 0, value54: 0 };
    let l = log(); let lc = l.clone();
    climate_copy_from(&mut dst, Some(&src), move |e| lc.borrow_mut().push(e.to_string()));
    assert_eq!(take(&l), vec![
        "base_copy".to_string(), "text_copy:0".to_string(),
        "tex_copy:0".to_string(), "tex_copy:1".to_string(), "model_copy".to_string()]);
    assert_eq!(dst.value50, 0xaa); assert_eq!(dst.value54, 0xbb);
    assert_eq!(dst.text_token, 2); assert_eq!(dst.textures, [3, 4]); assert_eq!(dst.model_token, 5);
    // failed cast -> nothing happens
    let l2 = log(); let lc2 = l2.clone();
    climate_copy_from(&mut dst, None, move |e| lc2.borrow_mut().push(e.to_string()));
    assert!(take(&l2).is_empty());
}

#[test]
fn land_swap_and_alpha_recompute() {
    let mut alphas_row = vec![[0.0f32; 6]; 0x121];
    alphas_row[0] = [0.5, 0.25, 0.0, 0.0, 0.0, 0.0];
    let mut land = LandState {
        textures: [10, 0, 0, 0],
        layers: [[20, 0, 0, 0, 0, 0], [0; 6], [0; 6], [0; 6]],
        alphas: [Some(alphas_row), None, None, None],
        has_data: true,
    };
    land_swap_layer(&mut land, 0, 0);
    assert_eq!(land.textures[0], 20); assert_eq!(land.layers[0][0], 10); // swapped
    // row0: sum over layers = .5+.25+0+0+0+0=.75 -> rest .25 stored at layer 0
    assert_eq!(land.alphas[0].as_ref().unwrap()[0][0], 0.25);
    // row1: sum 0 -> rest 1.0
    assert_eq!(land.alphas[0].as_ref().unwrap()[1][0], 1.0);
    // guards: quad>=4, layer>=6, no data -> no change
    let mut l2 = land.clone();
    land_swap_layer(&mut l2, 4, 0); assert_eq!(l2.textures, land.textures);
    land_swap_layer(&mut l2, 0, 6); assert_eq!(l2.layers, land.layers);
    // alphas missing: swap still happens, no recompute
    let mut l3 = LandState { textures: [1, 0, 0, 0], layers: [[2, 0, 0, 0, 0, 0], [0; 6], [0; 6], [0; 6]], alphas: [None, None, None, None], has_data: true };
    land_swap_layer(&mut l3, 0, 0);
    assert_eq!(l3.textures[0], 2); assert_eq!(l3.layers[0][0], 1);
}

#[test]
fn read_color_packed_and_float() {
    // packed BGRA bytes at index 1 with stride 4
    let data: [u8; 8] = [0, 0, 0, 0, 51, 102, 153, 255]; // b,g,r,a
    let c = read_color(&data, 4, 1, true);
    let exp = |v: u8| (v as f64 / 255.0) as f32;
    assert_eq!(c, [exp(153), exp(102), exp(51), exp(255)]);
    // float path: verbatim copy
    let mut raw = [0u8; 16];
    raw[0..4].copy_from_slice(&1.5f32.to_le_bytes());
    raw[4..8].copy_from_slice(&(-2.5f32).to_le_bytes());
    raw[8..12].copy_from_slice(&3.25f32.to_le_bytes());
    raw[12..16].copy_from_slice(&0.75f32.to_le_bytes());
    assert_eq!(read_color(&raw, 16, 0, false), [1.5, -2.5, 3.25, 0.75]);
}

#[test]
fn height_interp_four_branches() {
    let fetch = |_: i32, slot: i32| -> [f32; 3] {
        match slot { 10 => [0.0, 0.0, 256.0], 20 => [0.0, 0.0, 128.0], _ => [0.0, 0.0, 512.0] }
    };
    let base = HeightCell { key: 3, slot_a: 10, slot_b: 20, slot_d: 30, fx: 64.0, fy: 32.0, flag4c: false, flag4d: false };
    // !4C !4D: s1=(az-bz)/128=1, s2=(dz-az)/128=2; out = bz + fx*s1 + fy*s2 = 128+64+64
    assert_eq!(height_interp(&base, fetch), 256.0);
    // !4C with fx/fy asymmetric: 128 + 64*1 + 16*2 = 224; flag4D swaps fx/fy roles: 128 + 16*1 + 64*2 = 272
    let c2 = HeightCell { fx: 64.0, fy: 16.0, ..base };
    assert_eq!(height_interp(&c2, fetch), 224.0);
    let c2b = HeightCell { flag4d: true, ..c2 };
    assert_eq!(height_interp(&c2b, fetch), 272.0);
    // 4C 4D: s1=(az-dz)/128=-2, s2=(az-bz)/128=1; out = az - ((128-fx)*s1 + (128-fy)*s2) = 256 - (-128 + 96) = 288
    let c3 = HeightCell { flag4c: true, flag4d: true, ..base };
    assert_eq!(height_interp(&c3, fetch), 288.0);
    // 4C !4D: s1=(bz-az)/128=-1, s2=(dz-az)/128=2; out = az + s1*fx + s2*fy = 256-64+64 = 256
    let c4 = HeightCell { flag4c: true, ..base };
    assert_eq!(height_interp(&c4, fetch), 256.0);
}

#[test]
fn dispatch_param_offsets() {
    // no object -> nothing
    let l = log(); let lc = l.clone();
    dispatch_param(None, 0x1e, 111, move |e| lc.borrow_mut().push(e.to_string()), || Some(222));
    assert!(take(&l).is_empty());
    // type 0x1e -> call at +0x2c with the param itself; resolver not used
    let l2 = log(); let lc2 = l2.clone();
    dispatch_param(Some(9), 0x1e, 111, move |e| lc2.borrow_mut().push(e.to_string()), || panic!("resolver must not run"));
    assert_eq!(take(&l2), vec!["call:0x2c:111".to_string()]);
    // other type -> resolve; null result stops; else call at +0x1c with result
    let l3 = log(); let lc3 = l3.clone();
    dispatch_param(Some(9), 0x10, 111, move |e| lc3.borrow_mut().push(e.to_string()), || None);
    assert!(take(&l3).is_empty());
    let l4 = log(); let lc4 = l4.clone();
    dispatch_param(Some(9), 0x10, 111, move |e| lc4.borrow_mut().push(e.to_string()), || Some(222));
    assert_eq!(take(&l4), vec!["call:0x1c:222".to_string()]);
}

#[test]
fn save_form_conditional_sections_in_order() {
    let l = log(); let lc = l.clone();
    let form = SaveForm { byte24: 0xff, byte25: 0x05, name: Some("abc") };
    // flags: bit1|bit2|bit3|bit31 all set
    save_form(0x8000_000e, &form,
        move |e| lc.borrow_mut().push(e.to_string()),
        || Some(4242));
    assert_eq!(take(&l), vec![
        "base_save".to_string(),
        "write_byte:101".to_string(), // (0xff & 0x60) | 0x05 = 0x60 | 0x05 = 0x65 = 101
        "changes_save".to_string(),
        "write_text:abc".to_string(),
        "write_ref:4242".to_string(),
    ]);
    // no bits -> only base save; null name with bit2 -> empty text; bit3 with no item -> write_ref still fires with the seam value
    let l2 = log(); let lc2 = l2.clone();
    save_form(0, &form, move |e| lc2.borrow_mut().push(e.to_string()), || None);
    assert_eq!(take(&l2), vec!["base_save".to_string()]);
    let l3 = log(); let lc3 = l3.clone();
    let form3 = SaveForm { byte24: 0, byte25: 0, name: None };
    save_form(0x4, &form3, move |e| lc3.borrow_mut().push(e.to_string()), || None);
    assert_eq!(take(&l3), vec!["base_save".to_string(), "write_text:".to_string()]);
}

#[test]
fn load_extra_flag3_path() {
    let l = log(); let lc = l.clone();
    load_extra(1 << 3, move |e| lc.borrow_mut().push(e.to_string()), || Some(77), |v| (v * 2) as i32);
    assert_eq!(take(&l), vec!["base_load".to_string(), "list_add:154".to_string(), "mark:8".to_string()]);
    // flag clear -> base only
    let l2 = log(); let lc2 = l2.clone();
    load_extra(0, move |e| lc2.borrow_mut().push(e.to_string()), || Some(77), |v| (v * 2) as i32);
    assert_eq!(take(&l2), vec!["base_load".to_string()]);
    // flag set but no item -> no add, no mark
    let l3 = log(); let lc3 = l3.clone();
    load_extra(1 << 3, move |e| lc3.borrow_mut().push(e.to_string()), || None, |v| (v * 2) as i32);
    assert_eq!(take(&l3), vec!["base_load".to_string()]);
}

#[test]
fn find_or_create_entry_paths() {
    // flags bit0 clear -> None, no seams
    let mut nodes: Vec<EntryNode> = vec![];
    let r = find_or_create_entry(&mut nodes, 0, 1, 2, true, |_| {}, || None, |_| {});
    assert!(r.is_none());
    // existing entry found by walk
    let mut nodes2 = vec![
        EntryNode { a: 1, b: 2, next: Some(1) },
        EntryNode { a: 3, b: 4, next: None },
    ];
    let r = find_or_create_entry(&mut nodes2, 1, 3, 4, false, |_| {}, || Some(0), |_| {});
    assert_eq!(r, Some(1));
    // create appended after previous tail: no set_head, no mark
    let l = log(); let lc = l.clone(); let ld = l.clone();
    let r = find_or_create_entry(&mut nodes2, 1, 9, 9, true,
        move |e| lc.borrow_mut().push(e.to_string()), || Some(0),
        move |i| ld.borrow_mut().push(format!("set_head:{i}")));
    assert_eq!(r, Some(2));
    assert_eq!(nodes2[1].next, Some(2));
    assert!(take(&l).is_empty());
    // create at empty list: set_head + mark(0x80000000)
    let mut nodes3: Vec<EntryNode> = vec![];
    let l2 = log(); let lc2 = l2.clone(); let ld2 = l2.clone();
    let r = find_or_create_entry(&mut nodes3, 1, 5, 6, true,
        move |e| lc2.borrow_mut().push(e.to_string()), || None,
        move |i| ld2.borrow_mut().push(format!("set_head:{i}")));
    assert_eq!(r, Some(0));
    assert_eq!(take(&l2), vec!["set_head:0".to_string(), "mark".to_string()]);
    // not found and create=false -> None
    let mut nodes4 = vec![EntryNode { a: 1, b: 1, next: None }];
    let r = find_or_create_entry(&mut nodes4, 1, 2, 2, false, |_| {}, || Some(0), |_| {});
    assert!(r.is_none());
}

#[test]
fn node_probe_mask_gates_and_node7() {
    // mask 0b1011 (bits 0,1,3): probes nodes 0,1,3 and 7 (b3 set); node2/4 gated off
    let l = log(); let lc = l.clone();
    let found = node_probe(true, 0b1011,
        move |i| { lc.borrow_mut().push(format!("get:{i}")); (i * 100) as usize },
        |n| n == 300);
    assert!(found); // node 3 returns true
    assert_eq!(take(&l), vec!["get:0".to_string(), "get:1".to_string(), "get:3".to_string(), "get:7".to_string()]);
    // a missing or mask 0 -> no probes, false
    assert!(!node_probe(false, -1, |i| i as usize, |_| true));
    assert!(!node_probe(true, 0, |i| i as usize, |_| true));
    // all probes false -> false, but every gated probe still runs (no early exit on true either)
    let l2 = log(); let lc2 = l2.clone();
    let found = node_probe(true, 0b11111,
        move |i| { lc2.borrow_mut().push(format!("get:{i}")); i as usize },
        |_| true);
    assert!(found);
    assert_eq!(take(&l2).len(), 6); // nodes 0,1,2,3,4,7 all probed despite early trues
}
