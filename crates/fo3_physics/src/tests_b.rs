use crate::measured_a::Vec4;
use crate::measured_b::*;

fn v(x: f32, y: f32, z: f32) -> Vec4 { Vec4 { x, y, z, w: 0.0 } }

#[test]
fn ensure_sized_returns_58() {
    let mut o = None;
    assert_eq!(ensure_sized(&mut o, &mut || 4), 0x58);
    assert_eq!(o, Some(4));
    assert_eq!(ensure_sized(&mut o, &mut || 9), 0x58);
    assert_eq!(o, Some(4));
}

#[test]
fn subdivide_emits_three() {
    let mut s = FaceShape { a: v(1.0, 0.0, 0.0), b: v(2.0, 0.0, 0.0), c: v(3.0, 0.0, 0.0),
        d: v(4.0, 0.0, 0.0), e: v(5.0, 0.0, 0.0), f: v(6.0, 0.0, 0.0), triangle_count: 10 };
    let mut out = Vec::new();
    subdivide(&mut s, &mut |t| out.push(*t));
    assert_eq!(out.len(), 3);
    assert_eq!((out[0].a.x, out[0].b.x, out[0].c.x), (1.0, 3.0, 5.0));
    assert_eq!((out[1].a.x, out[1].b.x, out[1].c.x), (2.0, 1.0, 6.0));
    assert_eq!((out[2].a.x, out[2].b.x, out[2].c.x), (3.0, 2.0, 4.0));
    assert_eq!(s.triangle_count, 13);
}

#[test]
fn array_object_defaults() {
    let mut got = Vec::new();
    let r = array_object_new(1.5, 7, &mut |a, b| got.push((a, b)));
    assert_eq!(r, (0, 0, 0x80000000));
    assert_eq!(got, vec![(1.5, 7)]);
}

#[test]
fn dispatch_negated_branches() {
    let src = BigBlock { q: v(1.0, 2.0, 3.0), ..Default::default() };
    let mut calls = Vec::new();
    dispatch_negated(10, 20, &src, 3, 0, 0xAA, 0.5, &mut |x, y, buf, b, a| {
        calls.push((x, y, buf.q.x, b.e, a.map(|r| r.e)));
    });
    assert_eq!(calls, vec![(20, 10, -1.0, 3, None)]);
    let mut calls2 = Vec::new();
    dispatch_negated(10, 20, &src, 3, 8, 0xAA, 0.5, &mut |x, y, buf, b, a| {
        calls2.push((x, y, buf.q.w, b.e, a.map(|r| r.e)));
    });
    assert_eq!(calls2, vec![(20, 10, -0.0, 3, Some(8))]);
}

#[test]
fn copy_construct_realloc_path() {
    let src = CopySrc { base_float: 2.0, base_int: 5, f20: [1.0, 2.0, 3.0, 4.0], unk08: 9,
        unk14: 1, elems50: vec![10, 11], elems58: vec![12], shorts: vec![7, 8, 9],
        shorts_count: 3, flag6c: 4 };
    let ev = std::cell::RefCell::new(Vec::new());
    let dst = copy_construct(&src, 0x40000001, vec![0], &mut |_, _| {},
        &mut |e| ev.borrow_mut().push(e), &mut |e| ev.borrow_mut().push(e),
        &mut |bytes| ev.borrow_mut().push(bytes), &mut |bytes| vec![0i16; (bytes / 2) as usize],
        &mut || ev.borrow_mut().push(999));
    assert_eq!(ev.into_inner(), vec![10, 11, 12, 2, 999]); // cap_flags 0x40000001 has 0x80000000 clear -> free(cap*2=2)
    assert_eq!(dst.shorts, vec![7, 8, 9]);
    assert_eq!(dst.cap_flags, 0x40000003);
    assert_eq!(dst.hdr1, (0, 0, 0x80000000));
}

