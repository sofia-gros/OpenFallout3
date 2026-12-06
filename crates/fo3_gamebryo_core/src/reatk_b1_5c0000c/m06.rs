//! Segment walking and the position/radius search entry points. Callees and globals are seams.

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
    pub fn sub(self, o: Pt) -> Pt {
        Pt::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn add(self, o: Pt) -> Pt {
        Pt::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn scale(self, s: f32) -> Pt {
        Pt::new(self.x * s, self.y * s, self.z * s)
    }
    pub fn len3(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
}

/// A triangle reference: mesh index, triangle, edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TriRef {
    pub mesh: usize,
    pub tri: u16,
    pub edge: i32,
}

/// Triangle facts for the walk: flags (bit 4 = blocked) and per-edge record types, already
/// resolved through the flag-bit and link-index rules of the original accessor.
#[derive(Debug, Clone, PartialEq)]
pub struct WalkTri {
    pub flags: u32,
    pub edge_types: [Option<i32>; 3],
}

/// Crossing answer of the segment/triangle seam.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crossing {
    pub result: i32,
    pub edge: i32,
    pub point: Pt,
}

/// 005c4a10: walk the segment from the start location toward the target across triangles. Each
/// round asks the crossing seam; a zero result ends the walk successfully with the current
/// reference and the (unchanged) end point. Otherwise the current reference becomes (mesh,
/// triangle, crossed edge) and the neighbour seam decides: no neighbour is blocked. With the
/// obstacle limit above the threshold seam, a blocked (bit 4) next triangle clears the allowed
/// flag; a type-1 edge record on the current edge is blocked regardless; a cleared allowed flag
/// is blocked. Blocked ends with the current reference and the crossing point, returning false.
/// On a mesh change the start point is reprojected through the projection seam onto the next
/// edge's endpoints and nudged 1 percent toward the edge midpoint; on the same mesh it becomes
/// the crossing point. `meshes` supplies triangle facts per (mesh, triangle).
#[allow(clippy::too_many_arguments)]
pub fn v005c4a10(
    meshes: &[Vec<WalkTri>],
    from: TriRef,
    from_point: Pt,
    target: Pt,
    obstacle_limit: f32,
    threshold_seam: f32,
    mut crossing_seam: impl FnMut(TriRef, Pt, Pt) -> Crossing,
    mut neighbour_seam: impl FnMut(TriRef) -> Option<TriRef>,
    mut endpoints_seam: impl FnMut(TriRef) -> (Pt, Pt),
    mut project_seam: impl FnMut(Pt, Pt, Pt, Pt) -> Pt,
) -> (bool, TriRef, Pt) {
    let mut cur = from;
    let mut start = from_point;
    let end = target;
    loop {
        let hit = crossing_seam(cur, start, end);
        if hit.result == 0 {
            return (true, cur, end);
        }
        let current = TriRef { mesh: cur.mesh, tri: cur.tri, edge: hit.edge };
        let next = match neighbour_seam(current) {
            Some(n) => n,
            None => return (false, current, hit.point),
        };
        let mut allowed = true;
        if obstacle_limit > threshold_seam
            && (meshes[next.mesh][next.tri as usize].flags >> 4 & 1 != 0)
        {
            allowed = false;
        }
        let record = meshes[current.mesh][current.tri as usize].edge_types[current.edge as usize];
        if let Some(t) = record {
            if t == 1 {
                return (false, current, hit.point);
            }
        }
        if !allowed {
            return (false, current, hit.point);
        }
        if cur.mesh != next.mesh {
            let (e0, e1) = endpoints_seam(next);
            let middle = e0.add(e1).scale(0.5);
            start = project_seam(e0, e1, hit.point, end);
            start = start.add(middle.sub(start).scale(0.01));
        } else {
            start = hit.point;
        }
        cur = next;
    }
}

