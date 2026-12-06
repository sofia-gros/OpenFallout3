//! Navmesh edge expansion with full cost trace (address in MAPPING.md).
//! Mesh, door and hash operations are named seams; constants are original.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pt3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl Pt3 {
    pub fn sub(self, o: Pt3) -> Pt3 { Pt3 { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z } }
    pub fn sqr_len(self) -> f32 { self.x * self.x + self.y * self.y + self.z * self.z }
    pub fn planar_len(self) -> f32 { (self.x * self.x + self.y * self.y).sqrt() }
    pub fn magnitude(self) -> f32 { (self.x * self.x + self.y * self.y + self.z * self.z).sqrt() }
}

/// Triangle flag predicates, bit positions exactly as in the original type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TriFlags(pub u32);
impl TriFlags {
    pub fn edge_flag(self, edge: i32) -> bool { ((1u32 << edge) & self.0) != 0 }
    pub fn flag4(self) -> bool { ((self.0 >> 4) & 1) != 0 }
    pub fn flag6(self) -> bool { ((self.0 >> 6) & 1) != 0 }
    pub fn crouch(self) -> bool { ((self.0 >> 9) & 1) != 0 }
    pub fn door(self) -> bool { ((self.0 >> 12) & 1) != 0 }
    pub fn static_avoid(self) -> bool { ((self.0 >> 31) & 1) != 0 }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Request {
    pub max_distance: f32,
    pub destination: Pt3,
    pub no_doors: bool,
    pub ignore_locks: bool,
    pub radius: f32,
    pub allow_crouch: bool,
    pub prefer_crouch: bool,
    pub use_direction: bool,
    pub has_avoid: bool,
    pub source_id: i32,
}

/// Adjacent-triangle data supplied by the mesh seam for one edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Adj {
    pub mesh: i32,
    pub tri: u16,
    pub edge: i32,
    pub flags: TriFlags,
    pub center: Pt3,
    pub edge_type: Option<i32>,
    pub door_form: Option<u32>,
    pub static_weights: Option<&'static [f32]>,
    pub edge_a: Pt3,
    pub edge_b: Pt3,
}

/// Door seam results for one door triangle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoorInfo {
    pub locked: bool,
    pub access_ok: bool,
    pub base_is_openable: bool,
}

/// Wrap a value into range exactly as the original helper: only when
/// upper > lower; above upper wraps from lower, below lower wraps from
/// upper, both via the truncated remainder (fmod) over the span.
pub fn wrap_range(value: &mut f32, lower: f32, upper: f32) {
    if upper > lower {
        if *value > upper {
            *value = (*value - lower) % (upper - lower) + lower;
        } else if *value < lower {
            *value = (*value - upper) % (upper - lower) + upper;
        }
    }
}

