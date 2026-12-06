use crate::measured_a::Vec4;
use crate::measured_c::*;
use crate::measured_e::*;

fn v(x: f32, y: f32, z: f32) -> Vec4 { Vec4 { x, y, z, w: 0.0 } }

#[test]
fn normalize3_scales_w_too() {
    let n = normalize3(&Vec4 { x: 0.0, y: 3.0, z: 4.0, w: 10.0 });
    assert_eq!(n, Vec4 { x: 0.0, y: 0.6, z: 0.8, w: 2.0 });
    assert_eq!(normalize3(&Vec4::default()), Vec4::default());
}

#[test]
fn grid_fill_row_major() {
    let mut grows = Vec::new();
    let g = grid_new(0x10, 2, 2, 0.5, [Vec4::default(); 4], 7,
        &mut |x, y| (x + 10 * y) as f32, &mut |n| grows.push(n));
    assert_eq!(g.values.data, vec![0.0, 1.0, 10.0, 11.0]);
    assert_eq!(grows, vec![4]); // capacity 0 -> max(0, 4)
    assert_eq!((g.shape_type, g.type_code), (14, 7));
}

#[test]
fn gated60_gates() {
    let mut a = |_: i32, _: i32| ObjRec::default();
    let mut i = |_: &mut ObjRec, _: i32, _: i32, _: i32| {};
    assert!(gated_create60(3, 0, (0, 0), [0.0; 9], (0, 0), 0, &mut a, &mut i).is_none());
    let o = gated_create60(2, 0, (1, 2), [1.0; 9], (5, 6), 3, &mut a, &mut i).unwrap();
    assert_eq!(o.type_word, 0x60);
    assert_eq!((o.b5c, o.b5d), (5, 6));
}

#[test]
fn ragdoll_frame_axes() {
    let (fa, _fb) = ragdoll_frames(&v(0.0, 0.0, 5.0), &v(0.0, 0.0, 5.0),
        &v(2.0, 0.0, 0.0), &v(2.0, 0.0, 0.0));
    assert_eq!(fa[0], v(1.0, 0.0, 0.0));
    assert_eq!(fa[1], v(0.0, 0.0, 1.0));
    // cross((1,0,0),(0,0,1)) = (0*1-0*0, 0*0-1*1, 0) = (0,-1,0)
    assert_eq!(fa[2], v(0.0, -1.0, 0.0));
}

#[test]
fn hinge_translations_are_pivots() {
    let (ta, fa, tb, _fb) = hinge_frames(&v(1.0, 2.0, 3.0), &v(4.0, 5.0, 6.0),
        &v(0.0, 2.0, 0.0), &v(0.0, 2.0, 0.0), &v(3.0, 0.0, 0.0), &v(3.0, 0.0, 0.0));
    assert_eq!(ta, v(1.0, 2.0, 3.0));
    assert_eq!(tb, v(4.0, 5.0, 6.0));
    assert_eq!(fa[0], v(0.0, 1.0, 0.0));
}

#[test]
fn flip_point_moves_along_normal() {
    let mut p = CdPoint { position: v(1.0, 1.0, 1.0), normal: Vec4 { x: 0.0, y: 1.0, z: 0.0, w: 2.0 } };
    flip_point(&mut p);
    assert_eq!(p.position, Vec4 { x: 1.0, y: 3.0, z: 1.0, w: 4.0 });
    assert_eq!(p.normal, Vec4 { x: 0.0, y: -1.0, z: 0.0, w: 2.0 });
}

#[test]
fn symmetric_gsk_swaps_on_dist_change() {
    let mut out = GskOut { points: vec![CdPoint { position: Vec4::default(), normal: Vec4 { w: 1.0, ..Default::default() } }],
        first_free: 0, normal3020: v(1.0, 2.0, 3.0), dist3030: 5.0,
        vertices: [10, 11, 12, 13], dim_a: 1, dim_b: 2, lo: 3, hi: 4 };
    symmetric_gsk(&mut out, &mut |o| { o.first_free = 1; o.dist3030 = 6.0; });
    assert_eq!(out.points[0].normal.w, 1.0);
    assert_eq!(out.normal3020, v(-1.0, -2.0, -3.0));
    assert_eq!((out.lo, out.hi), (4, 3));
    assert_eq!((out.dim_a, out.dim_b), (2, 1));
    // i = 2+1-1 = 2 -> swap vertices[0], vertices[2]; (2&1)=0 -> no second swap
    assert_eq!(out.vertices, [12, 11, 10, 13]);
}

