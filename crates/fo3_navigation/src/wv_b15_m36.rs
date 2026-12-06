//! Thirty-sixth group of the 005e0000 block: the edge split and
//! the portal match.

/// One edge for the split pass.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SplitEdge {
    pub kind: i32,
    pub start: u64,
    pub end: u64,
    pub flags: u16,
    pub start_flag: bool,
    pub end_flag: bool,
    pub split: bool,
    pub has_ref: bool,
    pub tag: u16,
    pub data: u64,
}

/// 0x005e2110: splits crossing edges: each type-1 edge is tested
/// against each type-3/4 edge with no shared endpoint; a crossing
/// (segment intersection seam) within tolerance 0.0001 (squared XY
/// distance, compared in double precision) of an endpoint reuses
/// that vertex — near C or D only the first edge splits, near A
/// or B only the second — otherwise a new vertex is created
/// (find-or-add seam, create seam, insert event) and both split.
/// Split edges are created before the originals are removed: the
/// first pair (kind 1) copies flags and the reference, with the
/// start flag on the first half and the end flag on the second;
/// the second pair (the second edge's kind, through the other
/// create seam) also copies data and tag. Removals notify
/// referenced edges (events) and adjust the outer index exactly
/// as canon (both split: i -= 2 when i > j else i -= 1 after
/// removing the higher index first; single splits as written);
/// the new edges are then appended (events) and the inner search
/// breaks.
#[allow(clippy::too_many_arguments)]
pub fn split_crossing_edges(
    edges: &mut Vec<SplitEdge>,
    position: &dyn Fn(u64) -> [f32; 3],
    intersect: &dyn Fn([f32; 3], [f32; 3], [f32; 3], [f32; 3]) -> Option<[f32; 3]>,
    vertex_index: &dyn Fn([f32; 3]) -> u16,
    create_vertex: &dyn Fn(u16) -> u64,
    events: &mut Vec<(&'static str, i64)>,
) {
    let mut i: i64 = 0;
    while i >= 0 && (i as usize) < edges.len() {
        let first = edges[i as usize];
        if first.kind != 1 {
            i += 1;
            continue;
        }
        let (a, b) = (first.start, first.end);
        let (pa, pb) = (position(a), position(b));
        let mut j: i64 = 0;
        let mut split_done = false;
        while j >= 0 && (j as usize) < edges.len() {
            let second = edges[j as usize];
            if second.kind != 3 && second.kind != 4 {
                j += 1;
                continue;
            }
            let (c, d) = (second.start, second.end);
            if c == a || d == a || c == b || d == b {
                j += 1;
                continue;
            }
            let (pc, pd) = (position(c), position(d));
            let crossing = match intersect(pc, pd, pa, pb) {
                Some(p) => p,
                None => {
                    j += 1;
                    continue;
                }
            };
            let sq_xy = |p: [f32; 3]| -> f64 {
                let dx = (crossing[0] - p[0]) as f64;
                let dy = (crossing[1] - p[1]) as f64;
                dx * dx + dy * dy
            };
            let tolerance = 0.0001f64;
            let (x, split_first, split_second) = if sq_xy(pc) < tolerance {
                (c, true, false)
            } else if sq_xy(pd) < tolerance {
                (d, true, false)
            } else if sq_xy(pa) < tolerance {
                (a, false, true)
            } else if sq_xy(pb) < tolerance {
                (b, false, true)
            } else {
                let index = vertex_index(crossing);
                let vertex = create_vertex(index);
                events.push(("insert_vertex", vertex as i64));
                (vertex, true, true)
            };
            let mut created: Vec<SplitEdge> = Vec::new();
            if split_first {
                let mut e1 = SplitEdge {
                    kind: 1,
                    start: a,
                    end: x,
                    flags: first.flags,
                    start_flag: first.start_flag,
                    end_flag: false,
                    split: true,
                    has_ref: first.has_ref,
                    tag: 0,
                    data: 0,
                };
                let mut e2 = e1;
                e2.start = x;
                e2.end = b;
                e1.start_flag = first.start_flag;
                e2.start_flag = false;
                e2.end_flag = first.end_flag;
                created.push(e1);
                created.push(e2);
            }
            if split_second {
                let mut e1 = SplitEdge {
                    kind: second.kind,
                    start: c,
                    end: x,
                    flags: second.flags,
                    start_flag: second.start_flag,
                    end_flag: false,
                    split: true,
                    has_ref: second.has_ref,
                    tag: second.tag,
                    data: second.data,
                };
                let mut e2 = e1;
                e2.start = x;
                e2.end = d;
                e2.start_flag = false;
                e2.end_flag = second.end_flag;
                created.push(e1);
                created.push(e2);
            }
            // Removals, in canon order with canon index adjustments.
            if split_first && split_second {
                if edges[i as usize].has_ref {
                    events.push(("notify_ref", i));
                }
                if edges[j as usize].has_ref {
                    events.push(("notify_ref", j));
                }
                if i > j {
                    edges.remove(i as usize);
                    events.push(("remove_edge", i));
                    edges.remove(j as usize);
                    events.push(("remove_edge", j));
                    i -= 2;
                } else {
                    edges.remove(j as usize);
                    events.push(("remove_edge", j));
                    edges.remove(i as usize);
                    events.push(("remove_edge", i));
                    i -= 1;
                }
            } else {
                if split_first {
                    if edges[i as usize].has_ref {
                        events.push(("notify_ref", i));
                    }
                    edges.remove(i as usize);
                    events.push(("remove_edge", i));
                    i -= 1;
                }
                if split_second {
                    if edges[j as usize].has_ref {
                        events.push(("notify_ref", j));
                    }
                    edges.remove(j as usize);
                    events.push(("remove_edge", j));
                    if i > j {
                        i -= 1;
                    }
                }
            }
            for edge in created {
                events.push(("add_edge", edge.kind as i64));
                edges.push(edge);
            }
            split_done = true;
            break;
        }
        let _ = split_done;
        i += 1;
    }
}

/// One portal record for the match pass.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PortalRec {
    pub tri: u16,
    pub edge: i32,
    pub info: u64,
}

