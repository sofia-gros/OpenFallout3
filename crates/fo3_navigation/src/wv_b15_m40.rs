//! Visibility scoring, request solver, cover and edge queries, registry
//! update, benchmark sampler and teleport path bodies of the 005e0000
//! block.

/// The visibility score map state.
pub struct ScoreMap {
    pub scores: Vec<i8>,
    pub best: i8,
    pub worst: i8,
}

const UNKNOWN: i8 = 127;

/// 005f5590: visibility scoring over the map's meshes.
#[allow(clippy::too_many_arguments)]
pub fn visibility_scoring(
    mesh_count: usize,
    flag_query: &dyn Fn() -> bool,
    acquire: &dyn Fn() -> Option<(u32, u16)>,
    reset: bool,
    position: [f32; 3],
    map_centre: [f32; 3],
    map_radius: f32,
    max_distance: f32,
    angle: f32,
    sincos: &dyn Fn(f32) -> (f32, f32),
    mesh_at: &dyn Fn(usize) -> u32,
    score_base: &dyn Fn(u32) -> Option<u32>,
    tri_count: &dyn Fn(u32) -> usize,
    tri_flag20: &dyn Fn(u32, u16) -> bool,
    tri_centre: &dyn Fn(u32, u16) -> [f32; 3],
    count_edges: &dyn Fn(u32, u16) -> i8,
    count_blocking: &dyn Fn(u32, u16) -> i8,
    edge_exit: &dyn Fn(u32, u16, i32, [f32; 2], [f32; 2]) -> (i32, [f32; 2]),
    cross: &dyn Fn(u32, u16, i32) -> Option<(u32, u16, i32, bool)>,
    mesh_form: &dyn Fn(u32) -> u32,
    edge_vertices: &dyn Fn(u32, u16, i32) -> ([f32; 2], [f32; 2]),
    project: &dyn Fn([f32; 2], [f32; 2], [f32; 2], [f32; 2]) -> [f32; 2],
    map: &mut ScoreMap,
    events: &mut Vec<&'static str>,
) -> bool {
    if mesh_count == 0 {
        return false;
    }
    if !flag_query() {
        return false;
    }
    let (start_mesh, start_tri) = match acquire() {
        Some(v) => v,
        None => return false,
    };
    if reset {
        events.push("reset_scores");
    }
    let radius_sq = map_radius * map_radius;
    let mut heading = [0.0f32; 3];
    if angle >= 0.0 {
        let (s, c) = sincos(angle);
        heading = [s, c, 0.0];
    }
    let score = |map: &ScoreMap, idx: u32| -> i8 {
        map.scores.get(idx as usize).copied().unwrap_or(UNKNOWN)
    };
    let set_score = |map: &mut ScoreMap, idx: u32, v: i8| {
        let i = idx as usize;
        if i >= map.scores.len() {
            map.scores.resize(i + 1, UNKNOWN);
        }
        map.scores[i] = v;
    };
    for mesh_index in 0..mesh_count {
        let mesh = mesh_at(mesh_index);
        let base = match score_base(mesh_form(mesh)) {
            Some(b) => b,
            None => continue,
        };
        let total = tri_count(mesh);
        let mut tri: u32 = 0;
        while (tri as usize) < total {
            while score(map, tri + base) != UNKNOWN || tri_flag20(mesh, tri as u16) {
                tri += 1;
                if tri as usize >= total {
                    break;
                }
            }
            if tri as usize >= total {
                break;
            }
            let centre = tri_centre(mesh, tri as u16);
            if map_radius != 0.0 {
                let mut from = [
                    centre[0] - map_centre[0],
                    centre[1] - map_centre[1],
                    centre[2] - map_centre[2],
                ];
                from[2] *= 3.0;
                if from[0] * from[0] + from[1] * from[1] + from[2] * from[2] > radius_sq {
                    tri += 1;
                    continue;
                }
            }
            if max_distance > 0.0 || angle >= 0.0 {
                let to_tri = [
                    centre[0] - position[0],
                    centre[1] - position[1],
                    centre[2] - position[2],
                ];
                let mut rejected = false;
                if max_distance > 0.0
                    && to_tri[0] * to_tri[0] + to_tri[1] * to_tri[1] + to_tri[2] * to_tri[2]
                        > max_distance * max_distance
                {
                    rejected = true;
                }
                if !rejected
                    && angle >= 0.0
                    && heading[0] * to_tri[0] + heading[1] * to_tri[1] + heading[2] * to_tri[2]
                        < 0.0
                {
                    rejected = true;
                }
                if rejected {
                    if score(map, tri + base) == UNKNOWN {
                        let v = -count_blocking(mesh, tri as u16);
                        set_score(map, tri + base, v);
                    }
                    tri += 1;
                    continue;
                }
            }
            let start2 = [centre[0], centre[1]];
            let end2 = [position[0], position[1]];
            let mut walk_mesh = mesh;
            let mut walk_tri = tri as u16;
            let mut walk_base = base;
            let mut visible = false;
            let mut path: Vec<(u32, i8)> = vec![(walk_tri as u32 + walk_base, count_edges(walk_mesh, walk_tri))];
            if walk_tri == start_tri && walk_mesh == start_mesh {
                visible = true;
            } else {
                let (mut exit_edge, mut reached) = edge_exit(walk_mesh, walk_tri, -1, start2, end2);
                while exit_edge != -1 {
                    match cross(walk_mesh, walk_tri, exit_edge) {
                        Some((adj_mesh, adj_tri, adj_edge, type1)) => {
                            if type1 {
                                break;
                            }
                            if adj_mesh != walk_mesh {
                                match score_base(mesh_form(adj_mesh)) {
                                    Some(b) => walk_base = b,
                                    None => break,
                                }
                                let (p0, p1) = edge_vertices(adj_mesh, adj_tri, adj_edge);
                                reached = project(p0, p1, reached, end2);
                            }
                            walk_mesh = adj_mesh;
                            walk_tri = adj_tri;
                            path.push((walk_tri as u32 + walk_base, count_edges(walk_mesh, walk_tri)));
                            let (e2, next) = edge_exit(walk_mesh, walk_tri, adj_edge, reached, end2);
                            exit_edge = e2;
                            reached = next;
                            if walk_tri == start_tri && walk_mesh == start_mesh {
                                visible = true;
                                break;
                            }
                        }
                        None => break,
                    }
                }
            }
            if visible {
                for &(idx, value) in &path {
                    set_score(map, idx, value);
                }
                for &(_, value) in &path {
                    if map.best == 3 {
                        break;
                    }
                    if value > map.best {
                        map.best = value;
                    }
                }
            } else {
                for &(idx, value) in &path {
                    if score(map, idx) == UNKNOWN {
                        set_score(map, idx, -value);
                    }
                }
                for &(_, value) in &path {
                    if map.worst == -3 {
                        break;
                    }
                    if -value < map.worst {
                        map.worst = -value;
                    }
                }
            }
            tri += 1;
        }
    }
    true
}

