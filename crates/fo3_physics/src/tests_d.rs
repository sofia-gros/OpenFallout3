use crate::measured_a::Vec4;
use crate::measured_d::*;
use crate::measured_f::*;

fn v(x: f32, y: f32, z: f32) -> Vec4 { Vec4 { x, y, z, w: 0.0 } }
fn ident() -> [Vec4; 4] { [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0), Vec4::default()] }

#[test]
fn perpendicular_picks_smallest() {
    // v=(1,2,3): a=(1,2,3); a1<a0 false; a2<a0 false -> ok1=1, ok2=2: out[1]=v[2]=3, out[2]=-v[1]=-2
    assert_eq!(perpendicular(&v(1.0, 2.0, 3.0)), v(0.0, 3.0, -2.0));
    // v=(3,1,2): a1=1<a0=3 -> ok1=0, min=1, a0=1; a2=2<1 false -> out[0]=v[2]=2, out[2]=-v[0]=-3
    assert_eq!(perpendicular(&v(3.0, 1.0, 2.0)), v(2.0, 0.0, -3.0));
    // v=(2,3,1): a1<a0 false; a2=1<a0=2 -> ok2=min=0, min=2: out[1]=v[0]=2, out[0]=-v[1]=-3
    assert_eq!(perpendicular(&v(2.0, 3.0, 1.0)), v(-3.0, 2.0, 0.0));
}

#[test]
fn box_box_growth_and_check() {
    let mut marks = Vec::new();
    let mut adds = 0;
    box_box_penetrations(&v(1.0, 2.0, 3.0), 0.5, &v(4.0, 5.0, 6.0), 0.25, 0.1, true,
        &mut |m| marks.push(m),
        &mut |ra, rb| { assert_eq!(ra.x, 1.5); assert_eq!(rb.w, 0.25); }, // half w is 0 in the input: rb.w = 0 + radius
        &mut |tol| { assert_eq!(tol.y, 0.1); 0 },
        &mut || adds += 1);
    assert_eq!(marks, vec![0, 1]);
    assert_eq!(adds, 1);
}

#[test]
fn sphere_sphere_hit_and_miss() {
    let mut marks = Vec::new();
    let c = sphere_sphere(&v(1.0, 0.0, 0.0), &v(0.0, 0.0, 0.0), 0.5, 0.5, 0.5,
        &v(1.0, 0.0, 0.0), &mut |m| marks.push(m)).unwrap();
    // vec=(1,0,0), distSq=1 < (1.5)^2; inv=1; normal=(1,0,0,w=1*vec.w=0); dist=1
    // position = posB + normal*0.5 = (0.5,0,0); normal.w = 1 - 1 = 0
    assert_eq!(c.position, v(0.5, 0.0, 0.0));
    assert_eq!(c.normal.w, 0.0);
    assert_eq!(marks, vec![0, 1]);
    let miss = sphere_sphere(&v(10.0, 0.0, 0.0), &v(0.0, 0.0, 0.0), 0.5, 0.5, 0.0,
        &v(1.0, 0.0, 0.0), &mut |_| {});
    assert!(miss.is_none());
}

#[test]
fn sphere_sphere_zero_distance() {
    let c = sphere_sphere(&v(0.0, 0.0, 0.0), &v(0.0, 0.0, 0.0), 1.0, 2.0, 0.5,
        &v(1.0, 0.0, 0.0), &mut |_| {}).unwrap();
    assert_eq!(c.normal.x, 1.0);
    assert_eq!(c.position, v(2.0, 0.0, 0.0)); // posB + (1,0,0)*rB(2)
    assert_eq!(c.normal.w, -3.0); // 0 - (1+2)
}

