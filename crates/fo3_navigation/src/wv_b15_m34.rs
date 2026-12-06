//! Thirty-fourth group of the 005e0000 block: the third grow-slot
//! variant, the obstacle vertex/edge build, and the undo apply.

/// A growable array state for the third grow variant.
pub struct GrowArrayC {
    pub data: Vec<u64>,
    pub size: usize,
    pub capacity: usize,
}

/// 0x005e0330: grow-slot variant: at capacity, a zero capacity
/// allocates 4 (event); otherwise the new capacity is +0x400 past
/// 0x400 or doubled, applied through the resize seam (event). The
/// size increments and the previous size is returned.
pub fn grow_slot_c(array: &mut GrowArrayC, events: &mut Vec<&'static str>) -> usize {
    if array.size == array.capacity {
        if array.capacity == 0 {
            events.push("allocate");
            array.capacity = 4;
            array.data.resize(4, 0);
        } else {
            let new_capacity = if array.capacity > 0x400 {
                array.capacity + 0x400
            } else {
                array.capacity * 2
            };
            events.push("resize");
            array.capacity = new_capacity;
            array.data.resize(new_capacity, 0);
        }
    }
    array.size += 1;
    array.size - 1
}

/// A built obstacle vertex.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ObstacleVertex {
    pub index: u16,
    pub on_obstacle: bool,
    pub in_overlapped: bool,
    pub point: [f32; 3],
}

/// A built obstacle edge.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ObstacleEdge {
    pub start: usize,
    pub end: usize,
    pub flags: u16,
    pub start_flag: bool,
    pub end_flag: bool,
    pub has_obstacle: bool,
}

