//! Group E drafts: 0x005be450, 0x005b5ea0, 0x005bf670, 0x005a85f0.
use crate::reatk_b1_5a0000a::mod_a_005bd410::Point3;

// ---------- 0x005be450 ----------
#[derive(Clone)]
pub struct PortalTri {
    pub flags: u32,
    pub edge_indices: [i32; 3], // -1 = no edge
}

pub struct OtherMesh {
    pub tris: Vec<PortalTri>,
    pub links: Vec<LinkRecord>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct LinkRecord {
    pub owner: u32,
    pub other_tri: u16,
    pub kind: u32,
}

pub fn link_portal_triangles(
    tris: &[PortalTri],
    links: &[LinkRecord],
    threshold: f32,
    self_owner: u32,
    resolve_other: impl Fn(&LinkRecord) -> Option<OtherMesh>,
    endpoints: impl Fn(u16, i32) -> (Point3, Point3),
    other_endpoints: impl Fn(&OtherMesh, u16, i32) -> (Point3, Point3),
    out_links: &mut Vec<(usize, LinkRecord)>,
) -> bool {
    for i in 0..tris.len() {
        let tri = &tris[i];
        if tri.flags & 7 != 0 {
            for j in 0..3i32 {
                if tri.edge_indices[j as usize] >= 0 {
                    let link = &links[tri.edge_indices[j as usize] as usize];
                    let other = match resolve_other(link) {
                        None => continue,
                        Some(m) => m,
                    };
                    let other_tri = &other.tris[link.other_tri as usize];
                    let mut edge: i32 = -1;
                    let mut n = 0;
                    let f = other_tri.flags;
                    if f & 1 != 0 { n += 1; edge = 0; }
                    if f & 2 != 0 { n += 1; edge = 1; }
                    if f & 4 != 0 { n += 1; edge = 2; }
                    if n != 0 {
                        let (a1, b1) = endpoints(i as u16, j);
                        let mut linked = false;
                        for e in 0..3i32 {
                            let (b2, a2) = other_endpoints(&other, link.other_tri, e);
                            let dx = a1.x - a2.x;
                            let dy = a1.y - a2.y;
                            let dz = a1.z - a2.z;
                            let d1 = dx * dx + dy * dy + dz * dz;
                            if d1 < threshold {
                                let ex = b1.x - b2.x;
                                let ey = b1.y - b2.y;
                                let ez = b1.z - b2.z;
                                let d2 = ex * ex + ey * ey + ez * ez;
                                if d2 < threshold {
                                    edge = e;
                                    linked = true;
                                    break;
                                }
                            }
                        }
                        if linked {
                            out_links.push((link.other_tri as usize, LinkRecord {
                                owner: self_owner, other_tri: i as u16, kind: 3,
                            }));
                            continue;
                        }
                    }
                    if n == 1 {
                        out_links.push((link.other_tri as usize, LinkRecord {
                            owner: self_owner, other_tri: i as u16, kind: 3,
                        }));
                    }
                }
            }
        }
    }
    true
}

