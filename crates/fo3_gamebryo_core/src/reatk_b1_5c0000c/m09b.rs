//! Validation sweep (005da8c0) and obstacle overlap query (005c08a0). Types come from m09.

use crate::reatk_b1_5c0000c::m09::Pt;

/// One info record for the 005da8c0 sweep.
#[derive(Debug, Clone, PartialEq)]
pub struct SweepInfo {
    pub id: u32,
    pub registered: bool,
    pub has_parent_space: bool,
    pub has_world_space: bool,
    pub has_mesh: bool,
    pub mesh_deleted: bool,
    pub adjacent: Vec<Option<usize>>,
    pub preferred: Vec<Option<usize>>,
    pub connected_doors: Vec<i32>,
    pub edge_portals: Vec<Option<usize>>,
    pub door_portals: Vec<i32>,
}

/// Sweep outcome: log events as (code, info id, other id) with codes 1 = no parent space,
/// 2 = no mesh, 3 = (unused), 4 = dangling adjacency, 5 = adjacency without portals,
/// 6 = portal missing from lists but present in neighbour cells, 7 = door portal not
/// connected, 8 = connected door without portal; plus regenerate events (info indices),
/// removed ids in order, and the cleaned adjacency lists.
#[derive(Debug, Clone, PartialEq)]
pub struct SweepOutcome {
    pub logs: Vec<(u8, u32, u32)>,
    pub regenerated: Vec<usize>,
    pub removed: Vec<u32>,
    pub cleaned: Vec<(Vec<Option<usize>>, Vec<Option<usize>>)>,
    pub cleanup_events: Vec<usize>,
}

/// 005da8c0: validate every info in map order. No parent space: log code 1 and queue removal.
/// No mesh: log code 2, run the cleanup seam event, queue removal. Deleted mesh: queue
/// removal silently. Otherwise both adjacency lists are cleaned: a missing entry or one whose
/// id is no longer in the map logs code 4 and erases the slot (shifting, index not advanced).
/// Neighbour-cell candidates come from the neighbour seam when the info has a world space.
/// Then, when the mesh is present: for each adjacent (then preferred) entry whose portal
/// triangle count seam is zero, log code 5 and mark regeneration; for each valid edge portal
/// whose target is in neither list but is among the neighbour candidates, log code 6 and mark
/// regeneration; for each mesh door portal missing from the connected doors, log code 7 and
/// mark regeneration; for each connected door with no matching mesh door portal, log code 8
/// and mark regeneration. A marked info is regenerated through the regenerate seam (the
/// 005d91a0 rebuild). Queued removals are applied last, in order.
#[allow(clippy::too_many_arguments)]
pub fn v005da8c0(
    infos: &[SweepInfo],
    mut neighbour_seam: impl FnMut(usize) -> Vec<usize>,
    mut portal_count_seam: impl FnMut(usize, usize) -> usize,
    mut cleanup_seam: impl FnMut(usize),
    mut regenerate_seam: impl FnMut(usize),
) -> SweepOutcome {
    let mut logs: Vec<(u8, u32, u32)> = Vec::new();
    let mut regenerated: Vec<usize> = Vec::new();
    let mut removed: Vec<u32> = Vec::new();
    let mut cleanup_events: Vec<usize> = Vec::new();
    let mut cleaned: Vec<(Vec<Option<usize>>, Vec<Option<usize>>)> = Vec::new();
    let exists = |infos: &[SweepInfo], idx: usize| -> bool { infos[idx].registered };
    for (idx, info) in infos.iter().enumerate() {
        let mut adjacent = info.adjacent.clone();
        let mut preferred = info.preferred.clone();
        if !info.has_parent_space {
            logs.push((1, info.id, 0));
            removed.push(info.id);
        } else if !info.has_mesh {
            logs.push((2, info.id, 0));
            cleanup_seam(idx);
            cleanup_events.push(idx);
            removed.push(info.id);
        } else {
            if info.mesh_deleted {
                removed.push(info.id);
            }
            for list in [&mut adjacent, &mut preferred] {
                let mut i = 0;
                while i < list.len() {
                    let bremove = match list[i] {
                        None => true,
                        Some(target) => !exists(infos, target),
                    };
                    if bremove {
                        logs.push((4, info.id, 0));
                        list.remove(i);
                    } else {
                        i += 1;
                    }
                }
            }
            let potential = if info.has_world_space {
                neighbour_seam(idx)
            } else {
                Vec::new()
            };
            let mut regen = false;
            for &target in adjacent.iter().flatten() {
                if portal_count_seam(idx, target) == 0 {
                    logs.push((5, info.id, infos[target].id));
                    regen = true;
                    break;
                }
            }
            if !regen {
                for &target in preferred.iter().flatten() {
                    if portal_count_seam(idx, target) == 0 {
                        logs.push((5, info.id, infos[target].id));
                        regen = true;
                        break;
                    }
                }
            }
            if !regen {
                for target in info.edge_portals.iter().flatten() {
                    let missing =
                        !adjacent.contains(&Some(*target)) && !preferred.contains(&Some(*target));
                    if missing && potential.contains(target) {
                        logs.push((6, info.id, infos[*target].id));
                        regen = true;
                        break;
                    }
                }
            }
            if !regen {
                for &door in &info.door_portals {
                    if !info.connected_doors.contains(&door) {
                        logs.push((7, info.id, door as u32));
                        regen = true;
                        break;
                    }
                }
            }
            if !regen {
                for &door in &info.connected_doors {
                    if !info.door_portals.contains(&door) {
                        logs.push((8, info.id, door as u32));
                        regen = true;
                        break;
                    }
                }
            }
            if regen {
                regenerate_seam(idx);
                regenerated.push(idx);
            }
        }
        cleaned.push((adjacent, preferred));
    }
    SweepOutcome { logs, regenerated, removed, cleaned, cleanup_events }
}

