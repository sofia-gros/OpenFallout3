use fo3_gamebryo_core::reatk_b1_4c0000b::m01::*;
use std::cell::RefCell;

#[test]
fn create_effect_requires_source() {
    let mut list = vec![None];
    let mut ev = Vec::new();
    let r = create_effect_registered(None, 1.0, 2, &mut list, &mut ev, |_, _, _, _| 7);
    assert_eq!(r, None);
    let r = create_effect_registered(Some(3), 1.0, 2, &mut list, &mut ev, |s, start, v, m| {
        assert_eq!((s, start, v, m), (3, -10001.0, 1.0, 2)); 7
    });
    assert_eq!(r, Some(7));
    assert_eq!(list, vec![Some(7)]);
    assert_eq!(ev, vec!["incref".to_string()]);
}

#[test]
fn lazy_helper_gates() {
    let mut ev = Vec::new();
    let mut o = LazyOwner { flags: 0x400, flags24: 0, helper: None };
    assert_eq!(lazy_helper(&mut o, &mut ev, || 5, |_| {}), None);
    let mut o = LazyOwner { flags: 0, flags24: 1, helper: None };
    assert_eq!(lazy_helper(&mut o, &mut ev, || 5, |_| {}), None);
    let mut o = LazyOwner { flags: 0, flags24: 0, helper: None };
    assert_eq!(lazy_helper(&mut o, &mut ev, || 5, |_| {}), Some(5));
    assert_eq!(ev, vec!["tag:27".to_string(), "tag:restore".to_string()]);
    // Second call: no recreation.
    assert_eq!(lazy_helper(&mut o, &mut ev, || 9, |_| {}), Some(5));
}

#[test]
fn event_accepted_cases() {
    assert!(!event_accepted(None, 6, 99, |_| 0x3a));
    assert!(event_accepted(Some(99), 8, 99, |_| 0));
    assert!(!event_accepted(Some(99), 7, 99, |_| 0));
    assert!(event_accepted(Some(1), 0, 99, |_| 0x42));
    assert!(!event_accepted(Some(1), 0, 99, |_| 0x41));
}

#[test]
fn construct_with_tail_zeroes() {
    let mut ev = Vec::new();
    let c = construct_with_tail(0x41, 10, 20, &mut ev);
    assert_eq!(c.head, 0x41);
    assert_eq!((c.tail.f0c, c.tail.f10, c.tail.f14), (0, 0, 0));
    assert_eq!(ev, vec!["tail-construct".to_string(), "base-init".to_string()]);
}

#[test]
fn cell_center_cases() {
    assert_eq!(cell_center(Some((1, 2, 3.5)), || 9, || 9), [6144.0, 10240.0, 3.5]);
    assert_eq!(cell_center(None, || 1, || 0), [6144.0, 2048.0, 0.0]);
}

#[test]
fn locked_refresh_order() {
    let mut ev = Vec::new();
    let mut count = 1;
    let set_log = RefCell::new(Vec::new());
    locked_refresh(&[Some(1), None, Some(2)], &mut count, &mut ev,
        |id| id == 2, |_| 0x55, |id, v| set_log.borrow_mut().push((id, v)));
    assert_eq!(*set_log.borrow(), vec![(2, 0x55)]);
    assert_eq!(ev, vec!["lock".to_string(), "wake".to_string()]);
}

#[test]
fn update_tree_recursion() {
    let nodes = vec![
        TreeNode::Internal(vec![1, 2]),
        TreeNode::Leaf(Some(7)),
        TreeNode::Leaf(None),
    ];
    let mut ev = Vec::new();
    update_tree(&nodes, None, 1.5, &mut ev);
    assert!(ev.is_empty());
    update_tree(&nodes, Some(0), 1.5, &mut ev);
    assert_eq!(ev, vec!["update:7:1.5:true:false:false:false:false".to_string()]);
}

#[test]
fn finish_state_clears_flag() {
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let mut st = FinishState { target: Some(3), flag: true, base: 10, count: 4 };
    finish_state(6, &mut st, |_| true, |_| log.borrow_mut().push("mgr".to_string()), |b, c| b + c, &mut ev);
    assert!(!st.flag);
    assert_eq!(ev, vec!["sink:14".to_string()]);
    assert!(log.borrow().is_empty());
    let mut st = FinishState { target: Some(3), flag: true, base: 1, count: 2 };
    finish_state(5, &mut st, |_| true, |t| log.borrow_mut().push(format!("mgr:{}", t)), |b, c| b + c, &mut ev);
    assert_eq!(*log.borrow(), vec!["mgr:3".to_string()]);
    assert_eq!(ev[1], "sink:3");
}

#[test]
fn benchmark_frame_limits() {
    let lim = BenchLimits { a: 10, b: 10, c: 1000, d: 10, e: 10, f: 100 };
    let mut ev = Vec::new();
    let ticks = RefCell::new(vec![100u32, 105].into_iter());
    let ok = benchmark_frame(1, [0.0; 3], [0.0; 9], &lim, false, 1, 2, &mut ev,
        || ticks.borrow_mut().next().unwrap(), || {}, || 3, |_| {});
    assert!(ok);
    let ticks = RefCell::new(vec![0u32, 50].into_iter());
    let ok = benchmark_frame(1, [0.0; 3], [0.0; 9], &lim, true, 1, 2, &mut ev,
        || ticks.borrow_mut().next().unwrap(), || {}, || 3, |s| assert_eq!(s.e, 50));
    assert!(!ok);
}

#[test]
fn ensure_node_fills_once() {
    let mut ev = Vec::new();
    let mut slot = None;
    ensure_node(&mut slot, (11, 22, 33), &mut ev, |n| assert_eq!(n, 0x10), || {});
    let n = slot.unwrap();
    assert_eq!((n.f00, n.f04, n.f08, n.f0c), (11, 22, 33, 0.0));
}

#[test]
fn get_or_create_block_cases() {
    assert_eq!(get_or_create_block(1, true, || None, |_| 4, |_| {}), None);
    assert_eq!(get_or_create_block(0, false, || None, |_| 4, |_| {}), None);
    assert_eq!(get_or_create_block(0, true, || None, |_| 4, |_| {}), Some(4));
    assert_eq!(get_or_create_block(0, true, || Some(8), |_| 4, |_| {}), Some(8));
}

#[test]
fn scan_stream_paths() {
    let sub = StreamState { tag: 1, ty: 9 };
    let codes = RefCell::new(vec![0x10, 0x42].into_iter());
    let ok = scan_stream(true, &sub, 1, 1, |_| true, || true, || {},
        |c| c != 0, || codes.borrow_mut().next().unwrap_or(0));
    assert!(ok);
    let bad = StreamState { tag: 2, ty: 9 };
    assert!(!scan_stream(true, &bad, 1, 1, |_| true, || true, || {}, |_| true, || 0));
    assert!(!scan_stream(false, &sub, 1, 1, |_| true, || true, || {}, |_| true, || 0));
}

// ---- m02 ----
use fo3_gamebryo_core::reatk_b1_4c0000b::m02::*;
use std::cell::Cell;

#[test]
fn drain_map_remove_order() {
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let steps = RefCell::new(vec![(true, Some(5), 0u8), (true, Some(6), 2)].into_iter());
    drain_map_remove(|| steps.borrow_mut().next().unwrap(), |v, f| log.borrow_mut().push(format!("remove:{}:{}", v, f)), &mut ev);
    assert_eq!(*log.borrow(), vec!["remove:5:0".to_string(), "remove:6:0".to_string()]);
    assert_eq!(ev, vec!["decref:5".to_string(), "decref:6".to_string()]);
}

