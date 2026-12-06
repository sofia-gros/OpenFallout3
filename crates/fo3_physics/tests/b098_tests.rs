use fo3_physics::b098_dispatch::*;
use fo3_physics::b098_vecmath::*;

#[test]
fn t81430() {
    let src = Src81430 { u04: 3.0, u08: 5.0, u54: 2.0, u5c: 7.0, u10c: 11.0, u110: 13.0, u11c: 17.0, u120: 19.0 };
    let pair = Pair81430 { u08: 23.0, u0c: 29.0 };
    let mut d = Dst81430::default();
    f00981430(&mut d, &src, &pair);
    assert_eq!(d.u00, 11.0); assert_eq!(d.u04, 187.0); assert_eq!(d.u08, 13.0);
    assert_eq!(d.u18, 323.0); assert_eq!(d.u1c, 26.0); assert_eq!(d.u24, 91.0);
    assert_eq!(d.u40, 3.0); assert_eq!(d.u44, 5.0); assert_eq!(d.u0c, 23.0); assert_eq!(d.u10, 29.0);
}
#[test]
fn t90a90() {
    assert_eq!(f00990a90(10, 20, 30), 1);
    assert_eq!(f00990a90(30, 20, 10), 1);
    assert_eq!(f00990a90(30, 20, 40), 0);
    assert_eq!(f00990a90(0, 20, 0), 2);
}
#[test]
fn t90de0() {
    let o = Obj90de0 { u40: 1.0, u44: 2.0, u48: 3.0, u4c: 4.0, u60: 2.0, u64: 4.0, u68: 1.0 };
    let (mut a, mut b) = ([0.0; 4], [0.0; 4]);
    f00990de0(&o, &mut a, &mut b);
    assert_eq!(a, [-1.0, -2.0, -3.0, -4.0]);
    assert_eq!(b[0], 32766.0 - 1.0); assert_eq!(b[1], 16383.0 - 2.0);
    assert_eq!(b[2], 65532.0 - 3.0); assert_eq!(b[3], 65532.0 - 4.0);
}
#[test]
fn t_diag() {
    let mut m = M3::default(); f0099d4a0(4.0, &mut m);
    assert_eq!((m.c0.x, m.c1.y, m.c2.z), (0.25, 0.25, 0.25));
    let mut m2 = M3::default(); f0099e370(3.0, &mut m2);
    assert_eq!((m2.c0.x, m2.c1.y, m2.c2.z), (3.0, 3.0, 3.0));
    let mut m3 = M3::default(); diag_recip3(2.0, 4.0, 5.0, &mut m3);
    assert_eq!((m3.c0.x, m3.c1.y, m3.c2.z), (0.5, 0.25, 0.2));
}
#[test]
fn t_d650_daa0() {
    let mut out = [9.0; 12]; f0099d650(7.0, &mut out);
    assert_eq!(out[0], 7.0); assert_eq!(out[5], 7.0); assert_eq!(out[10], 7.0); assert_eq!(out[1], 0.0);
    let mut o2 = [9.0; 12]; f0099daa0(1.0, 2.0, 3.0, &mut o2);
    assert_eq!((o2[0], o2[5], o2[10]), (1.0, 2.0, 3.0));
}
#[test]
fn t_impulse() {
    // com 原点、imp=(0,0,?) で外積が単純になるケース: rel=(1,0,0), imp=(0,1,0) -> cross=(0,0,1)
    let mut b = BodyImpulse { lin_vel: V4::default(), ang_vel: V4::default(), com: V4::default(), inv_inertia: V4::new(1.0, 1.0, 1.0, 0.5) };
    apply_impulse(&mut b, &V4::new(0.0, 2.0, 0.0, 0.0), &V4::new(1.0, 0.0, 0.0, 0.0));
    assert_eq!(b.lin_vel.y, 1.0); // invMass 0.5 * 2
    assert_eq!(b.ang_vel.z, 2.0); // cross((1,0,0),(0,2,0))=(0,0,2), inv_inertia.z=1
}
#[test]
fn t_d7d0_d830() {
    let mut acc = [1.0, 1.0, 1.0, 1.0];
    f0099d7d0(&[2.0, 3.0, 4.0, 5.0], &[10.0, 10.0, 10.0, 10.0], &mut acc);
    assert_eq!(acc, [21.0, 31.0, 41.0, 51.0]);
    let mut acc2 = [0.0; 4];
    f0099d830(3.0, 2.0, &[1.0, 2.0, 3.0, 4.0], &mut acc2);
    assert_eq!(acc2, [6.0, 12.0, 18.0, 24.0]);
}
#[test]
fn t_dca0() {
    let mut out = V4::default();
    f0099dca0(2.0, 3.0, &V4::new(1.0, 1.0, 1.0, 1.0), &mut out);
    assert_eq!(out, V4::new(6.0, 6.0, 6.0, 6.0));
}
#[test]
fn t_d9c0_da40() {
    let mut m = M3 { c0: V4::new(9.0, 9.0, 9.0, 9.0), c1: V4::new(9.0, 9.0, 9.0, 9.0), c2: V4::new(9.0, 9.0, 9.0, 9.0) };
    f0099d9c0(2.0, 4.0, 5.0, &mut m);
    assert_eq!((m.c0.x, m.c1.y, m.c2.z), (0.5, 0.25, 0.2)); assert_eq!(m.c0.y, 0.0);
    let mut vals = [0.0; 11]; vals[0] = 2.0; vals[5] = 4.0; vals[10] = 5.0;
    assert_eq!(f0099da40(&vals, 9.0), [0.5, 0.25, 0.2, 9.0]);
}
#[test]
fn t_fea0() {
    // rows[3] が加算項、w はビットパターンで上書きされる
    let rows = vec![V4::new(1.0, 2.0, 3.0, 4.0), V4::new(5.0, 6.0, 7.0, 8.0), V4::default(), V4::new(10.0, 20.0, 30.0, 40.0)];
    let index = vec![0usize, 1];
    let scale = vec![0.5f32, 0.0];
    let src = [0u16, 1];
    let mut dst = [V4::default(); 2];
    f0099fea0(&src, &index, &rows, &scale, &mut dst);
    assert_eq!(dst[0].x, 6.0); assert_eq!(dst[0].y, 12.0);
    assert_eq!(dst[0].w, f32::from_bits(0x3f00_0000));
    assert_eq!(dst[1].x, 5.0); assert_eq!(dst[1].w, f32::from_bits(1 | 0x3f00_0000));
}
#[test]
fn t_dispatch_reverse() {
    let listeners: Vec<Option<i32>> = vec![Some(1), None, Some(3)];
    let mut order = Vec::new();
    let mut timers = Vec::new();
    let mut cleaned = false;
    dispatch_reverse(&listeners, &mut |t| timers.push(t.to_string()), "tag", &mut |v| order.push(*v), &mut || cleaned = true);
    assert_eq!(order, vec![3, 1]); assert!(cleaned); assert_eq!(timers.len(), 4);
}
#[test]
fn t_dispatch_clear_field() {
    let listeners: Vec<Option<i32>> = vec![Some(7)];
    let mut f = 99; let mut got = Vec::new();
    dispatch_contact_clear_field(&listeners, &mut f, &mut |_| {}, &mut |v| got.push(*v), &mut || {});
    assert_eq!(f, 0); assert_eq!(got, vec![7]);
}
#[test]
fn t_85e20() {
    let mut pairs = vec![(1, 2), (3, 4), (1, 2)];
    let mut seam_calls = Vec::new();
    f00985e20(&mut pairs, 1, 2, &mut |a, b| seam_calls.push((a, b)));
    assert_eq!(pairs, vec![(3, 4), (1, 2)]); assert_eq!(seam_calls, vec![(1, 2)]);
}
#[test]
fn t_87bc0_81750_81190() {
    let mut out = Vec::new(); f00987bc0(&[0xff, 5, 0xff, 9], &mut out);
    assert_eq!(out, vec![1u16, 3]);
    let mut vals = Vec::new(); f00981750(0, &mut |v| vals.push(v)); f00981750(3, &mut |v| vals.push(v));
    assert_eq!(vals, vec![0, 2]);
    let calls = std::cell::RefCell::new(Vec::new());
    f00981190(true, 42, &mut |v| calls.borrow_mut().push(v), &mut || calls.borrow_mut().push(-1));
    assert!(calls.borrow().is_empty());
    f00981190(false, 42, &mut |v| calls.borrow_mut().push(v), &mut || calls.borrow_mut().push(-1));
    assert_eq!(*calls.borrow(), vec![42, -1]);
}
#[test]
fn t_81680() {
    let val = |id: i32| -> f32 { [10.0, 1.0, 20.0, 2.0][id as usize] };
    assert!(f00981680((0, 1), (2, 3), &val)); // va=10 < vc=20
    assert!(!f00981680((2, 3), (0, 1), &val)); // va=20 > vc=10
    // 同値時: vb < vd で決まる (id0=10,id1=1 を左右に使う)
    assert!(f00981680((0, 1), (0, 3), &val)); // va==vc=10, vb=1 < vd=2
}
#[test]
fn t_query_build() {
    let q = build_query(&QueryInput { pos: V4::new(1.0, 2.0, 3.0, 4.0), flag: true, data: 77 }, Some((100, 200)), 5);
    assert_eq!(q.count, 1); assert_eq!(q.stride, 0x10); assert_eq!(q.linked14, 100); assert_eq!(q.linked10, 200); assert_eq!(q.user, 5);
    let q2 = build_query(&QueryInput { pos: V4::default(), flag: false, data: 0 }, Some((100, 200)), 0);
    assert_eq!(q2.linked10, 0);
}
#[test]
fn t_contact_record() {
    let r = build_contact_record(9, 11, 13, 17, 19);
    assert_eq!(r.flags, 0xffff); assert_eq!(r.first_contact, 11); assert_eq!(r.second_contact, 13); assert_eq!(r.owner, 9);
}
#[test]
fn t_caa0() {
    let mut entries = vec![
        EntryCaa0 { a: 50, b: 1, a_type: 3, a_id: 100, b_id: 101, sub: 7 },
        EntryCaa0 { a: 2, b: 50, a_type: 7, a_id: 102, b_id: 103, sub: 8 },
        EntryCaa0 { a: 3, b: 4, a_type: 1, a_id: 104, b_id: 105, sub: 9 },
    ];
    let mut removed = Vec::new();
    f0098caa0(&mut entries, 50, &mut |id, sub| removed.push((id, sub)));
    assert_eq!(removed, vec![(100, 7), (103, 8)]);
    assert_eq!(entries.len(), 1); assert_eq!(entries[0].a_id, 104);
}
#[test]
fn t_scaled_apply() {
    let mut got = Vec::new();
    scaled_apply(2.0, &V4::new(1.0, 2.0, 3.0, 4.0), &mut |v| got.push(*v));
    assert_eq!(got, vec![V4::new(2.0, 4.0, 6.0, 8.0)]);
}
