use crate::wv_b15_m15::*;

#[test]
fn edge_build() {
    // one triangle, all neighbours outside the input set -> 3 exterior edges
    let tris = vec![Tri { vertices: [10, 11, 12], adjacent: [99, 98, 97], flags: 0 }];
    let mut verts = vec![];
    let mut edges = vec![];
    build_edges(
        &[0],
        &tris,
        &|_| true,
        &|_, _| Some((55, 3)),
        &|_| 0,
        &|_| true,
        &mut verts,
        &mut edges,
    );
    assert_eq!(verts.len(), 3);
    assert!(verts.iter().all(|v| v.f03 && !v.f04 && v.f05));
    assert_eq!(edges.len(), 3);
    let e0 = edges[0].as_ref().unwrap();
    assert_eq!(e0.kind, 2);
    assert_eq!(e0.w08, 55);
    assert_eq!(e0.w0c, 3);
    assert_eq!((e0.start, e0.end), (0, 1));

    // boundary via flag bit and via 65535
    let tris = vec![Tri { vertices: [10, 11, 12], adjacent: [65535, 98, 97], flags: 0b100 }];
    let mut verts = vec![];
    let mut edges = vec![];
    build_edges(&[0], &tris, &|_| false, &|_, _| None, &|t| t as u64 + 100, &|_| true, &mut verts, &mut edges);
    assert_eq!(edges[0].as_ref().unwrap().kind, 3);
    assert_eq!(edges[0].as_ref().unwrap().ptr1c, 100);
    assert_eq!(edges[2].as_ref().unwrap().kind, 4);
    assert_eq!(edges[2].as_ref().unwrap().w24, 0);
    assert_eq!(edges[2].as_ref().unwrap().i28, 2);
    // new boundary vertex: f05 true without area call
    assert!(verts.iter().all(|v| v.f05));

    // neighbour inside the input set -> skipped
    let tris = vec![
        Tri { vertices: [10, 11, 12], adjacent: [1, 98, 97], flags: 0 },
        Tri { vertices: [10, 11, 13], adjacent: [0, 98, 97], flags: 0 },
    ];
    let mut verts = vec![];
    let mut edges = vec![];
    build_edges(&[0, 1], &tris, &|_| true, &|_, _| None, &|_| 0, &|_| true, &mut verts, &mut edges);
    assert_eq!(edges.len(), 4); // 2 per triangle (shared edge skipped both ways)

    // packed flag fields for edges 0 and 1
    let tris = vec![Tri { vertices: [10, 11, 12], adjacent: [99, 98, 97], flags: (0b110101 << 16) | (0b001011 << 22) }];
    let mut verts = vec![];
    let mut edges = vec![];
    build_edges(&[0], &tris, &|_| true, &|_, _| None, &|_| 0, &|_| true, &mut verts, &mut edges);
    let e0 = edges[0].as_ref().unwrap();
    assert_eq!(e0.w16, 0b0101);
    assert_eq!(e0.b18, true); // bit 4 of 0b110101
    assert_eq!(e0.b19, true); // bit 5
    let e1 = edges[1].as_ref().unwrap();
    assert_eq!(e1.w16, 0b1011);
    // edge 2 keeps defaults
    let e2 = edges[2].as_ref().unwrap();
    assert_eq!(e2.w16, 0);
}

#[test]
fn obstacle_pairing() {
    let verts = vec![1u64, 2, 3];
    let props = vec![
        ObstacleVertex { on_obstacle: true, in_area: false, on_bounds: false, on_open_edge: false },
        ObstacleVertex { on_obstacle: false, in_area: false, on_bounds: true, on_open_edge: false },
        ObstacleVertex { on_obstacle: false, in_area: true, on_bounds: true, on_open_edge: false },
    ];
    let mut ev = vec![];
    pair_obstacle_vertices(&verts, &props, &|_, _| true, &|| Some(9), &mut ev);
    // first=1 pairs with second=2 only (3 is in area); also with itself? j=0: props[0] not in area,
    // but on_bounds/on_open_edge false -> skipped
    assert_eq!(ev, vec![("construct_edge", 1, 2), ("add_edge", 9, 0)]);
    // helper rejects all
    let mut ev = vec![];
    pair_obstacle_vertices(&verts, &props, &|_, _| false, &|| Some(9), &mut ev);
    assert!(ev.is_empty());
}

#[test]
fn path_step() {
    let entries = vec![
        PathEntry { flags: 2, point: 100 },
        PathEntry { flags: 0, point: 101 },
        PathEntry { flags: 2, point: 102 },
    ];
    let mut out = vec![];
    // index 1 within count, entry lacks flag 2 -> merge attempted
    let r = step_path_entry(&entries, 1, 5, false, &|_, _| Some(999), &|_| false, &|_| false, &|_| 0, &|_| 0, &mut out);
    assert_eq!(r, 1);
    assert_eq!(out, vec![999]);
    // index 0: no merge; flag 2 set on entry 0? entries[0] flags=2, check passes, accept passes -> output point
    let mut out = vec![];
    let r = step_path_entry(&entries, 0, 5, false, &|_, _| panic!("no build"), &|_| true, &|_| true, &|_| 0, &|_| 0, &mut out);
    assert_eq!(r, 1);
    assert_eq!(out, vec![100]);
    // entry 2: merge path first (index<=count, entry HAS flag 2 -> no merge), then point path with mode 2
    let mut out = vec![];
    let r = step_path_entry(&entries, 2, 5, false, &|_, _| panic!("no build"), &|_| true, &|_| false, &|_| 2, &|_| -7, &mut out);
    assert_eq!(r, -7);
    // mode 1 -> fall through to output
    let mut out = vec![];
    let r = step_path_entry(&entries, 2, 5, false, &|_, _| None, &|_| true, &|_| false, &|_| 1, &|_| 0, &mut out);
    assert_eq!(r, 1);
    assert_eq!(out, vec![102]);
    // mode other -> 2
    let mut out = vec![];
    let r = step_path_entry(&entries, 2, 5, false, &|_, _| None, &|_| true, &|_| false, &|_| 5, &|_| 0, &mut out);
    assert_eq!(r, 2);
    // check fails -> 2
    let mut out = vec![];
    let r = step_path_entry(&entries, 2, 5, false, &|_, _| None, &|_| false, &|_| true, &|_| 0, &|_| 0, &mut out);
    assert_eq!(r, 2);
    // past the end: previous has flag 2 -> merge attempted
    let entries2 = vec![
        PathEntry { flags: 0, point: 100 },
        PathEntry { flags: 2, point: 101 },
        PathEntry { flags: 0, point: 102 },
    ];
    let mut out = vec![];
    let r = step_path_entry(&entries2, 2, 1, false, &|_, _| Some(888), &|_| false, &|_| false, &|_| 0, &|_| 0, &mut out);
    assert_eq!(r, 1);
    assert_eq!(out, vec![888]);
    // past the end but previous lacks flag 2 -> no merge, entry lacks flag 2 -> 2
    let mut out = vec![];
    let r = step_path_entry(&entries, 2, 1, false, &|_, _| panic!("no build"), &|_| false, &|_| false, &|_| 0, &|_| 0, &mut out);
    assert_eq!(r, 2);
    // busy blocks merge
    let mut out = vec![];
    let r = step_path_entry(&entries, 1, 5, true, &|_, _| panic!("no build"), &|_| false, &|_| false, &|_| 0, &|_| 0, &mut out);
    assert_eq!(r, 2);
}