#[test]
fn drain_map_typed_only_type5() {
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let steps = RefCell::new(vec![(true, Some(5), 2u8)].into_iter());
    drain_map_typed(|| steps.borrow_mut().next().unwrap(), &|v| if v == 5 { 5 } else { 1 },
        |v| log.borrow_mut().push(format!("apply:{}", v)), &mut ev);
    assert_eq!(*log.borrow(), vec!["apply:5".to_string()]);
    assert_eq!(ev, vec!["decref:5".to_string()]);
}

#[test]
fn imod_differs_cases() {
    let mk = || ImodData { header: vec![1, 2], arrays: vec![(vec![9, 9, 9, 9], 1)], grid: vec![(vec![3], 1)] };
    let mut ev = Vec::new();
    assert!(imod_differs(false, &mk(), &mk(), 4, &mut ev, |_| {}, || false));
    assert!(!imod_differs(true, &mk(), &mk(), 4, &mut ev, |_| {}, || false));
    assert!(imod_differs(true, &mk(), &mk(), 4, &mut ev, |_| {}, || true));
    let mut other = mk();
    other.arrays[0].0[0] = 8;
    assert!(imod_differs(true, &mk(), &other, 4, &mut ev, |_| {}, || false));
}

#[test]
fn endian_swap_all_swaps() {
    let mut d = EndianData { f04: 0x01020304, grid: [[0x05060708; 2]; 21], b4: 1, b8: 2, b0: 3,
        ec: 4, bc: 5, c0: 6, c4: 7, e4: 8, e8: 9, cc: 10, d0: 11, d4: 12, d8: 13, dc: 14, f0: 15 };
    endian_swap_all(&mut d);
    assert_eq!(d.f04, 0x04030201);
    assert_eq!(d.grid[20][1], 0x08070605);
    assert_eq!(d.b4, 1u32.swap_bytes());
}

#[test]
fn set_enabled_paths() {
    let mut o = EnableObj { flags: 0, data: None };
    let allocs = Cell::new(0);
    set_enabled(&mut o, true, [1.0, 2.0, 3.0], |n| { assert_eq!(n, 0x20); allocs.set(allocs.get() + 1); }, || {});
    assert_eq!(o.flags & 0x800, 0x800);
    assert_eq!(o.data.as_ref().unwrap().w, 1.0);
    set_enabled(&mut o, false, [0.0; 3], |_| allocs.set(99), || {});
    assert_eq!(o.flags & 0x800, 0);
    assert_eq!(allocs.get(), 1);
}

#[test]
fn sweep_orientations_counts() {
    let probes = Cell::new(0);
    let ok = sweep_orientations(|_| (0.0, 1.0), |_| { probes.set(probes.get() + 1); true });
    assert!(ok);
    assert_eq!(probes.get(), 24);
    let ok = sweep_orientations(|_| (0.0, 1.0), |_| false);
    assert!(!ok);
}

#[test]
fn resolve_result_keeps() {
    let mut o = ResolveObj { field: 0 };
    resolve_result(&mut o, |_| {}, || Some(7), |_| Some((7, 0x41, 0)));
    assert_eq!(o.field, 7);
    resolve_result(&mut o, |_| {}, || Some(7), |_| Some((7, 0x39, 0)));
    assert_eq!(o.field, 0);
    resolve_result(&mut o, |_| {}, || Some(7), |_| Some((7, 0x39, 1)));
    assert_eq!(o.field, 7);
    resolve_result(&mut o, |_| {}, || None, |_| None);
    assert_eq!(o.field, 0);
}

#[test]
fn sample_point_paths() {
    let d = SampleData { points: Some(vec![None, Some(vec![[1.0, 2.0, 3.0]])]),
        nodes: Some(vec![Some(vec![[4.0, 5.0, 6.0]]), None]), offset: 0.5 };
    assert_eq!(sample_point(Some(&d), 1, 0, 9.0), [1.0, 2.0, 3.5]);
    assert_eq!(sample_point(Some(&d), 0, 0, 9.0), [4.0, 5.0, 6.5]);
    assert_eq!(sample_point(None, 0, 0, 9.0), [0.0, 0.0, 9.0]);
}

#[test]
fn locked_find_cases() {
    let mut ev = Vec::new();
    let mut count = 1;
    let items = vec![Some((1, 10)), None, Some((2, 20))];
    assert_eq!(locked_find(&items, 20, &mut count, &mut ev), Some(2));
    assert_eq!(ev, vec!["lock".to_string(), "cas-release".to_string()]);
}

#[test]
fn form_dispatch_and_pool() {
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    form_dispatch(Some(3), 10, 5, |_, f| f == 0, |v| log.borrow_mut().push(format!("handle:{}", v)), |b, c| b + c, &mut ev);
    assert_eq!(*log.borrow(), vec!["handle:3".to_string()]);
    assert_eq!(ev, vec!["apply:15".to_string()]);
    let mut ev = Vec::new();
    let log2 = RefCell::new(Vec::new());
    let r = pool_serialize(true, &mut ev, || log2.borrow_mut().push("init".to_string()),
        || log2.borrow_mut().push("release".to_string()), |t, s| log2.borrow_mut().push(format!("ser:{:x}:{}", t, s)), || 42);
    assert_eq!(r, 42);
    assert_eq!(*log2.borrow(), vec!["init".to_string(), "release".to_string(), "ser:4d414e44:152".to_string(), "release".to_string()]);
}

#[test]
fn grid_point_math() {
    assert_eq!(grid_point(0, 0, Some(1), Some(2), || 9, || 9), [4096.0, 8192.0, 0.0]);
    assert_eq!(grid_point(3, 18, Some(0), Some(0), || 9, || 9), [2048.0 + 128.0, 2048.0 + 128.0, 0.0]);
}

// ---- m03 ----
use fo3_gamebryo_core::reatk_b1_4c0000b::m03::*;

#[test]
fn recompute_normals_gate_and_accumulate() {
    let mk = || std::array::from_fn(|_| vec![[0.0f32; 3]; 289]);
    let mut pos = mk();
    pos[0][1] = [1.0, 0.0, 0.0];
    pos[0][2] = [0.0, 1.0, 0.0];
    let mut disp = mk();
    let mut fl = std::array::from_fn(|_| vec![7u8; 289]);
    let mut idx = vec![0u16; 512 * 3];
    idx[0] = 0; idx[1] = 1; idx[2] = 2;
    recompute_normals(0, false, &mut pos, &mut disp, &mut fl, &idx, [0.0; 3], |_| true, |_| {}, |_| {});
    assert_eq!(fl[0][0], 7);
    recompute_normals(8, false, &mut pos, &mut disp, &mut fl, &idx, [0.0; 3], |_| true, |_| {}, |_| {});
    assert_eq!(fl[0][0], 0);
    // cross((1,0,0)-(0,0,0), (0,1,0)-(1,0,0)) = (0,0,1) accumulated once per tri at a.
    assert_eq!(disp[0][0], [0.0, 0.0, 1.0]);
}