/// Obstacle facts for 005c08a0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Obstacle {
    pub world_min: Pt,
    pub world_max: Pt,
    pub local_min: Pt,
    pub local_max: Pt,
    pub translation: Pt,
    pub rotation: [[f32; 3]; 3],
}

/// Triangle facts for 005c08a0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OverlapTri {
    pub indices: [u16; 3],
    pub flags: u32,
}

fn grid_cell(width: usize, dx: f32, dy: f32, lower: Pt, p: Pt) -> (usize, usize) {
    let gx = (p.x - lower.x) / dx;
    let gy = (p.y - lower.y) / dy;
    let clamp = |v: i32| -> usize {
        if v > width as i32 - 1 {
            (width - 1) as usize
        } else if v < 0 {
            0
        } else {
            v as usize
        }
    };
    let col = clamp((gx as f64).floor() as i32);
    let row = clamp((gy as f64).floor() as i32);
    (row, col)
}

fn rotate(p: Pt, m: &[[f32; 3]; 3]) -> Pt {
    Pt::new(
        p.x * m[0][0] + p.y * m[1][0] + p.z * m[2][0],
        p.x * m[0][1] + p.y * m[1][1] + p.z * m[2][1],
        p.x * m[0][2] + p.y * m[1][2] + p.z * m[2][2],
    )
}

