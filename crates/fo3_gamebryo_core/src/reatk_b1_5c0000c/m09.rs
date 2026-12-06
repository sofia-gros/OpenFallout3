//! Info rebuild, info file loading, the validation sweep and the obstacle overlap query.
//! Callees and globals are seams; log message texts are seams and are recorded as codes only.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pt {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Pt {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Pt { x, y, z }
    }
    pub fn add(self, o: Pt) -> Pt {
        Pt::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn sub(self, o: Pt) -> Pt {
        Pt::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn scale(self, s: f32) -> Pt {
        Pt::new(self.x * s, self.y * s, self.z * s)
    }
}

/// Triangle facts for 005d91a0: flags (bits 0-2 mark edge records), edge record indices and
/// the preferred bit (bit 6) precomputed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InfoTri {
    pub flags: u32,
    pub edges: [u16; 3],
    pub preferred: bool,
}

/// Rebuilt info state of 005d91a0.
#[derive(Debug, Clone, PartialEq)]
pub struct InfoState {
    pub navmesh_id: u32,
    pub parent_space_id: u32,
    pub ui_flags: u32,
    pub connected: Vec<usize>,
    pub preferred: Vec<usize>,
    pub doors: Vec<i32>,
    pub pathing_flags: u32,
    pub position: Pt,
    pub stored: f32,
    pub bounds_freed: bool,
}

/// The swap-with-last removal of the array used by 005d91a0: when the removed slot is not the
/// last, exactly one element (the last) is copied over it, then the size drops by one.
fn remove_fast(list: &mut Vec<usize>, index: usize) {
    let last = *list.last().unwrap();
    if index + 1 < list.len() {
        list[index] = last;
    }
    list.pop();
}

/// 005d91a0: rebuild an info record from its mesh. The id and parent space come from the mesh
/// (the parent space seam is consulted twice, as in the original); the three lists are
/// cleared; flags restart at 0, with bit 0x10 set when the mesh flag bit 11 is set and a
/// present bounds object cleared and freed first. Per triangle with any of flag bits 0-2 set,
/// per flagged edge, the edge record's portal must be valid; then, with the target info as the
/// candidate: when the target's mesh cannot be acquired the candidate is dropped; when the
/// target mesh is deleted the candidate is dropped; for a preferred triangle the candidate is
/// removed from the connected list (swap-with-last removal) and dropped when already in the
/// preferred list; for a plain triangle the candidate is dropped when already connected.
/// Survivors append to the preferred or connected list by the triangle's preferred bit. An
/// empty triangle list sets flag 8, a nonempty one clears it. Door portals append their door
/// ids in order. Pathing flags combine the two cell seam values through the combine seam when
/// the cell form seam yields a value, else 0. The position is the vertex average (zero seam
/// point when there are no vertices) and the stored value is preferred count / triangle count
/// as floats (a zero count divides by zero exactly as the original float division does).
#[allow(clippy::too_many_arguments)]
pub fn v005d91a0(
    form_id: u32,
    flag800: bool,
    bounds_present: bool,
    triangles: &[InfoTri],
    portal_valid: &[bool],
    portal_info: &[usize],
    acquire_ok: &[bool],
    target_deleted: &[bool],
    vertices: &[Pt],
    door_portals: &[i32],
    zero_point_seam: Pt,
    mut parent_space_seam: impl FnMut() -> u32,
    mut cell_form_seam: impl FnMut() -> Option<i32>,
    mut cell_value_seam: impl FnMut() -> (i32, i32),
    mut combine_seam: impl FnMut(i32, i32) -> u32,
) -> InfoState {
    let _space = parent_space_seam();
    let parent_space_id = parent_space_seam();
    let mut connected: Vec<usize> = Vec::new();
    let mut preferred: Vec<usize> = Vec::new();
    let mut doors: Vec<i32> = Vec::new();
    let mut ui_flags = 0u32;
    let bounds_freed = bounds_present;
    if flag800 {
        ui_flags |= 0x10;
    }
    for tri in triangles {
        if tri.flags & 7 == 0 {
            continue;
        }
        for edge in 0..3usize {
            if tri.flags & (1u32 << edge) == 0 {
                continue;
            }
            let record = tri.edges[edge] as usize;
            if !portal_valid[record] {
                continue;
            }
            let info = portal_info[record];
            let mut add = true;
            if acquire_ok[info] {
                if target_deleted[info] {
                    add = false;
                } else if tri.preferred {
                    if let Some(j) = connected.iter().position(|&x| x == info) {
                        remove_fast(&mut connected, j);
                    }
                    if preferred.contains(&info) {
                        add = false;
                    }
                } else if connected.contains(&info) {
                    add = false;
                }
            } else {
                add = false;
            }
            if add {
                if tri.preferred {
                    preferred.push(info);
                } else {
                    connected.push(info);
                }
            }
        }
    }
    if triangles.is_empty() {
        ui_flags |= 8;
    } else {
        ui_flags &= !8;
    }
    for &door in door_portals {
        doors.push(door);
    }
    let pathing_flags = match cell_form_seam() {
        Some(_) => {
            let (a, b) = cell_value_seam();
            combine_seam(a, b)
        }
        None => 0,
    };
    let mut position = zero_point_seam;
    if !vertices.is_empty() {
        let mut sum = position;
        for &v in vertices {
            sum = sum.add(v);
        }
        position = sum.scale(1.0 / vertices.len() as f32);
    }
    let preferred_count = triangles.iter().filter(|t| t.preferred).count();
    let stored = preferred_count as f32 / triangles.len() as f32;
    InfoState {
        navmesh_id: form_id,
        parent_space_id,
        ui_flags,
        connected,
        preferred,
        doors,
        pathing_flags,
        position,
        stored,
        bounds_freed,
    }
}