#[test]
fn best_entry_cases() {
    let t = BestTables { a20: vec![Some(100), None, None, None],
        a30: vec![Some(vec![201, 202, 203, 204, 205]), None, None, None],
        a40: vec![Some(vec![vec![0.0, 0.0, 9.0, 0.0, 0.0, 0.0]; 0x121]), None, None, None] };
    // best index 2 -> a30[1] = 202
    assert_eq!(best_entry(Some(&t), 0, 3, -1.0), Some(202));
    // nothing beats initial -> a20
    assert_eq!(best_entry(Some(&t), 0, 3, 100.0), Some(100));
    assert_eq!(best_entry(Some(&t), 4, 3, -1.0), None);
    assert_eq!(best_entry(None, 0, 3, -1.0), None);
}

#[test]
fn slot_lookup_bounds() {
    assert_eq!(slot_lookup(true, 0, 100, |_| (true, 42)), 42);
    assert_eq!(slot_lookup(true, 0, 100, |_| (false, 42)), 0);
    assert_eq!(slot_lookup(true, 0, 10, |_| (true, 42)), 0);
    assert_eq!(slot_lookup(true, 4, 100, |_| (true, 42)), 0);
    assert_eq!(slot_lookup(false, 0, 100, |_| (true, 42)), 0);
}

#[test]
fn serialize_b_sequence() {
    let mut ev = Vec::new();
    serialize_b(Some(9), [1, 2, 3], 4, &[(Some(7), true), (None, false)], &mut ev);
    assert_eq!(ev, vec!["init".to_string(), "w2:4d414e54:9".to_string(),
        "w3:4d414e48:[1, 2, 3]".to_string(), "w2b:4d414e53:4".to_string(),
        "w2:4d414e47:7".to_string(), "finish".to_string()]);
}

#[test]
fn resolve_value_paths() {
    assert_eq!(resolve_value(0, None, 99, &|_| 5, || 3, || None), 3);
    assert_eq!(resolve_value(0, Some(7), 99, &|v| v + 1, || 0, || None), 8);
    assert_eq!(resolve_value(1, Some(7), 99, &|v| v + 1, || 0, || None), 0);
    assert_eq!(resolve_value(0, None, 99, &|v| v + 1, || 0, || Some(99)), 0);
}

#[test]
fn shader_init_order() {
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let ok = shader_init(&mut ev, || log.borrow_mut().push("reset".to_string()), |t| log.borrow_mut().push(format!("load:{:x}", t)),
        |i, t| log.borrow_mut().push(format!("tag:{}:{:x}", i, t)), |a, b| log.borrow_mut().push(format!("setup:{:x}:{:x}", a, b)),
        |t, n| log.borrow_mut().push(format!("reg:{:x}:{}", t, n)), || true);
    assert!(ok);
    assert_eq!(*log.borrow(), vec!["reset".to_string(), "load:54534c57".to_string(),
        "tag:0:4d414e46".to_string(), "tag:1:4d414e47".to_string(),
        "setup:4c444f4d:54444f4d".to_string(), "reg:4d414e54:6".to_string()]);
}

#[test]
fn process_refs_flow() {
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let mut count = 2;
    process_refs(&[Some((1, 0x40, true)), None, Some((2, 0, true))], &mut count, &mut ev,
        || Some(50), |p, id| log.borrow_mut().push(format!("attach:{}:{}", p, id)));
    assert_eq!(ev, vec!["lock".to_string(), "scope".to_string(), "lock".to_string(),
        "reset:1".to_string(), "proc-flag".to_string(), "reset:2".to_string(), "cas-release".to_string()]);
    assert_eq!(*log.borrow(), vec!["attach:50:1".to_string()]);
}

#[test]
fn visit_items_filters() {
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let mut count = 1;
    visit_items(true, &[Some((1, 0)), Some((2, 1 << 5)), Some((3, 1 << 11))], &mut count, &mut ev,
        |_| true, |id| log.borrow_mut().push(format!("visit:{}", id)));
    assert_eq!(ev, vec!["lock".to_string(), "cas-release".to_string()]);
    assert_eq!(*log.borrow(), vec!["visit:1".to_string()]);
    let mut ev2 = Vec::new();
    visit_items(false, &[Some((1, 0))], &mut count, &mut ev2, |_| true, |id| log.borrow_mut().push(format!("{}", id)));
    assert!(ev2.is_empty());
}

#[test]
fn copy_land_and_dof() {
    let mut list = vec![None];
    let mut ev = Vec::new();
    let fields = LandFields { f18: 1, f1c: 2, f1e: 3, f1f: 4 };
    let out = copy_land(Some((fields, vec![(Some(8), true), (None, false)])), &mut list, &mut ev, || {}, || {});
    assert!(out.is_some());
    assert_eq!(list, vec![Some(8)]);
    let mut list2 = vec![None];
    let mut ev2 = Vec::new();
    let f = create_dof(1.0, 2.0, 3, 4.0, 5.0, 6.0, &mut list2, &mut ev2, 77);
    assert_eq!(f.start, -10001.0);
    assert_eq!(list2, vec![Some(77)]);
}

#[test]
fn update_item_branches() {
    let mut ptr = None;
    let mut dirty = 5;
    let mut log = Vec::new();
    update_item(&mut ptr, &mut dirty, 1, 2, 3, || 9, |id, a, b, c| log.push((id, a, b, c)));
    assert_eq!(ptr, Some(9));
    assert_eq!(dirty, 0);
    assert_eq!(log, vec![(9, 1, 2, 3)]);
    update_item(&mut ptr, &mut dirty, 1, 0, 3, || 10, |id, a, b, c| log.push((id, a, b, c)));
    assert_eq!(log[1], (9, 0, 0, 0));
}

#[test]
fn locked_publish_match() {
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let mut count = 1;
    locked_publish(&[Some((1, 0x1e)), Some((2, 0x1f))], &mut count, &mut ev,
        |id| if id == 1 { Some(55) } else { None }, |id, v, f| log.borrow_mut().push(format!("pub:{}:{}:{}", id, v, f)));
    assert_eq!(ev, vec!["lock".to_string(), "cas-release".to_string()]);
    assert_eq!(*log.borrow(), vec!["pub:1:55:0".to_string()]);
}

// ---- m04 ----
use fo3_gamebryo_core::reatk_b1_4c0000b::m04::*;

#[test]
fn call_current_and_flags() {
    let mut log = Vec::new();
    call_current_slot(None, |v| log.push(v));
    call_current_slot(Some(3), |v| log.push(v));
    assert_eq!(log, vec![3]);
    assert_eq!(any_flag_clear(0), 1);
    assert_eq!(any_flag_clear(1 << 6), 0);
    assert_eq!(any_flag_clear(1 << 3), 0);
    assert_eq!(any_flag_clear(1 << 2), 1);
}

#[test]
fn add_item_grows() {
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let mut arr = PtrArray { data: vec![Some(1)], count: 1, cap: 1 };
    let mut stored = None;
    add_item(true, &mut arr, Some(9), 77, &mut stored, &mut ev,
        || Some(5), |n, x| log.borrow_mut().push(format!("add:{}:{:?}", n, x)), |n, f| log.borrow_mut().push(format!("link:{}:{:?}", n, f)));
    assert_eq!(arr.count, 2);
    assert_eq!(stored, Some(9));
    assert_eq!(ev, vec!["grow:4".to_string()]);
    assert_eq!(*log.borrow(), vec!["add:5:Some(9)".to_string(), "link:5:Some(77)".to_string()]);
}