/// 005f8280: the preferred-direction request solver.
#[allow(clippy::too_many_arguments)]
pub struct SolverRequest {
    pub start: [f32; 3],
    pub end: [f32; 3],
    pub radius_a: f32,
    pub radius_b: f32,
    pub max_distance: f32,
    pub min_distance: f32,
    pub source_token: u32,
    pub source_info: u32,
}

pub fn preferred_solver(
    request: &SolverRequest,
    half_factor: f32,
    prepare: &dyn Fn() -> bool,
    acquire: &dyn Fn() -> Option<(u32, u16)>,
    project_point: &dyn Fn(u32, u32, [f32; 3]) -> Option<[f32; 3]>,
    source_valid: &dyn Fn() -> bool,
    search_a: &dyn Fn(&SolverRequest, (u32, u16), [f32; 3], f32) -> (bool, Vec<[f32; 3]>),
    search_b: &dyn Fn(&SolverRequest, &[[f32; 3]], [f32; 3], [f32; 3]) -> bool,
    fallback: &dyn Fn(&SolverRequest) -> bool,
    events: &mut Vec<&'static str>,
) -> bool {
    events.push("context_scope");
    if !prepare() {
        return false;
    }
    let (resource, marker) = match acquire() {
        Some(v) => v,
        None => return false,
    };
    let middle = (request.radius_a + request.radius_b) * half_factor;
    let direction = [
        request.end[0] - request.start[0],
        request.end[1] - request.start[1],
        request.end[2] - request.start[2],
    ];
    let distance = (direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2]).sqrt();
    let adjusted = [
        request.end[0] - direction[0] * middle,
        request.end[1] - direction[1] * middle,
        request.end[2] - direction[2] * middle,
    ];
    let width = (middle - distance).abs();
    let projected = match project_point(request.source_token, request.source_info, adjusted) {
        Some(p) => p,
        None => return false,
    };
    let delta = [
        projected[0] - adjusted[0],
        projected[1] - adjusted[1],
        projected[2] - adjusted[2],
    ];
    if delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2] > width * width {
        return false;
    }
    events.push("collect_filter");
    let source_flag2 = !source_valid();
    let (found, records) = search_a(request, (resource, marker), projected, width + width);
    let result_position = if found {
        let selected_pos = *records.last().unwrap();
        if source_flag2 { selected_pos } else { projected }
    } else if !records.is_empty() {
        // Canon takes the selected record from the search state in this
        // branch; modelled as the first record's position.
        records[0]
    } else {
        if request.max_distance < distance {
            return fallback(request);
        }
        return false;
    };
    let deviation = [
        result_position[0] - request.end[0],
        result_position[1] - request.end[1],
        result_position[2] - request.end[2],
    ];
    let squared = deviation[0] * deviation[0] + deviation[1] * deviation[1] + deviation[2] * deviation[2];
    if squared < request.min_distance * request.min_distance
        || squared > request.max_distance * request.max_distance
    {
        return false;
    }
    events.push("output_add_origin");
    events.push("output_add_result");
    events.push("output_flags");
    search_b(request, &records, request.start, result_position)
}

