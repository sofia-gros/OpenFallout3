use crate::reatk_b1_5a0000a::mod_a_005bd410::Point3;
use crate::reatk_b1_5a0000a::mod_e_005be450::*;
use crate::reatk_b1_5a0000a::mod_e_005bf670::*;

fn tri(flags: u32, edges: [i32; 3]) -> PortalTri {
    PortalTri { flags, edge_indices: edges }
}

#[test]
fn be450_links_when_endpoints_match() {
    let tris = vec![tri(1, [0, -1, -1])];
    let links = vec![LinkRecord { owner: 0, other_tri: 0, kind: 0 }];
    let other = OtherMesh { tris: vec![tri(1, [-1, -1, -1])], links: vec![] };
    let mut out = Vec::new();
    let ok = link_portal_triangles(&tris, &links, 0.001, 77,
        |_| Some(OtherMesh { tris: other.tris.clone(), links: vec![] }),
        |_, _| (Point3 { x: 0.0, y: 0.0, z: 0.0 }, Point3 { x: 1.0, y: 0.0, z: 0.0 }),
        |_, _, _| (Point3 { x: 1.0, y: 0.0, z: 0.0 }, Point3 { x: 0.0, y: 0.0, z: 0.0 }),
        &mut out);
    assert!(ok);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].1, LinkRecord { owner: 77, other_tri: 0, kind: 3 });
}

#[test]
fn be450_no_flags_no_links() {
    let tris = vec![tri(0, [0, -1, -1])];
    let links = vec![LinkRecord { owner: 0, other_tri: 0, kind: 0 }];
    let mut out = Vec::new();
    assert!(link_portal_triangles(&tris, &links, 0.001, 77,
        |_| None,
        |_, _| (Point3 { x: 0.0, y: 0.0, z: 0.0 }, Point3 { x: 0.0, y: 0.0, z: 0.0 }),
        |_, _, _| (Point3 { x: 0.0, y: 0.0, z: 0.0 }, Point3 { x: 0.0, y: 0.0, z: 0.0 }),
        &mut out));
    assert!(out.is_empty());
}

#[test]
fn bf670_removal_with_shift() {
    let mut infos = vec![InfoEntry {
        first: vec![5, 5, 7], second: vec![5], mesh_present: true, mesh_edges: vec![5, 5, 9],
    }];
    let mut ev = Vec::new();
    remove_info_entries(5, &mut infos, &mut ev);
    assert_eq!(infos[0].first, vec![7]);
    assert!(infos[0].second.is_empty());
    assert_eq!(infos[0].mesh_edges, vec![9]);
    let mut infos2 = vec![InfoEntry { first: vec![5], second: vec![], mesh_present: false, mesh_edges: vec![] }];
    let mut ev2 = Vec::new();
    remove_info_entries(0, &mut infos2, &mut ev2);
    assert_eq!(infos2[0].first, vec![5]);
    assert!(ev2.is_empty());
}
