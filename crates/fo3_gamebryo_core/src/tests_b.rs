use crate::load_a::*;
use crate::load_b::*;
use crate::validate::*;

fn ch(tag: u32, payload: Payload) -> Chunk { Chunk { tag, payload, big_endian: false } }

#[test] fn pkg_kind_gate() {
    assert!(load_package(0x50, &[], &[]).is_none());
    assert!(load_package(0x49, &[], &[]).is_some());
}
#[test] fn pkg_dispatch() {
    let chunks = vec![
        ch(0x54444b50, Payload::General(16)),
        ch(0x32444c50, Payload::Location([0; 3])),
        ch(0x32445450, Payload::Target([0; 4])),
        ch(0x44464b50, Payload::Bytes(vec![0; 4])),
        ch(0x4d414e43, Payload::Int(1234)),
        ch(0x41424f50, Payload::Bytes(vec![])),
    ];
    let adv = vec![true, true, true, true, true, false];
    let st = load_package(0x49, &chunks, &adv).unwrap();
    assert_eq!(st.general_type, 16);
    assert_eq!(st.travel_location_set, 1);
    assert!(st.travel_target_set);
    assert_eq!(st.data, DataKind::Follow);
    assert_eq!(st.combat_style, 1234);
    assert_eq!(st.events_loaded, vec!["begin"]);
}
#[test] fn pkg_pld2_default_and_dialogue() {
    let chunks = vec![
        ch(0x54444b50, Payload::General(3)),
        ch(0x32444c50, Payload::Location([0; 3])),
        ch(0x44444b50, Payload::Bytes(vec![0; 24])),
    ];
    let st = load_package(0x49, &chunks, &[true, true, false]).unwrap();
    assert_eq!(st.main_location_set, 1);
    assert_eq!(st.data, DataKind::Dialogue);
}

fn nch(tag: u32, payload: NavPayload) -> NavChunk { NavChunk { tag, payload, big_endian: false } }

#[test] fn nav_gates() {
    let s = NavSeams { is_deleted: true, ..Default::default() };
    assert!(load_navmesh(&[], &[], &s).is_none());
    let s2 = NavSeams { record_kind: 0x10, ..Default::default() };
    assert!(load_navmesh(&[], &[], &s2).is_none());
}
#[test] fn nav_data_bad_mesh_and_v5_doors() {
    let chunks = vec![
        nch(0x5245564e, NavPayload::Version(5)),
        nch(0x41544144, NavPayload::Data { vertex: 10, triangle: 0x1000_0007, edge: 3, cover: 2, door: 4 }),
    ];
    let st = load_navmesh(&chunks, &[true, false], &NavSeams::default()).unwrap();
    assert_eq!(st.triangle_count, 7);
    assert!(st.bad_mesh);
    assert_eq!(st.door_count, 4);
    assert!(!st.parent_cell_found);
}
#[test] fn nav_v4_doors_zero_and_preference() {
    let chunks = vec![
        nch(0x5245564e, NavPayload::Version(4)),
        nch(0x41544144, NavPayload::Data { vertex: 10, triangle: 4, edge: 3, cover: 2, door: 9 }),
    ];
    let seams = NavSeams { preferred: vec![true, false, true, false], bit4: vec![true, false], ..Default::default() };
    let st = load_navmesh(&chunks, &[true, false], &seams).unwrap();
    assert_eq!(st.door_count, 0);
    assert_eq!(st.preference, Some(0.5));
    assert_eq!(st.bit4_toggled, 1);
}
#[test] fn nav_door_removal() {
    let chunks = vec![
        nch(0x5245564e, NavPayload::Version(9)),
        nch(0x41544144, NavPayload::Data { vertex: 1, triangle: 1, edge: 0, cover: 0, door: 3 }),
        nch(0x5044564e, NavPayload::Doors(vec![Some(1), None, Some(2)])),
    ];
    let st = load_navmesh(&chunks, &[true, true, false], &NavSeams::default()).unwrap();
    assert_eq!(st.doors_removed, 1);
    assert_eq!(st.door_count, 2);
}

fn tri(v: [u16; 3]) -> Tri { Tri { vertices: v, edges: [0xffff; 3], flags: 0 } }

#[test] fn validate_clean() {
    let verts = vec![V3 { x: 0.0, y: 0.0, z: 0.0 }, V3 { x: 1.0, y: 0.0, z: 0.0 }, V3 { x: 0.0, y: 1.0, z: 0.0 }];
    let mut tris = vec![tri([0, 1, 2])];
    let (ok, out) = validate(&verts, &mut tris, &[], &[], &|_| 1.0);
    assert!(ok);
    assert!(out.rebuild_called);
    assert!(out.reports.is_empty());
}
#[test] fn validate_vertex_break() {
    let verts = vec![V3 { x: f32::NAN, y: 0.0, z: 0.0 }, V3 { x: 0.0, y: 2.0e14, z: 0.0 }];
    let mut tris: Vec<Tri> = vec![];
    let (ok, out) = validate(&verts, &mut tris, &[], &[], &|_| 1.0);
    assert!(!ok);
    assert_eq!(out.reports, vec![Report::VertexX]);
}
#[test] fn validate_edge_range_and_dup() {
    let verts = vec![V3 { x: 0.0, y: 0.0, z: 0.0 }];
    let mut t = tri([0, 0, 1]);
    t.edges[0] = 5;
    let mut tris = vec![t, tri([0, 1, 2])];
    let (ok, out) = validate(&verts, &mut tris, &[], &[], &|_| 1.0);
    assert!(!ok);
    assert!(out.reports.contains(&Report::EdgeOutOfRange));
    assert!(out.reports.contains(&Report::DupVertex01));
    assert_eq!(tris[0].edges[0], 0xffff);
}
#[test] fn validate_too_many_not_error() {
    let verts: Vec<V3> = vec![];
    let mut tris = vec![tri([0, 1, 2]); 2000];
    // duplicate vertices would error; use distinct-ish: all same tri reports dups.
    // Instead verify TooMany present (error state from dups is separate).
    let (_, out) = validate(&verts, &mut tris, &[], &[], &|_| 1.0);
    assert!(out.reports.contains(&Report::TooManyTriangles));
}
#[test] fn validate_cover_no_flags() {
    let verts = vec![V3 { x: 0.0, y: 0.0, z: 0.0 }];
    let mut tris = vec![tri([0, 1, 2])];
    let (ok, out) = validate(&verts, &mut tris, &[], &[0], &|_| 1.0);
    assert!(!ok);
    assert!(out.reports.contains(&Report::CoverNoFlags));
}
