//! Neighbour expansion of the directed search (005ce550) and the info-graph expansion
//! (005dc1c0). Pool semantics match m03/m04. Callees and globals are seams.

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
    pub fn len3(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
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

/// 005ce550: the direction starts as the zero point seam; with an avoid string present it
/// becomes unit(target - origin). A non-finite origin cost is reset to 0 in place. Per edge:
/// adjacency, type-1 record skip, door chain (teleport door raises the step multiplier to
/// 100.0), field-over-threshold flag-4 skip. Step = 2D centre distance times the multiplier
/// plus origin cost. With avoid: add the avoid seam value at the centre and the clamped
/// (at 0) dot of unit(centre - origin) with the direction, scaled by the 1e6 seam constant.
/// With a destination member: add the 2D centre-to-destination distance times the 10.0 seam
/// constant. On creation the node init is the matched sibling body with this search's target
/// and radius members (clamp(radius - distance, 0, radius), subtraction in double).
#[allow(clippy::too_many_arguments)]
pub fn v005ce550(
    nodes: &mut Vec<ExpNode>,
    origin: usize,
    no_doors: bool,
    request_field: f32,
    threshold_seam: f32,
    target: Pt,
    radius_member: f32,
    zero_point_seam: Pt,
    dest: Option<Pt>,
    mut adjacent_seam: impl FnMut(usize, u16, i32) -> Option<Adjacent>,
    mut edge_type_seam: impl FnMut(usize, u16, i32) -> Option<u32>,
    mut tri_flags_seam: impl FnMut(usize, u16) -> u32,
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
    let mut direction = zero_point_seam;
    if avoid_seam.is_some() {
        direction = target.sub(origin_pos).unitized();
    }
    if !nodes[origin].cost.is_finite() {
        nodes[origin].cost = 0.0;
    }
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
        let mut mult = 1.0f32;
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
                    mult = 100.0;
                }
            }
        }
        if request_field > threshold_seam && (tri_flags_seam(mesh, tri) >> 4 & 1 != 0) {
            continue;
        }
        let center = center_seam(mesh, tri);
        let delta = center.sub(origin_pos);
        let res = (delta.x * delta.x + delta.y * delta.y).sqrt();
        let mut cost = res * mult + origin_cost;
        if let Some(avoid) = avoid_seam.as_deref_mut() {
            cost += avoid(center);
            let normalized = delta.unitized();
            let dotted = normalized.dot(direction);
            let clamped = if (dotted as f64) < 0.0 { 0.0 } else { dotted };
            cost += clamped * 1_000_000.0f32;
        }
        if let Some(dest) = dest {
            let d = center.sub(dest);
            let res2 = (d.x * d.x + d.y * d.y).sqrt();
            cost += res2 * 10.0;
        }
        let key = (key_id << 16) | tri as u32;
        let (status, idx) = pool_get_or_create(nodes, key, cost);
        match status {
            0 => {
                nodes[idx].mesh = mesh;
                nodes[idx].tri = tri;
                nodes[idx].pos = center;
                let d = center.sub(target);
                let distance = d.len3();
                let mut q = (radius_member as f64 - distance as f64) as f32;
                if q > radius_member {
                    q = radius_member;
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

/// One info-graph vertex for 005dc1c0.
#[derive(Debug, Clone, PartialEq)]
pub struct Info {
    pub stored: f32,
    pub position: Pt,
    pub connected: Vec<Option<usize>>,
    pub preferred: Vec<Option<usize>>,
    pub doors: Vec<Option<DoorRef>>,
}

/// A door reference of an info vertex.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoorRef {
    pub id: i32,
    pub disabled: bool,
}

/// Teleport facts of one door, gathered through seams.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Teleport {
    pub linked_pos: Pt,
    pub door_pos: Pt,
    pub linked_info: Option<usize>,
}

/// One pooled info node.
#[derive(Debug, Clone, PartialEq)]
pub struct InfoNode {
    pub key: usize,
    pub cost: f32,
    pub heuristic: f32,
    pub resolver: usize,
    pub open_link: Option<i32>,
}

fn info_pool(nodes: &mut Vec<InfoNode>, key: usize, cost: f32) -> (u8, usize) {
    for (i, n) in nodes.iter().enumerate() {
        if n.key == key {
            if cost < n.cost {
                nodes[i].cost = cost;
                return (1, i);
            }
            return (2, i);
        }
    }
    nodes.push(InfoNode { key, cost, heuristic: 0.0, resolver: 0, open_link: None });
    (0, nodes.len() - 1)
}

/// 005dc1c0: expansion over the info graph. The multiplier is 1 - stored * 100 clamped to
/// [0.1, 1.0] (upper bound tested first). Connected list: cost = distance * multiplier * 3 +
/// initial cost; preferred list: cost = distance * multiplier + initial cost. Distances run
/// between the start position (when the side is the start info) or the vertex position, and the
/// goal position (when the side is the goal info) or the other vertex position. On creation the
/// resolver is set and the heuristic is goal distance * 0.1 with the heuristic member set, else
/// 1.0; the open link is cleared and the node appended.
/// The door pass runs only with an actor present or disposition ALLOW (1): per door reference
/// (missing and disabled skipped) the access seam yields (can, locked); when not can or locked,
/// disposition decides: ALLOW keeps cost 0, PENALIZE (2) sets the penalty seam, IGNORE (0)
/// skips. A teleport-type door then overwrites the door cost with the penalty seam regardless.
/// PENALIZE with a set penalise-check seam skips. Missing teleport data skips. The connection
/// cost is (distance from start point to the linked door position + distance from the door
/// position to the goal point) * multiplier * 3 + initial + door cost; on creation the heuristic
/// is the parent heuristic * 2 with the member set, else 1.0, and the open link is the door.
#[allow(clippy::too_many_arguments)]
pub fn v005dc1c0(
    nodes: &mut Vec<InfoNode>,
    infos: &[Info],
    current: usize,
    initial_cost: f32,
    parent_heuristic: f32,
    start_info: usize,
    goal_info: usize,
    start_pos: Pt,
    goal_pos: Pt,
    use_heuristic: bool,
    actor_present: bool,
    lock_disposition: i32,
    lock_penalty_seam: f32,
    mut door_access_seam: impl FnMut(i32) -> (bool, bool),
    mut door_teleport_type_seam: impl FnMut(i32) -> bool,
    mut door_penalise_check_seam: impl FnMut(i32) -> bool,
    mut door_teleport_seam: impl FnMut(i32) -> Option<Teleport>,
    output: &mut Vec<usize>,
) -> bool {
    let cur = &infos[current];
    let mut multiplier = 1.0 - cur.stored * 100.0;
    if multiplier > 1.0 {
        multiplier = 1.0;
    } else if multiplier < 0.1 {
        multiplier = 0.1;
    }
    let start_pt = if current == start_info { start_pos } else { cur.position };
    for &next in &cur.connected {
        let next = match next {
            Some(n) => n,
            None => continue,
        };
        let goal_pt = if next == goal_info { goal_pos } else { infos[next].position };
        let cost = goal_pt.sub(start_pt).len3() * multiplier * 3.0 + initial_cost;
        let (status, idx) = info_pool(nodes, next, cost);
        match status {
            0 => {
                nodes[idx].resolver = next;
                nodes[idx].heuristic = if use_heuristic {
                    goal_pos.sub(infos[next].position).len3() * 0.1
                } else {
                    1.0
                };
                nodes[idx].open_link = None;
                output.push(idx);
            }
            1 => {
                nodes[idx].open_link = None;
                output.push(idx);
            }
            _ => {}
        }
    }
    for &next in &cur.preferred {
        let next = match next {
            Some(n) => n,
            None => continue,
        };
        let goal_pt = if next == goal_info { goal_pos } else { infos[next].position };
        let cost = goal_pt.sub(start_pt).len3() * multiplier + initial_cost;
        let (status, idx) = info_pool(nodes, next, cost);
        match status {
            0 => {
                nodes[idx].resolver = next;
                nodes[idx].heuristic = if use_heuristic {
                    goal_pos.sub(infos[next].position).len3() * 0.1
                } else {
                    1.0
                };
                nodes[idx].open_link = None;
                output.push(idx);
            }
            1 => {
                nodes[idx].open_link = None;
                output.push(idx);
            }
            _ => {}
        }
    }
    if actor_present || lock_disposition == 1 {
        for door in &cur.doors {
            let door = match door {
                Some(d) => *d,
                None => continue,
            };
            if door.disabled {
                continue;
            }
            let (can, locked) = door_access_seam(door.id);
            let mut door_cost = 0.0f32;
            if !can || locked {
                match lock_disposition {
                    1 => {}
                    2 => door_cost = lock_penalty_seam,
                    _ => continue,
                }
            }
            if door_teleport_type_seam(door.id) {
                door_cost = lock_penalty_seam;
            }
            if lock_disposition == 2 && door_penalise_check_seam(door.id) {
                continue;
            }
            let teleport = match door_teleport_seam(door.id) {
                Some(t) => t,
                None => continue,
            };
            let next = match teleport.linked_info {
                Some(n) => n,
                None => continue,
            };
            let goal_pt = if next == goal_info { goal_pos } else { infos[next].position };
            let mut cost = teleport.linked_pos.sub(start_pt).len3()
                + goal_pt.sub(teleport.door_pos).len3();
            cost *= multiplier;
            cost *= 3.0;
            cost += initial_cost;
            cost += door_cost;
            let (status, idx) = info_pool(nodes, next, cost);
            match status {
                0 => {
                    nodes[idx].resolver = next;
                    nodes[idx].heuristic = if use_heuristic { parent_heuristic * 2.0 } else { 1.0 };
                    nodes[idx].open_link = Some(door.id);
                    output.push(idx);
                }
                1 => {
                    nodes[idx].open_link = Some(door.id);
                    output.push(idx);
                }
                _ => {}
            }
        }
    }
    true
}