#[test]
fn sep_normal_picks_nearer() {
    let pts = [Contact { normal: Vec4 { w: 2.0, x: 9.0, ..Default::default() }, ..Default::default() },
               Contact { normal: Vec4 { w: 1.0, x: 8.0, ..Default::default() }, ..Default::default() },
               Contact::default()];
    let n = capsule_triangle_sep_normal(&ident(), &[v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0)],
        &ident(), &[v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0)], 0.5, 0.5,
        &mut |_, _, _, _, tol| { assert_eq!(tol, 3.40282e38f32); pts });
    assert_eq!(n.x, 8.0);
}

#[test]
fn capsule_tri_closest_tolerance_gate() {
    let pts = [Contact { normal: Vec4 { w: 0.3, ..Default::default() }, ..Default::default() },
               Contact { normal: Vec4 { w: 0.4, ..Default::default() }, ..Default::default() },
               Contact::default()];
    let hit = capsule_triangle_closest(&ident(), &[v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0)],
        &ident(), &[v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0)], 0.5, 0.5, 0.35,
        &mut |_, _, _, _, _| pts);
    assert!(hit.is_some());
    let miss = capsule_triangle_closest(&ident(), &[v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0)],
        &ident(), &[v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0)], 0.5, 0.5, 0.25,
        &mut |_, _, _, _, _| pts);
    assert!(miss.is_none());
}

#[test]
fn prismatic_world_identity() {
    let ident3 = [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)];
    let (fa, pa, _fb, _pb) = prismatic_world(&ident3, &ident3, &v(7.0, 8.0, 9.0), &v(0.0, 0.0, 2.0),
        &mut |_, p| *p);
    assert_eq!(fa[0], v(0.0, 0.0, 1.0));
    // perpendicular of (0,0,1): a=(0,0,1): a1=0<a0=0 false; a2=1<0 false -> out[1]=v[2]=1, out[2]=-v[1]=0 -> (0,1,0)
    assert_eq!(fa[1], v(0.0, 1.0, 0.0));
    assert_eq!(fa[2], v(-1.0, 0.0, 0.0)); // cross((0,0,1),(0,1,0)) = (0*0-1*1, 1*0-0*0, 0*1-0*0)
    assert_eq!(pa, v(7.0, 8.0, 9.0));
}

#[test]
fn phantom_grows_aabb_and_casts_reverse() {
    let mut order = Vec::new();
    let out = phantom_cast(&v(0.0, 0.0, 0.0), &v(-2.0, 3.0, 0.0), 0.4, 0.1, 1e-7,
        &[10, 20, 30],
        &mut |tol| { assert_eq!(tol, 0.3); (v(-1.0, -1.0, -1.0), v(1.0, 1.0, 1.0)) },
        &mut |_, _| {},
        &mut |d, _, _| order.push(d));
    assert_eq!(out.aabb_min, v(-3.0, -1.0, -1.0));
    assert_eq!(out.aabb_max, v(1.0, 4.0, 1.0));
    assert_eq!(order, vec![30, 20, 10]);
    assert!((out.path_len - 13.0f32.sqrt()).abs() < 1e-6);
}

#[test]
fn wheel_body_space_frames() {
    let f = wheel_body_space(&v(1.0, 0.0, 0.0), &v(2.0, 0.0, 0.0),
        &v(0.0, 2.0, 0.0), &v(0.0, 4.0, 0.0), &v(0.0, 0.0, 5.0), &v(3.0, 0.0, 0.0));
    assert_eq!(f.susp_b[0], v(0.0, 0.0, 5.0)); // not normalised
    assert_eq!(f.initial_axle_b, v(0.0, 1.0, 0.0));
    assert_eq!(f.initial_steering_b, v(1.0, 0.0, 0.0));
    // steer_b cross = cross((0,1,0),(1,0,0)) = (1*0-0*0, 0*1-0*0, 0*0-1*1) = (0,0,-1)
    assert_eq!(f.steer_b[2], v(0.0, 0.0, -1.0));
}