#[test]
fn symmetric_gsk_no_change_no_swap() {
    let mut out = GskOut { points: vec![], first_free: 0, normal3020: v(1.0, 0.0, 0.0),
        dist3030: 5.0, vertices: [1, 2, 3, 4], dim_a: 1, dim_b: 1, lo: 0, hi: 0 };
    symmetric_gsk(&mut out, &mut |_| {});
    assert_eq!(out.vertices, [1, 2, 3, 4]);
    assert_eq!(out.normal3020, v(1.0, 0.0, 0.0));
}

#[test]
fn gated_count2_requires_exactly_two() {
    let mut a = |_: i32, _: i32| 0x60u16;
    let mut i = |_: i32, _: i32, _: i32| {};
    assert!(gated_create_count2(1, 0, (0, 0), [0.0; 14], 0, &mut a, &mut i).is_none());
    assert!(gated_create_count2(3, 0, (0, 0), [0.0; 14], 0, &mut a, &mut i).is_none());
    assert!(gated_create_count2(2, 0, (0, 0), [2.0; 14], 0, &mut a, &mut i).is_some());
}

#[test]
fn wheel_valid_short_circuits() {
    let mut calls = Vec::new();
    let ok = wheel_valid(&mut |i| { calls.push(i); i != 2 }, 1.0, 2.0);
    assert!(!ok);
    assert_eq!(calls, vec![0, 1, 2]);
    assert!(wheel_valid(&mut |_| true, 1.0, 2.0));
    assert!(!wheel_valid(&mut |_| true, 3.0, 2.0));
}

#[test]
fn symmetric_cast_byte_index_rule() {
    let mut out = CastOut { points: vec![], current: 0, normal3020: v(1.0, 0.0, 0.0),
        dist3030: 1.0, keys: [10, 11, 12, 13], byte48: 1, byte49: 2, point_a: 5, point_b: 6 };
    symmetric_cast(&mut out, &mut |o| { o.dist3030 = 2.0; });
    assert_eq!((out.point_a, out.point_b), (6, 5));
    // idx = old48 + old49 - 1 = 2 -> swap keys[0], keys[2]
    // new bytes: byte48=2, byte49=1 -> 2 & 1 = 0 -> no second swap
    assert_eq!(out.keys, [12, 11, 10, 13]);
    assert_eq!((out.byte48, out.byte49), (2, 1));
}

#[test]
fn sphere_triangle_first_hit_breaks() {
    let cols = [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0), Vec4::default()];
    let tri = [v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0)];
    let spheres = vec![Vec4 { w: 0.5, ..Default::default() }, Vec4 { w: 0.5, ..Default::default() }];
    let mut queries = 0;
    let mut adds = 0;
    let hit = sphere_triangle_pairs(&cols, &tri, &cols, &spheres, 0.5,
        &mut |_| 9, &mut |_, _, _| { queries += 1; 0.25 }, &mut || adds += 1);
    assert!(hit);
    assert_eq!(queries, 1); // first sphere already within radius sum 1.0
    assert_eq!(adds, 1);
    let miss = sphere_triangle_pairs_cached(&cols, &tri, &cols, &spheres, 0.5, 9,
        &mut |_, _, _| 5.0, &mut || adds += 1);
    assert!(!miss);
    assert_eq!(adds, 1);
}

#[test]
fn multi_sphere_cast_always_first_agent() {
    let cols = [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)];
    let spheres = vec![v(1.0, 0.0, 0.0), v(0.0, 2.0, 0.0)];
    let mut spheres2 = spheres.clone();
    spheres2[0].w = 0.5; spheres2[1].w = 0.25;
    let mut got = Vec::new();
    multi_sphere_cast(&cols, Vec4::default(), &spheres2, &[77, 78],
        &mut |agent, _pos, radius, key| got.push((agent, radius, key)));
    // countdown: i=1 first (sphere[1], radius .25), then i=0; agent always 77
    assert_eq!(got, vec![(77, 0.25, 1), (77, 0.5, 0)]);
}

#[test]
fn multi_sphere_agent_reserve_and_entries() {
    let spheres = vec![v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0)];
    let orig = Xform { cols: [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)],
        pos: Vec4::default(), center0: Vec4::default(), center1: Vec4::default() };
    let mut table = vec![0u8; 1024];
    table[1 * 32 + 2] = 5;
    let mut grows = Vec::new();
    let arr = multi_sphere_agent_new(&spheres, &orig, orig, 0, &table, &table, 1, 2,
        &mut |target, elem| grows.push((target, elem)), &mut |idx| idx as u32 + 1000);
    assert!(grows.is_empty()); // inline capacity 4 >= count 2
    assert_eq!(arr.entries, vec![(0, 1005), (1, 1005)]);
}

