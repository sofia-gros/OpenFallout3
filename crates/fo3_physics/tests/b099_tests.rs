use fo3_physics::b099_accessors::*;
use fo3_physics::b099_complex::*;
use fo3_physics::b099_dispatch::*;
use fo3_physics::b099_numeric::*;
use fo3_physics::b099_partial::*;

#[test]
fn held_offsets() {
    assert_eq!(va_0078bd80(), 128);
    assert_eq!(va_00a66f40(), 96);
    assert_eq!(va_00a66f50(), 112);
    assert_eq!(va_00a6b1b0(), 96);
    assert_eq!(va_00a6b1c0(1000), 1000 + 0x70);
    assert_eq!(va_00a6b1e0(), 0x90);
    let mut o = OffsetObj::default();
    o.at_80 = 77; assert_eq!(va_00ad3d70(&o), 77);
    o.field_0c = 5; va_00a68e20(&mut o); assert_eq!(o.field_0c, 0);
    o.at_90 = 1.5; assert_eq!(va_00a6ab90(&o), 1.5);
    o.at_94 = 2.5; assert_eq!(va_00a6aba0(&o), 2.5);
    o.value_f = 3.5; assert_eq!(va_00a6abb0(&o), 3.5);
    o.at_9c = 9; assert_eq!(va_00a6abc0(&o), 9);
    assert_eq!(va_00df8920(&o), 3.5);
    let mut t = Target04::default(); va_00a77a30(4.25, &mut t); assert_eq!(t.field04, 4.25);
    va_00def530(1.25, &mut t); assert_eq!(t.field04, 1.25);
}

#[test]
fn quad_and_stats() {
    let mut o = OffsetObj::default();
    o.at_60 = 1; o.at_64 = 2; o.at_68 = 3; o.at_6c = 4;
    assert_eq!(get_quad16(&o), Quad16 { x: 1, y: 2, z: 3, w: 4 });
    o.stats = [10, 20, 30, 40];
    let mut out = [0; 4]; copy_stats_to(&o, &mut out); assert_eq!(out, [10, 20, 30, 40]);
    o.vec80 = [5, 6, 7, 8];
    copy_vec4_to_buffer(&o, &mut out); assert_eq!(out, [5, 6, 7, 8]);
    o.at_70 = Vec4f { x: 1.0, y: 2.0, z: 3.0, w: 4.0 };
    assert_eq!(get_vec4_at70(&o).z, 3.0);
}

