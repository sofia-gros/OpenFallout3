//! Per-mesh geometry build for the navmesh debug renderer (address in
//! MAPPING.md). Peer resolution and colour lookup are data/seam inputs.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pt {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl Pt {
    pub fn add(self, o: Pt) -> Pt { Pt { x: self.x + o.x, y: self.y + o.y, z: self.z + o.z } }
    pub fn sub(self, o: Pt) -> Pt { Pt { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z } }
    pub fn scale(self, s: f32) -> Pt { Pt { x: self.x * s, y: self.y * s, z: self.z * s } }
    pub fn normalise(&mut self) {
        let length = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if length > 1e-06 {
            let recip = 1.0 / length;
            self.x *= recip;
            self.y *= recip;
            self.z *= recip;
        } else {
            self.x = 0.0;
            self.y = 0.0;
            self.z = 0.0;
        }
    }
}

/// A resolved peer edge: the peer triangle's edge index that points back,
/// and the peer triangle's three vertex positions in vertex order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Peer {
    pub other_edge: usize,
    pub points: [Pt; 3],
}

#[derive(Debug, Clone, PartialEq)]
pub struct TriIn {
    pub verts: [u16; 3],
    pub neighbors: [u16; 3],
    pub flag20: bool,
    pub extra: [bool; 3],
    /// Colour code seam result for this triangle (0 = no special colour).
    pub color: i32,
    /// Packed cover data per edge: (cover, cover_left, cover_right); only
    /// the first two edges carry cover data in the original.
    pub cover: [(u16, bool, bool); 3],
    pub peer: [Option<Peer>; 3],
}

#[derive(Debug, Clone, PartialEq)]
pub struct MeshIn {
    pub vertices: Vec<Pt>,
    pub tris: Vec<TriIn>,
    pub disabled: bool,
}

/// Global style seams for cover lines (values are seam parameters).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoverStyle {
    pub main_extent: f32,
    pub side_extent: f32,
    pub side_raise: f32,
    pub dir_scale: f32,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct MeshOut {
    pub indices: Vec<u16>,
    pub tri_vertices: Vec<Pt>,
    pub tri_colors: Vec<i32>,
    /// (start, end, colour_start, colour_end); flags are always (true, false).
    pub edges: Vec<(Pt, Pt, i32, i32)>,
    /// (from, to); colours are always (2, 9), flags (true, false).
    pub connections: Vec<(Pt, Pt)>,
    pub cover_events: Vec<String>,
}

/// The per-mesh body of 005c9bf0. Vertex/colour lists start as one entry
/// per mesh vertex (colour code 10 when disabled, else 0). Triangles with
/// flag 0x20 are skipped entirely. Index emission: disabled meshes emit
/// the triangle's own vertex indices; enabled meshes with a non-zero
/// triangle colour append three new vertices (copies of the triangle's
/// vertices, coloured with that code) and emit the new positions;
/// otherwise the own indices. Per edge, in order: the connection block
/// (only when the show-connections seam flag is set and the neighbour is
/// not 0xffff; a resolved peer produces one connection segment whose
/// endpoints are the 0.37/0.33/0.30 weighted blends — note the own side
/// weights the SECOND vertex by 0.37 while the peer side weights its
/// FIRST by 0.37), then the edge block, emitted when the neighbour index
/// is greater than this triangle's index or the edge has extra info:
/// colours are (0, 0) when a neighbour exists; with no neighbour the
/// cover switch maps cover 0->6, 1->10, 2->5, 0xf->9, default->7, and
/// when the show-cover seam flag is set and cover > 1, a cover line is
/// emitted at the cover-height seam, plus left/right tick lines (colour
/// 10, raised by the side-raise seam) when the packed flags say so.
pub fn build_mesh(
    mesh: &MeshIn,
    show_connections: bool,
    show_cover: bool,
    style: CoverStyle,
    mut cover_height: impl FnMut(u16) -> f32,
) -> MeshOut {
    let mut out = MeshOut::default();
    let vertex_count = mesh.vertices.len();
    for i in 0..vertex_count {
        out.tri_vertices.push(mesh.vertices[i]);
        out.tri_colors.push(if mesh.disabled { 10 } else { 0 });
    }
    let mut tri_vertex_count = vertex_count;
    for (tri_index, tri) in mesh.tris.iter().enumerate() {
        if tri.flag20 {
            continue;
        }
        let verts = tri.verts;
        if mesh.disabled {
            out.indices.extend_from_slice(&verts);
        } else if tri.color != 0 {
            for &v in &verts {
                out.tri_vertices.push(mesh.vertices[v as usize]);
                out.tri_colors.push(tri.color);
                out.indices.push(tri_vertex_count as u16);
                tri_vertex_count += 1;
            }
        } else {
            out.indices.extend_from_slice(&verts);
        }
        for edge in 0..3usize {
            let extra = tri.extra[edge];
            if show_connections && tri.neighbors[edge] != 0xffff {
                if let Some(peer) = tri.peer[edge] {
                    let p0 = mesh.vertices[verts[edge] as usize];
                    let p1 = mesh.vertices[verts[(edge + 1) % 3] as usize];
                    let p2 = mesh.vertices[verts[(edge + 2) % 3] as usize];
                    let from = p1.scale(0.37).add(p0.scale(0.33)).add(p2.scale(0.3));
                    let oe = peer.other_edge;
                    let t0 = peer.points[oe];
                    let t1 = peer.points[(oe + 1) % 3];
                    let t2 = peer.points[(oe + 2) % 3];
                    let to = t0.scale(0.37).add(t1.scale(0.33)).add(t2.scale(0.3));
                    out.connections.push((from, to));
                }
            }
            if (tri.neighbors[edge] as u32) > tri_index as u32 || extra {
                let start = mesh.vertices[verts[edge] as usize];
                let end = mesh.vertices[verts[(edge + 1) % 3] as usize];
                let (c0, c1);
                if tri.neighbors[edge] != 0xffff {
                    c0 = 0;
                    c1 = 0;
                } else {
                    let (cover, cover_left, cover_right) = if edge < 2 {
                        tri.cover[edge]
                    } else {
                        (0, false, false)
                    };
                    let code = match cover {
                        0 => 6,
                        1 => 10,
                        2 => 5,
                        0xf => 9,
                        _ => 7,
                    };
                    c0 = code;
                    c1 = code;
                    if show_cover && cover > 1 {
                        let height = cover_height(cover);
                        out.cover_events.push(format!(
                            "cover_line:{cover}:{height}:{}:{}",
                            style.main_extent, code
                        ));
                        let mut direction = start.sub(end);
                        direction.normalise();
                        direction = direction.scale(style.dir_scale);
                        if cover_left {
                            let ls = end.sub(direction);
                            let le = end.add(direction);
                            out.cover_events.push(format!(
                                "cover_left:{ls:?}:{le:?}:{}:{}",
                                style.side_extent,
                                height + style.side_raise
                            ));
                        }
                        if cover_right {
                            let rs = start.sub(direction);
                            let re = start.add(direction);
                            out.cover_events.push(format!(
                                "cover_right:{rs:?}:{re:?}:{}:{}",
                                style.side_extent,
                                height + style.side_raise
                            ));
                        }
                    }
                }
                out.edges.push((start, end, c0, c1));
            }
        }
    }
    out
}
