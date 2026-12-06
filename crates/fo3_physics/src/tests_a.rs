use crate::measured_a::*;

#[test]
fn lazy_get_creates_once() {
    let mut c = LazyCache { active: true, cached: None };
    let mut reg = Vec::new();
    let (v, created) = lazy_get(&mut c, &mut || 7, &mut |o| reg.push(o));
    assert_eq!((v, created), (7, true));
    assert_eq!(reg, vec![7]);
    let (v2, created2) = lazy_get(&mut c, &mut || 9, &mut |o| reg.push(o));
    assert_eq!((v2, created2), (7, false));
    assert_eq!(reg.len(), 1);
}

#[test]
fn lazy_get_inactive_skips_register() {
    let mut c = LazyCache { active: false, cached: None };
    let mut n = 0;
    let (_, created) = lazy_get(&mut c, &mut || 3, &mut |_| n += 1);
    assert!(created); assert_eq!(n, 0);
}

#[test]
fn spring_rest_ignores_w() {
    let mut l = SpringLink { a_tf: [Vec4::default(); 4], b_tf: [Vec4::default(); 4],
        pivot_a: Vec4::default(), pivot_b: Vec4::default(), rest: 0.0 };
    let x = Vec4 { x: 1.0, y: 2.0, z: 2.0, w: 99.0 };
    let y = Vec4 { x: 0.0, y: 0.0, z: 0.0, w: -5.0 };
    spring_setup(&mut l, &x, &y, &mut |_, p| *p);
    assert_eq!(l.rest, 3.0);
    assert_eq!(l.pivot_a, x);
}

#[test]
fn breakable_bridge_order() {
    let mut ev = Vec::new();
    let r = breakable_new(42, &mut |o| ev.push(o));
    assert_eq!(r, 1);
    assert_eq!(ev, vec![None, Some(42)]);
}

#[test]
fn generic_order_includes_scheme() {
    let ev = std::cell::RefCell::new(Vec::new());
    let r = generic_new(5, 1, &mut |o| ev.borrow_mut().push(format!("b{:?}", o)), &mut |f| ev.borrow_mut().push(format!("s{}", f)));
    assert_eq!(r, 1);
    assert_eq!(ev.into_inner(), vec!["bNone".to_string(), "s1".to_string(), "bSome(5)".to_string()]);
}

#[test]
fn owner330_addrefs_only_when_memory() {
    let mut p = ParentShape { memory: 4, refs: 10 };
    let o = owner330_new(&mut p, 77, 0.25, 0x1000, &mut |_| (3, 9), &mut || {});
    assert_eq!(p.refs, 11);
    assert_eq!((o.refs, o.marker, o.value, o.first, o.second, o.parent_id), (1, 1, 0.25, 3, 9, 77));
    let mut p2 = ParentShape { memory: 0, refs: 10 };
    let _ = owner330_new(&mut p2, 1, 0.0, 0, &mut |_| (0, 0), &mut || {});
    assert_eq!(p2.refs, 10);
}

#[test]
fn ref_assign_releases_old() {
    let mut objs = [RefCounted { live: 1, refs: 2 }, RefCounted { live: 1, refs: 1 }];
    let mut slot = Some(0usize);
    let mut deleted = Vec::new();
    ref_assign(&mut objs, &mut slot, Some(1), &mut |i| deleted.push(i));
    assert_eq!(objs[1].refs, 2);
    assert_eq!(objs[0].refs, 1);
    assert!(deleted.is_empty());
    ref_assign(&mut objs, &mut slot, None, &mut |i| deleted.push(i));
    assert_eq!(objs[1].refs, 1);
    assert_eq!(slot, None);
    // delete at zero
    let mut slot2 = Some(1usize);
    ref_assign(&mut objs, &mut slot2, None, &mut |i| deleted.push(i));
    assert_eq!(objs[1].refs, 0);
    assert_eq!(deleted, vec![1]);
}

