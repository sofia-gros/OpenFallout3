//! VA 0x005bbe20: NavMesh record loader — chunk dispatch + version fixups.

#[derive(Clone, PartialEq, Debug)]
pub enum NavPayload {
    Version(i32),
    Data { vertex: u32, triangle: u32, edge: u32, cover: u32, door: u32 },
    Doors(Vec<Option<u32>>),
    Other,
}
#[derive(Clone, PartialEq, Debug)]
pub struct NavChunk { pub tag: u32, pub payload: NavPayload, pub big_endian: bool }

#[derive(Default, PartialEq, Debug)]
pub struct NavState {
    pub version: i32,
    pub bad_mesh: bool,
    pub vertex_count: u32, pub triangle_count: u32, pub edge_count: u32,
    pub cover_count: u32, pub door_count: u32,
    pub parent_cell_found: bool,
    pub doors_removed: u32,
    pub door_tri_flags_cleared: u32,
    pub grid_failed: bool,
    pub bit4_toggled: u32,
    pub preference: Option<f32>,
    pub validate_called: bool,
    pub info_found: bool,
}

pub struct NavSeams {
    pub is_deleted: bool,
    pub record_kind: u32,
    pub cell_exists: bool,
    pub fallback_cell: bool,
    pub grid_ok: bool,
    pub info_map_present: bool,
    pub info_found: bool,
    pub validate_gate_global: bool,
    pub file_flag: bool,
    pub preferred: Vec<bool>,
    pub bit4: Vec<bool>,
}
impl Default for NavSeams {
    fn default() -> Self { Self { is_deleted: false, record_kind: 0x43, cell_exists: true,
        fallback_cell: false, grid_ok: true, info_map_present: true, info_found: true,
        validate_gate_global: false, file_flag: true, preferred: vec![], bit4: vec![] } }
}

/// VA 0x005bbe20. None mirrors a `return false` exit.
pub fn load_navmesh(chunks: &[NavChunk], advance_after: &[bool], seams: &NavSeams) -> Option<NavState> {
    if seams.is_deleted { return None; }
    if seams.record_kind != 0x43 { return None; }
    let mut st = NavState { version: 1, ..Default::default() };
    for (i, ch) in chunks.iter().enumerate() {
        match ch.tag {
            0x44494445 | 0x444e424f => {}              // EDID / OBND seams
            0x5245564e => { if let NavPayload::Version(v) = ch.payload { st.version = v; } } // NVER
            0x41544144 => {                            // DATA
                if let NavPayload::Data { vertex, mut triangle, edge, cover, door } = ch.payload {
                    let door = if st.version < 5 { 0 } else { door };
                    if triangle >= 0x1000_0000 { triangle -= 0x1000_0000; st.bad_mesh = true; }
                    st.vertex_count = vertex; st.triangle_count = triangle;
                    st.edge_count = edge; st.cover_count = cover; st.door_count = door;
                    st.parent_cell_found = seams.cell_exists || seams.fallback_cell;
                }
            }
            0x5856564e | 0x4143564e | 0x5254564e => {}  // NVVX / NVCA / NVTR bulk reads
            0x5044564e => {                            // NVDP
                if let NavPayload::Doors(doors) = &ch.payload {
                    let mut kept = 0u32;
                    for d in doors {
                        match d {
                            Some(_) => kept += 1,
                            None => { st.doors_removed += 1; st.door_tri_flags_cleared += 1; }
                        }
                    }
                    st.door_count = kept;
                }
            }
            0x4447564e => { if !seams.grid_ok { st.grid_failed = true; } } // NVGD
            0x5845564e => {}                           // NVEX versioned edge parse (seam)
            _ => {}
        }
        if !advance_after.get(i).copied().unwrap_or(false) { break; }
    }
    if st.bad_mesh { st.parent_cell_found = false; }
    if st.version < 8 {
        st.bit4_toggled = seams.bit4.iter().filter(|b| **b).count() as u32;
    }
    if !seams.info_map_present { return None; }
    st.info_found = seams.info_found;
    if st.version < 10 && st.triangle_count > 0 {
        let p = seams.preferred.iter().filter(|b| **b).count() as f32;
        st.preference = Some(p / st.triangle_count as f32);
    }
    if seams.validate_gate_global || !seams.file_flag {
        st.validate_called = true;
    }
    Some(st)
}
