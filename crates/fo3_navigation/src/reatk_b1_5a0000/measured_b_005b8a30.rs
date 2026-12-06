// ---- 0x005b8a30: cross a triangle edge ------------------------------------
#[derive(Clone, Copy, Default)]
pub struct NavTriangle {
    pub neighbors: [u16; 3],
    pub portal_mask: u32,
}

pub struct NavMeshView<'a> {
    pub triangles: &'a [NavTriangle],
}

pub trait PortalSeams {
    // returns (portal handle, triangle) for (mesh, triangle, edge)
    fn edge_connection(&mut self, mesh: usize, triangle: u16, edge: i32) -> Option<(usize, u16)>;
    fn portal_target(&mut self, portal: usize) -> Option<usize>;
}

pub struct CrossOut {
    pub mesh: usize,
    pub triangle: u16,
    pub edge: i32,
}

// 0x005b8a30. `identity` is the canon global the reverse portal is compared
// against (named seam value, not identified here).
pub fn cross_edge<S: PortalSeams>(
    meshes: &[NavMeshView],
    this_mesh: usize,
    triangle: u16,
    edge: i32,
    identity: usize,
    seams: &mut S,
) -> Option<CrossOut> {
    let mesh = &meshes[this_mesh];
    if triangle as usize >= mesh.triangles.len() {
        return None;
    }
    let source = mesh.triangles[triangle as usize];
    if source.neighbors[edge as usize] == 0xffff {
        return None;
    }
    if source.portal_mask & (1u32 << edge) != 0 {
        let (portal, conn_triangle) = seams.edge_connection(this_mesh, triangle, edge)?;
        if portal == 0 {
            return None;
        }
        let remote_id = seams.portal_target(portal)?;
        let remote = &meshes[remote_id];
        let remote_triangle = conn_triangle;
        if remote_triangle as usize >= remote.triangles.len() {
            return None;
        }
        let remote_face = remote.triangles[remote_triangle as usize];
        let mask = remote_face.portal_mask;
        let mut i = 0i32;
        let found = loop {
            if mask & (1u32 << i) != 0 {
                if let Some((rev_portal, rev_triangle)) =
                    seams.edge_connection(remote_id, remote_triangle, i)
                {
                    if rev_portal == identity && rev_triangle == triangle {
                        break true;
                    }
                }
            }
            i += 1;
            if !(i < 3) {
                break false;
            }
        };
        if !found {
            return None;
        }
        return Some(CrossOut { mesh: remote_id, triangle: remote_triangle, edge: i });
    }
    let other = source.neighbors[edge as usize];
    let destination = mesh.triangles[other as usize];
    let local_mask = destination.portal_mask;
    let mut i = 0i32;
    while i < 3 {
        if local_mask & (1u32 << i) == 0 && destination.neighbors[i as usize] == triangle {
            break;
        }
        i += 1;
    }
    if i >= 3 {
        return None;
    }
    Some(CrossOut { mesh: this_mesh, triangle: other, edge: i })
}