/// One info record for the 005da410 loader.
#[derive(Debug, Clone, PartialEq)]
pub struct LoadInfo {
    pub id: u32,
    pub location: Option<i32>,
    pub connected: Vec<i32>,
    pub preferred: Vec<i32>,
    pub doors: Vec<i32>,
}

/// One file chunk for the 005da410 loader: tag, declared size and payload bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct Chunk {
    pub tag: u32,
    pub size_field: usize,
    pub payload: Vec<u8>,
}

/// Loader outcome of 005da410. Event kinds: 1 = context tag set, 2 = read bounds,
/// 3 = set editor id, 4 = parse connection, 5 = merge into existing, 6 = restore location,
/// 7 = delete superseded info, 8 = buffer freed.
#[derive(Debug, Clone, PartialEq)]
pub struct LoadOutcome {
    pub ok: bool,
    pub infos: Vec<LoadInfo>,
    pub version: i32,
    pub old_version: bool,
    pub dirty: bool,
    pub capacity: usize,
    pub events: Vec<u8>,
}

fn read_u32_le(bytes: &[u8]) -> u32 {
    let mut b = [0u8; 4];
    b.copy_from_slice(&bytes[..4]);
    u32::from_le_bytes(b)
}

/// 005da410: load the info file. The context seam event (tag 0x2e) opens the call. When the
/// dirty flag is set, every record's door entries are replaced by their parent seam values (in
/// map order) and the flag is cleared. A 0x9b0-byte buffer is allocated; a header byte other
/// than 0x38 fails the load at once (the original does not free the buffer on this path, nor on
/// the unknown-connection path below). The prelude seam runs once after the header check. Chunks are then
/// consumed in order: tag 0x444e424f runs the bounds seam; 0x44494445 reads 0x200 bytes for the
/// editor id seam; 0x4943564e grows the buffer to the declared size when larger, reads the
/// payload, takes the first word as the id (byte-swapped when the swap flag is set), passes it
/// through the id fix seam, fails the load when the id is unknown, and parses the connection
/// (payload past the first word) when the version is at least 5; 0x5245564e sets the version
/// from the payload's first word (byte-swapped likewise) and marks old-version when below 5;
/// 0x494d564e grows and reads likewise, parses a fresh info through the parse seam, and either
/// inserts it or merges it into the existing record: location preserved, the three lists
/// swapped out and back around the merge seam, the location restored when there was one, and
/// the fresh info deleted. Unknown tags are ignored. The buffer is freed at the end.
#[allow(clippy::too_many_arguments)]
pub fn v005da410(
    mut infos: Vec<LoadInfo>,
    dirty: bool,
    old_version_initial: bool,
    swap_words: bool,
    chunks: &[Chunk],
    mut door_parent_seam: impl FnMut(i32) -> i32,
    mut header_seam: impl FnMut() -> u8,
    mut prelude_seam: impl FnMut(),
    mut bounds_seam: impl FnMut(),
    mut editor_id_seam: impl FnMut(&[u8]),
    mut id_fix_seam: impl FnMut(u32) -> u32,
    mut parse_connection_seam: impl FnMut(&[u8], i32),
    mut parse_info_seam: impl FnMut(&[u8], i32) -> LoadInfo,
    mut merge_seam: impl FnMut(&LoadInfo, &mut LoadInfo),
) -> LoadOutcome {
    let mut events: Vec<u8> = vec![1];
    let mut dirty = dirty;
    if dirty {
        for info in infos.iter_mut() {
            for door in info.doors.iter_mut() {
                *door = door_parent_seam(*door);
            }
        }
        dirty = false;
    }
    let mut capacity = 0x9b0usize;
    let mut version: i32 = 1;
    let mut old_version = old_version_initial;
    if header_seam() != 0x38 {
        return LoadOutcome { ok: false, infos, version, old_version, dirty, capacity, events };
    }
    prelude_seam();
    for chunk in chunks {
        match chunk.tag {
            0x444e_424f => {
                bounds_seam();
                events.push(2);
            }
            0x4449_4445 => {
                let mut buf = vec![0u8; 0x200];
                let n = chunk.payload.len().min(0x200);
                buf[..n].copy_from_slice(&chunk.payload[..n]);
                editor_id_seam(&buf);
                events.push(3);
            }
            0x4943_564e => {
                if chunk.size_field > capacity {
                    capacity = chunk.size_field;
                }
                let mut id = read_u32_le(&chunk.payload);
                if swap_words {
                    id = id.swap_bytes();
                }
                id = id_fix_seam(id);
                if !infos.iter().any(|i| i.id == id) {
                    return LoadOutcome {
                        ok: false,
                        infos,
                        version,
                        old_version,
                        dirty,
                        capacity,
                        events,
                    };
                }
                if version >= 5 {
                    parse_connection_seam(&chunk.payload[4..], version);
                    events.push(4);
                }
            }
            0x5245_564e => {
                let mut v = read_u32_le(&chunk.payload) as i32;
                if swap_words {
                    v = v.swap_bytes();
                }
                version = v;
                if version < 5 {
                    old_version = true;
                }
            }
            0x494d_564e => {
                if chunk.size_field > capacity {
                    capacity = chunk.size_field;
                }
                let fresh = parse_info_seam(&chunk.payload, version);
                if let Some(pos) = infos.iter().position(|i| i.id == fresh.id) {
                    let preserved = infos[pos].location;
                    let had_location = preserved.is_some();
                    let saved_connected = std::mem::take(&mut infos[pos].connected);
                    let saved_preferred = std::mem::take(&mut infos[pos].preferred);
                    let saved_doors = std::mem::take(&mut infos[pos].doors);
                    merge_seam(&fresh, &mut infos[pos]);
                    events.push(5);
                    if had_location {
                        infos[pos].location = preserved;
                        events.push(6);
                    }
                    infos[pos].connected = saved_connected;
                    infos[pos].preferred = saved_preferred;
                    infos[pos].doors = saved_doors;
                    events.push(7);
                } else {
                    infos.push(fresh);
                }
            }
            _ => {}
        }
    }
    events.push(8);
    LoadOutcome { ok: true, infos, version, old_version, dirty, capacity, events }
}