#[test]
fn climate_differs_chain() {
    assert!(climate_differs(false, || false, [false; 2], false, || false, [0; 6], [0; 6]));
    assert!(!climate_differs(true, || false, [false; 2], false, || false, [1; 6], [1; 6]));
    assert!(climate_differs(true, || false, [false, true], false, || false, [1; 6], [1; 6]));
    assert!(climate_differs(true, || false, [false; 2], false, || false, [1; 6], [2; 6]));
}

#[test]
fn apply_flags_order() {
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let mut o = FlagObj { f25: 0xff };
    apply_flags(&mut o, 0xc0000000, 0, &mut ev, |f| log.borrow_mut().push(format!("g:{:x}", f)),
        |v| log.borrow_mut().push(format!("a:{}", v)), |v| log.borrow_mut().push(format!("b:{}", v)), |v| log.borrow_mut().push(format!("n:{:x}", v)));
    assert_eq!(o.f25, 0);
    assert_eq!(*log.borrow(), vec!["g:c0000000".to_string(), "a:0".to_string(), "n:80000000".to_string(),
        "b:0".to_string(), "n:70000000".to_string()]);
}

#[test]
fn task_dispatch_states() {
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let states = RefCell::new(vec![0].into_iter());
    assert!(task_dispatch(|| states.borrow_mut().next().unwrap_or(6), |_, _| true, |_| {}, || {}, &mut ev));
    let states = RefCell::new(vec![3].into_iter());
    assert!(!task_dispatch(|| states.borrow_mut().next().unwrap_or(3), |_, _| true, |_| {}, || {}, &mut ev));
    let states = RefCell::new(vec![1].into_iter());
    assert!(task_dispatch(|| states.borrow_mut().next().unwrap_or(6), |_, _| true, |_| {}, || log.borrow_mut().push("enq".to_string()), &mut ev));
    assert_eq!(ev, vec!["incref".to_string(), "decref".to_string()]);
    assert_eq!(*log.borrow(), vec!["enq".to_string()]);
}

#[test]
fn count_failed_counts() {
    let steps = RefCell::new(vec![(true, Some(1), 0u8), (true, Some(2), 2)].into_iter());
    let n = count_failed(|| steps.borrow_mut().next().unwrap(), |t| t == 1);
    assert_eq!(n, 1);
}

#[test]
fn fetch_normal_sources() {
    let d = NormalData { normals: Some(vec![[9.0, 8.0, 7.0]]), res_valid: false, locked: None };
    let v = fetch_normal(Some((1, None, Some(vec![Some(d)]))), 0, 0, |_| false, || {});
    assert_eq!(v, [9.0, 8.0, 7.0]);
    assert_eq!(fetch_normal(None, 0, 0, |_| false, || {}), [0.0, 0.0, 1.0]);
    let table = vec![Some(vec![[1.0, 2.0, 3.0]])];
    assert_eq!(fetch_normal(Some((1, Some(table), None)), 0, 0, |_| false, || {}), [1.0, 2.0, 3.0]);
}

#[test]
fn first_child_and_map() {
    assert_eq!(first_child(&[5, 6], 2), Some(5));
    assert_eq!(first_child(&[5], 0), None);
    assert_eq!(map_get_or_create(true, Some((1, 10)), (10, 20), |_| Some(3), |_| 4), Some(3));
    assert_eq!(map_get_or_create(true, Some((1, 10)), (10, 20), |_| None, |_| 4), Some(4));
    assert_eq!(map_get_or_create(true, Some((1, 30)), (10, 20), |_| Some(3), |_| 4), None);
    assert_eq!(map_get_or_create(false, Some((1, 10)), (10, 20), |_| Some(3), |_| 4), None);
}

#[test]
fn update_fade_paths() {
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let mut st = FadeState { f0c: 1.0, f14: -20000.0, f24: 0.0, f2c: 2.0, flag08: true,
        has_sub: true, other: Some(9), own: 7 };
    update_fade(&mut st, 100.0, &mut ev, |r| log.borrow_mut().push(format!("blend:{}", r)),
        |a, b| log.borrow_mut().push(format!("a:{}:{}", a, b)), |a, b, c| log.borrow_mut().push(format!("c:{}:{}:{}", a, b, c)));
    assert_eq!(st.f14, 100.0);
    assert_eq!(*log.borrow(), vec!["blend:0".to_string()]);
    let mut st = FadeState { f0c: 1.0, f14: 0.0, f24: 0.0, f2c: 1.0, flag08: false,
        has_sub: true, other: None, own: 7 };
    update_fade(&mut st, 100.0, &mut ev, |_| {}, |a, b| log.borrow_mut().push(format!("a:{}:{}", a, b)),
        |a, b, c| log.borrow_mut().push(format!("c:{}:{}:{}", a, b, c)));
    assert_eq!(log.borrow()[1], "c:0:1:7");
}

// ---- m05 ----
use fo3_gamebryo_core::reatk_b1_4c0000b::m05::*;

fn cell(interior: bool) -> CellFields {
    CellFields { flags: 1, fdc: 2, fd8: 3, f4c: 4.0, interior,
        lighting: Some([5; 44]), coords: Some([6; 12]) }
}

#[test]
fn cell_differs_order() {
    assert!(!cell_differs(true, &cell(true), &cell(true), || false, || false, || false));
    let mut b = cell(true);
    b.f4c = 9.0;
    assert!(cell_differs(true, &cell(true), &b, || false, || false, || false));
    let mut b = cell(false);
    b.coords = Some([7; 12]);
    assert!(cell_differs(true, &cell(false), &b, || false, || false, || false));
    assert!(cell_differs(true, &cell(true), &cell(true), || false, || false, || true));
}

#[test]
fn map_insert_b_behaviour() {
    let mut buckets = vec![Vec::new()];
    let mut count = 0;
    map_insert_b(&mut buckets, &mut count, 1, 10, |_| 0, |a, b| a == b, || 0, |_, _, _| {});
    map_insert_b(&mut buckets, &mut count, 2, 20, |_| 0, |a, b| a == b, || 0, |_, _, _| {});
    assert_eq!(count, 2);
    assert_eq!(buckets[0], vec![(2, 20), (1, 10)]);
    map_insert_b(&mut buckets, &mut count, 1, 11, |_| 0, |a, b| a == b, || 0, |_, _, _| {});
    assert_eq!(count, 2);
    assert_eq!(buckets[0][1], (1, 11));
}

#[test]
fn child_forward_and_emitter() {
    let mut ev = Vec::new();
    child_forward_b(true, 5, &mut ev);
    assert_eq!(ev, vec!["second:5".to_string(), "first:5".to_string()]);
    let mut e = Emitter { volume: 0.5, time: -20000.0, mode: 1, range: 2.0,
        min_dist: 3.0, max_dist: 4.0, source: Some(None) };
    let log = RefCell::new(Vec::new());
    play_emitter(&mut e, 42.0, "default", &mut ev, || log.borrow_mut().push("prep".to_string()),
        |v, m, r, n| log.borrow_mut().push(format!("named:{}:{}:{}:{}", v, m, r, n)),
        |_, _, _, _, _| log.borrow_mut().push("ranged".to_string()));
    assert_eq!(e.time, 42.0);
    assert_eq!(*log.borrow(), vec!["prep".to_string(), "named:0.5:1:2:default".to_string()]);
    let mut e = Emitter { volume: 0.0, time: 0.0, mode: 0, range: 0.0, min_dist: 0.0, max_dist: 0.0, source: None };
    play_emitter(&mut e, 1.0, "d", &mut ev, || {}, |_, _, _, _| {}, |_, _, _, _, _| log.borrow_mut().push("x".to_string()));
    assert_eq!(log.borrow().len(), 2);
}

