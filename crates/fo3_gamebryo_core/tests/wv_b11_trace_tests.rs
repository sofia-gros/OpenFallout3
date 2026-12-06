use fo3_gamebryo_core::wv_b11::m09::triangle_cross;
use fo3_gamebryo_core::wv_b11::m10::circumcenter;
use fo3_gamebryo_core::wv_b11::m11::{MeshPartition, PriorityMesh, PriorityTriangle, WildcardKey, WildcardOwner};
use fo3_gamebryo_core::wv_b11::m12::{NavGeometry, NavTriangle};
use fo3_gamebryo_core::wv_b11::m13::ConditionObject;
use fo3_gamebryo_core::wv_b11::m14::SurfaceMesh;
use fo3_gamebryo_core::wv_b11::m15::decal_visible;
use fo3_gamebryo_core::wv_b11::m16::CrossMesh;
use fo3_gamebryo_core::wv_b11::m17::{classify_form, FormKind};

#[test]
fn cross_of_unit_triangle_is_unit_z() {
    let verts = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let tris = [[0u16, 1, 2, 0, 0, 0]];
    assert_eq!(triangle_cross(&verts, &tris, 0), [0.0, 0.0, 1.0]);
}

#[test]
fn circumcenter_of_right_triangle() {
    let verts = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]];
    let tris = [[0u16, 1, 2, 0, 0, 0]];
    let mut out = [0.0; 3];
    circumcenter(&verts, &tris, 0, &mut out);
    assert_eq!(out, [1.0, 1.0, 0.0]);
}

#[test]
fn wildcard_compare_orders_and_matches() {
    let owner = WildcardOwner {
        pad: [0; 0x38],
        f38: 1,
        f39: 2,
        f3a: 3,
        f3b: 4,
    };
    let same = WildcardKey { b0: 1, b1: 2, b2: 3, b3: 4 };
    assert_eq!(owner.compare_key(&same), 0);
    let greater_first = WildcardKey { b0: 0, b1: 2, b2: 3, b3: 4 };
    assert_eq!(owner.compare_key(&greater_first), 1);
    let lesser_first = WildcardKey { b0: 5, b1: 2, b2: 3, b3: 4 };
    assert_eq!(owner.compare_key(&lesser_first), -1);
}

#[test]
fn max_priority_scans_both_lists() {
    let mesh = PriorityMesh {
        fields: [0; 15],
        triangles: vec![
            PriorityTriangle { field_00: 0, field_04: 0, field_08: 0, flags: 2 << 13 },
            PriorityTriangle { field_00: 0, field_04: 0, field_08: 0, flags: 5 << 13 },
            PriorityTriangle { field_00: 0, field_04: 0, field_08: 0, flags: 1 << 13 },
        ],
    };
    let partition = MeshPartition {
        fields: [0; 9],
        primary: vec![0, 2],
        primary_count: 2,
        field_2c: 0,
        field_30: 0,
        secondary: vec![],
        secondary_count: 0,
    };
    assert_eq!(mesh.max_priority(&partition), 2);
}

#[test]
fn geometry_bounds_cover_all_vertices() {
    let geo = NavGeometry {
        fields: [0; 10],
        verts: vec![[0.0, 0.0, 0.0], [3.0, -1.0, 2.0], [1.0, 4.0, -2.0]],
        vertex_count: 3,
        vertex_capacity: 3,
        tris: vec![NavTriangle { vertex: [0, 1, 2], flags: 0, edge: [0; 3], field_0e: 0 }],
        triangle_count: 1,
        triangle_capacity: 1,
    };
    let (min, max) = geo.bounds().unwrap();
    assert_eq!(min, [0.0, -1.0, -2.0]);
    assert_eq!(max, [3.0, 4.0, 2.0]);
}

#[test]
fn condition_reset_applies_default_function() {
    let mut object = ConditionObject {
        flags: 0xff,
        value: 9.0,
        field_08: -1,
        field_0c: -1,
        field_10: -1,
        field_14: -1,
        field_18: -1,
    };
    object.reset_condition();
    assert_eq!(object.flags, 0);
    assert_eq!(object.value, 1.0);
    assert_eq!(object.field_08, 0x48);
}

#[test]
fn surface_height_inside_triangle() {
    let mesh = SurfaceMesh {
        fields: [0; 11],
        vertices: vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]],
        field_30: 0,
        field_34: 0,
        field_38: 0,
        triangles: vec![[0, 1, 2, 0, 0, 0, 0, 0]],
    };
    let mut height = -1.0;
    assert!(mesh.height_within(0, &[0.5, 0.5, 0.25], 1.0, 1.0, &mut height));
    assert_eq!(height, 0.0);
    assert!(!mesh.height_within(0, &[0.5, 0.5, 5.0], 1.0, 1.0, &mut height));
}

#[test]
fn decal_fully_inside_is_visible() {
    let indices = [0u16, 1, 2];
    let vertices = [[0.5, 0.5, 0.5], [0.25, 0.75, 0.5], [0.75, 0.25, 0.5]];
    assert!(decal_visible(0, 0, false, &indices, &vertices, None));
    let outside = [[2.5, 0.5, 0.05], [0.25, 0.75, 0.05], [0.75, 0.25, 0.05]];
    assert!(!decal_visible(0, 0, false, &indices, &outside, None));
}

#[test]
fn crossing_edge_detects_segment_cross() {
    let mesh = CrossMesh {
        fields: [0; 11],
        vertices: vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]],
        field_30: 0,
        field_34: 0,
        field_38: 0,
        triangles: vec![([0, 1, 2], 0, 0, 0)],
    };
    // segment from (-1, 0.5) to (0.5, 0.5) crosses edge 2 (from v2 to v0, x=0)
    let hit = mesh.crossing_edge(0, -1, &[-1.0, 0.5, 0.0], &[0.5, 0.5, 0.0]);
    assert_eq!(hit, 2);
    let miss = mesh.crossing_edge(0, -1, &[-2.0, 0.5, 0.0], &[-1.0, 0.5, 0.0]);
    assert_eq!(miss, -1);
}

#[test]
fn classify_form_kinds() {
    let mut check = |_: &FormKind| false;
    let base = FormKind { type_id: 0x15, flags_a0: 0, kind_f4: 0 };
    assert_eq!(classify_form(Some(&base), &mut check), 1);
    let cell = FormKind { type_id: 0x28, flags_a0: 0, kind_f4: 1 };
    assert_eq!(classify_form(Some(&cell), &mut check), 0x16);
    let cell2 = FormKind { type_id: 0x28, flags_a0: 0, kind_f4: 5 };
    assert_eq!(classify_form(Some(&cell2), &mut check), 0x17);
    let cell3 = FormKind { type_id: 0x28, flags_a0: 0, kind_f4: 13 };
    assert_eq!(classify_form(Some(&cell3), &mut check), 0xc);
    assert_eq!(classify_form(None, &mut check), 0);
}