/// Outcome bundle of the search entry points in this module.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchOutcome {
    pub found: bool,
    pub runtime_flag: bool,
    pub first_count: usize,
    pub second_count: usize,
}

/// 005d0840: store the input location and mode; zero the first output count when it has a
/// buffer, then the second likewise; run the reset seam. When the cell flag bit 1 is clear and
/// the cell load seam succeeds, a sample from the cell seam replaces the current point (centroid
/// seam) and marks the search sampled. The distance is the 3D length from the input point to
/// the (possibly replaced) current point; the register seam receives key (mesh id << 16) |
/// index and that distance. The thread seam sets the runtime flag. The find seam decides the
/// result; a found result is emitted through the emit seam (which may rewrite both counts).
#[allow(clippy::too_many_arguments)]
pub fn v005d0840(
    mesh_id: u32,
    index: u16,
    input_point: Pt,
    current_point: Pt,
    cell_flags: u8,
    first: (bool, usize),
    second: (bool, usize),
    mut reset_seam: impl FnMut(),
    mut cell_load_seam: impl FnMut() -> bool,
    mut cell_sample_seam: impl FnMut() -> Option<(usize, u16)>,
    mut centroid_seam: impl FnMut(usize, u16) -> Pt,
    mut register_seam: impl FnMut(u32, f32),
    mut thread_seam: impl FnMut() -> bool,
    mut find_seam: impl FnMut() -> Option<i32>,
    mut emit_seam: impl FnMut(i32, &mut usize, &mut usize),
) -> (SearchOutcome, Pt, bool) {
    let mut first_count = if first.0 { 0 } else { first.1 };
    let mut second_count = if second.0 { 0 } else { second.1 };
    reset_seam();
    let mut point = current_point;
    let mut sampled = false;
    if (cell_flags & 2) == 0 && cell_load_seam() {
        if let Some((mesh, sample_index)) = cell_sample_seam() {
            point = centroid_seam(mesh, sample_index);
            sampled = true;
        }
    }
    let displacement = input_point.sub(point);
    let distance = displacement.len3();
    let key = (mesh_id << 16) | index as u32;
    register_seam(key, distance);
    let runtime_flag = thread_seam();
    let found = find_seam();
    if let Some(result) = found {
        emit_seam(result, &mut first_count, &mut second_count);
    }
    (
        SearchOutcome {
            found: found.is_some(),
            runtime_flag,
            first_count,
            second_count,
        },
        point,
        sampled,
    )
}

/// 005cdf00: the radius search. The random radius is (maximum - minimum) * float(random seam)
/// * scale seam + minimum, the product widening to double before the final cast. The projected
/// point starts as the zero point seam with range 0; a projection seam, when present, rewrites
/// both. The sampled point is the centroid seam of the input location; the remaining range is
/// clamp(projected range - distance, 0, projected range) with the subtraction in double. The
/// register seam receives the key and the remaining range. After the thread seam, the result is
/// the find seam's answer or the fallback member; a present result is emitted. The return value
/// is whether the first output count is nonzero after emission.
#[allow(clippy::too_many_arguments)]
pub fn v005cdf00(
    config_pos: Pt,
    minimum: f32,
    maximum: f32,
    mesh_id: u32,
    index: u16,
    mesh: usize,
    zero_point_seam: Pt,
    random_scale_seam: f64,
    fallback: Option<i32>,
    first_count0: usize,
    second_count0: usize,
    mut random_seam: impl FnMut() -> u32,
    mut projection_seam: Option<&mut dyn FnMut(Pt, Pt) -> (f32, Pt)>,
    mut centroid_seam: impl FnMut(usize, u16) -> Pt,
    mut register_seam: impl FnMut(u32, f32),
    mut thread_seam: impl FnMut() -> bool,
    mut find_seam: impl FnMut() -> Option<i32>,
    mut emit_seam: impl FnMut(i32, &mut usize, &mut usize),
) -> (bool, f32, bool) {
    let random_radius = ((maximum - minimum) * (random_seam() as f32)) as f64 * random_scale_seam;
    let random_radius = (random_radius + minimum as f64) as f32;
    let mut projected = zero_point_seam;
    let mut projected_range = 0.0f32;
    if let Some(projection) = projection_seam.as_deref_mut() {
        let (range, out) = projection(config_pos, projected);
        projected = out;
        projected_range = range;
    }
    let sampled = centroid_seam(mesh, index);
    let displacement = sampled.sub(projected);
    let squared = displacement.x * displacement.x
        + displacement.y * displacement.y
        + displacement.z * displacement.z;
    let distance = squared.sqrt();
    let mut remaining = (projected_range as f64 - distance as f64) as f32;
    if remaining > projected_range {
        remaining = projected_range;
    } else if remaining < 0.0 {
        remaining = 0.0;
    }
    let key = (mesh_id << 16) | index as u32;
    register_seam(key, remaining);
    let runtime_flag = thread_seam();
    let result = find_seam().or(fallback);
    let mut first_count = first_count0;
    let mut second_count = second_count0;
    if let Some(r) = result {
        emit_seam(r, &mut first_count, &mut second_count);
    }
    (first_count != 0, random_radius, runtime_flag)
}

