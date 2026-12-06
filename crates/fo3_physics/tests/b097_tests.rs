//! トレース由来のリテラル期待値テスト。
use fo3_physics::b097_basis::*;
use fo3_physics::b097_constraint::*;
use fo3_physics::b097_constraint2::*;
use fo3_physics::b097_convex::*;
use fo3_physics::b097_cyl::*;
use fo3_physics::b097_misc::*;
use fo3_physics::b097_misc2::*;
use fo3_physics::b097_query::*;
use fo3_physics::b097_raycyl::*;
use fo3_physics::b097_shape1::*;
use fo3_physics::b097_stream::*;
use fo3_physics::b097_transform::*;
use fo3_physics::b097_vec4::V4;

fn v(x: f32, y: f32, z: f32, w: f32) -> V4 {
    V4::new(x, y, z, w)
}

#[test]
fn t0120() {
    let mut w = Writer120::default();
    let idx = f009e0120(&mut w, true, RefObj { size: 2, refs: 5 }, &mut |_| {});
    assert_eq!(idx, 0);
    assert_eq!(w.commands, vec![0xe, 1]);
    assert_eq!(w.shape_vectors[0], v(0.0, 0.0, 0.0, 0.0));
    assert_eq!(w.tracked[0].refs, 6);
    assert_eq!((w.unk04, w.unk08, w.unk0c), (0x40, 1, 3));
}

#[test]
fn t0240() {
    let mut h = Holder240::default();
    let mut a2 = RefObj { size: 0, refs: 3 };
    let idx = f009e0240(&mut h, 7, &mut a2, 42);
    assert_eq!(idx, 0);
    assert_eq!(h.ints, vec![0xf, 7]);
    assert_eq!(a2.refs, 3);
    assert_eq!(h.ptrs, vec![42]);
    assert_eq!((h.unk04, h.unk08, h.unk0c), (0x50, 1, 3));
}

#[test]
fn t0360() {
    let mut s = Storage360::default();
    let idx = f009e0360(&mut s, 9, 2.5);
    assert_eq!(idx, 0);
    assert_eq!(s.commands, vec![20, 9]);
    assert_eq!(s.points[0], v(2.5, 0.0, 0.0, 0.0));
    assert_eq!((s.bytes, s.count, s.headers), (48, 1, 2));
}

#[test]
fn t0500_0590() {
    let mut w = Writer500::default();
    assert_eq!(f009e0500(&mut w, 1.5), 0);
    assert_eq!(w.count, 1);
    assert_eq!(w.ops, vec![0x16]);
    let mut w2 = Writer590::default();
    f009e0590(&mut w2, 3, 4);
    assert_eq!(w2.ops, vec![0x18, 4]);
    assert_eq!(w2.args, vec![3]);
}

#[test]
fn t0630() {
    let mut p = BasisPair::default();
    f009e0630(&mut p, v(0.0, 3.0, 0.0, 0.0), v(4.0, 0.0, 0.0, 0.0), v(0.0, 0.0, 5.0, 0.0), v(0.0, 6.0, 0.0, 0.0));
    assert_eq!(p.first_a, v(0.0, 1.0, 0.0, 0.0));
    assert_eq!(p.first_c, v(15.0, 0.0, 0.0, 0.0));
    assert_eq!(p.second_c, v(0.0, 0.0, 24.0, 0.0));
}

#[test]
fn t09b0_1b50_2850() {
    let t = f009e09b0(-0.25);
    assert_eq!(t.max_angle, 3.14159265);
    assert_eq!(t.tau_factor, 1.0);
    assert_eq!(f009e1b50().0, 3);
    assert_eq!(f009e1b50().1, 5);
    let i = f009e2850(1.0, 2.0);
    assert_eq!(i.unk18, 0.3);
    assert_eq!(i.unk00, 0.05);
    assert!(!i.unk20 && i.unk1c);
}