/// 005f8d20: the two-level request dispatcher.
#[allow(clippy::too_many_arguments)]
pub fn request_dispatch(
    start_prepare: &dyn Fn() -> bool,
    start_acquire: &dyn Fn() -> Option<(u32, u16)>,
    dest_prepare: &dyn Fn() -> bool,
    dest_acquire: &dyn Fn() -> Option<(u32, u16)>,
    search: &dyn Fn((u32, u16), (u32, u16)) -> bool,
    solver_build: &dyn Fn() -> bool,
    solver_extract: &dyn Fn(f32) -> bool,
    solver_count: &dyn Fn() -> u32,
    min_distance: f32,
    spawn_query: &dyn Fn() -> bool,
    events: &mut Vec<&'static str>,
) -> bool {
    if !start_prepare() {
        return false;
    }
    let start = match start_acquire() {
        Some(v) => v,
        None => return false,
    };
    if !dest_prepare() {
        return false;
    }
    let dest = match dest_acquire() {
        Some(v) => v,
        None => return false,
    };
    events.push("collect_meshes");
    if !search(start, dest) {
        events.push("copy_request");
        if !solver_build() {
            return false;
        }
        let count = solver_count();
        if !solver_extract((count - 1) as f32) {
            let _ = min_distance;
            events.push("copy_request_swapped");
            if spawn_query() {
                return true;
            }
            return false;
        }
    } else {
        events.push("search_store");
    }
    true
}

/// A cover item.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CoverItem {
    pub mesh: u32,
    pub triangle: u16,
    pub edge: i32,
    pub point: [f32; 3],
    pub height: f32,
    pub dist_sq: f32,
}

/// 005f90b0: collects cover entries around a location; returns 0, 1 or 2.
#[allow(clippy::too_many_arguments)]
pub fn cover_collect(
    radius: f32,
    limit: u32,
    flag_query: &dyn Fn(),
    ready: &dyn Fn() -> bool,
    position: [f32; 3],
    gather: &dyn Fn(f32) -> Vec<u32>,
    tri_count: &dyn Fn(u32) -> usize,
    tri_edge: &dyn Fn(u32, u16, i32) -> u16,
    tri_vertex: &dyn Fn(u32, u16, i32) -> [f32; 3],
    tri_centre: &dyn Fn(u32, u16) -> [f32; 3],
    closest_on_segment: &dyn Fn([f32; 3], [f32; 3], [f32; 3]) -> [f32; 3],
    out: &mut Vec<CoverItem>,
) -> i32 {
    flag_query();
    if ready() {
        return 1;
    }
    let radius_sq = radius * radius;
    let meshes = gather(radius);
    let mut items: Vec<CoverItem> = Vec::new();
    for &mesh in &meshes {
        for t in 0..tri_count(mesh) {
            let tri = t as u16;
            for edge in 0..3 {
                if tri_edge(mesh, tri, edge) == 0xffff {
                    let a = tri_vertex(mesh, tri, edge);
                    let next = if edge + 1 == 3 { 0 } else { edge + 1 };
                    let b = tri_vertex(mesh, tri, next);
                    let closest = closest_on_segment(position, a, b);
                    let delta = [
                        position[0] - closest[0],
                        position[1] - closest[1],
                        position[2] - closest[2],
                    ];
                    let dist_sq = delta[0] * delta[0] + delta[1] * delta[1];
                    if dist_sq < radius_sq {
                        let centre = tri_centre(mesh, tri);
                        items.push(CoverItem {
                            mesh,
                            triangle: tri,
                            edge,
                            point: [
                                closest[0] + (centre[0] - closest[0]) * 0.1,
                                closest[1] + (centre[1] - closest[1]) * 0.1,
                                closest[2] + (centre[2] - closest[2]) * 0.1,
                            ],
                            height: delta[2],
                            dist_sq,
                        });
                    }
                }
            }
        }
    }
    if items.is_empty() {
        return 0;
    }
    // Canon sorts with the shared item comparator; for cover items the
    // ordering key is modelled as the squared distance.
    items.sort_by(|a, b| a.dist_sq.partial_cmp(&b.dist_sq).unwrap());
    let count = (limit as usize).min(items.len());
    out.extend_from_slice(&items[..count]);
    if count > 0 {
        2
    } else {
        0
    }
}

