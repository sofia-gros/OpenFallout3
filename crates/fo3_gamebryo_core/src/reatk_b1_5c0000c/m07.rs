//! Path smoothing: node building, left/right edge classification, path offsetting and the
//! smoother driver. Callees and globals are seams.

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
    pub fn dot(self, o: Pt) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn sq(self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
    /// The unitize used by 005d4d10: when the length exceeds the epsilon seam, scale by
    /// 1/length, else zero the vector.
    pub fn unitized_eps(self, eps_seam: f32) -> Pt {
        let len = self.sq().sqrt();
        if len > eps_seam {
            self.scale(1.0 / len)
        } else {
            Pt::new(0.0, 0.0, 0.0)
        }
    }
    /// The unitize used by 005d5ef0: threshold 1e-6.
    pub fn unitized(self) -> Pt {
        let len = self.sq().sqrt();
        if len > 1e-6 {
            self.scale(1.0 / len)
        } else {
            Pt::new(0.0, 0.0, 0.0)
        }
    }
}

/// Link triple carried by a chain entry: (first word, second word, third word) plus its vertex.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Link {
    pub a: i32,
    pub b: u16,
    pub c: i32,
    pub vertex: u16,
}

/// One smoothing node built by 005d4d10.
#[derive(Debug, Clone, PartialEq)]
pub struct SmoothNode {
    pub kind: i32,
    pub position: Pt,
    pub radius: f32,
    pub link: Link,
    pub before: Pt,
    pub after: Pt,
    pub scale: f32,
    pub next: i32,
    pub mark: i32,
    pub vertex: u16,
}

/// Builder state for 005d4d10.
#[derive(Debug, Default)]
pub struct Builder {
    pub positive: Vec<SmoothNode>,
    pub negative: Vec<SmoothNode>,
    pub all: Vec<SmoothNode>,
}

/// 005d4d10: build one node at a chain index. before = start - position at index 0 else
/// previous point - position; after = end - position at the last index else next point -
/// position. Both z lanes are zeroed, then both are unitized with the epsilon seam. The cross
/// product is before x after when reversed, else after x before. At interior indices the node
/// is rejected when the dot is positive and the cross z fails to be below the first threshold
/// seam, or the dot is not positive and the cross z fails to be below the second threshold
/// seam. The node takes kind = not-reversed, the entry link, scale 1, radius = radius object
/// seam times the radius scale seam (double product), mark -1, and next = the count of the
/// side list it joins (positive when reversed, else negative); the entry's output index is set
/// to that next value. The node is appended to the all list, then to its side list.
#[allow(clippy::too_many_arguments)]
pub fn v005d4d10(
    builder: &mut Builder,
    points: &[Pt],
    links: &[Link],
    output_indices: &mut [i32],
    index: usize,
    reverse: bool,
    start: Pt,
    end: Pt,
    radius_object_seam: f32,
    radius_scale_seam: f64,
    eps_seam: f32,
    threshold_a_seam: f64,
    threshold_b_seam: f64,
) -> bool {
    let position = points[index];
    let mut before = if index == 0 {
        start.sub(position)
    } else {
        points[index - 1].sub(position)
    };
    let mut after = if index == points.len() - 1 {
        end.sub(position)
    } else {
        points[index + 1].sub(position)
    };
    after.z = 0.0;
    before.z = 0.0;
    before = before.unitized_eps(eps_seam);
    after = after.unitized_eps(eps_seam);
    let cross = if reverse { before.cross(after) } else { after.cross(before) };
    if index != 0 && index != points.len() - 1 {
        let dot = before.dot(after);
        if dot > 0.0 {
            if !((cross.z as f64) < threshold_a_seam) {
                return false;
            }
        } else {
            if !((cross.z as f64) < threshold_b_seam) {
                return false;
            }
        }
    }
    let next = if reverse {
        builder.positive.len() as i32
    } else {
        builder.negative.len() as i32
    };
    let node = SmoothNode {
        kind: if reverse { 0 } else { 1 },
        position,
        radius: (radius_object_seam as f64 * radius_scale_seam) as f32,
        link: links[index],
        before,
        after,
        scale: 1.0,
        next,
        mark: -1,
        vertex: links[index].vertex,
    };
    output_indices[index] = next;
    builder.all.push(node.clone());
    if reverse {
        builder.positive.push(node);
    } else {
        builder.negative.push(node);
    }
    true
}

/// A mesh/triangle/edge handle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Handle {
    pub mesh: usize,
    pub tri: u16,
    pub edge: i32,
}

/// One classified edge record of 005d7510.
#[derive(Debug, Clone, PartialEq)]
pub struct EdgeRecord {
    pub vertex_mesh: usize,
    pub vertex: u16,
    pub handle: Handle,
    pub reference_index: usize,
    pub own_index: usize,
    pub trailing: i32,
}