#[test]
fn t1c10_2090() {
    let clip = f009e1c10_clip(v(0.0, 0.0, 0.0, 2.0), &Aabb { min: v(-5.0, 1.0, 0.0, 0.0), max: v(9e7, 3.0, 0.0, 9e7) });
    assert_eq!(clip.min, v(0.0, 1.0, 0.0, 2.0));
    assert_eq!(clip.max.x, 8388608.0);
    let (_, c2) = f009e2090(v(0.0, 0.0, 0.0, 2.0), 4, v(-1.0, -1.0, -1.0, -1.0), v(1e9, 1e9, 1e9, 1e9));
    assert_eq!(c2.max.x, 8388608.0);
}

#[test]
fn t2a20() {
    let arg = Arg2a20 { r: 0.0, v1: v(2.0, 0.0, 0.0, 0.0), v2: v(-2.0, 0.0, 0.0, 0.0), lim: 0.5 };
    let out = f009e2a20(v(1.0, 0.0, 0.0, 0.0), v(0.0, 0.0, 0.0, 0.0), v(10.0, 10.0, 10.0, 10.0), &arg).unwrap();
    assert_eq!(out.t, 0.5);
    assert_eq!(out.i14, -1);
    assert!(f009e2a20(v(1.0, 0.0, 0.0, 0.0), v(0.0, 0.0, 0.0, 0.0), v(10.0, 10.0, 10.0, 10.0), &Arg2a20 { r: 0.0, v1: v(-2.0, 0.0, 0.0, 0.0), v2: v(2.0, 0.0, 0.0, 0.0), lim: 0.5 }).is_none());
}

#[test]
fn t2c60() {
    let src = vec![Plane { v: v(1.0, 0.0, 0.0, 5.0) }];
    let mut out = vec![Plane::default()];
    f009e2c60(&src, &|_| v(1.0, 0.0, 0.0, 2.0), &mut out);
    assert_eq!(out[0].v.w, -2.0);
}

#[test]
fn t2df0_2ec0() {
    let s = f009e2df0(v(9.0, 9.0, 9.0, 9.0), v(0.0, 0.0, 0.0, 0.0), v(4.0, 6.0, 8.0, 10.0));
    assert_eq!(s.half_extents, v(2.0, 3.0, 4.0, 5.0));
    assert_eq!(s.center, v(2.0, 3.0, 4.0, 5.0));
    let p = f009e2ec0(&[1.0, 2.0, 3.0, 99.0], &[1.0, 0.0, 0.0, 7.0], &[0.0; 4]);
    assert_eq!(p.v0[3], -1.0);
    assert_eq!(p.unk0c, 0x1b);
}

#[test]
fn t34d0_3520() {
    assert_eq!(f009e34d0_index(0, 32, 5), Some((false, 12)));
    assert_eq!(f009e34d0_index(0, 32, 1), None);
    assert_eq!(f009e3520(None), 0);
    assert_eq!(f009e3520(Some(7)), 7);
}

#[test]
fn t3630_37e0() {
    let u = f009e3630(&[Aabb { min: v(0.0, 0.0, 0.0, 0.0), max: v(1.0, 1.0, 1.0, 1.0) }, Aabb { min: v(-1.0, 0.0, 0.0, 0.0), max: v(0.5, 2.0, 0.0, 0.0) }]);
    assert_eq!(u.min.x, -1.0);
    assert_eq!(u.max.y, 2.0);
    let (half, center) = f009e37e0(0.5, &[Aabb { min: v(0.0, 0.0, 0.0, 0.0), max: v(2.0, 2.0, 2.0, 2.0) }], &[], 1e30, -1e30);
    assert_eq!(center, v(1.0, 1.0, 1.0, 1.0));
    assert_eq!(half, v(1.5, 1.5, 1.5, 1.5));
}

#[test]
fn t3b50() {
    let (off, keys, done, mode) = f009e3b50(&[2, 1], 30, 5, 5, &|k, _a, _b| k as i32);
    assert_eq!(off, vec![0, 2]);
    assert_eq!(keys.len(), 3);
    assert!(done);
    assert_eq!(mode, 5);
}

