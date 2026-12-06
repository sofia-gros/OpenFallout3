//! B134 trace expectations. Every expected value below was derived from the
//! canon computation trace alone, before the implementation was written.

use fo3_gamebryo_core::b134_geo::*;
use fo3_gamebryo_core::b134_misc::*;
use fo3_gamebryo_core::b134_misc2::*;
use fo3_gamebryo_core::b134_wrap::*;

fn p(x: f32, y: f32, z: f32) -> Point3 {
    Point3 { x, y, z }
}

// ---- 00aa10c0 sphere-vs-box: returns 2 (inside), 1 (edge), 0 (outside)
#[test]
fn sphere_box_test_traces() {
    let b = SphereBox { center: p(0.0, 0.0, 0.0), extents: p(1.0, 1.0, 1.0) };
    // sphere centre at box centre, radius 0.5: |0| - (1-0.5) <= 0 and |0| - (1+0.5) <= 0 -> s stays true -> 2
    assert_eq!(b.test(&Bound { center: p(0.0, 0.0, 0.0), radius: 0.5 }), 2);
    // centre at x=1.4, radius 0.5: s: 1.4-(1-0.5)=0.9 > 0 -> s=false; eb: 1.4-(1+0.5)<=0 -> eb=true -> 1
    assert_eq!(b.test(&Bound { center: p(1.4, 0.0, 0.0), radius: 0.5 }), 1);
    // centre at x=3.0: eb: 3.0-1.5 > 0 -> both false -> 0
    assert_eq!(b.test(&Bound { center: p(3.0, 0.0, 0.0), radius: 0.5 }), 0);
}

// ---- 00aa0c60 corner box: out[i] = center +/- a +/- b +/- c in trace order
#[test]
fn corner_box_traces() {
    let cb = CornerBox { center: p(10.0, 0.0, 0.0), ex: p(1.0, 0.0, 0.0), ey: p(0.0, 2.0, 0.0), ez: p(0.0, 0.0, 3.0) };
    // axis scale seam values 2,3,4 -> a=(2,0,0) b=(0,6,0) c=(0,0,12)
    let out = cb.corners(2.0, 3.0, 4.0);
    assert_eq!(out[0], p(12.0, 6.0, 12.0));
    assert_eq!(out[1], p(12.0, 6.0, -12.0));
    assert_eq!(out[2], p(12.0, -6.0, 12.0));
    assert_eq!(out[3], p(12.0, -6.0, -12.0));
    assert_eq!(out[4], p(8.0, 6.0, 12.0));
    assert_eq!(out[7], p(8.0, -6.0, -12.0));
}

// ---- 00aa14b0 centred point bounds: all three |diff|-extent <= 0.01 (note z uses <=, x/y use !(>))
#[test]
fn centered_point_bounds_traces() {
    let b = CenteredBounds { center: p(0.0, 0.0, 0.0), extent: p(1.0, 1.0, 1.0) };
    assert!(b.contains(p(1.005, 0.0, 0.0)));
    assert!(!b.contains(p(1.02, 0.0, 0.0)));
    assert!(b.contains(p(0.0, 0.0, 1.01)));
    assert!(!b.contains(p(0.0, 0.0, 1.02)));
}

// ---- 00aad780 sphere vs sphere: d - (r_self - r_other) <= 0 -> 2; d - (r_other + r_self) <= 0 -> 1; else 0
#[test]
fn sphere_sphere_traces() {
    let a = SphereShape { center: p(0.0, 0.0, 0.0), radius: 5.0 };
    let inside = SphereShape { center: p(1.0, 0.0, 0.0), radius: 1.0 };
    assert_eq!(a.classify(&inside), 2); // d=1, 1-(5-1)<=0
    let overlap = SphereShape { center: p(5.5, 0.0, 0.0), radius: 1.0 };
    assert_eq!(a.classify(&overlap), 1); // 5.5-4>0, 5.5-6<=0
    let apart = SphereShape { center: p(9.0, 0.0, 0.0), radius: 1.0 };
    assert_eq!(a.classify(&apart), 0);
}

// ---- 00aad8f0 sphere vs plane set: plane passes only when t >= r (and t > -r)
#[test]
fn sphere_plane_set_traces() {
    let sph = SphereShape { center: p(0.0, 0.0, 3.0), radius: 1.0 };
    let mut planes = [Plane { nx: 0.0, ny: 0.0, nz: 1.0, d: 0.0 }; 6];
    planes[0] = Plane { nx: 0.0, ny: 0.0, nz: 1.0, d: 0.0 }; // t = 3 >= 1 -> ok
    let ps = PlaneSet { planes, mask: 1 };
    assert!(sph.test_plane_set(&ps));
    planes[0] = Plane { nx: 0.0, ny: 0.0, nz: 1.0, d: 2.5 }; // t = 0.5, not >= 1 -> false
    let ps = PlaneSet { planes, mask: 1 };
    assert!(!sph.test_plane_set(&ps));
    // inactive planes are skipped entirely
    let ps = PlaneSet { planes, mask: 0 };
    assert!(sph.test_plane_set(&ps));
}