fn push_left(left: &mut Vec<EdgeRecord>, right: &Vec<EdgeRecord>, v: (usize, u16), h: Handle) {
    let record = EdgeRecord {
        vertex_mesh: v.0,
        vertex: v.1,
        handle: h,
        reference_index: right.len(),
        own_index: left.len(),
        trailing: -1,
    };
    left.push(record);
}

fn push_right(left: &Vec<EdgeRecord>, right: &mut Vec<EdgeRecord>, v: (usize, u16), h: Handle) {
    let record = EdgeRecord {
        vertex_mesh: v.0,
        vertex: v.1,
        handle: h,
        reference_index: left.len(),
        own_index: right.len(),
        trailing: -1,
    };
    right.push(record);
}

/// 005d7510: classify the path edges into left and right chains, then cross-link them. Both
/// lists are cleared (contents only). For edge i with endpoint vertices l and e (endpoint seam):
/// at i == 0 the cross z of (l - e) x (l - start) decides the order (positive: left gets e,
/// right gets l; else left gets l, right gets e). Later edges compare l, then e, against the
/// last records' vertices of both chains and append the other endpoint to the matching chain.
/// When neither matches, the previous triangle's adjacency seam yields a detour handle whose
/// endpoints are compared instead, appending to the chain named by the matching endpoint with
/// the detour handle. Afterwards the build seam runs over the left list with `true` and the
/// right list with `false` (it sets trailing values), and the link loops copy, for each record
/// with trailing != -1, the first trailing != -1 found scanning the other list from the
/// record's reference index onward into the matching point-link slot.
#[allow(clippy::too_many_arguments)]
pub fn v005d7510(
    edges: &[Handle],
    prior: &[Handle],
    start: Pt,
    left_points: &mut [i32],
    right_points: &mut [i32],
    mut endpoints_seam: impl FnMut(usize, u16, i32) -> (u16, u16),
    mut vertex_pos_seam: impl FnMut(usize, u16) -> Pt,
    mut adjacent_seam: impl FnMut(usize, u16, i32) -> Handle,
    mut build_seam: impl FnMut(&mut Vec<EdgeRecord>, bool),
) -> (Vec<EdgeRecord>, Vec<EdgeRecord>) {
    let mut left: Vec<EdgeRecord> = Vec::new();
    let mut right: Vec<EdgeRecord> = Vec::new();
    for (i, &h) in edges.iter().enumerate() {
        let (la, lb) = endpoints_seam(h.mesh, h.tri, h.edge);
        let l = (h.mesh, la);
        let e = (h.mesh, lb);
        if i == 0 {
            let lp = vertex_pos_seam(l.0, l.1);
            let ep = vertex_pos_seam(e.0, e.1);
            let diff = lp.sub(ep);
            let cross = diff.cross(lp.sub(start));
            if cross.z > 0.0 {
                push_left(&mut left, &right, e, h);
                push_right(&left, &mut right, l, h);
            } else {
                push_left(&mut left, &right, l, h);
                push_right(&left, &mut right, e, h);
            }
        } else if (l.0, l.1) == (left.last().unwrap().vertex_mesh, left.last().unwrap().vertex) {
            push_right(&left, &mut right, e, h);
        } else if (l.0, l.1) == (right.last().unwrap().vertex_mesh, right.last().unwrap().vertex) {
            push_left(&mut left, &right, e, h);
        } else if (e.0, e.1) == (left.last().unwrap().vertex_mesh, left.last().unwrap().vertex) {
            push_right(&left, &mut right, l, h);
        } else if (e.0, e.1) == (right.last().unwrap().vertex_mesh, right.last().unwrap().vertex) {
            push_left(&mut left, &right, l, h);
        } else {
            let prev = prior[i - 1];
            let detour = adjacent_seam(prev.mesh, prev.tri, prev.edge);
            let (da, db) = endpoints_seam(detour.mesh, detour.tri, detour.edge);
            let edge9 = (h.mesh, da);
            let edge6 = (h.mesh, db);
            if l == edge9 {
                push_right(&left, &mut right, e, detour);
            } else if l == edge6 {
                push_left(&mut left, &right, e, detour);
            } else if e == edge9 {
                push_right(&left, &mut right, l, detour);
            } else if e == edge6 {
                push_left(&mut left, &right, l, detour);
            }
        }
    }
    build_seam(&mut left, true);
    build_seam(&mut right, false);
    for l in 0..left.len() {
        let link = left[l].trailing;
        if link != -1 {
            for m in left[l].reference_index..right.len() {
                if right[m].trailing != -1 {
                    left_points[link as usize] = right[m].trailing;
                    break;
                }
            }
        }
    }
    for n in 0..right.len() {
        let link = right[n].trailing;
        if link != -1 {
            for o in right[n].reference_index..left.len() {
                if left[o].trailing != -1 {
                    right_points[link as usize] = left[o].trailing;
                    break;
                }
            }
        }
    }
    (left, right)
}