#[test]
fn breakable_breaks_and_zeroes() {
    let mut st = BreakableState { broken: false, callback_request: 0xff,
        saved_lin_a: Vec4::default(), saved_lin_b: Vec4::default(),
        saved_ang_a: Vec4::default(), saved_ang_b: Vec4::default(),
        lin_a: v(10.0, 0.0, 0.0), lin_b: Vec4::default(), ang_a: Vec4::default(), ang_b: Vec4::default() };
    let mut impulses = [3.0f32, 4.0];
    let mut notes = Vec::new();
    breakable_check(&mut impulses, 2.0, &mut st, true, true, true, &mut |m, r| notes.push((m, r)));
    // sum = 9+16 = 25 > 4 -> broken; magnitude 5; f = 2 * 1/5 = 0.4
    // lin_a = saved(0) + (10-0)*0.4 = 4
    assert!(st.broken);
    assert_eq!(st.callback_request, 0xfb);
    assert_eq!(notes, vec![(5.0, true)]);
    assert_eq!(st.lin_a.x, 4.0);
    assert_eq!(impulses, [0.0, 0.0]);
}

#[test]
fn breakable_under_limit_keeps_state() {
    let mut st = BreakableState { broken: false, callback_request: 0xff,
        saved_lin_a: Vec4::default(), saved_lin_b: Vec4::default(),
        saved_ang_a: Vec4::default(), saved_ang_b: Vec4::default(),
        lin_a: Vec4::default(), lin_b: Vec4::default(), ang_a: Vec4::default(), ang_b: Vec4::default() };
    let mut impulses = [1.0f32];
    breakable_check(&mut impulses, 2.0, &mut st, true, false, false, &mut |_, _| panic!("no notify"));
    assert!(!st.broken);
    assert_eq!(impulses, [0.0]); // zeroed regardless
}

#[test]
fn sphere_capsule_hit_and_zero_edge() {
    let hit = sphere_capsule(&v(0.0, 1.0, 0.0), &ident(),
        &[v(0.0, 0.0, 0.0), v(2.0, 0.0, 0.0)], 0.5, 0.5, 0.1,
        &mut |p, a, _b| Vec4 { x: p.x, y: a.y, z: p.z, w: 0.0 }).unwrap();
    // point on edge (0,0,0); amb=(0,1,0); dist 1 < (1.1)^2? distSq=1 < 1.21 yes
    // normal (0,1,0); position = posA + n*(0.5-1) = (0, 0.5, 0); dist field = 1 - 1 = 0
    assert_eq!(hit.position, v(0.0, 0.5, 0.0));
    assert_eq!(hit.normal.w, 0.0);
    let miss = sphere_capsule(&v(0.0, 5.0, 0.0), &ident(),
        &[v(0.0, 0.0, 0.0), v(2.0, 0.0, 0.0)], 0.5, 0.5, 0.1,
        &mut |p, a, _b| Vec4 { x: p.x, y: a.y, z: p.z, w: 0.0 });
    assert!(miss.is_none());
}

#[test]
fn bv_flow_creates_agent_lazily() {
    let mut st = BvState { agent: None };
    let mut marks = Vec::new();
    let mut runs = Vec::new();
    bv_penetrations(&mut st, 11, 22, &mut |m| marks.push(m),
        &mut |shape, key| { assert_eq!((shape, key), (11, 0xffffffff)); true },
        &mut |shape| { assert_eq!(shape, 22); 99 },
        &mut |agent, shape| runs.push((agent, shape)));
    assert_eq!(marks, vec![0, 1, 2]);
    assert_eq!(runs, vec![(99, 22)]);
    // second call: probe fails -> no run
    bv_penetrations(&mut st, 11, 22, &mut |_| {}, &mut |_, _| false,
        &mut |_| panic!("no create"), &mut |a, s| runs.push((a, s)));
    assert_eq!(runs.len(), 1);
}

