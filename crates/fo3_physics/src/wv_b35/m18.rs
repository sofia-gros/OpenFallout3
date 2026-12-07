//! Eighteenth group: the mesh merge (00a5d9c0).

/// One merge edge.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct MergeEdge {
    pub vertex: u16,
    pub twin: u16,
    pub next: u16,
    pub flags: u16,
}

impl MergeEdge {
    fn has_twin(&self) -> bool {
        self.flags == 2
    }
}

/// One merge record: mesh edge indices plus the pass-1 fields.
#[derive(Clone, Copy, Default)]
pub struct MergeRec {
    pub e0_mesh: usize,
    pub e1_mesh: usize,
    pub s8: u16,
    pub sc: u16,
    pub se: u16,
}

/// 00a5d9c0: merges the two meshes' edges into the output: both
/// meshes transfer in (the 00a5d780 body, as a seam here), the
/// records are remapped into output edges, and the reverse pass
/// stitches twins — comparing each record's first edge against
/// the previous record's (which starts as the FIRST record,
/// canon as written).
#[allow(clippy::too_many_arguments)]
pub fn mesh_merge(
    mesh_a: &[MergeEdge],
    mesh_b: &[MergeEdge],
    recs: &mut [MergeRec],
    out: &mut Vec<MergeEdge>,
    transfer: &dyn Fn(&[MergeEdge], &mut Vec<MergeEdge>) -> Vec<u16>,
    events: &mut Vec<&'static str>,
) {
    out.clear();
    let map_a = transfer(mesh_a, out);
    events.push("transfer_a");
    let map_b = transfer(mesh_b, out);
    events.push("transfer_b");
    events.push("reserve");
    // Pass 1: remap the record edges into the output array.
    let mut mapped: Vec<(Option<usize>, Option<usize>)> = Vec::with_capacity(recs.len());
    for rec in recs.iter_mut() {
        let e0 = mesh_a[rec.e0_mesh];
        rec.s8 = e0.vertex;
        rec.sc = mesh_a[e0.next as usize].vertex;
        rec.se = mesh_b[rec.e1_mesh].vertex;
        let ia = rec.e0_mesh;
        let ib = mesh_b[rec.e1_mesh].twin as usize;
        let map_edge = |map: &[u16], index: usize| -> Option<usize> {
            let v = map[index];
            if v == 0xffff { None } else { Some(v as usize) }
        };
        mapped.push((map_edge(&map_a, ia), map_edge(&map_b, ib)));
    }
    if recs.is_empty() {
        events.push("destroy_maps");
        return;
    }
    // Pass 2: reverse stitching.
    let mut prev_e0 = mapped[0].0;
    let mut prev_edge: Option<usize> = None;
    let mut prev_idx: u16 = 0xffff;
    let first_idx = out.len();
    for j in (0..recs.len()).rev() {
        let rec = recs[j];
        let (e0, e1) = mapped[j];
        let cur_idx = out.len();
        out.push(MergeEdge::default());
        let next_idx = out.len();
        out.push(MergeEdge::default());
        if e0 == prev_e0 {
            let e1_index = e1.unwrap();
            let e = out[e1_index];
            let third_idx = if e.has_twin() {
                e.twin as usize
            } else {
                let idx = out.len();
                out.push(MergeEdge::default());
                idx
            };
            out[cur_idx].vertex = out[e1_index].vertex;
            out[cur_idx].next = next_idx as u16;
            out[cur_idx].twin = prev_idx;
            if let Some(prev) = prev_edge {
                out[prev].twin = cur_idx as u16;
            }
            out[third_idx].vertex = rec.se;
            out[third_idx].next = cur_idx as u16;
            out[third_idx].twin = e1_index as u16;
            out[e1_index].twin = third_idx as u16;
            out[next_idx].vertex = rec.s8;
            out[next_idx].next = third_idx as u16;
        } else {
            let e0_index = e0.unwrap();
            let e = out[e0_index];
            let third_idx = if e.has_twin() {
                e.twin as usize
            } else {
                let idx = out.len();
                out.push(MergeEdge::default());
                idx
            };
            out[cur_idx].vertex = rec.se;
            out[cur_idx].next = third_idx as u16;
            out[cur_idx].twin = prev_idx;
            if let Some(prev) = prev_edge {
                out[prev].twin = cur_idx as u16;
            }
            out[third_idx].vertex = rec.sc;
            out[third_idx].next = next_idx as u16;
            out[third_idx].twin = e0_index as u16;
            out[e0_index].twin = third_idx as u16;
            out[next_idx].vertex = out[e0_index].vertex;
            out[next_idx].next = cur_idx as u16;
        }
        prev_idx = next_idx as u16;
        prev_e0 = e0;
        prev_edge = Some(next_idx);
    }
    out[prev_edge.unwrap()].twin = first_idx as u16;
    out[first_idx].twin = prev_idx;
    events.push("destroy_maps");
}