/// 005c08a0: collect the triangles overlapping an obstacle. The grid range runs from the cell
/// of world min to the cell of world max (floor of the divided offsets, clamped to the grid).
/// The local corners are the margin-expanded xy box at local min z, in the original's order.
/// Per cell (row then column), per listed triangle not already in the result: flag 0x20
/// skips; the triangle bounds (max z raised by 128.0) must pass the box seam against the
/// margin-expanded world box. Then the first height seam (centroid, obstacle height, 128.0),
/// else the second height seam (translation), else the segment seam over every triangle edge
/// (rotated into obstacle space) against every box edge decides. Hits append in visit order.
#[allow(clippy::too_many_arguments)]
pub fn v005c08a0(
    width: usize,
    dx: f32,
    dy: f32,
    lower: Pt,
    cells: &[Vec<u16>],
    obstacle: &Obstacle,
    margin: Pt,
    triangles: &[OverlapTri],
    vertices: &[Pt],
    mut box_seam: impl FnMut(Pt, Pt, Pt, Pt) -> bool,
    mut height_seam_a: impl FnMut(Pt, f32, f32) -> bool,
    mut height_seam_b: impl FnMut(u16, Pt) -> bool,
    mut segment_seam: impl FnMut(Pt, Pt, Pt, Pt) -> bool,
    mut centroid_seam: impl FnMut(u16) -> Pt,
) -> Vec<u16> {
    let (start_row, start_col) = grid_cell(width, dx, dy, lower, obstacle.world_min);
    let (end_row, end_col) = grid_cell(width, dx, dy, lower, obstacle.world_max);
    let corners = [
        Pt::new(
            obstacle.local_min.x - margin.x,
            obstacle.local_min.y - margin.y,
            obstacle.local_min.z,
        ),
        Pt::new(
            obstacle.local_min.x - margin.x,
            obstacle.local_max.y + margin.y,
            obstacle.local_min.z,
        ),
        Pt::new(
            obstacle.local_max.x + margin.x,
            obstacle.local_max.y + margin.y,
            obstacle.local_min.z,
        ),
        Pt::new(
            obstacle.local_max.x + margin.x,
            obstacle.local_min.y - margin.y,
            obstacle.local_min.z,
        ),
    ];
    let obstacle_height = obstacle.world_max.z - obstacle.world_min.z;
    let mut result: Vec<u16> = Vec::new();
    for r in start_row..=end_row {
        for c in start_col..=end_col {
            let cell = &cells[width * r + c];
            for &ti in cell {
                if result.contains(&ti) {
                    continue;
                }
                let tri = &triangles[ti as usize];
                if tri.flags & 0x20 != 0 {
                    continue;
                }
                let mut tri_min = Pt::new(f32::MAX, f32::MAX, f32::MAX);
                let mut tri_max = Pt::new(-f32::MAX, -f32::MAX, -f32::MAX);
                for v in 0..3 {
                    let vert = vertices[tri.indices[v] as usize];
                    tri_min.x = tri_min.x.min(vert.x);
                    tri_min.y = tri_min.y.min(vert.y);
                    tri_min.z = tri_min.z.min(vert.z);
                    tri_max.x = tri_max.x.max(vert.x);
                    tri_max.y = tri_max.y.max(vert.y);
                    tri_max.z = tri_max.z.max(vert.z);
                }
                tri_max.z += 128.0;
                if !box_seam(
                    obstacle.world_min.sub(margin),
                    obstacle.world_max.add(margin),
                    tri_min,
                    tri_max,
                ) {
                    continue;
                }
                let mut overlap = false;
                if height_seam_a(centroid_seam(ti), obstacle_height, 128.0) {
                    overlap = true;
                } else if height_seam_b(ti, obstacle.translation) {
                    overlap = true;
                } else {
                    'outer: for triv in 0..3usize {
                        let triw = if triv + 1 == 3 { 0 } else { triv + 1 };
                        let vert1 = rotate(
                            vertices[tri.indices[triv] as usize].sub(obstacle.translation),
                            &obstacle.rotation,
                        );
                        let vert2 = rotate(
                            vertices[tri.indices[triw] as usize].sub(obstacle.translation),
                            &obstacle.rotation,
                        );
                        for boxv in 0..4usize {
                            let boxw = if boxv + 1 == 4 { 0 } else { boxv + 1 };
                            if segment_seam(vert1, vert2, corners[boxv], corners[boxw]) {
                                overlap = true;
                                break 'outer;
                            }
                        }
                    }
                }
                if overlap {
                    result.push(ti);
                }
            }
        }
    }
    result
}