/// 0x005e1c70: builds the obstacle's vertices and edges: the four
/// corners sit at the bounds' minimum Z in canon order; the height
/// is the world Z span; the edge flags come from the flags seam
/// (height, true, false). Each corner is rotated (seam) and
/// translated, and its Z is replaced when the height probe seam
/// (128.0, height) yields one. Each point's vertex index comes
/// from the find-or-add seam; the vertex record is allocated
/// through the seam and marked on-obstacle; its overlapped flag
/// is the point-in-obstacle seam over the mesh vertex location
/// (vertices on bounds or open edges would count as overlapped —
/// freshly built vertices never are). Four edges join consecutive
/// vertices cyclically (events); an edge longer than 8 in XY
/// (squared length over 64) takes the flags, both end flags, and
/// the obstacle (events).
#[allow(clippy::too_many_arguments)]
pub fn build_obstacle_geometry(
    min: [f32; 3],
    max: [f32; 3],
    world_z: (f32, f32),
    translate: [f32; 3],
    edge_flags: &dyn Fn(f32, bool, bool) -> u32,
    rotate: &dyn Fn([f32; 3]) -> [f32; 3],
    probe_z: &dyn Fn([f32; 3], f32, f32) -> Option<f32>,
    vertex_index: &dyn Fn([f32; 3]) -> u32,
    mesh_vertex: &dyn Fn(u16) -> [f32; 3],
    point_in_obstacle: &dyn Fn([f32; 3]) -> bool,
    events: &mut Vec<(&'static str, usize)>,
) -> (Vec<ObstacleVertex>, Vec<ObstacleEdge>) {
    let corners = [
        [min[0], min[1], min[2]],
        [min[0], max[1], min[2]],
        [max[0], max[1], min[2]],
        [max[0], min[1], min[2]],
    ];
    let height = world_z.1 - world_z.0;
    let flags = edge_flags(height, true, false);
    let mut points = [[0.0f32; 3]; 4];
    for i in 0..4 {
        let rotated = rotate(corners[i]);
        let mut point = [
            rotated[0] + translate[0],
            rotated[1] + translate[1],
            rotated[2] + translate[2],
        ];
        if let Some(z) = probe_z(point, 128.0, height) {
            point[2] = z;
        }
        points[i] = point;
    }
    let mut vertices = Vec::new();
    for i in 0..4 {
        let index = vertex_index(points[i]) as u16;
        events.push(("alloc_vertex", i));
        let location = mesh_vertex(index);
        let overlapped = point_in_obstacle(location);
        vertices.push(ObstacleVertex {
            index,
            on_obstacle: true,
            in_overlapped: overlapped,
            point: points[i],
        });
        events.push(("add_vertex", i));
    }
    let mut edges = Vec::new();
    for i in 0..4 {
        edges.push(ObstacleEdge {
            start: i,
            end: (i + 1) % 4,
            flags: 0,
            start_flag: false,
            end_flag: false,
            has_obstacle: false,
        });
        events.push(("add_edge", i));
    }
    for i in 0..4 {
        let start = mesh_vertex(vertices[edges[i].start].index);
        let end = mesh_vertex(vertices[edges[i].end].index);
        let diff = [end[0] - start[0], end[1] - start[1]];
        let len_sq = diff[0] * diff[0] + diff[1] * diff[1];
        if len_sq > 64.0 {
            edges[i].flags = flags as u16;
            edges[i].start_flag = true;
            edges[i].end_flag = true;
            edges[i].has_obstacle = true;
            events.push(("flag_edge", i));
        }
    }
    (vertices, edges)
}

/// Portal swap state for the undo apply.
pub struct PortalSwap {
    pub removed: Vec<u32>,
    pub added: Vec<u32>,
}

fn add_unique(list: &mut Vec<u32>, value: u32) {
    if !list.contains(&value) {
        list.push(value);
    }
}

/// One bounds-triangle record for the undo apply.
pub struct UndoBounds {
    pub triangle: u16,
    pub edge: [bool; 3],
    pub link: [u16; 3],
}

/// 0x005e12c0: applies the undo data: each edge swap is reversed
/// into the portal swap — a reversed old entry already in the
/// removed list records its index for later removal, otherwise it
/// joins the added list; the reversed new entry always joins the
/// removed list uniquely. The recorded indices are sorted (seam
/// modelled as a sort) and removed from the back (events).
/// Overlapped triangles clear flag 0x20; bounds triangles clear
/// 0x100 and have each edge's flag bit and link restored from the
/// record; added triangles set 0x20; bounds triangles then have
/// their count field (bits 13..15) decremented with wrapping,
/// clamped to 7. The added range is erased from the obstacle map
/// (events), the removed-obstacle map entries are restored
/// (events), the mesh and owner rebuild seams run (events), and
/// the undo state becomes 3.
#[allow(clippy::too_many_arguments)]
pub fn apply_undo(
    swaps: &[(u32, u32)],
    portal: &mut PortalSwap,
    triangles: &mut [crate::wv_b15_m32::TriState],
    overlapped: &[u16],
    bounds: &[UndoBounds],
    added_range: (usize, usize),
    removed_map: &[(u16, u64)],
    events: &mut Vec<(&'static str, u32)>,
) -> bool {
    let mut removed_indices: Vec<u32> = Vec::new();
    for &(old, new) in swaps {
        let reverse_old = new;
        let reverse_new = old;
        match portal.removed.iter().position(|&v| v == reverse_old) {
            Some(idx) => add_unique(&mut removed_indices, idx as u32),
            None => add_unique(&mut portal.added, reverse_old),
        }
        add_unique(&mut portal.removed, reverse_new);
    }
    if !removed_indices.is_empty() {
        removed_indices.sort();
        for i in (0..removed_indices.len()).rev() {
            let index = removed_indices[i];
            portal.removed.remove(index as usize);
            events.push(("portal_remove", index));
        }
    }
    for &t in overlapped {
        triangles[t as usize].flags &= !0x20;
    }
    for record in bounds {
        let tri = &mut triangles[record.triangle as usize];
        tri.flags &= !0x100;
        for j in 0..3 {
            tri.adjacent[j] = record.link[j];
            if record.edge[j] {
                tri.flags |= 1 << j;
            } else {
                tri.flags &= !(1 << j);
            }
        }
    }
    for i in added_range.0..added_range.0 + added_range.1 {
        triangles[i].flags |= 0x20;
    }
    for record in bounds {
        let tri = &mut triangles[record.triangle as usize];
        let mut count = ((tri.flags >> 13) & 7).wrapping_sub(1) as u16;
        if count > 7 {
            count = 7;
        }
        tri.flags = (tri.flags & !0xE000) | ((count as u32) << 13);
    }
    for i in added_range.0..added_range.0 + added_range.1 {
        events.push(("map_erase", i as u32));
    }
    for &(tri, old) in removed_map {
        events.push(("map_restore", tri as u32 + old as u32));
    }
    events.push(("rebuild_mesh", 0));
    events.push(("rebuild_owner", 0));
    events.push(("set_state", 3));
    true
}
