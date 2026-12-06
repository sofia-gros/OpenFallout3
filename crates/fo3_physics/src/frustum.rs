// Frustum-vs-frustum overlap test (canon VA 0x00b1e2f0 in this file).
// Two frustum pyramids (apex + 4 far corners) are tested: first every vertex
// against the other frustum's 6 planes, then every edge against plane
// crossings. Basis accessors and plane building are named seams.

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub fn add(self, o: Vec3) -> Vec3 {
        Vec3 { x: self.x + o.x, y: self.y + o.y, z: self.z + o.z }
    }
    pub fn sub(self, o: Vec3) -> Vec3 {
        Vec3 { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z }
    }
    pub fn scale(self, f: f32) -> Vec3 {
        Vec3 { x: self.x * f, y: self.y * f, z: self.z * f }
    }
    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
}

#[derive(Clone, Copy, Default)]
pub struct Plane {
    pub normal: Vec3,
    pub constant: f32,
}

impl Plane {
    /// Canon side classification: 2 when strictly behind (d<0), 1 when
    /// strictly in front (d>0), 0 exactly on the plane.
    pub fn side(&self, p: &Vec3) -> i32 {
        let d = (self.normal.x * p.x + self.normal.y * p.y + self.normal.z * p.z) - self.constant;
        if d < 0.0 {
            2
        } else if d > 0.0 {
            1
        } else {
            0
        }
    }
}

#[derive(Clone, Copy)]
pub struct CuboidView {
    pub position: Vec3,
    /// Basis fields in canon memory order (offsets 0x68..0x88):
    /// forward = (m[0], m[3], m[6]), up = (m[1], m[4], m[7]),
    /// right = (m[2], m[5], m[8]).
    pub basis: [f32; 9],
    /// Scale for the up basis (canon field at 0xe4).
    pub up_scale: f32,
    /// Scale for the right basis (canon field at 0xe0).
    pub right_scale: f32,
    /// Far-plane distance (canon field at 0xf0).
    pub far_dist: f32,
    /// Opaque token handed to the plane-building seam (canon field at 0xdc).
    pub plane_source: u32,
}

impl CuboidView {
    pub fn forward(&self) -> Vec3 {
        Vec3 { x: self.basis[0], y: self.basis[3], z: self.basis[6] }
    }
    pub fn up(&self) -> Vec3 {
        Vec3 { x: self.basis[1], y: self.basis[4], z: self.basis[7] }
    }
    pub fn right(&self) -> Vec3 {
        Vec3 { x: self.basis[2], y: self.basis[5], z: self.basis[8] }
    }
}

/// Named seam: construction of a cuboid's 6 planes (canon plane-builder callee).
pub trait FrustumSeams {
    fn build_planes(&mut self, c: &CuboidView) -> [Plane; 6];
}

const ADJACENCY: [[usize; 2]; 8] = [
    [0, 1], [0, 2], [0, 3], [0, 4], [1, 2], [1, 3], [2, 4], [3, 4],
];

fn frustum_verts(c: &CuboidView) -> [Vec3; 5] {
    let forward = c.forward();
    let pos = c.position;
    let up = c.up().scale(c.up_scale);
    let right = c.right().scale(c.right_scale);
    let far = c.far_dist;
    let f = forward.scale(far);
    let u = up.scale(far);
    let r = right.scale(far);
    [
        pos,
        pos.add(f).add(u).add(r),
        pos.add(f).add(u).sub(r),
        pos.add(f).sub(u).add(r),
        pos.add(f).sub(u).sub(r),
    ]
}

/// Returns 1 when the two frustums overlap, 0 otherwise.
pub fn frustums_overlap<S: FrustumSeams>(seams: &mut S, p1: &CuboidView, p2: &CuboidView) -> u8 {
    let verts_a = frustum_verts(p1);
    let verts_b = frustum_verts(p2);
    let first = seams.build_planes(p1);
    let second = seams.build_planes(p2);

    // Phase 1: a vertex is skipped as soon as one plane classifies it
    // != 1; a vertex classified 1 by all 6 planes returns overlap (1).
    for phase in 0..2 {
        let (verts, active) = if phase == 0 {
            (&verts_a, &second)
        } else {
            (&verts_b, &first)
        };
        for i in 0..5 {
            let mut j = 0usize;
            let mut all_front = true;
            loop {
                if active[j].side(&verts[i]) != 1 {
                    all_front = false;
                    break;
                }
                j += 1;
                if j >= 6 {
                    break;
                }
            }
            if all_front {
                return 1;
            }
        }
    }

    // Phase 2: edge/plane crossings.
    for phase in 0..2 {
        let (verts, active) = if phase == 0 {
            (&verts_a, &second)
        } else {
            (&verts_b, &first)
        };
        for edge in 0..8 {
            let v1 = verts[ADJACENCY[edge][0]];
            let v2 = verts[ADJACENCY[edge][1]];
            'plane_loop: for plane in 0..6 {
                let r1 = active[plane].side(&v1);
                let r2 = active[plane].side(&v2);
                if r1 != r2 {
                    let c = active[plane].constant;
                    let normal = active[plane].normal;
                    let delta = Vec3 {
                        x: normal.x * c,
                        y: normal.y * c,
                        z: normal.z * c,
                    }
                    .sub(v1);
                    let direction = v2.sub(v1);
                    let fraction = normal.dot(delta) / normal.dot(direction);
                    let step = direction.scale(fraction);
                    let point = Vec3 {
                        x: v1.x + step.x,
                        y: v1.y + step.y,
                        z: v1.z + step.z,
                    };
                    if fraction >= 0.0 && fraction <= 1.0 {
                        let mut k = 0usize;
                        loop {
                            if k != plane && active[k].side(&point) == 2 {
                                continue 'plane_loop;
                            }
                            k += 1;
                            if k >= 6 {
                                break;
                            }
                        }
                        return 1;
                    }
                } else if r1 == 0 && r2 == 0 {
                    return 1;
                }
            }
        }
    }
    0
}
