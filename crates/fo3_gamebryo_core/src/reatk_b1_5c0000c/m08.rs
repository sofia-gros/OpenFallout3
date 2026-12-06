//! Reference-counted lookup use, the two-phase position query, the volume probe and the
//! boundary map construction. Callees and globals are seams.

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
    pub fn cross(self, o: Pt) -> Pt {
        Pt::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn len3(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
    pub fn unit_cross(self, o: Pt) -> Pt {
        let c = self.cross(o);
        let len = c.len3();
        if len > 1e-6 {
            c.scale(1.0 / len)
        } else {
            Pt::new(0.0, 0.0, 0.0)
        }
    }
}

/// Event kinds of 005c8f20: 1 = old object released to zero (destroyed), 2 = engine set-object,
/// 3 = engine apply-settings (default settings: time 0, five false flags), 4 = engine update,
/// 5 = manager erase, 6 = held object released to zero at scope end.
#[derive(Debug, Clone, PartialEq)]
pub struct LookupOutcome {
    pub found: bool,
    pub events: Vec<u8>,
    pub current: Option<(i32, i32)>,
}

/// 005c8f20: look the argument up in the manager table (entries are (key, object id, ref
/// count), matched through the equality seam). On a hit the held reference is reseated first:
/// a different old object is decremented (event 1 when it reaches zero), the found object is
/// stored and incremented. Then, in order: engine set-object with the found object, engine
/// apply-settings with a default settings block, engine update, and the manager erase of the
/// argument. The held reference is released at scope end (event 6 when it reaches zero).
pub fn v005c8f20(
    entries: &[(i32, i32, i32)],
    argument: i32,
    current: Option<(i32, i32)>,
    mut equal_seam: impl FnMut(i32, i32) -> bool,
) -> LookupOutcome {
    let mut events: Vec<u8> = Vec::new();
    let mut current = current;
    let found_entry = entries.iter().find(|e| equal_seam(argument, e.0)).copied();
    let found = found_entry.is_some();
    if let Some((_, obj, refs)) = found_entry {
        if let Some((old_id, old_refs)) = current {
            if old_id != obj {
                if old_refs - 1 == 0 {
                    events.push(1);
                }
                current = Some((obj, refs + 1));
            }
        } else {
            current = Some((obj, refs + 1));
        }
        events.push(2);
        events.push(3);
        events.push(4);
        events.push(5);
    }
    if let Some((_, refs)) = current {
        if refs - 1 == 0 {
            events.push(6);
        }
    }
    LookupOutcome { found, events, current }
}

/// 005d0a80: two-phase position query. The start entry is set from key a and its centroid seam
/// fills the start position; the length to the previous goal position is computed and the
/// lookup seam receives (mesh id of a << 16) | index of a with that length. A null key b
/// (modelled as None) clears the goal flag; otherwise the flag is set, the goal entry is set
/// from b and its centroid fills the goal position. The float argument is stored, the poll seam
/// (fed the thread id seam) fills the poll flag, and the check seam decides: a nonzero result
/// runs the finish seam with it and returns the default point; zero returns the result member
/// point seam. Returns (point, goal flag, stored float).
#[allow(clippy::too_many_arguments)]
pub fn v005d0a80(
    key_a: (u32, u16),
    key_b: Option<(u32, u16)>,
    default_point: Pt,
    goal_prev: Pt,
    result_point_seam: Pt,
    f: f32,
    thread_id_seam: u32,
    mut centroid_seam: impl FnMut(u32, u16) -> Pt,
    mut lookup_seam: impl FnMut(u32, f32),
    mut poll_seam: impl FnMut(u32) -> u8,
    mut check_seam: impl FnMut() -> u32,
    mut finish_seam: impl FnMut(u32),
) -> (Pt, u8, f32) {
    let start_pos = centroid_seam(key_a.0, key_a.1);
    let len = start_pos.sub(goal_prev).len3();
    lookup_seam((key_a.0 << 16) | key_a.1 as u32, len);
    let goal_flag = if key_b.is_none() {
        0u8
    } else {
        let b = key_b.unwrap();
        let _goal_pos = centroid_seam(b.0, b.1);
        1u8
    };
    let _poll_flag = poll_seam(thread_id_seam);
    let r = check_seam();
    if r != 0 {
        finish_seam(r);
        (default_point, goal_flag, f)
    } else {
        (result_point_seam, goal_flag, f)
    }
}

/// 005d0f30: the volume probe. The direction is point - center; when its length is below
/// 0.0001 the point is first shifted +10 in x. Scales are outer radius / length and
/// (spacing + outer radius) / length; the mid point is center + dir * inner scale, the origin
/// center + dir * outer scale, the axis the unit cross of the direction with the unit-z seam.
/// Three path checks (path seam) must pass in order: centre, left (origin/goal shifted by
/// -axis * spacing), right (+axis * spacing); any failure returns false. The mid point must
/// resolve through the sample seam; its height comes from the height seam. When the height is
/// negative and the goal is above the origin, the mid point is pulled back: reach = distance
/// to center - member seam - spacing, the flat direction is unitized (returning its length),
/// and when the rise squared does not exceed reach squared and the run sqrt(reach^2 - rise)
/// is below the flat length, the mid point shifts by (flat length - run) along the flat
/// direction. Finally the height is added to the mid z. Returns (ok, result, origin, axis).
#[allow(clippy::too_many_arguments)]
pub fn v005d0f30(
    point: Pt,
    center: Pt,
    mesh_info: i32,
    goal_info: i32,
    outer_radius: f32,
    spacing: f32,
    member_seam: f32,
    unit_z_seam: Pt,
    mut path_seam: impl FnMut(Pt, i32, Pt, i32) -> bool,
    mut sample_seam: impl FnMut(Pt, i32) -> Option<u16>,
    mut height_seam: impl FnMut(u16, Pt) -> f32,
) -> (bool, Option<Pt>, Pt, Pt) {
    let mut dir = point.sub(center);
    let mut len = dir.len3();
    if len < 0.0001 {
        dir = point;
        dir.x += 10.0;
        dir = dir.sub(center);
        len = dir.len3();
    }
    let inner_scale = outer_radius / len;
    let outer_scale = (spacing + outer_radius) / len;
    let mut mid = dir.scale(inner_scale).add(center);
    let origin = dir.scale(outer_scale).add(center);
    let axis = dir.unit_cross(unit_z_seam);
    let side = axis.scale(spacing);
    if !path_seam(origin, mesh_info, center, goal_info) {
        return (false, None, origin, axis);
    }
    if !path_seam(origin.sub(side), mesh_info, center.sub(side), goal_info) {
        return (false, None, origin, axis);
    }
    if !path_seam(origin.add(side), mesh_info, center.add(side), goal_info) {
        return (false, None, origin, axis);
    }
    let triangle = match sample_seam(mid, mesh_info) {
        Some(t) => t,
        None => return (false, None, origin, axis),
    };
    let height = height_seam(triangle, mid);
    if height < 0.0 && center.z - origin.z > 0.0 {
        let mut to_center = center.sub(mid);
        let distance = to_center.len3();
        let reach = distance - member_seam - spacing;
        to_center = to_center.scale(reach / distance);
        let top_z = mid.z + to_center.z;
        let mut flat = (to_center.x, to_center.y);
        let flat_len = {
            let l = (flat.0 * flat.0 + flat.1 * flat.1).sqrt();
            if l > 1e-6 {
                flat.0 *= 1.0 / l;
                flat.1 *= 1.0 / l;
                l
            } else {
                flat.0 = 0.0;
                flat.1 = 0.0;
                0.0
            }
        };
        let reach_sq = reach * reach;
        let mut rise = top_z - (mid.z + height);
        rise = rise * rise;
        if rise > reach_sq {
            return (false, None, origin, axis);
        }
        let run = (reach_sq - rise).sqrt();
        if run >= flat_len {
            return (false, None, origin, axis);
        }
        let shift = flat_len - run;
        flat.0 *= shift;
        flat.1 *= shift;
        mid.x += flat.0;
        mid.y += flat.1;
    }
    mid.z += height;
    (true, Some(mid), origin, axis)
}

/// Triangle facts for 005c1a20.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridTri {
    pub vertex: [u16; 3],
    pub neighbor: [u16; 3],
    pub flags: u32,
}