#[test]
fn ref_assign_dead_object_not_counted() {
    let mut objs = [RefCounted { live: 0, refs: 5 }];
    let mut slot = None;
    ref_assign(&mut objs, &mut slot, Some(0), &mut |_| panic!("no delete"));
    assert_eq!(objs[0].refs, 5);
    assert_eq!(slot, Some(0));
}

#[test]
fn wheel_defaults() {
    let w = wheel_new();
    assert_eq!((w.limit_min, w.limit_max, w.perp_a_axis, w.perp_b_axis, w.refs), (-0.5, 0.5, 1, 2, 1));
}

#[test]
fn stiff_spring_defaults() {
    assert_eq!(stiff_spring_new(), (1, 0, 3, Vec4::default(), Vec4::default(), 6, 0.0));
}

#[test]
fn solver_step_no_wrap() {
    let stream = [0, 2];
    let mut pos = 0usize;
    let mut recs = [AngleRecord { x: 1.0, y: 2.0, angle: 0.5, unk0c: 0.0 }];
    let mut cur = 0usize;
    let pool: Vec<Vec4> = (0..10).map(|i| Vec4 { x: i as f32, ..Default::default() }).collect();
    let mut count = 0i32;
    let mut seen = Vec::new();
    let info = solver_step(&stream, &mut pos, &mut recs, &mut cur, &pool, &mut count,
        6.283185307179586, &mut |_| -0.25, &mut |i| seen.push(i.out));
    assert_eq!(pos, 1); assert_eq!(cur, 1); assert_eq!(count, 1);
    assert_eq!(info.jacobian.x, 7.0); // pool[index+5] = pool[7], element size 16 bytes (Vec4)
    assert_eq!((info.f0, info.f1, info.scale), (1.0, 2.0, 0.5));
    assert_eq!(recs[0].angle, -0.25); // -0.25 - ... no wrap: angle-out diff small
    assert_eq!(seen, vec![-0.25]);
}

#[test]
fn solver_step_wraps_negative() {
    // out=-3.0 (<0), record angle=+3.0 (>0): angle-out = 6.0 > pi -> out += 2pi
    let stream = [0, 0];
    let mut pos = 0usize;
    let mut recs = [AngleRecord { x: 0.0, y: 0.0, angle: 3.0, unk0c: 0.0 }];
    let mut cur = 0usize;
    let pool = vec![Vec4::default(); 8];
    let mut count = 0i32;
    let info = solver_step(&stream, &mut pos, &mut recs, &mut cur, &pool, &mut count,
        6.283185307179586, &mut |_| -3.0, &mut |_| {});
    let expect = (-3.0f64 + 6.283185307179586f64) as f32;
    assert_eq!(info.out, expect);
    assert_eq!(recs[0].angle, expect);
}

#[test]
fn solver_step_wraps_positive() {
    // out=+3.0 (>0), record angle=-3.0 (<0): out-angle = 6.0 > pi -> out -= 2pi
    let stream = [0, 0];
    let mut pos = 0usize;
    let mut recs = [AngleRecord { x: 0.0, y: 0.0, angle: -3.0, unk0c: 0.0 }];
    let mut cur = 0usize;
    let pool = vec![Vec4::default(); 8];
    let mut count = 0i32;
    let info = solver_step(&stream, &mut pos, &mut recs, &mut cur, &pool, &mut count,
        6.283185307179586, &mut |_| 3.0, &mut |_| {});
    let expect = (3.0f64 - 6.283185307179586f64) as f32;
    assert_eq!(info.out, expect);
}

#[test]
fn float_block_copy() {
    let b = FloatBlock { fields: [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0] };
    let mut out = [0.0; 12];
    b.copy_out(&mut out);
    assert_eq!(out[11], 11.0);
}

#[test]
fn prismatic_defaults() {
    let p = prismatic_new();
    assert_eq!(p.limit_min, -3.40282e38f32);
    assert_eq!(p.limit_max, 3.40282e38f32);
    assert_eq!((p.motor_init_off, p.motor_prev_off, p.angular_axis_count), (0x40, 0x44, 3));
}