#[test]
fn subpart_byte_strided_gather() {
    let input = SubpartIn { index_type: 1, index_stride: 2,
        index_bytes: Some(vec![10, 0, 20, 0, 30, 0]), material_stride: 0,
        material_count: 9, material_bytes: Some(vec![7, 0, 0, 0]),
        children: vec![0, 1, 2] };
    let mut shapes = vec![ChildShape { size_flags: 1, refs: 1 }, ChildShape { size_flags: 0, refs: 5 },
        ChildShape { size_flags: 2, refs: 0 }];
    let (st, out) = subpart_build(&input, &mut shapes, 0x20, &mut |_| {}, &mut |_, _| {}, &mut || {});
    assert_eq!(out.indices, vec![10, 20, 30]);
    assert_eq!(out.index_stride, 1); // normalised to element size
    assert_eq!(out.material_count, 1); // stride 0 -> single copy, count forced to 1
    assert_eq!(out.materials, vec![7]);
    assert_eq!(st.shapes.data.len(), 3);
    assert_eq!(shapes[0].refs, 2); // retained (size_flags != 0)
    assert_eq!(shapes[1].refs, 5); // not retained
    assert_eq!(shapes[2].refs, 1);
}

#[test]
fn subpart_no_indices_no_materials() {
    let input = SubpartIn { index_type: 2, index_stride: 0, index_bytes: None,
        material_stride: 4, material_count: 3, material_bytes: Some(vec![0; 12]), children: vec![] };
    let mut shapes: Vec<ChildShape> = vec![];
    let (_st, out) = subpart_build(&input, &mut shapes, 0, &mut |_| {}, &mut |_, _| {}, &mut || {});
    assert!(!out.has_indices);
    assert_eq!(out.index_stride, 0);
    assert!(out.materials.is_empty());
}

#[test]
fn ragdoll_world_identity_rotation() {
    let ident = [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)];
    let (fa, _fb) = ragdoll_world(&ident, &ident, &v(2.0, 0.0, 0.0), &v(0.0, 0.0, 4.0));
    assert_eq!(fa[0], v(1.0, 0.0, 0.0));
    assert_eq!(fa[1], v(0.0, 0.0, 1.0));
    assert_eq!(fa[2], v(0.0, -1.0, 0.0));
}

#[test]
fn dashpot_impulse_order_and_negation() {
    let mut events = Vec::new();
    let applied = std::cell::RefCell::new(Vec::new());
    angular_dashpot(0.5, 2.0, &v(0.0, 0.0, 0.0), &v(0.0, 0.0, 0.0), &v(0.0, 0.0, 0.0),
        &Vec4 { x: 1.0, ..Default::default() }, &Vec4::default(), 3.0, 4.0,
        &mut |l, r| Vec4 { x: l.x + r.x, ..Default::default() },
        &mut |_| 0.0,
        &mut |b| events.push(b),
        &mut |b, imp| applied.borrow_mut().push((b, *imp)));
    // weight = (0.5*2.0) as f32 = 1.0; angle 0 -> correction 0;
    // temp = (1,0,0,0) * (1*4) = (4,0,0,0); impulse b: +4, a: -4
    assert_eq!(events, vec![1, 0]);
    let applied = applied.into_inner();
    assert_eq!(applied[0].1.x, 4.0);
    assert_eq!(applied[1].1.x, -4.0);
}

#[test]
fn dashpot_correction_branch() {
    let applied = std::cell::RefCell::new(Vec::new());
    angular_dashpot(1.0, 1.0, &v(0.0, 0.0, 0.0), &v(0.0, 0.0, 0.0), &v(0.0, 0.0, 0.0),
        &Vec4::default(), &Vec4::default(), 2.0, 0.0,
        &mut |_, _| Vec4 { x: 0.5, ..Default::default() },
        &mut |_| 0.5,
        &mut |_| {},
        &mut |b, imp| applied.borrow_mut().push((b, *imp)));
    // product after two qmul seams = (0.5,0,0,0); angle 0.5 > 0.001 ->
    // correction = 0.5*0.5=0.25, * spring weight (1*2)=2 -> 0.5
    let applied = applied.into_inner();
    assert_eq!(applied[0].1.x, 0.5);
    assert_eq!(applied[1].1.x, -0.5);
}