/// One entry of the 005cd600 entry list: disabled flag and the form it may yield.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Entry {
    pub disabled: bool,
    pub form: Option<i32>,
}

/// 005cd600: the two-location search. Output counts are zeroed when their buffers exist; the
/// reset seam runs. Start and goal points come from the centroid seam; the stored radius member
/// is the start-goal distance times 2.0, and the register seam receives (mesh id << 16) | start
/// index with the distance computed a second time (same value). With an entry list present,
/// each entry that is not disabled and yields a form fills the held slot of the same index.
/// The thread seam sets the runtime flag; the find seam or the fallback member supplies the
/// result, which is emitted when present. Returns (found as 0/1, stored radius, held forms,
/// runtime flag).
#[allow(clippy::too_many_arguments)]
pub fn v005cd600(
    from: (usize, u32, u16),
    to: (usize, u32, u16),
    entries: Option<&[Entry]>,
    fallback: Option<i32>,
    first: (bool, usize),
    second: (bool, usize),
    mut reset_seam: impl FnMut(),
    mut centroid_seam: impl FnMut(usize, u16) -> Pt,
    mut register_seam: impl FnMut(u32, f32),
    mut thread_seam: impl FnMut() -> bool,
    mut find_seam: impl FnMut() -> Option<i32>,
    mut emit_seam: impl FnMut(i32, &mut usize, &mut usize),
) -> (u8, f32, Vec<Option<i32>>, bool) {
    let mut first_count = if first.0 { 0 } else { first.1 };
    let mut second_count = if second.0 { 0 } else { second.1 };
    reset_seam();
    let start_point = centroid_seam(from.0, from.2);
    let goal_point = centroid_seam(to.0, to.2);
    let radius = start_point.sub(goal_point).len3() * 2.0;
    let dist = start_point.sub(goal_point).len3();
    register_seam((from.1 << 16) | from.2 as u32, dist);
    let mut held: Vec<Option<i32>> = Vec::new();
    if let Some(list) = entries {
        held = vec![None; list.len()];
        for (i, entry) in list.iter().enumerate() {
            if !entry.disabled {
                if let Some(form) = entry.form {
                    held[i] = Some(form);
                }
            }
        }
    }
    let runtime_flag = thread_seam();
    let found = find_seam();
    let (result_flag, effective) = match found {
        Some(r) => (1u8, Some(r)),
        None => (0u8, fallback),
    };
    if let Some(r) = effective {
        emit_seam(r, &mut first_count, &mut second_count);
    }
    let _ = (first_count, second_count);
    (result_flag, radius, held, runtime_flag)
}