/// 005f9620: finds the closest boundary edge location.
#[allow(clippy::too_many_arguments)]
pub fn closest_edge(
    radius: f32,
    flag_query: &dyn Fn(),
    ready: &dyn Fn() -> bool,
    cover_fallback: &dyn Fn() -> Vec<CoverItem>,
    acquire: &dyn Fn() -> Option<(u32, u16)>,
    position: [f32; 3],
    edge_vertices: &dyn Fn(u32, u16, i32) -> ([f32; 3], [f32; 3]),
    edge_distance: &dyn Fn([f32; 3], [f32; 3], [f32; 3]) -> f32,
    neighbour: &dyn Fn(u32, u16, i32) -> u16,
    adjacent: &dyn Fn(u32, u16, i32) -> Option<(u32, u16, i32)>,
    closest_on_segment: &dyn Fn([f32; 3], [f32; 3], [f32; 3]) -> [f32; 3],
) -> Option<CoverItem> {
    flag_query();
    if !ready() {
        let locations = cover_fallback();
        return locations.into_iter().next();
    }
    let (mesh, tri) = acquire()?;
    let crossed = |m: u32, t: u16| -> [bool; 3] {
        let mut c = [false; 3];
        for (e, slot) in c.iter_mut().enumerate() {
            let (begin, end) = edge_vertices(m, t, e as i32);
            *slot = edge_distance(position, begin, end) < radius;
        }
        c
    };
    let mut candidates: Vec<(u32, u16, [bool; 3])> = vec![(mesh, tri, crossed(mesh, tri))];
    let mut boundaries: Vec<(u32, u16, i32)> = Vec::new();
    let mut ci = 0;
    while ci < candidates.len() {
        let (cm, ct, cc) = candidates[ci];
        for edge in 0..3i32 {
            if !cc[edge as usize] {
                continue;
            }
            if neighbour(cm, ct, edge) == 0xffff {
                boundaries.push((cm, ct, edge));
                continue;
            }
            let (am, at, _ae) = match adjacent(cm, ct, edge) {
                Some(v) => v,
                None => continue,
            };
            if candidates.iter().any(|&(m, t, _)| m == am && t == at) {
                continue;
            }
            candidates.push((am, at, crossed(am, at)));
        }
        ci += 1;
    }
    if boundaries.is_empty() {
        return None;
    }
    let mut best = f32::MAX;
    let mut chosen: Option<CoverItem> = None;
    for &(m, t, e) in &boundaries {
        let (begin, end) = edge_vertices(m, t, e);
        let point = closest_on_segment(position, begin, end);
        let d = [
            point[0] - position[0],
            point[1] - position[1],
            point[2] - position[2],
        ];
        let dist = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        if dist < best {
            best = dist;
            chosen = Some(CoverItem {
                mesh: m,
                triangle: t,
                edge: e,
                point,
                height: 0.0,
                dist_sq: dist,
            });
        }
    }
    chosen
}

/// Parameters of the cover portal query.
pub struct PortalParams {
    pub dir: [f32; 3],
    pub start: [f32; 3],
    pub v: [f32; 3],
    pub n: [f32; 3],
    pub radius: f32,
    pub max_count: u32,
    pub c0: f32,
    pub c6c: f32,
    pub c4: f32,
    pub scale: f32,
    pub bcc: bool,
    pub bd0: bool,
    pub bd1: bool,
    pub bcd: bool,
    pub bce: bool,
    pub bcf: bool,
}

