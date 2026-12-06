//! VA 0x005b97f0: NavMesh validation. Reports are recorded as codes in order;
//! repair seams (flip triangle, remove edge entry, final rebuild) are recorded.

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Tri {
    pub vertices: [u16; 3],
    pub edges: [u16; 3],
    pub flags: u32,
}
impl Tri {
    pub fn edge_flag(&self, i: usize) -> bool { self.flags & (1 << i) != 0 }
    pub fn has_flags(&self) -> bool { self.flags & 0xfbe0000 != 0 }
    fn clear_flag(&mut self, i: usize) { self.flags &= !(1 << i); self.edges[i] = 0xffff; }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct EdgeInfo { pub info_present: bool, pub tri_index: u16, pub same_world: bool, pub other_tri_count: u32 }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Report {
    VertexX, VertexY, VertexZ, TooManyTriangles, EdgeOutOfRange, NormalFlipped,
    EdgeInfoOutOfRange, OtherTriOutOfRange, WorldMismatch, DupVertex01, DupVertex02,
    DupVertex12, DupEdge01, DupEdge02, DupEdge12, SharedVertexOrder, SharedEdgeFlagSet,
    SharedEdgeMismatch, SharedEdgeFlagMissing, ReciprocalMissing, ReciprocalVertexMismatch,
    CoverMissing, CoverNoFlags,
}

#[derive(Default)]
pub struct ValidateOut {
    pub reports: Vec<Report>,
    pub flips: Vec<u16>,
    pub edge_removals: Vec<u16>,
    pub rebuild_called: bool,
}

pub const VERTEX_LIMIT: f32 = 1.0e14;

/// VA 0x005b97f0. `normal_z` and `edge_infos` are seams for the original's
/// normal computation and cross-mesh edge-info objects.
pub fn validate(vertices: &[V3], tris: &mut [Tri], edge_infos: &[EdgeInfo],
                cover_list: &[u16], normal_z: &dyn Fn(usize) -> f32) -> (bool, ValidateOut) {
    let mut out = ValidateOut::default();
    let mut had_error = false;
    // vertex finiteness (breaks at first bad vertex)
    for v in vertices {
        if !v.x.is_finite() || v.x.abs() > VERTEX_LIMIT { out.reports.push(Report::VertexX); had_error = true; break; }
        if !v.y.is_finite() || v.y.abs() > VERTEX_LIMIT { out.reports.push(Report::VertexY); had_error = true; break; }
        if !v.z.is_finite() || v.z.abs() > VERTEX_LIMIT { out.reports.push(Report::VertexZ); had_error = true; break; }
    }
    if tris.len() >= 0x7d0 { out.reports.push(Report::TooManyTriangles); }
    let n = tris.len();
    // per-triangle edge range + normal direction
    for j in 0..n {
        for k in 0..3 {
            if !tris[j].edge_flag(k) && tris[j].edges[k] != 0xffff && (tris[j].edges[k] as usize) >= n {
                out.reports.push(Report::EdgeOutOfRange);
                tris[j].clear_flag(k); // body: SetArrayValue clears flag then sets 0xffff
                tris[j].edges[k] = 0xffff;
                had_error = true;
            }
        }
        if normal_z(j) < 0.0 {
            out.reports.push(Report::NormalFlipped);
            out.flips.push(j as u16);
            had_error = true;
        }
    }
    // flagged edges -> edge-extra-info checks
    for b in 0..n {
        for e in 0..3 {
            if !tris[b].edge_flag(e) { continue; }
            let idx = tris[b].edges[e] as usize;
            if idx >= edge_infos.len() {
                out.reports.push(Report::EdgeInfoOutOfRange);
                tris[b].clear_flag(e);
                had_error = true;
                continue;
            }
            let info = edge_infos[idx];
            if !info.info_present || info.tri_index == 0xffff {
                out.edge_removals.push(tris[b].edges[e]);
                had_error = true;
                continue;
            }
            if (info.tri_index as u32) >= info.other_tri_count {
                out.reports.push(Report::OtherTriOutOfRange);
                out.edge_removals.push(tris[b].edges[e]);
                had_error = true;
                continue;
            }
            if !info.same_world {
                out.reports.push(Report::WorldMismatch);
                out.edge_removals.push(tris[b].edges[e]);
                had_error = true;
                continue;
            }
        }
    }
    // duplicate vertices
    for t in 0..n {
        let v = tris[t].vertices;
        if v[0] == v[1] { out.reports.push(Report::DupVertex01); had_error = true; }
        if v[0] == v[2] { out.reports.push(Report::DupVertex02); had_error = true; }
        if v[1] == v[2] { out.reports.push(Report::DupVertex12); had_error = true; }
    }
    // duplicate edges
    for t in 0..n {
        let (e, f) = (tris[t].edges, tris[t].flags);
        let set = |i: usize| f & (1 << i) != 0;
        if e[0] == e[1] && e[0] != 0xffff && set(0) == set(1) { out.reports.push(Report::DupEdge01); had_error = true; }
        if e[0] == e[2] && e[0] != 0xffff && set(0) == set(2) { out.reports.push(Report::DupEdge02); had_error = true; }
        if e[1] == e[2] && e[1] != 0xffff && set(1) == set(2) { out.reports.push(Report::DupEdge12); had_error = true; }
    }
    // shared-vertex consistency
    for t6 in 0..n {
        for e6 in 0..3 {
            let nxt = if e6 + 1 == 3 { 0 } else { e6 + 1 };
            let va = tris[t6].vertices[e6];
            let pf = tris[t6].vertices[nxt];
            for t3 in 0..n {
                if t3 == t6 { continue; }
                for t5 in 0..3 {
                    if tris[t3].vertices[t5] != pf { continue; }
                    let tin = if t5 + 1 == 3 { 0 } else { t5 + 1 };
                    for e8 in 0..3 {
                        if e8 == t5 { continue; }
                        if tris[t3].vertices[e8] != va { continue; }
                        if e8 != tin { out.reports.push(Report::SharedVertexOrder); had_error = true; }
                        if !tris[t6].edge_flag(e6) {
                            if tris[t6].edges[e6] != 0xffff {
                                if tris[t3].edge_flag(t5) { out.reports.push(Report::SharedEdgeFlagSet); had_error = true; }
                                if tris[t6].edges[e6] as usize != t3 { out.reports.push(Report::SharedEdgeMismatch); had_error = true; }
                                if tris[t3].edges[t5] as usize != t6 { out.reports.push(Report::SharedEdgeMismatch); had_error = true; }
                            }
                        } else if !tris[t3].edge_flag(t5) {
                            out.reports.push(Report::SharedEdgeFlagMissing); had_error = true;
                        }
                    }
                }
            }
        }
    }
    // reciprocal edge check
    for e10 in 0..n {
        for e9 in 0..3 {
            if tris[e10].edge_flag(e9) || tris[e10].edges[e9] == 0xffff { continue; }
            let hidx = tris[e10].edges[e9] as usize;
            if hidx >= n { continue; }
            let h = tris[hidx];
            let mut found: Option<usize> = None;
            for a in 0..3 {
                if !h.edge_flag(a) && h.edges[a] != 0xffff && h.edges[a] as usize == e10 { found = Some(a); break; }
            }
            if found.is_none() {
                out.reports.push(Report::ReciprocalMissing); had_error = true;
            }
            if let Some(a) = found {
                let c = if e9 + 1 == 3 { 0 } else { e9 + 1 };
                let q = if a + 1 == 3 { 0 } else { a + 1 };
                if tris[e10].vertices[e9] != h.vertices[q] || tris[e10].vertices[c] != h.vertices[a] {
                    out.reports.push(Report::ReciprocalVertexMismatch); had_error = true;
                }
            }
        }
    }
    // cover list
    for &tri_c in cover_list {
        let idx = tri_c as usize;
        if idx >= n {
            // body dereferences the triangle pointer; a null-equivalent is the
            // out-of-range case in this model
            out.reports.push(Report::CoverMissing); had_error = true;
        } else if !tris[idx].has_flags() {
            out.reports.push(Report::CoverNoFlags); had_error = true;
        }
    }
    out.rebuild_called = true;
    (!had_error, out)
}