#[test]
fn default_construct_values() {
    let d = default_construct(2.5);
    assert_eq!(d.range, (f32::MAX, -f32::MAX));
    assert_eq!(d.boxes, [2.5; 4]);
    assert_eq!(d.arr, [0; 8]);
}

#[test]
fn apply_to_groups_order() {
    let mut ev = Vec::new();
    apply_to_groups(&[Some(1), None, Some(2)], &[(true, true, vec![Some(9), None])], 0, &mut ev,
        |v| Some(v * 10), |r| r == 90);
    assert_eq!(ev, vec!["apply:20".to_string(), "apply:10".to_string(), "apply:90".to_string()]);
}

#[test]
fn describe_cell_forms() {
    assert_eq!(describe_cell(true, "Cell", 0x1a, (0, 0), None), "'Cell' (0000001A)");
    assert_eq!(describe_cell(false, "Cell", 0x1a, (3, -2), Some(("WS", 0x2b))),
        "'Cell' (0000001A) (3, -2) in WorldSpace 'WS' (0000002B)");
    assert_eq!(describe_cell(false, "Cell", 0x1a, (3, -2), None),
        "'Cell' (0000001A) Invalid WorldSpace");
}

#[test]
fn gated_tail_bits() {
    let log = RefCell::new(Vec::new());
    gated_tail(1 << 1, 0, true, 5, |a| log.borrow_mut().push(format!("base:{}", a)), |a| log.borrow_mut().push(format!("tail:{}", a)));
    assert_eq!(*log.borrow(), vec!["base:5".to_string(), "tail:1".to_string()]);
    let log = RefCell::new(Vec::new());
    gated_tail((1 << 1) | (1 << 14), 0, true, 5, |a| log.borrow_mut().push(format!("base:{}", a)), |a| log.borrow_mut().push(format!("tail:{}", a)));
    assert_eq!(*log.borrow(), vec!["base:5".to_string()]);
}

#[test]
fn start_tree_order() {
    let nodes = vec![StartNode::Internal(vec![1]), StartNode::Leaf];
    let ctrls = vec![Some(10), Some(11)];
    let mut ev = Vec::new();
    start_tree(&nodes, &ctrls, Some(0), 1.0, &mut ev, &mut |_, _| {});
    assert_eq!(ev, vec!["start:10:1".to_string(), "start:11:1".to_string()]);
}

#[test]
fn set_pair_flags_cases() {
    let log = RefCell::new(Vec::new());
    let o = PairObj { f24: 0, pair: Some((0, 0)) };
    set_pair_flags(&o, 3, false, true, |v| log.borrow_mut().push(format!("h:{}", v)), |s, v| log.borrow_mut().push(format!("{}:{:x}", s, v)));
    assert_eq!(*log.borrow(), vec!["a:40000000".to_string(), "a:20000000".to_string()]);
    let log = RefCell::new(Vec::new());
    set_pair_flags(&o, 0, false, true, |v| log.borrow_mut().push(format!("h:{}", v)), |s, v| log.borrow_mut().push(format!("{}:{:x}", s, v)));
    assert_eq!(*log.borrow(), vec!["h:0".to_string(), "b:70000000".to_string()]);
}

#[test]
fn locked_value_paths() {
    let mut ev = Vec::new();
    let mut guard = false;
    let mut count = 1;
    let r = locked_value(0, &mut guard, true, &mut count, &mut ev, || 0, || 33);
    assert_eq!(r, 33);
    assert_eq!(ev, vec!["lock".to_string(), "init-point".to_string(), "global-store:33".to_string(), "cas-release".to_string()]);
    let mut count = 1;
    let r = locked_value(0, &mut guard, true, &mut count, &mut ev, || 8, || 33);
    assert_eq!(r, 8);
}

#[test]
fn create_scratch_texture_flow() {
    let mut ev = Vec::new();
    assert_eq!(create_scratch_texture(None, true, &mut ev, || 5, |_| {}, |_| 4, |_| 3), 0);
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let r = create_scratch_texture(Some(0), true, &mut ev, || 5, |t| log.borrow_mut().push(format!("attach:{}", t)), |_| 4, |_| 3);
    assert_eq!(r, 1);
    assert_eq!(*log.borrow(), vec!["attach:5".to_string()]);
    assert_eq!(ev.last().unwrap(), "zero:12");
}

// ---- m06 ----
use fo3_gamebryo_core::reatk_b1_4c0000b::m06::*;

#[test]
fn locked_collect_filters() {
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let mut count = 1;
    let items = vec![
        Some(CollectItem { id: 1, bits: 0, info_byte: 0x1c, info_id: 5 }),
        Some(CollectItem { id: 2, bits: 1 << 5, info_byte: 0x1c, info_id: 5 }),
        Some(CollectItem { id: 3, bits: 0, info_byte: 0x1c, info_id: 99 }),
    ];
    locked_collect(true, &items, 99, &mut count, &mut ev, |_| false, |_| true, |id| log.borrow_mut().push(format!("add:{}", id)));
    assert_eq!(ev, vec!["lock".to_string(), "cas-release".to_string()]);
    assert_eq!(*log.borrow(), vec!["add:1".to_string()]);
    let mut ev2 = Vec::new();
    locked_collect(false, &items, 99, &mut count, &mut ev2, |_| true, |_| true, |_| {});
    assert!(ev2.is_empty());
}

#[test]
fn handle_event_fills() {
    let mut r = Response { f00: 9, f04: 9, target: 9, ty: 9, f10: 9 };
    handle_event(Some(&mut r), Some((7, 3)), 7, 55, || 7);
    assert_eq!((r.f00, r.ty, r.target, r.f04, r.f10), (55, 6, 7, 0, 0));
    let mut r = Response { f00: 9, f04: 9, target: 9, ty: 9, f10: 9 };
    handle_event(Some(&mut r), Some((7, 6)), 7, 55, || 0);
    assert_eq!((r.f00, r.ty), (55, 9));
    let mut r = Response { f00: 9, f04: 9, target: 9, ty: 9, f10: 9 };
    handle_event(Some(&mut r), None, 7, 55, || 0);
    assert_eq!(r.f00, 0);
}

#[test]
fn flag_machine_branches() {
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let mut m = FlagMachine { flags: 8, slot0: 0 };
    assert!(flag_machine(&mut m, true, &mut ev, || false, || log.borrow_mut().push("create".to_string()), || {}, || true, |_| false));
    assert_eq!(ev, vec!["tag:27".to_string(), "tag:restore".to_string()]);
    assert_eq!(*log.borrow(), vec!["create".to_string()]);
    let mut m = FlagMachine { flags: 0x400, slot0: 1 };
    let mut ev = Vec::new();
    assert!(!flag_machine(&mut m, false, &mut ev, || false, || {}, || log.borrow_mut().push("rebuild".to_string()), || false, |_| false));
    assert_eq!(m.flags & 8, 8);
}