#[test]
fn t4220_43d0() {
    assert!(!f009e4220_flag(v(0.0, 0.0, 0.0, 0.0), v(0.0, 0.0, 0.0, 0.0)));
    assert!(!f009e4220_flag(v(0.0005, 0.0005, 0.0005, 9.0), v(0.0, 0.0, 0.0, 0.0)));
    assert!(f009e4220_flag(v(5.0, 0.0005, 0.0005, 0.0), v(0.0, 0.0, 0.0, 0.0)));
    let mut refs = [0, 0];
    let (ni, _) = f009e43d0(&[true, false], &mut refs, v(0.0, 0.0, 0.0, 0.0), v(0.0, 0.0, 0.0, 0.0));
    assert_eq!(refs, [1, 0]);
    assert!(!ni);
}

#[test]
fn t4a80_4c80() {
    let mut a = [0, 2, 0];
    let mut b = [1];
    assert_eq!(f009e4a80(&mut a, &mut b, 1), 0xf);
    assert_eq!(a, [1, 2, 1]);
    let mut ctr = [0.0; 4];
    let mut ext = [1.0; 4];
    f009e4c80(&mut ctr, &mut ext, [-2.0, -2.0, -2.0, -2.0, 2.0, 2.0, 2.0, 2.0], 0.0);
    assert_eq!(ext, [2.0; 4]);
    assert_eq!(ctr, [0.0; 4]);
}

#[test]
fn t5a70_52e0() {
    assert_eq!(f009e5a70(v(2.0, 4.0, 6.0, 8.0), v(0.0, 0.0, 0.0, 0.0)), v(1.0, 2.0, 3.0, 4.0));
    let (d, p, n) = f009e52e0(v(0.0, 0.0, 0.0, 0.0), v(0.0, 0.0, 2.0, 0.0), &|_| v(1.0, 0.0, 0.0, 0.0));
    assert_eq!(d, v(0.0, 0.0, 1.0, 0.0));
    assert_eq!(n, v(0.0, 1.0, 0.0, 0.0));
    let _ = p;
}

#[test]
fn t5f80() {
    let (mn, mx) = f009e5f80([v(0.0, 0.0, 0.0, 0.0), v(0.0, 0.0, 4.0, 0.0)], 1.0, 0.5, 0.0);
    assert!(mn.x < -1.4 && mx.x > 1.4);
    assert!((mn.z - -0.6).abs() < 1e-6);
}

#[test]
fn t7960() {
    let blocks = vec![Block7960 { x: [1.0, 2.0, 3.0, 4.0], y: [5.0, 6.0, 7.0, 8.0], z: [9.0, 10.0, 11.0, 12.0] }];
    let out = f009e7960(&blocks, 2, 0.25);
    assert_eq!(out.len(), 2);
    assert_eq!(out[1], v(2.0, 6.0, 10.0, 0.25));
}

#[test]
fn t7b60() {
    let blocks = vec![Transposed { x: v(1.0, 0.0, 0.0, 0.0), y: v(0.0, 1.0, 0.0, 0.0), z: v(0.0, 0.0, 1.0, 0.0) }];
    let (out, id) = f009e7b60(&blocks, v(0.0, 1.0, 0.0, 0.0));
    assert_eq!(id, 1);
    assert_eq!(out.y, 1.0);
}

#[test]
fn t8450() {
    let planes = [v(1.0, 0.0, 0.0, 1.0)];
    let hit = f009e8450(&planes, &RayIn { from: v(2.0, 0.0, 0.0, 0.0), to: v(-2.0, 0.0, 0.0, 0.0) }, 1.0);
    assert_eq!(hit.unwrap().1, 0.75);
    assert!(f009e8450(&planes, &RayIn { from: v(2.0, 0.0, 0.0, 0.0), to: v(3.0, 0.0, 0.0, 0.0) }, 1.0).is_none());
}

#[test]
fn t91d0_9c60() {
    let (a, b, c, ok) = f009e91d0([v(1.0, 0.0, 0.0, 0.0), v(0.0, 1.0, 0.0, 0.0), v(0.0, 0.0, -1.0, 0.0)], true);
    assert!(ok);
    assert_eq!(a.x, 1.0);
    assert_eq!(b.y, 1.0);
    assert_eq!(c.z, 1.0);
    let out = f009e9c60([v(1.0, 0.0, 0.0, 0.0), v(0.0, 1.0, 0.0, 0.0)], [v(0.0, 0.0, 0.0, 0.0); 2], 1.0);
    assert_eq!(out[2], v(0.0, 0.0, 1.0, 0.0));
}