#[test]
fn factory_order() {
    let ev = std::cell::RefCell::new(Vec::new());
    let mut counters = (0, 0);
    factory_create(&mut counters, 9, &mut |on| ev.borrow_mut().push(format!("lock{}", on)), &mut |a| ev.borrow_mut().push(format!("init{}", a)));
    assert_eq!(counters, (1, 1));
    assert_eq!(ev.into_inner(), vec!["locktrue".to_string(), "init9".to_string(), "lockfalse".to_string()]);
}

#[test]
fn ensure_init_creates_once() {
    let mut obj = None;
    let mut inits = Vec::new();
    ensure_init(&mut obj, 4, &mut || 55, &mut |o, b| inits.push((o, b)));
    ensure_init(&mut obj, 6, &mut || 66, &mut |o, b| inits.push((o, b)));
    assert_eq!(inits, vec![(55, 4), (55, 6)]);
}

#[test]
fn write_result_writer_sees_unset_record() {
    let mut r = ResultRec::default();
    let mut seen = Vec::new();
    write_result(0x1000, &mut r, &mut |rec| seen.push((rec.data, rec.count)));
    assert_eq!(seen, vec![(0, 0)]);
    assert_eq!((r.data, r.count), (0x100c, 0xc));
}

#[test]
fn packet_build_advances_value_cursor_by_four() {
    let commands = [0, 1];
    let mut pos = 0usize;
    let values = [10.0, 20.0, 0.0, 0.0, 30.0];
    let mut vpos = 0usize;
    let mut st = PacketState { vectors: (0..6).map(|i| Vec4 { x: i as f32, ..Default::default() }).collect(), current: 0 };
    let mut got = Vec::new();
    build_packet(&commands, &mut pos, &values, &mut vpos, &mut st, 3, &mut |p, i| got.push((p.selected.x, p.minimum, p.maximum, i)));
    assert_eq!(vpos, 4);
    assert_eq!(st.current, 1);
    assert_eq!(got, vec![(3.0, 10.0, 20.0, 3)]); // selected = vectors[1+2]
}

#[test]
fn iterate_points_dispatch_index() {
    // mode=0 -> byte at table[offset + 13*32]; offset=0 -> table[416]
    let mut table = vec![0u8; 512];
    table[416] = 7;
    let set = PointSet { points: vec![(1.0, 0.0, 0.0, 2.5), (0.0, 1.0, 0.0, 3.5)] };
    let cols = [Vec4 { x: 1.0, y: 0.0, z: 0.0, w: 0.0 },
                Vec4 { x: 0.0, y: 1.0, z: 0.0, w: 0.0 },
                Vec4 { x: 0.0, y: 0.0, z: 1.0, w: 0.0 }];
    let mut calls = Vec::new();
    iterate_points(&set, &cols, Vec4 { x: 10.0, y: 20.0, z: 30.0, w: 1.0 }, 0, 0, &table,
        &mut |idx, i, w, c3| calls.push((idx, i, w, c3)));
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].0, 7);
    assert_eq!(calls[0].2, 2.5);
    assert_eq!(calls[0].3, Vec4 { x: 11.0, y: 20.0, z: 30.0, w: 1.0 });
    assert_eq!(calls[1].3, Vec4 { x: 10.0, y: 21.0, z: 30.0, w: 1.0 });
}

#[test]
fn point_link_distance_uses_transformed() {
    let mut l = PointLink { a_tf: [Vec4::default(); 4], b_tf: [Vec4::default(); 4],
        local_a: Vec4::default(), local_b: Vec4::default(), distance: 0.0 };
    let a = Vec4 { x: 1.0, ..Default::default() };
    let b = Vec4::default();
    point_link_setup(&mut l, &a, &b, &mut |_, p| Vec4 { x: p.x * 3.0, ..Default::default() });
    assert_eq!(l.local_a, a);
    assert_eq!(l.distance, 3.0);
}