#[test]
fn copy_construct_no_realloc_when_flagged() {
    let src = CopySrc { base_float: 0.0, base_int: 0, f20: [0.0; 4], unk08: 0, unk14: 0,
        elems50: vec![], elems58: vec![], shorts: vec![5], shorts_count: 1, flag6c: 0 };
    let mut freed = 0;
    let dst = copy_construct(&src, 0x80000000, vec![0], &mut |_, _| {},
        &mut |_| {}, &mut |_| {}, &mut |_| freed += 1,
        &mut |_| vec![0i16; 1], &mut || {});
    assert_eq!(freed, 0); // capacity 0 < 1 but 0x80000000 set: alloc still happens, free skipped
    assert_eq!(dst.shorts, vec![5]);
    assert_eq!(dst.cap_flags, 1); // (old & 0x40000000) | count: the 0x80000000 bit is NOT preserved by canon
}

#[test]
fn capsule_transform_identity() {
    let cols = [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0), v(10.0, 20.0, 30.0)];
    let verts = [v(1.0, 1.0, 1.0), v(2.0, 2.0, 2.0)];
    let mut seen = Vec::new();
    let r = capsule_capsule(&cols, &verts, 0.5, &cols, &verts, 0.25, 0.1,
        &mut |a, ra, b, rb, t| { seen.push((a[0], a[1], ra, rb, t)); 42 });
    assert_eq!(r, 42);
    assert_eq!(seen[0].0, v(11.0, 21.0, 31.0));
    assert_eq!(seen[0].1, v(12.0, 22.0, 32.0));
    assert_eq!(seen[0].0.w, 0.0);
}

#[test]
fn collection_forward_order() {
    let agents = [(5u32, 50u32), (6, 60), (7, 70)];
    let mut order = Vec::new();
    let mut marks = Vec::new();
    collection_process(&agents, 3, &mut || 1, &mut |k| k * 10,
        &mut |a, s, k, _m| order.push((a, s, k)), &mut |m| marks.push(m));
    assert_eq!(order, vec![(50, 50, 5), (60, 60, 6), (70, 70, 7)]);
    assert_eq!(marks, vec![0, 1]);
}

#[test]
fn dir_owner_normalises_with_w() {
    let d = Vec4 { x: 0.0, y: 0.0, z: 0.0, w: 2.0 };
    let o = dir_owner_new(0x10, &d, 1.0, 2.0, &mut || {});
    assert_eq!(o.dir.w, 1.0);
    assert_eq!(o.active, 1);
    let z = dir_owner_new(0x10, &Vec4::default(), 0.0, 0.0, &mut || {});
    assert_eq!(z.dir, Vec4::default());
}

#[test]
fn multi_sphere_keys_count_down() {
    let motion = MotionState { cols: [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)],
        pos: v(100.0, 0.0, 0.0), center0: Vec4::default(), center1: Vec4::default() };
    let spheres = [Vec4 { x: 1.0, y: 0.0, z: 0.0, w: 0.5 }, Vec4 { x: 0.0, y: 2.0, z: 0.0, w: 0.25 }];
    let entries = [(1i32, 9u32), (0, 8)];
    let mut got = Vec::new();
    multi_sphere_process(&motion, &spheres, &entries, &mut |ms, r, key, child| {
        got.push((ms.pos, r, key, child));
    });
    assert_eq!(got.len(), 2);
    assert_eq!(got[0].0, v(100.0, 2.0, 0.0));
    assert_eq!((got[0].1, got[0].2, got[0].3), (0.25, 1, 9));
    assert_eq!((got[1].1, got[1].2, got[1].3), (0.5, 0, 8));
}

#[test]
fn block50_copy() {
    let b = FloatBlock50 { fields: [12.0; 12] };
    let mut out = [0.0; 12];
    b.copy_out(&mut out);
    assert_eq!(out, [12.0; 12]);
}