#[test]
fn t93b0() {
    let (half, center) = f009e93b0(&[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], 3, [v(1.0, 0.0, 0.0, 0.0), v(0.0, 1.0, 0.0, 0.0), v(0.0, 0.0, 1.0, 0.0)], 1e30, -1e30);
    assert_eq!(half.x, 0.5);
    assert_eq!(center, v(0.5, 0.5, 0.5, 0.0));
}

#[test]
fn tec800_ab50() {
    assert_eq!(f009ec800_should_free(0x8000_0005), None);
    assert_eq!(f009ec800_should_free(5), Some(5));
    let mut pts = [v(0.0, 0.0, 0.0, 0.0), v(10.0, 0.0, 0.0, 0.0)];
    let s = f009eab50(&mut pts, 0, 0.0, &f009eab50_base);
    assert!(s.radius >= 0.0);
}

#[test]
fn ted780_edc20() {
    let out = f009ed780(v(1.0, 0.0, 0.0, 0.0), v(1.0, 0.0, 0.0, 0.0), v(0.0, 1.0, 0.0, 0.0), v(0.0, 0.0, 1.0, 0.0), v(5.0, 6.0, 7.0, 0.0));
    assert_eq!(out, v(6.0, 6.0, 7.0, 0.0));
    assert!(f009edc20(false, &[], 1e30, -1e30).is_none());
    let (c, h) = f009edc20(true, &[[0.0, 0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 2.0]], 1e30, -1e30).unwrap();
    assert_eq!(c, v(1.0, 1.0, 1.0, 1.0));
    assert_eq!(h, v(1.0, 1.0, 1.0, 1.0));
}

#[test]
fn tedf50_eef30() {
    assert_eq!(f009edf50_newcap(3, 10), Some(10));
    assert_eq!(f009edf50_newcap(0x8000_0000 | 20, 10), None);
    let (re, data, flags) = f009eef30_copy(2, &[7, 8, 9]);
    assert!(re);
    assert_eq!(data, vec![7, 8, 9]);
    assert_eq!(flags & 0x3fff_ffff, 3);
}

#[test]
fn tf7bd0_f7dc0() {
    let (n, rem) = f009f7bd0(v(3.0, 0.0, 0.0, 0.0), v(0.0, 0.0, 0.0, 0.0), 5.0, v(1.0, 0.0, 0.0, 0.0));
    assert_eq!(n, v(1.0, 0.0, 0.0, 0.0));
    assert_eq!(rem, 2.0);
    let rhs = f009f7dc0(v(1.0, 0.0, 0.0, 0.0), v(0.0, 0.0, 0.0, 0.0), v(0.0, 0.0, 0.0, 0.0), v(0.0, 0.0, 0.0, 0.0), v(0.0, 0.0, 0.0, 0.0), v(0.0, 0.0, 0.0, 0.0), &|x| x, &|x| x, 2.0);
    assert_eq!(rhs, v(-1.0, 0.0, 0.0, 0.0));
}

#[test]
fn tf90f0_f9370() {
    let mut row = [0.0f32; 12];
    f009f90f0([1.0, 2.0, 3.0, 4.0], 0.5, 2.0, &mut row);
    assert_eq!(row[3], 2.0);
    assert_eq!(row[7], -1.5);
    assert_eq!(row[10], 4.0);
    let (_, _, vm) = f009f9370(v(1.0, 0.0, 0.0, 0.0), &|x| x, &|x| x.neg(), 1.0);
    assert!((vm - 1.0).abs() < 0.001);
}

#[test]
fn tfa730_fc3e0() {
    assert_eq!(f009fa730_key(2, 3), 35);
    let r = f009fa730(0, 0.0, 0, 7, 0, 1.0).unwrap();
    assert_eq!(r.0, 7);
    assert!((r.1 - 1.0000001).abs() < 1e-6);
    assert_eq!(r.2, 3);
    assert_eq!(f009fc3e0_allowed(2.0, 0.5, 0.5, 0.5), 1.0);
    let mut mi = [5.0, 0.5];
    f009fc3e0_clamp(&[0.0, 0.0], &mut mi, 1.0);
    assert_eq!(mi, [1.0, 0.5]);
}

