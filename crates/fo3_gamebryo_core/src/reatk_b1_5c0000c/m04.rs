//! Neighbour expansion of the line-of-sight search (005cf920) and the flee search (005cee70).
//! Pool semantics match m03. Callees and globals are seams.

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
    pub fn dot(self, o: Pt) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn len2d(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
    pub fn len3(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
    /// Unitize of the original headers: scale by 1/length when length > 1e-6, else zero.
    pub fn unitized(self) -> Pt {
        let len = self.len3();
        if len > 1e-6 {
            let r = 1.0 / len;
            Pt::new(self.x * r, self.y * r, self.z * r)
        } else {
            Pt::new(0.0, 0.0, 0.0)
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExpNode {
    pub key: u32,
    pub cost: f32,
    pub dist: f32,
    pub mesh: usize,
    pub tri: u16,
    pub pos: Pt,
    pub has_owner: bool,
    pub pred_mesh: usize,
    pub pred_tri: u16,
    pub pred_edge: i32,
}

impl ExpNode {
    fn blank(key: u32, cost: f32) -> Self {
        ExpNode {
            key,
            cost,
            dist: 0.0,
            mesh: 0,
            tri: 0,
            pos: Pt::new(0.0, 0.0, 0.0),
            has_owner: false,
            pred_mesh: 0,
            pred_tri: 0,
            pred_edge: 0,
        }
    }
}

pub fn pool_get_or_create(nodes: &mut Vec<ExpNode>, key: u32, cost: f32) -> (u8, usize) {
    for (i, n) in nodes.iter().enumerate() {
        if n.key == key {
            if cost < n.cost {
                nodes[i].cost = cost;
                return (1, i);
            }
            return (2, i);
        }
    }
    nodes.push(ExpNode::blank(key, cost));
    (0, nodes.len() - 1)
}

pub type Adjacent = (usize, u16, u32);

/// 005cf920: edges 0..3 in order. A present edge record of type 1 skips. A mesh change requires
/// the rooms seam to contain the new mesh id. A door triangle (flag 12): no-doors skips; the
/// door chain runs and a teleport door raises the modifier to 100.0. With max distance nonzero,
/// a candidate centre farther than it (squared compare) from the request position skips. With
/// the request field above the threshold seam, a flag-4 (bit 4) candidate skips. The step cost is
/// the 2D distance from the origin position to the candidate centre; with the direction member
/// set it is scaled by 1 - dot(unit(origin-destination), unit(origin-candidate)) and floored at
/// 0. The total is (origin cost + step) * (1 + avoid seam value) * modifier. On creation the
/// node is initialised inline: centre stored, dist = 2D distance to the destination when the
/// direction member is set (y lane squared first), else 0.
#[allow(clippy::too_many_arguments)]
pub fn v005cf920(
    nodes: &mut Vec<ExpNode>,
    origin: usize,
    no_doors: bool,
    request_field: f32,
    threshold_seam: f32,
    max_distance: f32,
    request_pos: Pt,
    use_direction: bool,
    destination: Pt,
    mut adjacent_seam: impl FnMut(usize, u16, i32) -> Option<Adjacent>,
    mut edge_type_seam: impl FnMut(usize, u16, i32) -> Option<u32>,
    mut tri_flags_seam: impl FnMut(usize, u16) -> u32,
    mut rooms_seam: impl FnMut(u32) -> bool,
    mut door_form_seam: impl FnMut(usize, u16) -> u32,
    mut door_lookup_seam: impl FnMut(u32) -> Option<i32>,
    mut door_pass_seam: impl FnMut(i32) -> bool,
    mut door_teleport_seam: impl FnMut(i32) -> bool,
    mut center_seam: impl FnMut(usize, u16) -> Pt,
    mut avoid_seam: Option<&mut dyn FnMut(Pt) -> f32>,
    output: &mut Vec<usize>,
) -> bool {
    let src_mesh = nodes[origin].mesh;
    let src_tri = nodes[origin].tri;
    let origin_pos = nodes[origin].pos;
    let origin_cost = nodes[origin].cost;
    for edge in 0..3i32 {
        let (mesh, tri, key_id) = match adjacent_seam(src_mesh, src_tri, edge) {
            Some(a) => a,
            None => continue,
        };
        if let Some(t) = edge_type_seam(src_mesh, src_tri, edge) {
            if t == 1 {
                continue;
            }
        }
        if mesh != src_mesh && !rooms_seam(key_id) {
            continue;
        }
        let mut modifier = 1.0f32;
        if tri_flags_seam(mesh, tri) >> 12 & 1 != 0 {
            if no_doors {
                continue;
            }
            let form = door_form_seam(mesh, tri);
            if let Some(door) = door_lookup_seam(form) {
                if !door_pass_seam(door) {
                    continue;
                }
                if door_teleport_seam(door) {
                    modifier = 100.0;
                }
            }
        }
        if max_distance != 0.0 {
            let diff = center_seam(mesh, tri).sub(request_pos);
            if diff.dot(diff) > max_distance * max_distance {
                continue;
            }
        }
        if request_field > threshold_seam && (tri_flags_seam(mesh, tri) >> 4 & 1 != 0) {
            continue;
        }
        let candidate = center_seam(mesh, tri);
        let d = origin_pos.sub(candidate);
        let mut cost = (d.x * d.x + d.y * d.y).sqrt();
        let mut extra = 0.0f32;
        if let Some(avoid) = avoid_seam.as_deref_mut() {
            extra = avoid(candidate);
        }
        if use_direction {
            let dir_a = origin_pos.sub(destination).unitized();
            let dir_b = origin_pos.sub(candidate).unitized();
            cost *= 1.0 - dir_a.dot(dir_b);
            cost = cost.max(0.0);
        }
        cost = (origin_cost + cost) * (1.0 + extra);
        cost *= modifier;
        let key = (key_id << 16) | tri as u32;
        let (status, idx) = pool_get_or_create(nodes, key, cost);
        match status {
            0 => {
                nodes[idx].mesh = mesh;
                nodes[idx].tri = tri;
                nodes[idx].pos = candidate;
                nodes[idx].dist = if use_direction {
                    let dd = candidate.sub(destination);
                    (dd.y * dd.y + dd.x * dd.x).sqrt()
                } else {
                    0.0
                };
                nodes[idx].pred_mesh = src_mesh;
                nodes[idx].pred_tri = src_tri;
                nodes[idx].pred_edge = edge;
                output.push(idx);
            }
            1 => {
                nodes[idx].pred_mesh = src_mesh;
                nodes[idx].pred_tri = src_tri;
                nodes[idx].pred_edge = edge;
                output.push(idx);
            }
            _ => {}
        }
    }
    true
}

/// 005cee70: the flee search expansion. The origin position is the origin node's position when
/// it has an owner, else the flee request position. Per edge: adjacency, type-1 record skip,
/// door handling (modifier 1, teleport-type door record raises it to 100.0; the pass check is
/// fed the *other* request's source seam), radius-over-threshold flag-4 skip. The base cost is
/// the 2D step length times the modifier plus the origin cost. The extra cost adds the avoid
/// seam value, then max(1 - 2D distance to the flee point times the proximity scale seam, 0),
/// then the heading term max(dot(flee dir, step) / (flee length * step length), 0) with a zero
/// term when either length is zero. Total = base * (1 + extra). On creation the node init is the
/// matched sibling body: centre stored, dist = clamp(flee radius member - 3D distance to the
/// flee anchor member, 0, flee radius member), subtraction in double.
#[allow(clippy::too_many_arguments)]
pub fn v005cee70(
    nodes: &mut Vec<ExpNode>,
    origin: usize,
    no_doors: bool,
    flee_radius_field: f32,
    threshold_seam: f32,
    proximity_scale_seam: f64,
    flee_point: Pt,
    flee_anchor: Pt,
    flee_radius_member: f32,
    flee_request_pos: Pt,
    request_source: i32,
    mut adjacent_seam: impl FnMut(usize, u16, i32) -> Option<Adjacent>,
    mut edge_type_seam: impl FnMut(usize, u16, i32) -> Option<u32>,
    mut tri_flags_seam: impl FnMut(usize, u16) -> u32,
    mut door_form_seam: impl FnMut(usize, u16) -> u32,
    mut door_lookup_seam: impl FnMut(u32) -> Option<i32>,
    mut door_pass_seam: impl FnMut(i32, i32) -> bool,
    mut door_record_seam: impl FnMut(i32) -> bool,
    mut centroid_seam: impl FnMut(usize, u16) -> Pt,
    mut avoid_seam: Option<&mut dyn FnMut(Pt) -> f32>,
    output: &mut Vec<usize>,
) -> bool {
    let src_mesh = nodes[origin].mesh;
    let src_tri = nodes[origin].tri;
    let origin_pos = if nodes[origin].has_owner { nodes[origin].pos } else { flee_request_pos };
    let origin_cost = nodes[origin].cost;
    for edge in 0..3i32 {
        let (mesh, tri, key_id) = match adjacent_seam(src_mesh, src_tri, edge) {
            Some(a) => a,
            None => continue,
        };
        if let Some(t) = edge_type_seam(src_mesh, src_tri, edge) {
            if t == 1 {
                continue;
            }
        }
        let mut modifier = 1.0f32;
        if tri_flags_seam(mesh, tri) >> 12 & 1 != 0 {
            if no_doors {
                continue;
            }
            let form = door_form_seam(mesh, tri);
            if let Some(door) = door_lookup_seam(form) {
                if !door_pass_seam(request_source, door) {
                    continue;
                }
                if door_record_seam(door) {
                    modifier = 100.0;
                }
            }
        }
        if flee_radius_field > threshold_seam && (tri_flags_seam(mesh, tri) >> 4 & 1 != 0) {
            continue;
        }
        let candidate = centroid_seam(mesh, tri);
        let displacement = candidate.sub(origin_pos);
        let base = displacement.len2d() * modifier + origin_cost;
        let mut extra = 0.0f32;
        if let Some(avoid) = avoid_seam.as_deref_mut() {
            extra = avoid(candidate);
        }
        let flee_offset = candidate.sub(flee_point);
        extra += (1.0 - flee_offset.len2d() as f64 * proximity_scale_seam).max(0.0) as f32;
        let flee_dir = flee_point.sub(origin_pos);
        let flee_len = flee_dir.len3();
        let travel_len = displacement.len3();
        let directional = if flee_len != 0.0 && travel_len != 0.0 {
            (flee_dir.dot(displacement) / (flee_len * travel_len)).max(0.0)
        } else {
            0.0
        };
        extra += directional;
        let cost = base * (1.0 + extra);
        let key = (key_id << 16) | tri as u32;
        let (status, idx) = pool_get_or_create(nodes, key, cost);
        match status {
            0 => {
                nodes[idx].mesh = mesh;
                nodes[idx].tri = tri;
                nodes[idx].pos = candidate;
                let d = candidate.sub(flee_anchor);
                let distance = d.len3();
                let mut q = (flee_radius_member as f64 - distance as f64) as f32;
                if q > flee_radius_member {
                    q = flee_radius_member;
                } else if q < 0.0 {
                    q = 0.0;
                }
                nodes[idx].dist = q;
                nodes[idx].pred_mesh = src_mesh;
                nodes[idx].pred_tri = src_tri;
                nodes[idx].pred_edge = edge;
                output.push(idx);
            }
            1 => {
                nodes[idx].pred_mesh = src_mesh;
                nodes[idx].pred_tri = src_tri;
                nodes[idx].pred_edge = edge;
                output.push(idx);
            }
            _ => {}
        }
    }
    true
}