/// 005f9e70: the cover portal query. Portal construction is modelled by
/// event names; returns the number of portals collected.
#[allow(clippy::too_many_arguments)]
pub fn cover_portals(
    p: &PortalParams,
    range_clamp: &dyn Fn(f32) -> u16,
    gather: &dyn Fn() -> Vec<u32>,
    index_count: &dyn Fn(u32) -> usize,
    index_at: &dyn Fn(u32, usize) -> u16,
    tri_flags: &dyn Fn(u32, u16) -> u32,
    centre: &dyn Fn(u32, u16) -> [f32; 3],
    normal: &dyn Fn(u32, u16) -> [f32; 3],
    edge_vertices: &dyn Fn(u32, u16, i32) -> ([f32; 3], [f32; 3]),
    side_test: &dyn Fn([f32; 2], [f32; 2], [f32; 2], [f32; 2]) -> bool,
    events: &mut Vec<&'static str>,
) -> u32 {
    events.push("resize_output");
    let zero = [0.0f32; 3];
    let mut dir = p.dir;
    let pos = p.start;
    let mut use_dir = true;
    if dir == zero {
        dir = p.start;
        use_dir = false;
    }
    let v = p.v;
    let v2 = [v[0], v[1]];
    let delta2 = [dir[0] - v[0], dir[1] - v[1]];
    let r1 = range_clamp(p.c0);
    let r2 = range_clamp(p.c6c);
    let radius_sq = p.radius * p.radius;
    let meshes = gather();
    let mut dists: Vec<f32> = Vec::new();
    let mut result: u32 = 0;
    for &mesh in &meshes {
        let count = index_count(mesh);
        for j in 0..count {
            let idx = index_at(mesh, j);
            let flags = tri_flags(mesh, idx);
            if flags & 0xfbe0000 == 0 {
                continue;
            }
            let c = centre(mesh, idx);
            let d = [dir[0] - c[0], dir[1] - c[1], dir[2] - c[2]];
            let mut len_sq = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
            if use_dir {
                let pc = [pos[0] - c[0], pos[1] - c[1], pos[2] - c[2]];
                if pc[0] * pc[0] + pc[1] * pc[1] + pc[2] * pc[2] > radius_sq {
                    continue;
                }
            } else if radius_sq < len_sq {
                continue;
            }
            let n = p.n;
            if p.bd0 {
                let e = [v[0] - c[0], v[1] - c[1], v[2] - c[2]];
                len_sq = e[0] * e[0] + e[1] * e[1] + e[2] * e[2];
                if n != zero {
                    let dot = e[0] * n[0] + e[1] * n[1] + e[2] * n[2];
                    len_sq = len_sq + dot * dot / len_sq * 2.0;
                }
            } else if n != zero {
                let dot = d[0] * n[0] + d[1] * n[1] + d[2] * n[2];
                len_sq = len_sq + dot * dot / len_sq * 2.0;
            }
            if d[2].abs() > p.c4 {
                continue;
            }
            let mut side = (c[1] - v2[1]) * delta2[1] + (c[0] - v2[0]) * delta2[0];
            if p.bce {
                side = -side;
            }
            if !p.bcd && !(side > 0.0) {
                continue;
            }
            let nrm = normal(mesh, idx);
            for k in 0..2i32 {
                let bits = ((flags >> (k * 6 + 0x10)) & 0xff) as u8;
                let ty = (bits & 0xf) as u16;
                let b1 = bits & 0x10 > 0;
                let b2 = bits & 0x20 > 0;
                if ty < 4 {
                    match ty {
                        2 => {
                            if p.bd1 {
                                continue;
                            }
                        }
                        _ => continue,
                    }
                } else if ty < if p.bcc { r1 } else { r2 } {
                    continue;
                }
                if !b1 && !b2 && ty > r1 && !p.bd1 {
                    continue;
                }
                let (first, second) = edge_vertices(mesh, idx, k);
                let edge_dir = [
                    second[0] - first[0],
                    second[1] - first[1],
                    second[2] - first[2],
                ];
                let mut mid = [
                    first[0] + edge_dir[0] * 0.5,
                    first[1] + edge_dir[1] * 0.5,
                    first[2] + edge_dir[2] * 0.5,
                ];
                let mut perp = [
                    edge_dir[1] * nrm[2] - edge_dir[2] * nrm[1],
                    edge_dir[2] * nrm[0] - edge_dir[0] * nrm[2],
                    0.0,
                ];
                let plen = (perp[0] * perp[0] + perp[1] * perp[1]).sqrt();
                if plen != 0.0 {
                    perp = [perp[0] / plen, perp[1] / plen, 0.0];
                }
                mid = [
                    mid[0] - perp[0] * p.scale,
                    mid[1] - perp[1] * p.scale,
                    mid[2] - perp[2] * p.scale,
                ];
                let mid2 = [mid[0], mid[1]];
                if !side_test(mid2, v2, [first[0], first[1]], [second[0], second[1]]) {
                    continue;
                }
                events.push("portal_build");
                events.push("portal_set");
                events.push("portal_configure");
                let mut at = 0usize;
                if result > 0 {
                    loop {
                        if p.bcf {
                            if dists[at] < len_sq {
                                break;
                            }
                        } else if dists[at] > len_sq {
                            break;
                        }
                        at += 1;
                        if at >= result as usize {
                            break;
                        }
                    }
                }
                dists.insert(at, len_sq);
                events.push("portal_insert");
                result += 1;
                if result >= p.max_count {
                    return result;
                }
            }
        }
    }
    result
}