#[test]
fn copy_land_full_flow() {
    let src = LandCopy { flags: 0, cell: 3, base_textures: [1, 2, 3, 4], cell_x: 5, cell_y: 6 };
    let mut dest = LandCopy { flags: 0, cell: 0, base_textures: [0; 4], cell_x: 0, cell_y: 0 };
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    copy_land_full(Some(src), &mut dest, &mut ev, |_| log.borrow_mut().push("load".to_string()), || log.borrow_mut().push("rebuild".to_string()), || log.borrow_mut().push("finish".to_string()));
    assert_eq!(dest.cell, 3);
    assert_eq!(dest.flags & 8, 8);
    assert_eq!(*log.borrow(), vec!["load".to_string(), "rebuild".to_string(), "finish".to_string()]);
    assert_eq!(ev.len(), 24);
}

#[test]
fn get_texture_and_purge() {
    let mut ev = Vec::new();
    assert_eq!(get_texture(0, &mut ev, || 10, |_, _| Some(11), |_| {}), Some(11));
    assert_eq!(get_texture(1, &mut ev, || 10, |_, _| Some(11), |_| {}), None);
    let mut count = 1;
    locked_purge(&mut count, &mut ev);
    assert_eq!(ev, vec!["lock".to_string(), "mgr-purge".to_string(), "cas-release".to_string()]);
}

#[test]
fn form_matches_dispatch() {
    assert!(form_matches(0x43, 1, 2, |_| true, |_| Some((0, 2)), |_| None, |_| false));
    assert!(!form_matches(0x3a, 1, 2, |_| true, |_| Some((0, 2)), |_| Some(true), |_| false));
    assert!(form_matches(0x3a, 1, 2, |_| true, |_| Some((0, 2)), |_| Some(false), |_| false));
    assert!(form_matches(0x10, 7, 2, |_| false, |_| None, |_| None, |f| f == 7));
}

#[test]
fn realloc_block_and_clear() {
    let mut ev = Vec::new();
    let mut block = Some(BlockKind::B);
    realloc_block(&mut block, 1, &mut ev);
    assert_eq!(ev, vec!["dealloc".to_string(), "alloc:A".to_string()]);
    let mut data = Some(5);
    let (mut c, mut s) = (3, 4);
    clear_owner(&mut data, &mut c, &mut s, || {}, |_| {});
    assert_eq!((data, c, s), (None, 0, 0));
}

#[test]
fn gated_runtime_value_shifts() {
    assert_eq!(gated_runtime_value(1, Some(2.0), 1 << 3, 3, true, || 9.0), 9.0);
    assert_eq!(gated_runtime_value(1, Some(2.0), 0, 3, true, || 9.0), 2.0);
    assert_eq!(gated_runtime_value(0, Some(2.0), 1 << 3, 3, true, || 9.0), 0.0);
    assert_eq!(gated_runtime_value(1, Some(2.0), 1 << 4, 4, false, || 9.0), 2.0);
    assert_eq!(gated_runtime_value(1, Some(2.0), 1 << 7, 7, true, || 9.0), 9.0);
}

// ---- m07 ----
use fo3_gamebryo_core::reatk_b1_4c0000b::m07::*;
use fo3_gamebryo_core::reatk_b1_4c0000b::m04::PtrArray;

#[test]
fn locked_dispatch_items_calls() {
    let mut ev = Vec::new();
    let mut count = 1;
    let items = vec![Some(DispatchItem { id: 1, sub_byte: 0x1c }), Some(DispatchItem { id: 2, sub_byte: 0 })];
    locked_dispatch_items(&items, &mut count, &mut ev, |id| id == 2, |id| id + 100);
    assert_eq!(ev, vec!["lock".to_string(), "other:101".to_string(), "method:102".to_string(), "cas-release".to_string()]);
}

#[test]
fn add_child_pushes() {
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let mut arr = PtrArray { data: vec![None], count: 0, cap: 4 };
    add_child(true, &mut arr, Some(7), &mut ev, || Some(3), |n, c| log.borrow_mut().push(format!("node:{}:{:?}", n, c)));
    assert_eq!(arr.count, 1);
    assert_eq!(arr.data[0], Some(7));
    assert_eq!(*log.borrow(), vec!["node:3:Some(7)".to_string()]);
}

#[test]
fn ownership_matches_cases() {
    assert!(ownership_matches(5, || Some((5, true, false)), || 0, |_, _| None));
    assert!(!ownership_matches(6, || Some((5, true, false)), || 0, |_, _| None));
    assert!(ownership_matches(5, || Some((9, false, true)), || -1, |_, _| Some(0)));
    assert!(!ownership_matches(5, || Some((9, false, true)), || 2, |_, _| Some(1)));
    assert!(!ownership_matches(5, || None, || 0, |_, _| None));
}

#[test]
fn z_range_b_rebuild() {
    let mut r = RangeF { min: f32::MAX, max: -f32::MAX };
    let out = z_range_b(Some(&mut r), 1, |i| RangeF { min: -i as f32, max: i as f32 }, || 5.0);
    assert_eq!((out.min, out.max), (-3.0, 3.0));
    let mut r = RangeF { min: f32::MAX, max: -f32::MAX };
    let calls = std::cell::Cell::new(0);
    let out = z_range_b(Some(&mut r), 0, |_| RangeF { min: 0.0, max: 0.0 }, || { calls.set(calls.get() + 1); 5.0 });
    assert_eq!((out.min, out.max), (5.0, 5.0));
    assert_eq!(calls.get(), 2);
    assert_eq!(z_range_b(None, 0, |_| RangeF { min: 0.0, max: 0.0 }, || 0.0).min, f32::MAX);
}

#[test]
fn construct_resolved_order() {
    let mut ev = Vec::new();
    let (src, val, res, flags) = construct_resolved(3, Some(4), &mut ev, |_| Some(9));
    assert_eq!((src, val, res, flags), (3, Some(4), Some(9), 0));
    assert_eq!(ev, vec!["base:4".to_string(), "incref:4".to_string(), "incref:9".to_string()]);
}

#[test]
fn shutdown_globals_flow() {
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let (mut owner, mut object, mut global) = (Some(1), Some(2), 7);
    shutdown_globals(&mut owner, &mut object, &mut global, &mut ev, |_| Some(8), |p| log.borrow_mut().push(format!("consume:{:?}", p)));
    assert_eq!((owner, object, global), (None, None, 0));
    assert_eq!(*log.borrow(), vec!["consume:Some(8)".to_string()]);
    assert_eq!(ev, vec!["delete:1".to_string(), "decref:2".to_string()]);
}

#[test]
fn set_value_near_cases() {
    assert_eq!(set_value_near(0, Some(1), 1.05, 0.1, -1.0, |_| 1.0), -1.0);
    assert_eq!(set_value_near(0, Some(1), 2.0, 0.1, -1.0, |_| 1.0), 2.0);
    assert_eq!(set_value_near(1, Some(1), 1.05, 0.1, -1.0, |_| 1.0), 1.05);
}

#[test]
fn color_out_channels() {
    let out = color_out(1, Some(0x00030201), 0, false, || 0);
    assert_eq!(out, [1.0 / 255.0, 2.0 / 255.0, 3.0 / 255.0]);
    assert_eq!(color_out(0, Some(0xffffff), 0, false, || 0), [0.0; 3]);
    let out = color_out(1, Some(0), 1 << 2, true, || 0x000000ff);
    assert_eq!(out, [1.0, 0.0, 0.0]);
}

