// Group B: save-iteration / triangle test / shape serialise / pick test.

/// 005d97a0: save owner data. Sequence: begin seam, header-write seam with
/// ('REVN', 11), then a first pass over the map in iteration order — for each
/// record its size is (data size seam + 28) + 4 when data exists, else
/// 28 + 4 = 32; a buffer of that size is allocated (seam), the record is
/// serialised into it (seam), the chunk ('IMVN', buffer, size) is written
/// (seam) and the buffer freed (seam). Then a second full pass: size is
/// (count_a + count_b + count_c) * 4 + 12, plus 4; buffer allocated; the
/// record id is written first (byte-swapped when the swap seam flag is set);
/// the record tail is serialised after it (seam); chunk ('ICVN', buffer,
/// size) written; buffer freed. Finally the finish seam runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SaveRecord {
    pub id: u32, pub data_size: Option<u32>,
    pub count_a: u32, pub count_b: u32, pub count_c: u32,
}

pub fn v005d97a0(records: &[SaveRecord], swap: bool, log: &mut Vec<String>) {
    log.push("begin".into());
    log.push("write_header:REVN:11".into());
    for r in records {
        let size = match r.data_size { Some(d) => d + 28, None => 28 } + 4;
        log.push(format!("alloc:{size}"));
        log.push(format!("serialise_a:{}", r.id));
        log.push(format!("write_chunk:IMVN:{size}"));
        log.push("free".into());
    }
    for r in records {
        let size = (r.count_a + r.count_b + r.count_c) * 4 + 12 + 4;
        log.push(format!("alloc:{size}"));
        let id = if swap { r.id.swap_bytes() } else { r.id };
        log.push(format!("write_id:{id}"));
        log.push(format!("serialise_b:{}", r.id));
        log.push(format!("write_chunk:ICVN:{size}"));
        log.push("free".into());
    }
    log.push("finish".into());
}

/// 005df580: triangle acceptance test. Vertices are fetched by index; the
/// centre is (p0 + p1 + p2) * 0.33333 (note the source's addition operator
/// adds the third operand's z to the second's z for the z component — that
/// quirk is preserved). Each item other than the three corners (pointer
/// identity in the source; index identity here) is tested with the point-in-
/// triangle seam at (128.0, 180.0); any hit rejects. Then the centre is
/// tested with the region seam at (128.0, 180.0); a hit rejects. Otherwise
/// the triangle is accepted.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TriPoint { pub x: f32, pub y: f32, pub z: f32 }

fn tri_add(a: TriPoint, b: TriPoint) -> TriPoint {
    // Source operator+: z component is b.z + a.z (same sum, order preserved).
    TriPoint { x: a.x + b.x, y: a.y + b.y, z: b.z + a.z }
}

pub fn v005df580(
    vertices: &[TriPoint], items: &[u16], v0: u16, v1: u16, v2: u16,
    point_in_tri_seam: &mut impl FnMut(TriPoint, TriPoint, TriPoint, TriPoint, f32, f32) -> bool,
    region_seam: &mut impl FnMut(TriPoint, f32, f32) -> bool,
) -> bool {
    let p0 = vertices[v0 as usize];
    let p1 = vertices[v1 as usize];
    let p2 = vertices[v2 as usize];
    let sum = tri_add(tri_add(p0, p1), p2);
    let center = TriPoint { x: sum.x * 0.33333, y: sum.y * 0.33333, z: sum.z * 0.33333 };
    for &idx in items {
        let pt = vertices[idx as usize];
        if idx == v0 || idx == v1 || idx == v2 { continue; }
        if point_in_tri_seam(p0, p1, p2, pt, 128.0, 180.0) { return false; }
    }
    if region_seam(center, 128.0, 180.0) { return false; }
    true
}