/// 005c1a20: build the boundary map and the per-triangle closest boundary vertex list. The
/// boundary map and the closest list are cleared first (not modelled). Every triangle edge
/// with no neighbour (0xffff) appends a boundary record to the incident entries of both its
/// endpoint vertices (find-or-create by vertex, insertion order); an edge with its flag bit
/// set appends a flagged record instead. Entries whose boundary + flagged total is not exactly
/// 2 are dropped. For the rest, the first/second records are (boundary 0, boundary 1), or
/// (boundary 0, flagged 0) when exactly one is boundary. The endpoint seam yields vertex-index
/// pairs; a shared endpoint becomes the centre and the pair is ordered around it, else the
/// entry is dropped. The two unit xy directions from the centre are tested: with a positive
/// dot, cross z below 0.1 passes (swapping the directions when cross z is positive); with a
/// non-positive dot, cross z below -0.1 passes. A failure is still accepted when exactly one
/// record was boundary. Accepted pairs are packed as (triangle & 0x3fff) | (edge << 14) per
/// record and inserted under the vertex. All incident entries are then destroyed (the count is
/// returned). Per triangle, the closest boundary vertex starts from a radius of
/// ((2D distance from triangle centre seam to vertex 0) + 128)^4 and improves over the boundary
/// map in insertion order when the 2D squared distance is strictly smaller and |z difference|
/// is below 180.0; 0xffff is appended when nothing qualifies.
pub fn v005c1a20(
    vertices: &[Pt],
    triangles: &[GridTri],
    mut endpoints_seam: impl FnMut(u16, i32) -> (usize, usize),
    mut centroid_seam: impl FnMut(u16) -> Pt,
) -> (Vec<(u16, (u16, u16))>, Vec<u16>, usize) {
    struct Incident {
        vertex: u16,
        boundary: Vec<(u16, i32)>,
        flagged: Vec<(u16, i32)>,
    }
    let mut incidents: Vec<Incident> = Vec::new();
    let mut find_or_create = |incidents: &mut Vec<Incident>, vertex: u16| -> usize {
        if let Some(i) = incidents.iter().position(|e| e.vertex == vertex) {
            i
        } else {
            incidents.push(Incident { vertex, boundary: Vec::new(), flagged: Vec::new() });
            incidents.len() - 1
        }
    };
    for (ti, tri) in triangles.iter().enumerate() {
        for edge in 0..3i32 {
            let eu = edge as usize;
            if tri.neighbor[eu] == 0xffff {
                let a = find_or_create(&mut incidents, tri.vertex[eu]);
                incidents[a].boundary.push((ti as u16, edge));
                let b = find_or_create(&mut incidents, tri.vertex[(eu + 1) % 3]);
                incidents[b].boundary.push((ti as u16, edge));
            } else if tri.flags & (1u32 << edge) != 0 {
                let a = find_or_create(&mut incidents, tri.vertex[eu]);
                incidents[a].flagged.push((ti as u16, edge));
                let b = find_or_create(&mut incidents, tri.vertex[(eu + 1) % 3]);
                incidents[b].flagged.push((ti as u16, edge));
            }
        }
    }
    let incident_count = incidents.len();
    let mut boundary_map: Vec<(u16, (u16, u16))> = Vec::new();
    for entry in &incidents {
        let boundary_count = entry.boundary.len();
        let total = boundary_count + entry.flagged.len();
        if total != 2 {
            continue;
        }
        let (first, second) = if boundary_count == total {
            (entry.boundary[0], entry.boundary[1])
        } else if boundary_count == 1 {
            (entry.boundary[0], entry.flagged[0])
        } else {
            continue;
        };
        let a = endpoints_seam(first.0, first.1);
        let b = endpoints_seam(second.0, second.1);
        let (selected_first, selected_second, center, outer_a, outer_b) =
            if a.0 == b.1 {
                (first, second, a.0, a.1, b.0)
            } else if a.1 == b.0 {
                (second, first, b.0, b.1, a.0)
            } else {
                continue;
            };
        let cp = vertices[center];
        let mut dir_a = Pt::new(vertices[outer_a].x - cp.x, vertices[outer_a].y - cp.y, 0.0);
        let mut dir_b = Pt::new(vertices[outer_b].x - cp.x, vertices[outer_b].y - cp.y, 0.0);
        dir_a = dir_a.unitized_xy();
        dir_b = dir_b.unitized_xy();
        let cross = dir_a.cross(dir_b);
        let dot = dir_a.x as f64 * dir_b.x as f64
            + dir_a.y as f64 * dir_b.y as f64
            + dir_a.z as f64 * dir_b.z as f64;
        let dot = dot as f32;
        let ok = if dot > 0.0 {
            if cross.z < 0.1 {
                if cross.z > 0.0 {
                    std::mem::swap(&mut dir_a, &mut dir_b);
                }
                true
            } else {
                false
            }
        } else {
            cross.z < -0.1
        };
        if !ok && boundary_count != 1 {
            continue;
        }
        let pack = |r: (u16, i32)| -> u16 { (r.0 & 0x3fff) | ((r.1 as u16) << 14) };
        boundary_map.push((entry.vertex, (pack(selected_first), pack(selected_second))));
    }
    let mut closest_list: Vec<u16> = Vec::new();
    for (ti, tri) in triangles.iter().enumerate() {
        let center = centroid_seam(ti as u16);
        let first = vertices[tri.vertex[0] as usize];
        let dx = first.x - center.x;
        let dy = first.y - center.y;
        let r0 = (dx as f64 * dx as f64 + dy as f64 * dy as f64).sqrt() as f32;
        let r1 = r0 + 128.0;
        let r2 = r1 * r1;
        let mut radius = r2 * r2;
        let mut closest = 0xffffu16;
        for &(vertex, _) in &boundary_map {
            let candidate = vertices[vertex as usize];
            let x = candidate.x - center.x;
            let y = candidate.y - center.y;
            let z = candidate.z - center.z;
            let distance = x * x + y * y;
            if distance < radius && (z as f64).abs() < 180.0 {
                radius = distance;
                closest = vertex;
            }
        }
        closest_list.push(closest);
    }
    (boundary_map, closest_list, incident_count)
}

impl Pt {
    /// Unitize in the xy plane with z zeroed first (the normalise used by 005c1a20, whose
    /// threshold behaviour matches the shared point unitize).
    pub fn unitized_xy(self) -> Pt {
        let len = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if len > 1e-6 {
            self.scale(1.0 / len)
        } else {
            Pt::new(0.0, 0.0, 0.0)
        }
    }
}