#[test]
fn ref_count_update_flow() {
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let (mut count, mut lock) = (0, 1);
    let items = vec![Some(MobileItem { id: 1, is_mobile: true, disabled: false, has_unk60: true, check: 3 }),
                     Some(MobileItem { id: 2, is_mobile: true, disabled: true, has_unk60: true, check: 3 })];
    ref_count_update(false, true, &items, &mut count, &mut lock, &mut ev, || {}, |id| log.borrow_mut().push(format!("mgr:{}", id)));
    assert_eq!(count, 1);
    assert_eq!(ev, vec!["add-data".to_string(), "lock".to_string(), "cas-release".to_string()]);
    assert_eq!(*log.borrow(), vec!["mgr:1".to_string()]);
}

#[test]
fn text_width_sum() {
    let mut logged = Vec::new();
    let total = text_width(0x40000000 | 2 | 4 | 8, Some("abc"), "d", true, Some((0x12, 3)),
        |_| 10, || true, || 5, |w, id, ch| logged.push((w, id, ch)));
    // 4 + 10 + 6 + 1 + (1+3) + 4 = 29; log width = 29 - 14 = 15
    assert_eq!(total, 29);
    assert_eq!(logged, vec![(15, 0x12, 3)]);
}

#[test]
fn float_settings_values() {
    let mut f = [0.0f32; 39];
    float_settings_init(&mut f);
    assert_eq!(f[0x18 / 4], 0.5);
    assert_eq!(f[0x20 / 4], 1.0);
    assert_eq!(f[0x30 / 4], 2.25);
    assert_eq!(f[0x98 / 4], 0.0);
    assert_eq!(f[0x78 / 4], 2.5);
}

#[test]
fn geom_data_construct_defaults() {
    let g = geom_data_construct(289);
    assert_eq!((g.vertex_count, g.rev, g.stream_count, g.data_size), (289, 0, 0, 0));
    assert!(g.streams_null);
}

// ---- m08 ----
use fo3_gamebryo_core::reatk_b1_4c0000b::m08::*;

#[test]
fn forwards_and_locked_process() {
    let mut log = Vec::new();
    forward_to_storage_a(true, 5, |v| log.push(v));
    forward_to_storage_a(false, 6, |v| log.push(v));
    forward_to_storage_b(true, 7, |v| log.push(v));
    assert_eq!(log, vec![5, 7]);
    let mut ev = Vec::new();
    let clog = RefCell::new(Vec::new());
    let mut count = 1;
    locked_process_typed(true, &[Some((1, 9)), Some((2, 8))], 9, &mut count, &mut ev,
        |_| 1, |id| clog.borrow_mut().push(format!("proc:{}", id)));
    assert_eq!(ev, vec!["lock".to_string(), "cas-release".to_string()]);
    assert_eq!(*clog.borrow(), vec!["proc:1".to_string()]);
    let mut ev2 = Vec::new();
    locked_process_typed(false, &[Some((1, 9))], 9, &mut count, &mut ev2, |_| 1, |_| {});
    assert!(ev2.is_empty());
}

#[test]
fn serialize_cell_branches() {
    let cell = CellSer { flags: 1, light_template: None, light_flags: 3, water: 2.5,
        name: "abc".into(), name_len_is_sentinel: false };
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let ok = serialize_cell(&cell, true, &mut ev, |s| log.borrow_mut().push(format!("swap:{}", s)), || Some(4), || true);
    assert!(ok);
    assert_eq!(ev, vec!["init".to_string(), "comp18".to_string(), "wb:41544144:1".to_string(),
        "wblock:4c4c4358:44".to_string(), "result-finish:4".to_string(), "wi:504d544c:0".to_string(), "wi:4d414e4c:3".to_string(),
        "wf:574c4358:2.5".to_string(), "ws:4d414e58:4".to_string(), "comp28-clean".to_string()]);
    assert_eq!(*log.borrow(), vec!["swap:data".to_string(), "swap:data".to_string()]);
    let cell2 = CellSer { flags: 0, light_template: Some(8), light_flags: 0, water: 0.0, name: String::new(), name_len_is_sentinel: false };
    let mut ev = Vec::new();
    serialize_cell(&cell2, false, &mut ev, |s| log.borrow_mut().push(format!("swap:{}", s)), || None, || false);
    assert!(ev.contains(&"wblock:434c4358:12".to_string()));
    assert!(ev.contains(&"wi:504d544c:8".to_string()));
}

#[test]
fn get_node_and_register() {
    assert_eq!(get_node(1, Some(5), 1 << 5, Some(9), |m| m + 1), Some(10));
    assert_eq!(get_node(1, Some(5), 0, Some(9), |m| m + 1), Some(5));
    assert_eq!(get_node(0, Some(5), 1 << 5, Some(9), |m| m + 1), None);
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    register_obj(Some(1), 7, &mut ev, |_| Some((3, 7)), |o| log.borrow_mut().push(format!("remove:{}", o)), |_, _| {});
    assert_eq!(ev, vec!["wait".to_string(), "signal".to_string()]);
    assert_eq!(*log.borrow(), vec!["remove:3".to_string()]);
    let mut ev = Vec::new();
    register_obj(Some(1), 7, &mut ev, |_| Some((3, 8)), |_| {}, |o, k| log.borrow_mut().push(format!("insert:{}:{}", o, k)));
    assert_eq!(*log.borrow(), vec!["remove:3".to_string(), "insert:3:7".to_string()]);
}

#[test]
fn create_obj_and_parse_block() {
    let mut list = vec![None];
    let mut ev = Vec::new();
    let o = create_obj_registered([1.0, 2.0, 3.0, 4.0, 5.0, 6.0], (7, 8), 9.5, 42, &mut list, &mut ev);
    assert_eq!((o.f0c, o.f14, o.i10, o.f1c, o.p30, o.p34), (1.0, 9.5, 0, 6.0, 7, 8));
    assert_eq!(list, vec![Some(42)]);
    let mut out = None;
    assert!(!parse_block(Some(&[1u8; 8]), &mut out));
    assert_eq!(out, None);
    let data: Vec<u8> = (0..20).collect();
    assert!(parse_block(Some(&data), &mut out));
    assert_eq!(out.as_ref().unwrap().0.len(), 16);
    assert_eq!(out.as_ref().unwrap().1.len(), 4);
    assert!(!parse_block(None, &mut out));
}

#[test]
fn locked_scope_and_ensure_cell() {
    let mut ev = Vec::new();
    let mut count = 1;
    locked_scope_call(&mut count, 12, &mut ev);
    assert_eq!(ev, vec!["lock".to_string(), "scope:12".to_string(), "cas-release".to_string()]);
    let mut entry = CellEntry { x: 1, y: 2, cell: None, done: false };
    let mut cs = CellState { flag50: false, flags: 0 };
    let mut ev = Vec::new();
    ensure_cell(&mut entry, &mut cs, &mut ev, |_, _| None, |_, _| Some(9),
        |_| Some(3), |_| 1.0, |_| 2.0, 0x60, true);
    assert!(entry.done && cs.flag50);
    assert_eq!(cs.flags & 2, 2);
    assert_eq!(ev, vec!["cell-init:9".to_string(), "land-load:3".to_string(),
        "land-apply:96".to_string(), "notify:9".to_string()]);
}