#[test]
fn multi_sphere_points_no_break() {
    let cols = ident();
    let tri = [v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0)];
    let spheres = vec![Vec4 { w: 0.5, ..Default::default() }, Vec4 { w: 0.5, ..Default::default() }];
    let mut adds = 0;
    multi_sphere_triangle_points(&cols, &tri, &cols, &spheres, 0.5, 0.1,
        &mut |_, _| (v(0.0, 0.0, 1.0), 0.2), &mut |_| adds += 1);
    assert_eq!(adds, 2); // both spheres qualify, no break
}

#[test]
fn id_process_hit_then_miss_removes() {
    let cols = ident();
    let tri = [v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0)];
    let spheres = vec![Vec4 { w: 0.5, ..Default::default() }];
    let mut st = IdState { ids: vec![-1] };
    let mut commits = Vec::new();
    let mut removed = Vec::new();
    multi_sphere_triangle_process(&cols, &tri, &cols, &spheres, 0.5, 0.1, &mut st,
        &mut |_, _| (v(0.0, 0.0, 1.0), 0.2), &mut |_| {}, &mut |_| 42,
        &mut |id| commits.push(id), &mut || panic!("no abort"), &mut |id| removed.push(id));
    assert_eq!(st.ids, vec![42]);
    assert_eq!(commits, vec![42]);
    multi_sphere_triangle_process(&cols, &tri, &cols, &spheres, 0.5, 0.1, &mut st,
        &mut |_, _| (v(0.0, 0.0, 1.0), 9.0), &mut |_| panic!("no reserve on miss"),
        &mut |_| panic!("no add"), &mut |_| {}, &mut || {}, &mut |id| removed.push(id));
    assert_eq!(st.ids, vec![-1]);
    assert_eq!(removed, vec![42]);
}

#[test]
fn sphere_box_process_reserve_before_test() {
    let mut id = -1i32;
    let ev = std::cell::RefCell::new(Vec::new());
    sphere_box_process(&mut id, &mut |m| ev.borrow_mut().push(m), &mut || ev.borrow_mut().push(9),
        &mut || true, &mut || 7, &mut |_| ev.borrow_mut().push(3), &mut || ev.borrow_mut().push(4), &mut |_| ev.borrow_mut().push(5));
    assert_eq!(id, 7);
    assert_eq!(ev.into_inner(), vec![0, 9, 3, 1]);
}

#[test]
fn interpret_basic_flow() {
    let input = InterpInput { rot_a: [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)],
        rot_b: [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)],
        trans_a: Vec4::default(), trans_b: Vec4::default(), factor_bits: 1.0f32.to_bits() };
    // commands: [5, 1, 22, 23, 0]; data: [axis vec (2,0,0), scale vec x=3]
    let commands = [5, 1, 22, 23, 0];
    let data = [v(2.0, 0.0, 0.0), Vec4 { x: 3.0, ..Default::default() }];
    let (st, factor) = interpret(&commands, &data, &[], &input,
        &mut |_, _| panic!("no basis"), &mut |_| panic!("no basis tf"),
        &mut |_, _, _, _| panic!("no handler"), &mut |_, _, _| panic!("no modifier"));
    assert_eq!(st.axes[1], v(2.0, 0.0, 0.0));
    // case 22: factor 1.0*3 = 3.0; case 23: restore original bits = 1.0
    assert_eq!(f32::from_bits(factor), 1.0);
}

#[test]
fn interpret_case22_without_restore() {
    let input = InterpInput { rot_a: [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)],
        rot_b: [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)],
        trans_a: Vec4::default(), trans_b: Vec4::default(), factor_bits: 2.0f32.to_bits() };
    let commands = [22, 0];
    let data = [Vec4 { x: 3.0, ..Default::default() }];
    let (_st, factor) = interpret(&commands, &data, &[], &input,
        &mut |_, _| {}, &mut |_| {}, &mut |_, _, _, _| {}, &mut |_, _, _| {});
    assert_eq!(f32::from_bits(factor), 6.0);
}
