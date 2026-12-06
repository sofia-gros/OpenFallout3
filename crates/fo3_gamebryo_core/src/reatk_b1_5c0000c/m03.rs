//! Neighbour expansion of the randomised and the cost-limited A* searches. The node pool follows
//! the semantics of the matched sibling implementation in the same original file: find by key;
//! a cheaper cost updates and requeues (status 1), a non-cheaper one leaves the node (status 2),
//! otherwise a node is created with the cost (status 0). Callees and globals are seams.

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
}

/// One pooled node. Meshes and triangles are indices into the caller's mesh table.
#[derive(Debug, Clone, PartialEq)]
pub struct ExpNode {
    pub key: u32,
    pub cost: f32,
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
            mesh: 0,
            tri: 0,
            pos: Pt::new(0.0, 0.0, 0.0),
            pred_mesh: 0,
            pred_tri: 0,
            pred_edge: 0,
        }
    }
}

/// Pool lookup shared by both expansions: returns (status, node index).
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

/// Adjacency answer: (adjacent mesh index, adjacent triangle, adjacent mesh key id).
pub type Adjacent = (usize, u16, u32);

fn emit(
    nodes: &mut Vec<ExpNode>,
    status: u8,
    idx: usize,
    adj_mesh: usize,
    adj_tri: u16,
    src_mesh: usize,
    src_tri: u16,
    edge: i32,
    init_seam: &mut impl FnMut(&mut ExpNode, usize, u16),
    output: &mut Vec<usize>,
) {
    match status {
        0 => {
            init_seam(&mut nodes[idx], adj_mesh, adj_tri);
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

/// 005cdc60: randomised edge order. direction = random seam % 6; the three edges visited are
/// start = direction / 2, then advancing by step = (direction & 1) + 1 modulo 3, the advance and
/// the remaining-count decrement happening after every body execution, skips included.
/// Per visited edge: no adjacency seam result skips. If the source triangle's flag bit for this
/// edge is set and its edge record exists with type 1, skip. If the adjacent triangle has flag
/// 12: reject-doors skips; otherwise the door seam chain runs (form id, door lookup, pass check);
/// a failing pass check skips, and a set door record flag replaces the multiplier 1.0 with the
/// door multiplier seam. If obstacle limit > obstacle threshold seam and the adjacent triangle
/// has flag 4, skip. The cost is the multiplier when it differs from 1.0, else 0.0. The pool key
/// is (adjacent mesh key << 16) | triangle. On created, the init seam fills the node; on created
/// or updated the predecessor fields are set from the source location and the node is appended
/// to the output. Always returns true.
#[allow(clippy::too_many_arguments)]
pub fn v005cdc60(
    nodes: &mut Vec<ExpNode>,
    source: usize,
    reject_doors: bool,
    obstacle_limit: f32,
    obstacle_threshold_seam: f32,
    door_multiplier_seam: f32,
    mut random_seam: impl FnMut() -> u32,
    mut adjacent_seam: impl FnMut(usize, u16, i32) -> Option<Adjacent>,
    mut tri_flags_seam: impl FnMut(usize, u16) -> u32,
    mut edge_type_seam: impl FnMut(usize, u16, i32) -> Option<u32>,
    mut door_form_seam: impl FnMut(usize, u16) -> u32,
    mut door_lookup_seam: impl FnMut(u32) -> Option<i32>,
    mut door_pass_seam: impl FnMut(i32) -> bool,
    mut door_record_seam: impl FnMut(i32) -> bool,
    mut init_seam: impl FnMut(&mut ExpNode, usize, u16),
    output: &mut Vec<usize>,
) -> bool {
    let direction = (random_seam() % 6) as i32;
    let start = direction / 2;
    let step = (direction & 1) + 1;
    let src_mesh = nodes[source].mesh;
    let src_tri = nodes[source].tri;
    for k in 0..3 {
        let edge = (start + k * step) % 3;
        let (adj_mesh, adj_tri, adj_key) = match adjacent_seam(src_mesh, src_tri, edge) {
            Some(a) => a,
            None => continue,
        };
        if tri_flags_seam(src_mesh, src_tri) & (1u32 << edge) != 0 {
            if let Some(t) = edge_type_seam(src_mesh, src_tri, edge) {
                if t == 1 {
                    continue;
                }
            }
        }
        let mut multiplier = 1.0f32;
        if tri_flags_seam(adj_mesh, adj_tri) >> 12 & 1 != 0 {
            if reject_doors {
                continue;
            }
            let form = door_form_seam(adj_mesh, adj_tri);
            if let Some(door) = door_lookup_seam(form) {
                if !door_pass_seam(door) {
                    continue;
                }
                if door_record_seam(door) {
                    multiplier = door_multiplier_seam;
                }
            }
        }
        if obstacle_limit > obstacle_threshold_seam
            && (tri_flags_seam(adj_mesh, adj_tri) >> 4 & 1 != 0)
        {
            continue;
        }
        let cost = if multiplier != 1.0 { multiplier } else { 0.0 };
        let key = (adj_key << 16) | adj_tri as u32;
        let (status, idx) = pool_get_or_create(nodes, key, cost);
        emit(nodes, status, idx, adj_mesh, adj_tri, src_mesh, src_tri, edge, &mut init_seam, output);
    }
    true
}

/// 005d05b0: edges in plain order 0, 1, 2. The type-1 edge record skip matches 005cdc60. The
/// cost is source cost + the 2D distance (sqrt of x and y lanes only) between the adjacent
/// triangle centroid seam and the source position; a cost above the max cost member skips,
/// before any door handling. Flag 12 on the adjacent triangle: reject-doors skips, the door
/// seam chain runs, a failing pass check skips, and a set door record flag skips outright
/// (unlike 005cdc60's multiplier). Pool, init seam, predecessor writes and output match 005cdc60.
#[allow(clippy::too_many_arguments)]
pub fn v005d05b0(
    nodes: &mut Vec<ExpNode>,
    source: usize,
    max_cost: f32,
    reject_doors: bool,
    mut adjacent_seam: impl FnMut(usize, u16, i32) -> Option<Adjacent>,
    mut tri_flags_seam: impl FnMut(usize, u16) -> u32,
    mut edge_type_seam: impl FnMut(usize, u16, i32) -> Option<u32>,
    mut centroid_seam: impl FnMut(usize, u16) -> Pt,
    mut door_form_seam: impl FnMut(usize, u16) -> u32,
    mut door_lookup_seam: impl FnMut(u32) -> Option<i32>,
    mut door_pass_seam: impl FnMut(i32) -> bool,
    mut door_record_seam: impl FnMut(i32) -> bool,
    mut init_seam: impl FnMut(&mut ExpNode, usize, u16),
    output: &mut Vec<usize>,
) -> bool {
    let src_mesh = nodes[source].mesh;
    let src_tri = nodes[source].tri;
    let src_pos = nodes[source].pos;
    let src_cost = nodes[source].cost;
    for edge in 0..3i32 {
        let (adj_mesh, adj_tri, adj_key) = match adjacent_seam(src_mesh, src_tri, edge) {
            Some(a) => a,
            None => continue,
        };
        if tri_flags_seam(src_mesh, src_tri) & (1u32 << edge) != 0 {
            if let Some(t) = edge_type_seam(src_mesh, src_tri, edge) {
                if t == 1 {
                    continue;
                }
            }
        }
        let c = centroid_seam(adj_mesh, adj_tri);
        let dx = c.x - src_pos.x;
        let dy = c.y - src_pos.y;
        let dist = (dx * dx + dy * dy).sqrt();
        let cost = src_cost + dist;
        if cost > max_cost {
            continue;
        }
        if tri_flags_seam(adj_mesh, adj_tri) >> 12 & 1 != 0 {
            if reject_doors {
                continue;
            }
            let form = door_form_seam(adj_mesh, adj_tri);
            if let Some(door) = door_lookup_seam(form) {
                if !door_pass_seam(door) {
                    continue;
                }
                if door_record_seam(door) {
                    continue;
                }
            }
        }
        let key = (adj_key << 16) | adj_tri as u32;
        let (status, idx) = pool_get_or_create(nodes, key, cost);
        emit(nodes, status, idx, adj_mesh, adj_tri, src_mesh, src_tri, edge, &mut init_seam, output);
    }
    true
}