/// 005c2d60: shape serialisation into an output buffer (returned as words /
/// halfwords exactly as written). Both point triples are written first (each
/// component byte-swapped when the swap flag is set), then vertex count and
/// triangle count as halfwords (swapped when flag set). Only when the vertex
/// count is nonzero: vertices are copied to a temp (seam allocation), swapped
/// per component when flag set, written, temp freed; then triangles likewise
/// (each of the 3 indices swapped as halfwords when flag set), written, freed.
/// When the vertex count is zero the triangle block is not written at all.
pub fn v005c2d60(
    a: [u32; 3], b: [u32; 3], verts: &[[u32; 3]], tris: &[[u16; 3]], swap: bool,
    log: &mut Vec<&'static str>,
) -> Vec<u8> {
    let sw = |v: u32| if swap { v.swap_bytes() } else { v };
    let sw16 = |v: u16| if swap { v.swap_bytes() } else { v };
    let mut out: Vec<u8> = Vec::new();
    let put32 = |out: &mut Vec<u8>, v: u32| out.extend_from_slice(&v.to_ne_bytes());
    let put16 = |out: &mut Vec<u8>, v: u16| out.extend_from_slice(&sw16(v).to_ne_bytes());
    for v in a { put32(&mut out, sw(v)); }
    for v in b { put32(&mut out, sw(v)); }
    put16(&mut out, verts.len() as u16);
    put16(&mut out, tris.len() as u16);
    if !verts.is_empty() {
        log.push("alloc_verts");
        let mut tmp: Vec<[u32; 3]> = verts.to_vec();
        if swap { for t in tmp.iter_mut() { for c in t.iter_mut() { *c = c.swap_bytes(); } } }
        for t in &tmp { for c in t { put32(&mut out, *c); } }
        log.push("free_verts");
        log.push("alloc_tris");
        let mut tt: Vec<[u16; 3]> = tris.to_vec();
        if swap { for t in tt.iter_mut() { for c in t.iter_mut() { *c = c.swap_bytes(); } } }
        for t in &tt { for c in t { out.extend_from_slice(&c.to_ne_bytes()); } }
        log.push("free_tris");
    }
    out
}

/// 005cf640: pick acceptance test. The grid map seam is queried with the
/// form id; a hit also requires index + base < grid size, and the cell byte
/// is read only on a hit. On a hit with a negative cell, every sample point
/// is tested in order: the 2D squared distance (x and y only) from the pick
/// position is compared against radius squared; a strictly-smaller distance
/// sets `first` when unset and rejects. Surviving the loop accepts. On a hit
/// with a cell other than 0x7f, the pick becomes `blocked` and rejects. With
/// no hit (or cell 0x7f): an existing blocked pick rejects; the last form /
/// index pair rejects; otherwise the 3D squared distance to the grid origin
/// replaces nearest when strictly smaller, and the pick still rejects
/// (returns false on every path except the negative-cell survival path).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PickState {
    pub first: Option<u32>, pub blocked: Option<u32>,
    pub nearest: Option<u32>, pub nearest_dist: f32,
    pub last_form: u32, pub last_index: u16,
}

pub fn v005cf640(
    state: &mut PickState, pick_id: u32, form_id: u32, index: u16, pick_pos: [f32; 3],
    map_seam: &mut impl FnMut(u32) -> Option<i32>,
    grid_size: u32, cells: &[i8], points: &[[f32; 3]], radius: f32, grid_pos: [f32; 3],
) -> bool {
    let mut hit = false;
    let mut cell: i8 = 0;
    if let Some(base) = map_seam(form_id) {
        if (index as i32 + base) < grid_size as i32 {
            hit = true;
            cell = cells[(index as i32 + base) as usize];
        }
    }
    if hit {
        if cell < 0 {
            for p in points {
                let dx = pick_pos[0] - p[0];
                let dy = pick_pos[1] - p[1];
                let dist = dx * dx + dy * dy;
                if dist < radius * radius {
                    if state.first.is_none() { state.first = Some(pick_id); }
                    return false;
                }
            }
            return true;
        }
        if cell != 0x7f {
            state.blocked = Some(pick_id);
            return false;
        }
    }
    if state.blocked.is_some() { return false; }
    if index == state.last_index && form_id == state.last_form { return false; }
    let dx = grid_pos[0] - pick_pos[0];
    let dy = grid_pos[1] - pick_pos[1];
    let dz = grid_pos[2] - pick_pos[2];
    let dist = dx * dx + dy * dy + dz * dz;
    if dist < state.nearest_dist {
        state.nearest = Some(pick_id);
        state.nearest_dist = dist;
    }
    false
}