#[test]
fn points_collide_counts() {
    let cols = [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0), Vec4::default()];
    let pts = [v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(2.0, 0.0, 0.0)];
    let mut n = 0;
    points_collide(&cols, &pts, 1.0, &cols, &pts, 2.0, 3, 0.5, 4, 5,
        &mut |a, ra, b, rb, p3, f, p4, p5| { n += 1; assert_eq!((a.len(), b.len()), (2, 3));
            assert_eq!((ra, rb, p3, f, p4, p5), (1.0, 2.0, 3, 0.5, 4, 5)); });
    assert_eq!(n, 1);
}

#[test]
fn build_quad_trace() {
    let stream = [0, 3];
    let mut pos = 0usize;
    let values = [Vec4 { x: 8.0, ..Default::default() }];
    let mut vpos = 0usize;
    let rows: Vec<Vec4> = (0..8).map(|i| Vec4 { x: i as f32, w: i as f32 * 0.5, ..Default::default() }).collect();
    let mut index = 4i32;
    let mut got = Vec::new();
    build_quad(&stream, &mut pos, &values, &mut vpos, &rows, &mut index, &mut |q| got.push(*q));
    assert_eq!(got[0].b.x, 5.0); // rows[3+2]
    assert_eq!(got[0].a.x, -1.0); // rows[0]-rows[1]
    assert_eq!(got[0].a.w, -0.5);
    assert_eq!(got[0].f_c, 8.0);
    assert_eq!(got[0].p_d_index, 4);
    assert_eq!(index, 5);
}

#[test]
fn gated_create_gates() {
    let mut alloc = |_: i32, _: i32| NodeRec::default();
    let mut init = |_: &mut NodeRec, _: i32, _: i32, _: i32| {};
    assert!(gated_create(1, 0, (1, 2), [0.0; 6], 0, &mut alloc, &mut init).is_none());
    assert!(gated_create(2, 1, (1, 2), [0.0; 6], 0, &mut alloc, &mut init).is_none());
    let n = gated_create(2, 0, (1, 2), [1.0, 2.0, 3.0, 4.0, 5.0, 6.0], 7, &mut alloc, &mut init).unwrap();
    assert_eq!(n.unk04, 0x40);
    assert_eq!(n.floats[5], 6.0);
}

#[test]
fn hk_arr_assign_grows() {
    let mut dst = HkArr { data: vec![], cap_flags: 0x80000000 };
    let src = HkArr { data: vec![1, 2, 3], cap_flags: 3 };
    let mut freed = 0;
    dst.assign(&src, &mut |_| freed += 1, &mut |bytes| vec![0; bytes / 4]);
    assert_eq!(freed, 0);
    assert_eq!(dst.data, vec![1, 2, 3]);
    assert_eq!(dst.cap_flags, 3); // (old & 0x40000000) | size = 0 | 3
}

#[test]
fn triple_new_fields() {
    let mut got = Vec::new();
    let r = triple_new(1, 2, 3, &mut |a, b| got.push((a, b)));
    assert_eq!(r, (3, (0, 0, 0x80000000)));
    assert_eq!(got, vec![(1, 2)]);
}

#[test]
fn add_pair_gates_and_index() {
    let mut table = vec![0u8; 32 * 32];
    table[2 * 32 + 3] = 9;
    let mut arr = PairArr { pairs: vec![], cap_flags: 0 };
    let mut grows = 0;
    let ok = add_pair(&mut arr, 2, 3, 77, true, &table, &mut || 0, &mut || grows += 1,
        &mut |idx| idx as i32 + 100);
    assert!(ok);
    assert_eq!(grows, 1); // size 0 == capacity 0 -> grow before push
    assert_eq!(arr.pairs, vec![(109, 77)]);
    let mut arr2 = PairArr { pairs: vec![], cap_flags: 4 };
    assert!(!add_pair(&mut arr2, 2, 3, 1, false, &table, &mut || 0, &mut || {}, &mut |_| 0));
    assert!(!add_pair(&mut arr2, 2, 3, 1, true, &table, &mut || 1, &mut || {}, &mut |_| 0));
}