#[test]
fn tfa7a0() {
    let u = f009fa7a0_unwrap(0.0, 7.0, 2.0 * std::f32::consts::PI);
    assert!((u - 2.0 * std::f32::consts::PI).abs() < 0.01);
    assert_eq!(f009fa7a0_motor_in(3.0, 1.0, 0.5), (2.0, 0.5));
    assert!(f009fa7a0_should_update(1.0, 1.0, false));
    assert!(!f009fa7a0_should_update(1.0, 1.0, true));
}

#[test]
fn tf2720_f33f0() {
    let f = f009f2720(None);
    assert!(f.f60 && !f.f61 && f.f63);
    assert_eq!(f.value68, -1.0);
    assert_eq!(f009f2720(Some(false)).f60, false);
    assert!(f009f33f0_ok(1, &|_| -1));
    assert!(!f009f33f0_ok(9, &|_| -1));
    let mut items = vec![(6, 0), (1, 1), (6, 0)];
    let removed = f009f33f0_filter(&mut items);
    assert_eq!(removed.len(), 2);
    assert_eq!(items, vec![(1, 1)]);
}

#[test]
fn tmisc() {
    assert_eq!(f009f3bd0_tag(7), Some(4));
    assert_eq!(f009f3bd0_tag(5), None);
    assert_eq!(f009f3bd0_tag(4), Some(4));
    assert!(f009f3bd0_should_spawn(1, true, 3, true));
    assert!(!f009f3bd0_should_spawn(1, true, 7, true));
    let mut u = 0u8;
    f009f22d0(&mut u, 42);
    assert_eq!(u, 42);
    assert_eq!(f009eceb0(v(1.0, 2.0, 3.0, 4.0), 9.0), v(1.0, 2.0, 3.0, 9.0));
    assert_eq!(f009e1ae0_args(), (0x10, 50));
}

#[test]
fn t0d90_0e20() {
    let mut log = Vec::new();
    assert!(f009e0d90(true, true, &Seam0d90 { v38_self: 1, v38_other: 2 }, &mut log));
    assert_eq!(log.len(), 3);
    let mut log2 = Vec::new();
    assert!(!f009e0d90(true, false, &Seam0d90 { v38_self: 1, v38_other: 2 }, &mut log2));
    assert!(f009e0e20(true, true, &mut Vec::new()));
    assert!(!f009e0e20(false, true, &mut Vec::new()));
}

#[test]
fn t5520() {
    let k = CylConsts { threshold: 0.0, factor: 0.0, bias: 0.0, angle_scale: 0.0, half_step: 0.0 };
    let (out, id) = f009e5520(v(0.0, 0.0, 1.0, 0.0), [v(0.0, 0.0, 0.0, 0.0), v(0.0, 0.0, 2.0, 0.0)], v(1.0, 0.0, 0.0, 0.0), v(0.0, 1.0, 0.0, 0.0), 2.0, &k, &|x| x as i32);
    assert_eq!(id & 0x3f00_0000, 0x3f00_0000);
    let _ = out;
}

#[test]
fn t6e80() {
    let mesh = f009e6e80(v(0.0, 0.0, 0.0, 0.0), v(0.0, 0.0, 2.0, 0.0), 1.0, 1, 2, &|_| v(0.0, 1.0, 0.0, 0.0), &|_, r| r);
    assert_eq!(mesh.vertices.len(), 2 + 2 * 2);
    assert!(!mesh.triangles.is_empty());
}

#[test]
fn tfb4b0_dir() {
    let d = f009fb4b0_dir(v(2.0, 0.0, 0.0, 0.0), v(0.0, 0.0, 0.0, 0.0), v(1.0, 0.0, 0.0, 0.0), false);
    assert_eq!(d, v(1.0, 0.0, 0.0, 0.0));
    let d2 = f009fb4b0_dir(v(0.0, 0.0, 0.0, 0.0), v(0.0, 0.0, 0.0, 0.0), v(1.0, 0.0, 0.0, 0.0), true);
    assert_eq!(d2, v(-1.0, 0.0, 0.0, 0.0));
}