// ---- 00aa2ea0 / 00aa4990 / small integer helpers
#[test]
fn integer_helper_traces() {
    assert_eq!(hash_bucket(0x1_0000_0007u64, 4), 3); // (7 % 4) after u32 truncation: 7%4=3
    assert_eq!(hash_bucket(10, 3), 1);
    assert_eq!(settings_index(0x1200_0000_0034_0000i64), 0x12 + 0x34 * 4);
    let mut dst = 0i64;
    store_i64(42, &mut dst);
    assert_eq!(dst, 42);
    assert_eq!(ge_i64(5, 5), 1);
    assert_eq!(ge_i64(4, 5), 0);
    assert!(pair_eq(1, 2, 1, 2));
    assert!(!pair_eq(1, 2, 1, 3));
}

// ---- interlocked counters: increment returns new value semantics via fetch_add
#[test]
fn counter_traces() {
    let c = CountedState::default();
    c.increment();
    c.increment();
    assert_eq!(c.value(), 2);
    c.decrement();
    assert_eq!(c.value(), 1);
}

// ---- 00aac080 polygon signed area * 0.5
#[test]
fn polygon_area_traces() {
    let poly = Polygon2 { points: vec![[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]] };
    assert_eq!(poly.area(), 4.0);
    let mut flat = Polygon3 { points: vec![p(1.0, 2.0, 9.0), p(3.0, 4.0, 8.0)] };
    flat.flatten_z();
    assert_eq!(flat.points[0].z, 0.0);
    assert_eq!(flat.points[1].z, 0.0);
}

// ---- 00aac5f0 reverse in place
#[test]
fn reverse_traces() {
    let mut a = vec![1, 2, 3, 4, 5];
    reverse_in_place(&mut a);
    assert_eq!(a, vec![5, 4, 3, 2, 1]);
}

// ---- 00aac1f0 point in triangle (all three cross terms <= 0)
#[test]
fn point_in_triangle_traces() {
    // A=(0,0) B=(4,0) C=(0,4) in (m_00, m_04) pairs; winding chosen so interior gives <= 0 terms
    let tri = Triangle2 { pts: [[0.0, 0.0], [0.0, 4.0], [4.0, 0.0]] };
    assert!(tri.contains(1.0, 1.0));
    assert!(!tri.contains(3.0, 3.0));
}

// ---- 00ab00a0 angle normalisation with period seam = 3600 (angle stored *1000 as u16 after wrap)
#[test]
fn angle_wrap_traces() {
    let mut s = AngleValue { value: 0 };
    s.set_from_angle(370.0, 360.0);
    assert_eq!(s.value, 10000); // wraps to 10.0 -> *1000
    s.set_from_angle(-10.0, 360.0);
    assert_eq!(s.value, 350000u32 as u16); // 350.0*1000 truncated to u16 per trace cast
}

// ---- 00aa73e0 section name: after last ':' if present, else "MAIN", cap 0x40 buffer semantics
#[test]
fn section_name_traces() {
    assert_eq!(section_name(Some("a:b:SEC")), "b:SEC"); // strchr = first ':'
    assert_eq!(section_name(Some("plain")), "plain");
    assert_eq!(section_name(None), "MAIN");
}

// ---- 00aa7420 key: up to ':' in setting name
#[test]
fn key_name_traces() {
    assert_eq!(key_name(Some("Key:rest")), "Key");
    assert_eq!(key_name(Some("Solo")), "Solo");
    assert_eq!(key_name(None), "");
}

// ---- 00ab8130 ptr-array resize: shrink clears tail and decrements effective size
#[test]
fn ptr_array_resize_traces() {
    let mut a: PtrArray<u32> = PtrArray::new(vec![5, 0, 7, 9], 4, 4, 3);
    a.resize(2);
    assert_eq!(a.size, 2);
    assert_eq!(a.effective_size, 1); // only element 7 (index 2) was non-zero in the dropped tail
    assert_eq!(a.base, vec![5, 0]);
    a.resize(4);
    assert_eq!(a.base, vec![5, 0, 0, 0]);
    assert_eq!(a.max_size, 4);
}

// ---- 00ab8300 compaction: removes zero entries preserving order
#[test]
fn ptr_array_compact_traces() {
    let mut a: PtrArray<u32> = PtrArray::new(vec![5, 0, 7, 0, 9], 5, 5, 3);
    a.compact();
    assert_eq!(a.base, vec![5, 7, 9]);
    assert_eq!(a.size, 3);
    assert_eq!(a.max_size, 3);
}