/// One obstacle's portal state.
pub struct ObstaclePortals {
    pub has_mesh: bool,
    pub tri_count: usize,
    pub portals: Vec<PortalRec>,
    pub open: Vec<PortalRec>,
    pub dirty: bool,
    pub info: u64,
}

fn dist_xy2(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    dx * dx + dy * dy
}

/// 0x005e5610: matches portals between obstacles: for each
/// portal of each meshed obstacle (skipping out-of-range
/// triangles), the reversed endpoint distances (XY squared,
/// strictly under 2500 both ways) against another obstacle's
/// portals link the pair through the link body (0x005e4710,
/// event), mark both dirty, and remove both records. Unmatched
/// portals try the open list: a source link whose info differs
/// leads either to the obstacle owning that info (when it has a
/// mesh; the flag seam then receives the obstacle index) or to a
/// resolved mesh; with no target mesh, extra info may create a new link
/// triangle (add seam) connected to the portal's triangle
/// (events) and consume the portal; with a target, an unflagged
/// (0x20) in-range triangle with matching reversed distances
/// links the same way (the resolved target has no obstacle to
/// mark). Returns true.
#[allow(clippy::too_many_arguments)]
pub fn match_portals(
    obstacles: &mut [ObstaclePortals],
    edge_vertices: &dyn Fn(usize, &PortalRec) -> ([f32; 3], [f32; 3]),
    source_link: &dyn Fn(usize, &PortalRec) -> Option<PortalRec>,
    source_extra: &dyn Fn(usize, &PortalRec) -> Option<(u32, u16)>,
    resolve_info: &dyn Fn(u64) -> Option<u64>,
    target_vertices: &dyn Fn(u64, &PortalRec) -> ([f32; 3], [f32; 3]),
    target_tri_count: &dyn Fn(u64) -> usize,
    target_has_flag: &dyn Fn(u64, u16) -> bool,
    add_link_triangle: &dyn Fn(usize, u32, u16) -> u16,
    events: &mut Vec<(&'static str, u64)>,
) -> bool {
    let count = obstacles.len();
    for i in 0..count {
        if !obstacles[i].has_mesh {
            continue;
        }
        let mut j = 0usize;
        while j < obstacles[i].portals.len() {
            let first = obstacles[i].portals[j];
            if first.tri as usize >= obstacles[i].tri_count {
                j += 1;
                continue;
            }
            let (a, b) = edge_vertices(i, &first);
            let mut matched = false;
            for k in 0..count {
                if k == i || !obstacles[k].has_mesh {
                    continue;
                }
                let mut l = 0usize;
                while l < obstacles[k].portals.len() {
                    let second = obstacles[k].portals[l];
                    if second.tri as usize >= obstacles[k].tri_count {
                        l += 1;
                        continue;
                    }
                    let (qa, qb) = edge_vertices(k, &second);
                    if dist_xy2(b, qa) < 2500.0 && dist_xy2(a, qb) < 2500.0 {
                        events.push(("link_portals", i as u64));
                        obstacles[i].dirty = true;
                        obstacles[k].dirty = true;
                        obstacles[i].portals.remove(j);
                        obstacles[k].portals.remove(l);
                        matched = true;
                        break;
                    }
                    l += 1;
                }
                if matched {
                    break;
                }
            }
            if matched {
                // j was rewound by the removal; canon decrements
                // and the loop increment restores it.
                continue;
            }
            // Open-list attempts.
            let mut m = 0usize;
            while m < obstacles[i].open.len() {
                let open = obstacles[i].open[m];
                if let Some(linked) = source_link(i, &open) {
                    if open.info == linked.info {
                        m += 1;
                        continue;
                    }
                    let owner = (0..count).find(|&n| obstacles[n].info == linked.info);
                    match owner {
                        Some(n) if obstacles[n].has_mesh => {
                            if linked.tri as usize >= obstacles[n].tri_count {
                                m += 1;
                                continue;
                            }
                            if target_has_flag(n as u64, linked.tri) {
                                m += 1;
                                continue;
                            }
                            let (qa, qb) = edge_vertices(n, &linked);
                            if dist_xy2(b, qa) < 2500.0 && dist_xy2(a, qb) < 2500.0 {
                                events.push(("link_portals", i as u64));
                                obstacles[i].dirty = true;
                                obstacles[n].dirty = true;
                                obstacles[i].portals.remove(j);
                                matched = true;
                                break;
                            }
                        }
                        _ => match resolve_info(linked.info) {
                            None => {
                                if let Some((id, tri)) = source_extra(i, &open) {
                                    let new_index = add_link_triangle(i, id, tri);
                                    events.push(("connect_new", new_index as u64));
                                    obstacles[i].portals.remove(j);
                                    matched = true;
                                    break;
                                }
                            }
                            Some(target) => {
                                if linked.tri as usize >= target_tri_count(target) {
                                    m += 1;
                                    continue;
                                }
                                if target_has_flag(target, linked.tri) {
                                    m += 1;
                                    continue;
                                }
                                let (qa, qb) = target_vertices(target, &linked);
                                if dist_xy2(b, qa) < 2500.0 && dist_xy2(a, qb) < 2500.0 {
                                    events.push(("link_portals", i as u64));
                                    obstacles[i].dirty = true;
                                    obstacles[i].portals.remove(j);
                                    matched = true;
                                    break;
                                }
                            }
                        },
                    }
                }
                m += 1;
            }
            if !matched {
                j += 1;
            }
        }
    }
    true
}
