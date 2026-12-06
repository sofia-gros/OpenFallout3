use crate::band_d::*;
use crate::common::Vec4;

fn source_one() -> Source94faa0 {
    Source94faa0 {
        num_tris: 1,
        tris: vec![Tri { v0: 0, v1: 1, v2: 2 }],
        verts: vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        items: vec![Item { unk00: 11, num_verts: 3, unk08: 22 }],
        f08: 1.0,
        f10: 2.0,
        f14: 3.0,
        f18: 4.0,
        f1c: 5.0,
    }
}

#[test]
fn shape_null_source() {
    assert!(build_shape_94faa0(None).is_none());
}

#[test]
fn shape_one_item() {
    let src = source_one();
    let out = build_shape_94faa0(Some(&src)).unwrap();
    assert_eq!(out.count, 1);
    assert_eq!(out.strips.len(), 1);
    let s = &out.strips[0];
    assert_eq!(s.num_tris, 1);
    assert_eq!(s.num_verts, 3);
    assert_eq!(s.indices, vec![0, 1, 2]);
    assert_eq!(s.verts, vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    assert_eq!(s.extra, Some((11, 22)));
    assert_eq!((out.f08, out.f10, out.f14, out.f18, out.f1c), (1.0, 2.0, 3.0, 4.0, 5.0));
}

#[test]
fn shape_empty_first_item() {
    // Canon trace: item A owns no tri with v0 < 2, so it is empty and the
    // vertex base does NOT advance; item B is then judged against base 0,
    // so a tri with v0 = 2 is also out of B's range (2 >= 2 + 0).
    let mut src = source_one();
    src.items = vec![
        Item { unk00: 1, num_verts: 2, unk08: 2 },
        Item { unk00: 3, num_verts: 2, unk08: 4 },
    ];
    src.tris = vec![Tri { v0: 2, v1: 3, v2: 0 }];
    src.verts = vec![[7.0, 8.0, 9.0], [10.0, 11.0, 12.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]];
    let out = build_shape_94faa0(Some(&src)).unwrap();
    assert_eq!(out.count, 0);
    assert_eq!(out.strips[0], Strip::default());
    assert_eq!(out.strips[1], Strip::default());
}

#[test]
fn shape_empty_first_item_base_quirk() {
    // With the base still at 0, a tri with v0 = 1 does fall into item B and
    // B copies its verts starting at source vertex 0.
    let mut src = source_one();
    src.items = vec![
        Item { unk00: 1, num_verts: 1, unk08: 2 },
        Item { unk00: 3, num_verts: 2, unk08: 4 },
    ];
    src.tris = vec![Tri { v0: 1, v1: 0, v2: 1 }];
    src.verts = vec![[7.0, 8.0, 9.0], [10.0, 11.0, 12.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]];
    let out = build_shape_94faa0(Some(&src)).unwrap();
    assert_eq!(out.count, 1);
    let s = &out.strips[1];
    assert_eq!(s.indices, vec![1, 0, 1]);
    assert_eq!(s.verts, vec![7.0, 8.0, 9.0, 10.0, 11.0, 12.0]);
    assert_eq!(s.extra, Some((3, 4)));
}

fn constraint_input(endian: u8) -> ConstraintLoadInput {
    ConstraintLoadInput {
        pivot_a: Vec4::new(1.0, 0.0, 0.0, 0.0),
        plane_a: Vec4::new(1.0, 0.0, 0.0, 0.0),
        twist_a: Vec4::new(0.0, 1.0, 0.0, 0.0),
        pivot_b: Vec4::new(0.0, 0.0, 0.0, 0.0),
        plane_b: Vec4::new(0.0, 1.0, 0.0, 0.0),
        twist_b: Vec4::new(0.0, 0.0, 1.0, 0.0),
        scalars: [0.5, -0.1, 0.2, -0.3, 0.4, 0.0],
        endian,
        read_log: vec!["read_fields"],
    }
}

#[test]
fn constraint_supplied_info() {
    let mut log = Vec::new();
    let data = load_constraint_94a330(
        true,
        &constraint_input(1),
        &ConstraintInfo::default(),
        &mut log,
    );
    assert!(!log.contains(&"load_binary_info"));
    assert_eq!(data.ta_cols[2], Vec4::new(0.0, 0.0, 1.0, 0.0));
    assert_eq!(data.ta_cols[0], Vec4::new(0.0, 1.0, 0.0, 0.0));
    assert_eq!(data.ta_cols[1], Vec4::new(1.0, 0.0, 0.0, 0.0));
    assert_eq!(data.max_friction_torque, 100.0);
    assert_eq!(data.cone_max_angle, 0.5);
}

#[test]
fn constraint_default_info() {
    let mut log = Vec::new();
    load_constraint_94a330(false, &constraint_input(1), &ConstraintInfo::default(), &mut log);
    assert_eq!(log[0], "load_binary_info");
}

#[test]
fn constraint_foreign_endian() {
    let mut log = Vec::new();
    let data = load_constraint_94a330(
        true,
        &constraint_input(0),
        &ConstraintInfo::default(),
        &mut log,
    );
    assert_eq!(data.ta_translation.x.to_bits(), 0x0000803F);
}