#[test]
fn setters_and_pairs() {
    let mut p = TargetPairF::default(); va_00a77a40(1.0, 2.0, &mut p); assert_eq!((p.unk00, p.unk04), (1.0, 2.0));
    va_00def540(3.0, 4.0, &mut p); assert_eq!((p.unk00, p.unk04), (3.0, 4.0));
    let mut v = Vec4f::default(); set_vec4(1.0, 2.0, 3.0, 4.0, &mut v); assert_eq!((v.x, v.y, v.z, v.w), (1.0, 2.0, 3.0, 4.0));
    let mut x = 0; va_00df30a0(&mut x, 42); assert_eq!(x, 42);
    let mut t0 = Target00::default(); va_00df30b0(&mut t0, 7); assert_eq!(t0.unk00, 7);
    va_00df30c0(&mut t0, 8); assert_eq!(t0.unk00, 8);
    let mut dst = [Pair2::default(); 4]; let src = Pair2 { a: 3, b: 4 };
    copy_pair_at_index(&mut dst, 2, &src); assert_eq!(dst[2], src);
    copy_pair_to_index(&mut dst, 1, &src); assert_eq!(dst[1], src);
    let mut d4 = [[0.0; 4]; 3]; va_00df30f0(&mut d4, 1, &[1.0, 2.0, 3.0, 4.0]); assert_eq!(d4[1], [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(va_00df3110_ctor().array_length, 0);
    assert_eq!(va_00df2740([9.0, 8.0, 7.0, 6.0]), [9.0, 8.0, 7.0, 6.0]);
}

#[test]
fn ctors() {
    let o = va_00de1210_ctor(); assert_eq!(o.vec60, Vec4f::default());
    let o = va_00de5450_ctor(); assert_eq!(o.item_count, 0);
    let o = va_00de4a80_ctor(0x1234);
    assert_eq!(o.field06, 1); assert_eq!(o.field50, 5);
    assert_eq!(o.block10[0], 1.0); assert_eq!(o.block20[1], 1.0); assert_eq!(o.block30[2], 1.0);
    assert_eq!(o.vtable, 0x1234); assert_eq!(o.block40, [0.0; 4]);
    let o = va_00deefd0_ctor(0x55);
    assert_eq!(o.translation_type, 3); assert_eq!(o.pulley_type, 0x14); assert_eq!(o.leverage, 1.0);
    let mut called = 0; { let mut c = |v: i32| { called = v; }; let o = va_00dfc850_ctor(3, &mut c); assert_eq!(o.at_168, 0x8000_0000u32 as i32); } assert_eq!(called, 3);
    let o = Obj7210 { inner14: 2 }; let mut out = 0i8; va_00df7210(&o, &mut out); assert_eq!(out, 1);
}

#[test]
fn nan_check() {
    let mut v = [1.0f32; 12]; let mut r = 9u8;
    has_no_nan_or_inf(&v, &mut r); assert_eq!(r, 1);
    v[5] = f32::INFINITY; has_no_nan_or_inf(&v, &mut r); assert_eq!(r, 0);
    v[5] = f32::NAN; has_no_nan_or_inf(&v, &mut r); assert_eq!(r, 0);
}

#[test]
fn jacobian() {
    let mut a = JacBlock::default(); let mut b = JacBlock::default();
    for r in a.rows.iter_mut() { *r = JacRow { x: 9.0, y: 9.0, z: 9.0 }; }
    for r in b.rows.iter_mut() { *r = JacRow { x: 9.0, y: 9.0, z: 9.0 }; }
    reset_jacobian_rows(&0x3f, true, &mut a, &mut b);
    assert_eq!(a.rows[3].x, 1.0); assert_eq!(a.rows[4].y, 1.0); assert_eq!(a.rows[5].z, 1.0);
    assert_eq!(a.rows[0].x, 0.0); assert_eq!(b.rows[0].x, 0.0); assert_eq!(b.rows[3].x, 0.0);
    assert_eq!(b.rows[3].y, 0.0); assert_eq!(b.rows[4].y, 0.0); // B はゼロ化のみで対角 1 を置かない
    reset_jacobian_rows(&0, true, &mut a, &mut b);
    assert_eq!(a.rows[3].x, 1.0);
}

#[test]
fn hash_and_write_float() {
    // state=0: t = 0x3039 & 0x7fffffff = 12345
    assert_eq!(va_00df9ae0(0, 1.0), 12345.0);
    assert_eq!(va_00df9ae0(0, 0.5), 6172.5);
    let mut out = [0.0; 3];
    write_float_to_vector(2.0, 6.0, &mut out, &mut || 1.0);
    assert_eq!(out, [12.0, 12.0, 12.0]); // (1+2)*(6-2)=12
}

#[test]
fn nearest() {
    let e = [NearEntry { distance: 5.0 }, NearEntry { distance: 3.0 }, NearEntry { distance: 4.0 }, NearEntry { distance: 1.0 }];
    assert_eq!(get_nearest_entry(&e), 3);
    let e2 = [NearEntry { distance: 1.0 }, NearEntry { distance: 3.0 }];
    assert_eq!(get_nearest_entry(&e2), 0);
}

#[test]
fn transpose() {
    let m: [f32; 16] = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0];
    let mut d = [0.0; 16]; copy_transposed_matrix(&mut d, &m);
    assert_eq!(d, [0.0, 4.0, 8.0, 12.0, 1.0, 5.0, 9.0, 13.0, 2.0, 6.0, 10.0, 14.0, 3.0, 7.0, 11.0, 15.0]);
}

#[test]
fn edges_mask() {
    let mut edges = [Edge::default(); 2];
    // d = [-1, 1, 1]: prev=2→i=0: d2*d0 <=0 かつ != で mask|=4, t2 = 1/(1-(-1))=0.5; i=1: d0*d1<=0 で mask|=1, t0=-1/(-1-1)=0.5 → mask 5
    let mask = va_00de9bd0(&[-1.0, 1.0, 1.0], &mut edges, 1.0, &mut |r: f32| r.clamp(0.0, 1.0));
    assert_eq!(mask, 5);
    assert_eq!(edges[0], Edge { axis: 2, t: 0.5 });
    assert_eq!(edges[1], Edge { axis: 0, t: 0.5 });
    let mask2 = va_00de9bd0(&[1.0, 1.0, 1.0], &mut edges, 1.0, &mut |r: f32| r);
    assert_eq!(mask2, 0);
}

#[test]
fn bit3250() {
    // 手計算トレース: arg=0 → eax は 8→12→14、最終減算 0、+2 で 16
    assert_eq!(va_00df3250(0), 16);
    // arg=0x8000 → 各段シフト量 0、ecx=2、edx2=2、eax=-2、+2 で 0
    assert_eq!(va_00df3250(0x8000), 0);
}

#[test]
fn pair3330() {
    let mut out = [Pair8::default(); 2];
    let src: Vec<Vec16> = (0..6).map(|i| Vec16 { u: [i, i + 1, i + 2, i + 3] }).collect();
    let mut dst = [[0u32; 4]; 8];
    let r = va_00df3330(&mut out, &src, &mut dst, 1, 2, 3);
    assert_eq!(r, 4);
    assert_eq!(out[1].key, 2); assert_eq!(out[1].array_length, 3);
    assert_eq!(dst[2], [2, 3, 4, 5]); assert_eq!(dst[4], [4, 5, 6, 7]);
}

#[test]
fn dispatch_guards() {
    let mut log: Vec<i32> = Vec::new();
    va_00df6440(None, 5, &mut |h, v| log.push(h + v));
    assert!(log.is_empty());
    va_00df6440(Some(10), 5, &mut |h, v| log.push(h + v));
    assert_eq!(log, [15]);
    va_00dfc770(Some(1), 2, &mut |h, v| log.push(h + v));
    call_method_on_both_helpers(Some(100), 7, &mut |h, v| log.push(h + v));
    assert_eq!(log, [15, 3, 107, 111]);
    let mut order: Vec<i32> = Vec::new();
    va_00dfb490(40, &mut |id| order.push(id));
    assert_eq!(order, [44, 40]);
    va_00dfbc70(40, &mut |id| order.push(id));
    assert_eq!(order, [44, 40, 44]);
}

#[test]
fn refcount_and_flags() {
    let mut c = 1; let mut destroyed = false;
    let r = va_00df7a90(3, &mut c, &mut || destroyed = true);
    assert_eq!(r, 1); assert_eq!(c, 0); assert!(destroyed);
    let mut c2 = 2; let mut d2 = false;
    va_00df7a90(9, &mut c2, &mut || d2 = true);
    assert_eq!(c2, 2); assert!(!d2);
    let mut o = Obj553b0 { unk08: 0 };
    let seq = std::cell::RefCell::new(Vec::new());
    va_004553b0(&mut o, &mut || seq.borrow_mut().push(1), Some(&mut |v: i32| seq.borrow_mut().push(2 + v)), None);
    assert_eq!(*seq.borrow(), [1, 2]); assert_eq!(o.unk08, 0x4000);
}

#[test]
fn buffers() {
    let mut freed: Vec<usize> = Vec::new();
    let mut b = BufferBac0 { word04: 9, data: 3, flags: 2 };
    va_00dfbac0(&mut b, &mut |_, n| freed.push(n));
    assert_eq!(freed, [4]); assert_eq!(b.flags, 0x8000_0000); assert_eq!(b.word04, 0);
    let mut b2 = BufferBac0 { word04: 9, data: 3, flags: 0x8000_0002 };
    va_00dfbac0(&mut b2, &mut |_, n| freed.push(n));
    assert_eq!(freed.len(), 1);
}

#[test]
fn registry_and_copyfields() {
    let mut reg = Registry { pairs: Vec::new() };
    va_00de30a0(&mut reg, 100, 7);
    va_00de30a0(&mut reg, 200, 7);
    va_00de30a0(&mut reg, 300, 8);
    assert_eq!(reg.pairs, [(7, 100), (8, 300)]);
    let mut src = [0u8; 0x44]; let mut dst = [0u8; 0x44];
    src[0x14..0x18].copy_from_slice(&42i32.to_le_bytes());
    copy_fields(&src, &mut dst);
    assert_eq!(i32::from_le_bytes(dst[0x14..0x18].try_into().unwrap()), 42);
}

#[test]
fn bnd_split() {
    let src: Vec<BndEntry> = vec![
        BndEntry { minimum: [0, 0, 0], maximum: [2, 2, 2] },
        BndEntry { minimum: [10, 0, 0], maximum: [12, 2, 2] },
    ];
    let mut dest = vec![BndEntry::default(); 2];
    let mut split = BndSplit::default();
    let r = va_00df33b0(&src, &mut dest, 0, 2, &mut split, [0, 0, 0], [12, 2, 2]);
    assert_eq!(r, 0); assert_eq!(split.axis, 0); assert_eq!(split.middle, 1);
    assert_eq!(dest[0].minimum[0], 0); assert_eq!(dest[1].minimum[0], 10);
    assert_eq!(split.left_maximum, 2); assert_eq!(split.right_minimum, 10);
}

#[test]
fn advance() {
    let mut src = AdvanceSrc { words: [0; 32], kind: 0, unk20: 3, unk24: 0, unk28: 5, unk30: 9 };
    for i in 0..32 { src.words[i] = i as i32; }
    let mut dst = [0i32; 32];
    let r = copy_and_advance(&mut src, &mut dst);
    assert_eq!(r, 1); assert_eq!(dst[31], 31); assert_eq!(dst[10], 3);
    assert_eq!(src.unk28, 2); assert_eq!(src.unk24, 240);
}

#[test]
fn profiled() {
    let mut buf = ProfBuf { records: Vec::new(), capacity: 4 };
    let mut tick = 100u32;
    profiled_call(&mut buf, "Begin", &mut || { tick += 1; tick }, &mut || {}, &mut || {});
    assert_eq!(buf.records.len(), 2);
    assert_eq!(buf.records[0].0, "Begin"); assert_eq!(buf.records[1].0, "Et");
}

#[test]
fn rel_velocity() {
    let n = Vec4f { x: 1.0, y: 0.0, z: 0.0, w: 0.0 };
    let r = va_00df2510(&mut || Vec4f { x: 5.0, y: 0.0, z: 0.0, w: 0.0 }, &mut || Vec4f { x: 2.0, y: 0.0, z: 0.0, w: 0.0 }, &n);
    assert_eq!(r, 3.0);
}
