//! Tests for module group B. Expectations derived from the canon traces
//! (see MAPPING.md derivation table) before any test run.
use crate::reatk_b1_5a0000::measured_b_005b8a30::*;
use crate::reatk_b1_5a0000::measured_b_005be260::*;


struct PortalRec {
    conns: std::collections::HashMap<(usize, u16, i32), Option<(usize, u16)>>,
    targets: std::collections::HashMap<usize, Option<usize>>,
}
impl PortalSeams for PortalRec {
    fn edge_connection(&mut self, m: usize, t: u16, e: i32) -> Option<(usize, u16)> {
        self.conns.get(&(m, t, e)).copied().flatten()
    }
    fn portal_target(&mut self, p: usize) -> Option<usize> {
        self.targets.get(&p).copied().flatten()
    }
}

fn tri(neighbors: [u16; 3], mask: u32) -> NavTriangle { NavTriangle { neighbors, portal_mask: mask } }

#[test]
fn cross_edge_local() {
    let tris = [tri([1, 0xffff, 0xffff], 0), tri([0, 0xffff, 0xffff], 0)];
    let meshes = [NavMeshView { triangles: &tris }];
    let mut rec = PortalRec { conns: Default::default(), targets: Default::default() };
    let out = cross_edge(&meshes, 0, 0, 0, 999, &mut rec).unwrap();
    assert_eq!((out.mesh, out.triangle, out.edge), (0, 1, 0));
    // out of range
    assert!(cross_edge(&meshes, 0, 5, 0, 999, &mut rec).is_none());
    // 0xffff neighbor
    assert!(cross_edge(&meshes, 0, 0, 1, 999, &mut rec).is_none());
}

#[test]
fn cross_edge_local_no_backlink() {
    let tris = [tri([1, 0xffff, 0xffff], 0), tri([0xffff; 3], 0)];
    let meshes = [NavMeshView { triangles: &tris }];
    let mut rec = PortalRec { conns: Default::default(), targets: Default::default() };
    assert!(cross_edge(&meshes, 0, 0, 0, 999, &mut rec).is_none());
}

#[test]
fn cross_edge_portal() {
    // mesh0 tri0 has portal bit on edge 0; connection -> portal 50, remote tri 0
    // remote mesh1 tri0 mask bit1 set; reverse connection at edge1 -> (identity, tri 0)
    // canon checks neighbors[edge] != 0xffff before the portal branch, so a
    // portal edge carries a non-0xffff neighbor entry
    let tris0 = [tri([0, 0xffff, 0xffff], 0b001)];
    let tris1 = [tri([0xffff; 3], 0b010)];
    let meshes = [NavMeshView { triangles: &tris0 }, NavMeshView { triangles: &tris1 }];
    let mut conns = std::collections::HashMap::new();
    conns.insert((0usize, 0u16, 0i32), Some((50usize, 0u16)));
    conns.insert((1usize, 0u16, 1i32), Some((999usize, 0u16)));
    let mut targets = std::collections::HashMap::new();
    targets.insert(50usize, Some(1usize));
    let mut rec = PortalRec { conns, targets };
    let out = cross_edge(&meshes, 0, 0, 0, 999, &mut rec).unwrap();
    assert_eq!((out.mesh, out.triangle, out.edge), (1, 0, 1));
}

#[derive(Default)]
struct NavRec { linked: usize, log: Vec<String> }
impl NavInfoSeams for NavRec {
    fn lookup_info(&mut self, _f: u32) -> usize { 20 }
    fn linked_object(&mut self) -> usize { self.linked }
    fn make_info(&mut self) -> usize { self.log.push("make".into()); 21 }
    fn info_attach_a(&mut self, _i: usize, _m: usize) { self.log.push("attach_a".into()); }
    fn set_linked_object(&mut self, _i: usize) { self.log.push("set_linked".into()); }
    fn info_attach_b(&mut self, _i: usize, _m: usize) { self.log.push("attach_b".into()); }
    fn manager_register(&mut self, _i: usize) { self.log.push("register".into()); }
}

#[test]
fn navmesh_info_cases() {
    let mut rec = NavRec { linked: 0, log: vec![] };
    assert!(ensure_navmesh_info(5, 8, &mut rec));
    assert_eq!(rec.log, vec!["make", "attach_a", "set_linked", "attach_b", "register"]);
    let mut rec2 = NavRec { linked: 3, log: vec![] };
    assert!(!ensure_navmesh_info(5, 8, &mut rec2));
    assert_eq!(rec2.log, vec!["attach_a"]);
}