/// 005ff620: registry insert-or-update for a batch of objects.
pub fn registry_update(
    keys: &[u32],
    present: &mut Vec<u32>,
    events: &mut Vec<&'static str>,
) -> bool {
    events.push("lock_acquire");
    for &key in keys {
        if !present.contains(&key) {
            events.push("entry_create");
            present.push(key);
            events.push("entry_insert");
        } else {
            events.push("entry_update");
        }
    }
    events.push("lock_release");
    true
}

/// 005faa80: the sampling benchmark; always returns zero.
#[allow(clippy::too_many_arguments)]
pub fn sample_benchmark(
    interior: bool,
    grid: (i32, i32),
    position: [f32; 3],
    mode: i32,
    count: u32,
    flag_query: &dyn Fn() -> bool,
    random_in_cell: &dyn Fn([f32; 3]) -> Option<[f32; 3]>,
    random_range: &dyn Fn(f32, f32) -> f32,
    events: &mut Vec<&'static str>,
) -> f32 {
    let range = 500.0f32;
    let (x0, y0, x1, y1) = if interior {
        (-range, -range, range, range)
    } else {
        let gx = (grid.0 << 12) as f32;
        let gy = (grid.1 << 12) as f32;
        (gx, gy, gx + 4096.0, gy + 4096.0)
    };
    if !flag_query() {
        return 0.0;
    }
    events.push("acquire_mesh");
    let mut points: Vec<[f32; 3]> = Vec::new();
    if mode == 2 {
        let mut i = 0;
        while i < count {
            match random_in_cell(position) {
                Some(pt) => {
                    points.push(pt);
                    i += 1;
                }
                None => continue,
            }
        }
    } else {
        for _ in 0..count {
            points.push([
                random_range(x0, x1),
                random_range(y0, y1),
                position[2],
            ]);
        }
    }
    for k in 0..count as usize {
        match mode {
            0 => {
                let n = count as usize;
                let _p1 = points[k % n];
                let _p2 = points[(k + 1) % n];
                let _p3 = points[(k + 2) % n];
                let _p4 = points[(k + 3) % n];
                events.push("bench_geometry_a");
                events.push("bench_geometry_b");
            }
            1 => events.push("bench_cover_query"),
            2 => events.push("bench_solve"),
            _ => {}
        }
    }
    0.0
}

/// 005f50d0: builds a teleport path between two locations.
#[allow(clippy::too_many_arguments)]
pub fn teleport_path(
    origin_valid: &dyn Fn() -> bool,
    dest_valid: &dyn Fn() -> bool,
    info_search: &dyn Fn() -> Option<(Vec<u32>, Vec<Option<u32>>)>,
    space_of: &dyn Fn(u32) -> (u32, u32, bool),
    door_link: &dyn Fn(u32) -> [f32; 3],
    fallback: &dyn Fn() -> bool,
    events: &mut Vec<&'static str>,
) -> bool {
    if origin_valid() && dest_valid() {
        if let Some((infos, doors)) = info_search() {
            let (w, c, b) = space_of(infos[0]);
            let _ = (w, c, b);
            events.push("add_space");
            for (i, door) in doors.iter().enumerate() {
                if let Some(door) = door {
                    let _link = door_link(*door);
                    events.push("add_door");
                    let (w, c, b) = space_of(infos[i + 1]);
                    let _ = (w, c, b);
                    events.push("add_space");
                }
            }
            events.push("set_start_end");
            return true;
        }
    }
    fallback()
}
