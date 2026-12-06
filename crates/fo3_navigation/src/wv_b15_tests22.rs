use crate::wv_b15_m22::*;

#[test]
fn spawn_query() {
    let mut ev = vec![];
    assert_eq!(spawn_point_query(&|| false, &|| panic!("no acquire"), &|_, _| None, &|_, _| [[0.0; 3]; 3], &mut ev), None);
    let mut ev = vec![];
    assert_eq!(spawn_point_query(&|| true, &|| None, &|_, _| None, &|_, _| [[0.0; 3]; 3], &mut ev), None);
    assert!(ev.is_empty());
    let mut ev = vec![];
    let out = spawn_point_query(&|| true, &|| Some((9, 3)), &|res, idx| {
        assert_eq!((res, idx), (9, 3));
        Some(vec![SearchHit { geom: 1, tri: 0, pos: [1.0, 0.0, 0.0] }])
    }, &|_, _| [[1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [-5.0, 0.0, 0.0]], &mut ev);
    // sum = 1 + 1 + 0 + -5 = -3 -> third vertex
    assert_eq!(out, Some([-5.0, 0.0, 0.0]));
    assert_eq!(ev, vec!["construct_search", "destroy_search", "release_resource"]);
    let mut ev = vec![];
    let out = spawn_point_query(&|| true, &|| Some((9, 3)), &|_, _| {
        Some(vec![SearchHit { geom: 1, tri: 0, pos: [10.0, 0.0, 0.0] }])
    }, &|_, _| [[1.0, 0.0, 0.0], [0.0; 3], [-5.0, 0.0, 0.0]], &mut ev);
    assert_eq!(out, Some([1.0, 0.0, 0.0]));
}

#[test]
fn pick_text() {
    let base = PickInfo {
        pos: [1.234, -2.0, 300.0],
        has_mesh: true,
        tri_field: None,
        tri_index: 12,
        cell_name: None,
        world_name: None,
    };
    assert_eq!(
        pick_description(&base, "MeshName", &|_| None),
        "MeshName, Tri 12, 1.23 -2.00 300.00"
    );
    let no_tri = PickInfo { tri_index: 0xffff, ..PickInfo { pos: base.pos, has_mesh: true, tri_field: None, tri_index: 0, cell_name: None, world_name: None } };
    assert_eq!(pick_description(&no_tri, "MeshName", &|_| None), "MeshName, 1.23 -2.00 300.00");
    // blocking tri field -> cell branch
    let blocked = PickInfo { pos: base.pos, has_mesh: true, tri_field: Some(0), tri_index: 3, cell_name: Some("C1".into()), world_name: None };
    assert_eq!(pick_description(&blocked, "X", &|_| None), "Cell C1, 1.23 -2.00 300.00");
    let no_cell = PickInfo { pos: base.pos, has_mesh: false, tri_field: None, tri_index: 0, cell_name: None, world_name: None };
    assert_eq!(pick_description(&no_cell, "X", &|_| None), "Cell NONE, 1.23 -2.00 300.00");
    // world branch: (8192.0 as i32) >> 12 = 2, (4096.0) >> 12 = 1
    let world = PickInfo { pos: [8192.0, 4096.0, 0.0], has_mesh: false, tri_field: None, tri_index: 0, cell_name: None, world_name: Some("Wasteland".into()) };
    assert_eq!(
        pick_description(&world, "X", &|_| Some("CellA".into())),
        "Cell Wasteland[2,1] CellA,  8192.00 4096.00 0.00"
    );
    assert_eq!(
        pick_description(&world, "X", &|_| None),
        "Cell Wasteland[2,1], 8192.00 4096.00 0.00"
    );
}

#[test]
fn holder_reset() {
    let mut ev = vec![];
    assert!(!holder_reset_dispatch(true, None, &|_| panic!("no dispatch"), &mut ev));
    assert_eq!(ev, vec!["destroy_elements", "release_array"]);
    let mut ev = vec![];
    assert!(holder_reset_dispatch(false, Some(5), &|v| v == 5, &mut ev));
    assert!(ev.is_empty());
}