/// 005ccc70: for edges 0,1,2 in order, expand the current node.
/// Gates, in original order per edge: allowed-portal gate (only when the
/// portal list seam exists and the edge flag is set; a portal not in the
/// list skips the edge); adjacency seam must succeed; edge-info type 1
/// skips; expanding into the same mesh+tri skips; max-distance gate uses
/// the adjacent centre vs the request destination (squared, strict >);
/// door triangles: no-doors skips, otherwise a found door that is locked
/// (when locks are not ignored) skips, access-test failure skips, and an
/// openable door base sets door factor 100 (a missing door record leaves
/// the factor at 1); radius seam threshold plus flag4 skips; stance:
/// crouch forbidden skips a crouch neighbour, differing crouch gives
/// stance 5, both crouch gives 4, else 1; revisit factor 100 when the
/// prior-edge list contains (mesh, tri, edge) of the current node.
/// Cost: planar length centre-to-centre, flag6 scales by
/// 0.009999999776482582, avoid seam scales by 1+avoid when avoid > 0,
/// static avoid multiplies by the summed weights, edge width gives
/// narrow = clamp(1 - width * 0.001953125, 0, 1) and cost *= narrow*0.5+0.5,
/// then *= stance, revisit, door factor; the direction block (when
/// enabled) wraps the heading difference into [-pi, pi], takes fabs, and
/// scales by fabs(node_len - (pi - angle) * goal_len / pi) * the
/// direction-scale seam. Finally cost += current cost and the hash seam
/// decides: 0 = created (init seam runs, then falls through), 1 = improved:
/// in both cases the result link is set to (current mesh, current tri,
/// edge) and the result is added to connections; 2 = kept: nothing.
/// Always returns true.
#[allow(clippy::too_many_arguments)]
pub fn v005ccc70(
    cur_mesh: i32,
    cur_tri: u16,
    cur_flags: TriFlags,
    cur_center: Pt3,
    cur_cost: f32,
    request: &Request,
    allowed_portals: Option<&[i32]>,
    prior_edges: &[(i32, u16, i32)],
    radius_threshold: f32,
    direction_scale: f32,
    start: Pt3,
    goal: Pt3,
    mut portal_of: impl FnMut(i32) -> i32,
    mut adjacency: impl FnMut(i32) -> Option<Adj>,
    mut door: impl FnMut(u32, i32) -> Option<DoorInfo>,
    mut avoid: impl FnMut(Pt3) -> f32,
    mut heading: impl FnMut(Pt3) -> f32,
    mut lookup: impl FnMut(u32, f32) -> (i32, usize),
    mut init_node: impl FnMut(usize, i32, u16),
    connections: &mut Vec<(usize, i32, u16, i32)>,
) -> bool {
    for edge in 0..3i32 {
        if let Some(list) = allowed_portals {
            if cur_flags.edge_flag(edge) {
                let portal = portal_of(edge);
                if !list.contains(&portal) {
                    continue;
                }
            }
        }
        let adj = match adjacency(edge) {
            Some(a) => a,
            None => continue,
        };
        if adj.edge_type == Some(1) {
            continue;
        }
        if cur_mesh == adj.mesh && cur_tri == adj.tri {
            continue;
        }
        if request.max_distance > 0.0 {
            let diff = adj.center.sub(request.destination);
            if diff.sqr_len() > request.max_distance * request.max_distance {
                continue;
            }
        }
        let mut door_factor: f32 = 1.0;
        if adj.flags.door() {
            if request.no_doors {
                continue;
            }
            if let Some(form) = adj.door_form {
                if let Some(d) = door(form, request.source_id) {
                    if !request.ignore_locks {
                        if d.locked {
                            continue;
                        }
                        if !d.access_ok {
                            continue;
                        }
                    }
                    if d.base_is_openable {
                        door_factor = 100.0;
                    }
                }
            }
        }
        if request.radius > radius_threshold && adj.flags.flag4() {
            continue;
        }
        let mut stance: f32 = 1.0;
        let adj_crouch = adj.flags.crouch();
        let here_crouch = cur_flags.crouch();
        if !request.allow_crouch && !request.prefer_crouch {
            if adj_crouch {
                continue;
            }
        } else if adj_crouch != here_crouch {
            stance = 5.0;
        } else if adj_crouch {
            stance = 4.0;
        }
        let mut revisit: f32 = 1.0;
        for &(m, t, e) in prior_edges {
            if t == cur_tri && m == cur_mesh && e == edge {
                revisit = 100.0;
                break;
            }
        }
        let mut cost = adj.center.sub(cur_center).planar_len();
        if adj.flags.flag6() {
            cost *= 0.009999999776482582f32;
        }
        if request.has_avoid {
            let a = avoid(adj.center);
            if a > 0.0 {
                cost *= 1.0 + a;
            }
        }
        if adj.flags.static_avoid() {
            if let Some(weights) = adj.static_weights {
                let mut sum: f32 = 0.0;
                for &w in weights {
                    sum = w + sum;
                }
                cost *= sum;
            }
        }
        let width = adj.edge_a.sub(adj.edge_b).planar_len();
        let mut narrow = 1.0 - width * 0.001953125f32;
        if narrow > 1.0 {
            narrow = 1.0;
        } else if narrow < 0.0 {
            narrow = 0.0;
        }
        cost *= narrow * 0.5 + 0.5;
        cost *= stance;
        cost *= revisit;
        cost *= door_factor;
        if request.use_direction {
            let goal_dir = start.sub(goal);
            let node_dir = adj.center.sub(goal);
            let goal_heading = heading(goal_dir);
            let node_heading = heading(node_dir);
            let mut angle = node_heading - goal_heading;
            wrap_range(&mut angle, -3.14159274f32, 3.14159274f32);
            angle = angle.abs();
            let goal_len = goal_dir.magnitude();
            let adjusted = (3.1415927410125732f32 - angle) * goal_len / 3.1415927410125732f32;
            let node_len = node_dir.magnitude();
            cost *= (node_len - adjusted).abs() * direction_scale;
        }
        cost += cur_cost;
        let key = ((adj.mesh as u32) << 16) | adj.tri as u32;
        let (code, result) = lookup(key, cost);
        match code {
            0 => {
                init_node(result, adj.mesh, adj.tri);
                connections.push((result, cur_mesh, cur_tri, edge));
            }
            1 => {
                connections.push((result, cur_mesh, cur_tri, edge));
            }
            _ => {}
        }
    }
    true
}