// ---- 00abd420 / 00ab0270 set-at with used-count bookkeeping (empty sentinel = 0)
#[test]
fn set_at_traces() {
    let mut a: SetAtArray<u32> = SetAtArray::new(vec![0, 0, 0], 3, 0);
    a.set_at(1, 9);
    assert_eq!(a.used, 1);
    a.set_at(1, 0);
    assert_eq!(a.used, 0);
    a.set_at(5, 3); // grows size to 6
    assert_eq!(a.size, 6);
    assert_eq!(a.used, 1);
}

// ---- 00aa7b30 tree container walk: method result 2 breaks, 1 clears the flag bit
#[test]
fn tree_walk_traces() {
    let mut c = FlagContainer { flags: 0b111111, entries: [10, 20, 30, 40, 50, 60] };
    let mut seen = Vec::new();
    let done = tree_walk(&mut c, &mut |e: &i32| {
        seen.push(*e);
        if *e == 20 { 1 } else { 0 }
    });
    assert!(done); // loop completed all 6 slots
    assert_eq!(seen, vec![10, 20, 30, 40, 50, 60]);
    assert_eq!(c.flags & 0b000010, 0); // bit for entry 20 cleared
}

// ---- 00aae7d0 linear search
#[test]
fn find_index_traces() {
    let s = IntSearch { items: vec![7, 8, 9] };
    assert_eq!(s.find(8), 1);
    assert_eq!(s.find(3), -1);
}

// ---- 00ab8f60 point integration step
#[test]
fn integrate_point_traces() {
    let mut d = IntegrateData { a: vec![IntegratePair { v: p(1.0, 1.0, 1.0) }], b: vec![p(10.0, 10.0, 10.0)] };
    let k = Integrator { v: p(1.0, 2.0, 3.0), s: 2.0 };
    k.step(&mut d, 0);
    assert_eq!(d.a[0].v, p(2.0, 3.0, 4.0));
    assert_eq!(d.b[0], p(8.0, 6.0, 4.0)); // b -= v*s
}

// ---- 00aa7ab0 block copy honours overlap direction
#[test]
fn block_copy_traces() {
    let mut log: Vec<(usize, usize)> = Vec::new();
    copy_blocks(2, 5, 3, &mut |d, s| log.push((d, s)));
    assert_eq!(log, vec![(2, 5), (3, 6), (4, 7)]); // dst < src: forward
    let mut log2: Vec<(usize, usize)> = Vec::new();
    copy_blocks(5, 2, 3, &mut |d, s| log2.push((d, s)));
    assert_eq!(log2, vec![(7, 4), (6, 3), (5, 2)]); // dst > src: backward
}

// ---- wrappers: 00aa2820/00aa2840 fire callback only when the pool call returns true
#[test]
fn pool_callback_traces() {
    let mut fired = 0;
    pool_callback(true, Some(&mut || fired += 1));
    assert_eq!(fired, 1);
    let mut fired2 = 0;
    pool_callback(false, Some(&mut || fired2 += 1));
    assert_eq!(fired2, 0);
}

// ---- 00aa9b90 string storage: replaces contents, clears when None
#[test]
fn string_store_traces() {
    let mut s = OwnedText { text: None };
    s.assign(Some("hello"));
    assert_eq!(s.text.as_deref(), Some("hello"));
    s.assign(None);
    assert_eq!(s.text, None);
}

// ---- 00aaa910 particle drift step: pos += k * ((d - u14) * f18) per element, counted from the tail
#[test]
fn drift_step_traces() {
    let mut parts = vec![
        DriftParticle { pos: 1.0, u14: 0.5 },
        DriftParticle { pos: 2.0, u14: 0.0 },
    ];
    drift_step(&mut parts, 1.5, 2.0, 3.0);
    // element order of processing is tail-first but each element is independent:
    // p0: 1.0 + 3.0 * ((1.5-0.5)*2.0) = 7.0 ; p1: 2.0 + 3.0 * ((1.5-0.0)*2.0) = 11.0
    assert_eq!(parts[0].pos, 7.0);
    assert_eq!(parts[1].pos, 11.0);
}

// ---- 00aad3a0 / 00aad3d0 value stack push/pop-index bookkeeping
#[test]
fn value_stack_traces() {
    let mut st = ValueStack { stack: [0; 8], depth: 0, current: 5, counter: 0, restored: 0, saved: [0; 8] };
    st.push(9);
    assert_eq!(st.stack[0], 5);
    assert_eq!(st.depth, 1);
    assert_eq!(st.current, 9);
}