#[test]
fn teardown_sequence() {
    let mut d = TeardownData { lists: [Some(1), None, None, None], list1: [Some(2); 4],
        list3: [Some(3); 4], list2: [Some(4), None, None, None], has_list0: true,
        ref94: Some(5), child: Some((6, Some(7))) };
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    teardown(true, false, &mut d, &mut ev, || Some(9), |b| log.borrow_mut().push(format!("free:{}", b)), |i| log.borrow_mut().push(format!("mgr:{}", i)));
    assert_eq!(ev, vec!["drop-ref24".to_string(), "assign:-1:5".to_string(),
        "call0:1".to_string(), "free-list0".to_string(), "sink:7:6".to_string()]);
    assert_eq!(*log.borrow(), vec!["free:4".to_string(), "mgr:1".to_string()]);
    assert!(!d.has_list0);
}

#[test]
fn normalize_weights_picks() {
    let mut ids = [[1, 2, 0, 0, 0, 0], [0; 6], [0; 6], [0; 6]];
    // weights: group0 slot j index0 = 1.0 for all j -> values[0] = 289
    let mut w = vec![vec![vec![0.0f32; 6]; 0x121]; 4];
    for j in 0..0x121 { w[0][j][0] = 1.0; }
    let weights = Some(w);
    let mut ev = Vec::new();
    let mut selected = Vec::new();
    normalize_weights(&mut ids, &weights, &mut ev, |_, _| 289.0, |_, _| {}, |q, b| selected.push((q, b)));
    assert_eq!(selected, vec![(0, 0)]);
    assert_eq!(get_weight(&weights, 0, 5, 0), 1.0);
    assert_eq!(get_weight(&weights, 0, 5, 6), 0.0);
}

// ---- m09 ----
use fo3_gamebryo_core::reatk_b1_4c0000b::m09::*;

#[test]
fn color_out_b_shift1() {
    let out = color_out_b(1, Some(0x00030201), 1 << 1, true, || 0xff000000);
    assert_eq!(out, [0.0, 0.0, 0.0]);
    let out = color_out_b(1, Some(0x00030201), 0, true, || 0);
    assert_eq!(out, [1.0 / 255.0, 2.0 / 255.0, 3.0 / 255.0]);
}

#[test]
fn neighbor_cells_gather() {
    let mut st = NeighborState { last: [0.0; 3] };
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let mut updated = Vec::new();
    update_neighbor_cells(&mut st, Some(([4150.0, 5000.0, 0.0], Some((10, 0, Some(20))))),
        100.0, 4096.0, &mut ev, |_| {}, |a, b| a != b,
        |x, y| { log.borrow_mut().push(format!("get:{}:{}", x, y)); Some(30) },
        |c| updated.push(c));
    assert_eq!(updated, vec![10, 30]);
    assert_eq!(st.last, [4150.0, 5000.0, 0.0]);
    assert_eq!(*log.borrow(), vec!["get:0:1".to_string()]);
    let mut updated2 = Vec::new();
    update_neighbor_cells(&mut st, Some(([4150.0, 5000.0, 0.0], Some((10, 0, Some(20))))),
        100.0, 4096.0, &mut ev, |_| {}, |a, b| a != b, |_, _| None, |c| updated2.push(c));
    assert!(updated2.is_empty());
    let mut updated3 = Vec::new();
    update_neighbor_cells(&mut st, Some(([1.0, 1.0, 0.0], Some((10, 1, None)))),
        100.0, 4096.0, &mut ev, |_| {}, |a, b| a != b, |_, _| None, |c| updated3.push(c));
    assert_eq!(updated3, vec![10]);
}

#[test]
fn gated_value_default1_cases() {
    assert_eq!(gated_value_default1(0, Some(2.0), 0, false, || 9.0), 1.0);
    assert_eq!(gated_value_default1(1, None, 0, false, || 9.0), 1.0);
    assert_eq!(gated_value_default1(1, Some(2.0), 1 << 8, true, || 9.0), 9.0);
    assert_eq!(gated_value_default1(1, Some(2.0), 0, true, || 9.0), 2.0);
}

#[test]
fn refresh_refs_passes() {
    let mut ev = Vec::new();
    let log = RefCell::new(Vec::new());
    let mut count = 1;
    let items = vec![
        Some(RefItem { id: 1, ty: 100, has3d: true, check_a: false, flags: 1 << 11 }),
        Some(RefItem { id: 2, ty: 200, has3d: false, check_a: false, flags: 0 }),
        Some(RefItem { id: 3, ty: 100, has3d: false, check_a: false, flags: 0 }),
    ];
    refresh_refs(&items, (100, 101), false, 7, &mut count, &mut ev, |_| true, |id, x| log.borrow_mut().push(format!("q:{}:{}", id, x)));
    assert_eq!(ev, vec!["lock".to_string(), "clear3d:1:true".to_string(), "cas-release".to_string()]);
    assert_eq!(*log.borrow(), vec!["q:3:7".to_string(), "q:2:7".to_string()]);
}

#[test]
fn remove_matching_slots() {
    let mut slots = vec![Some(1), Some(2), Some(3)];
    let forms = vec![Some(9), Some(8), Some(9)];
    let mut ev = Vec::new();
    remove_matching(Some(9), &mut slots, &forms, &mut ev);
    assert_eq!(slots, vec![None, Some(2), None]);
    assert_eq!(ev, vec!["remove:1".to_string(), "remove:3".to_string()]);
    remove_matching(None, &mut slots, &forms, &mut ev);
    assert_eq!(ev.len(), 2);
}

#[test]
fn apply_flags_from_source_cases() {
    let log = RefCell::new(Vec::new());
    let mut f25 = 0xffu8;
    apply_flags_from_source(&mut f25, 0xc0000000, |v| log.borrow_mut().push(format!("g:{:x}", v)),
        |_| log.borrow_mut().push("a".to_string()), |_| log.borrow_mut().push("b".to_string()), |v| log.borrow_mut().push(format!("n:{:x}", v)));
    assert_eq!(f25, 0);
    assert_eq!(*log.borrow(), vec!["g:c0000000".to_string(), "a".to_string(), "n:80000000".to_string(), "b".to_string(), "n:70000000".to_string()]);
}

#[test]
fn resolve_image_space_paths() {
    assert_eq!(resolve_image_space(0, true, || Some(5), || None, |_| None), Some(5));
    assert_eq!(resolve_image_space(0, true, || None, || Some(6), |_| None), Some(6));
    assert_eq!(resolve_image_space(1, false, || None, || None, |id| if id == 0x160 { Some(7) } else { Some(8) }), Some(7));
    assert_eq!(resolve_image_space(1 | 0x80, false, || None, || None, |id| if id == 0x160 { Some(7) } else { Some(8) }), Some(8));
}

#[test]
fn clear_fades_resets() {
    let (mut cf, mut ce, mut c8, mut d0) = (true, true, 0.0, true);
    let mut fades = vec![FadeSlot { ty: 6, flags: 0x4000 | 3, b4: 1.0, b8: 2.0 },
                         FadeSlot { ty: 5, flags: 0x4000, b4: 1.0, b8: 1.0 }];
    let mut ev = Vec::new();
    let mut count = 1;
    clear_fades(&mut cf, &mut ce, &mut c8, &mut d0, 3.5, &[Some(1), Some(99)], 99, 1, Some(0),
        &mut fades, &mut count, &mut ev, |_| None, |c| Some(c));
    assert!(cf && !ce && !d0);
    assert_eq!(c8, 3.5);
    assert_eq!(fades[0].flags, 3);
    assert_eq!(fades[0].b4, 0.0);
    assert_eq!(fades[1].flags, 0x4000);
}
