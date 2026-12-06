//! Hit initialisation, water/plane acceptance and the near-object query. Seams carry every
//! unidentified callee and member value; nothing is invented.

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
}

/// Shared body of 005ce140 / 005cec30: the caller stores mesh and triangle into the result, the
/// centroid seam fills the point, the point is stored, then the quality value is
/// clamp(radius - distance(point, anchor), 0, radius) with the subtraction done in double.
fn hit_init(
    mesh: i32,
    triangle: u16,
    anchor: Pt,
    radius: f32,
    mut centroid: impl FnMut(u16) -> Pt,
) -> (i32, u16, Pt, f32) {
    let point = centroid(triangle);
    let d = point.sub(anchor);
    let distance = (d.x * d.x + d.y * d.y + d.z * d.z).sqrt();
    let mut q = (radius as f64 - distance as f64) as f32;
    if q > radius {
        q = radius;
    } else if q < 0.0 {
        q = 0.0;
    }
    (mesh, triangle, point, q)
}

/// 005ce140: hit initialisation with the anchor/radius members of this search variant.
pub fn v005ce140(
    mesh: i32,
    triangle: u16,
    anchor: Pt,
    radius: f32,
    centroid: impl FnMut(u16) -> Pt,
) -> (i32, u16, Pt, f32) {
    hit_init(mesh, triangle, anchor, radius, centroid)
}

/// 005cec30: hit initialisation, same trace as 005ce140 with this variant's anchor/radius members.
pub fn v005cec30(
    mesh: i32,
    triangle: u16,
    anchor: Pt,
    radius: f32,
    centroid: impl FnMut(u16) -> Pt,
) -> (i32, u16, Pt, f32) {
    hit_init(mesh, triangle, anchor, radius, centroid)
}

/// 005ced20: acceptance test of a location against the seeker target. Fails at once unless some of
/// the mask 0x0fbe_0000 bits are set in the triangle flags. The direction starts as target - pos;
/// only its x/y lanes feed the length sqrt(dir.y*dir.y + dir.x*dir.x); if that length is below the
/// config radius seam the test fails. The plane seam then overwrites the whole direction. The test
/// then requires (dir.x < 0 and the flags>>22 nibble nonzero) or (dir.z < 0 and the flags>>16
/// nibble nonzero). Finally, with no water seam the result is true; with one, it is the water
/// seam's below-test of the position.
pub fn v005ced20(
    tri_flags: u32,
    pos: Pt,
    target: Pt,
    radius: f32,
    mut plane_seam: impl FnMut() -> Pt,
    water_seam: Option<&mut dyn FnMut(Pt) -> bool>,
) -> bool {
    if tri_flags & 0x0fbe_0000 == 0 {
        return false;
    }
    let mut dir = target.sub(pos);
    let sq = dir.y * dir.y + dir.x * dir.x;
    let len = sq.sqrt();
    if len < radius {
        return false;
    }
    dir = plane_seam();
    let gate = (dir.x < 0.0 && ((tri_flags >> 22) & 0xf) > 0)
        || (dir.z < 0.0 && ((tri_flags >> 16) & 0xf) > 0);
    if !gate {
        return false;
    }
    match water_seam {
        None => true,
        Some(water) => water(pos),
    }
}

/// One object of the 005c46e0 query: identity, kind, position, radius and the identities its
/// link list holds.
#[derive(Debug, Clone, PartialEq)]
pub struct QueryObj {
    pub id: i32,
    pub kind: i32,
    pub pos: Pt,
    pub radius: f32,
    pub links: Vec<i32>,
}

/// 005c46e0: build the source sphere; the end point is (startX + radius*arc.x, y + radius*arc.y,
/// z + 0.0) with startX read before the offset lanes. Walk the groups in order, their objects in
/// order: skip the ignored and the source object, skip objects whose link list contains the
/// source, skip objects whose centre is strictly inside their own radius around the end point
/// (squared distance < radius*radius), skip objects the sphere/arc seam accepts. The first
/// remaining object decides: kind 5 returns 2.0, anything else returns 100.0. No hit returns 1.0.
pub fn v005c46e0(
    source: &QueryObj,
    arc: (f32, f32),
    ignored_id: i32,
    groups: &[Vec<QueryObj>],
    mut sphere_test: impl FnMut(Pt, f32, Pt, f32) -> bool,
) -> f32 {
    let start_x = source.pos.x;
    let d = Pt::new(source.radius * arc.0, source.radius * arc.1, 0.0);
    let end = Pt::new(start_x + d.x, source.pos.y + d.y, source.pos.z + 0.0);
    for group in groups {
        for p in group {
            if p.id == ignored_id || p.id == source.id {
                continue;
            }
            if p.links.contains(&source.id) {
                continue;
            }
            let delta = p.pos.sub(end);
            let distance = delta.x * delta.x + delta.y * delta.y + delta.z * delta.z;
            if distance < p.radius * p.radius {
                continue;
            }
            if sphere_test(source.pos, source.radius, p.pos, p.radius) {
                continue;
            }
            if p.kind == 5 {
                return 2.0;
            }
            return 100.0;
        }
    }
    1.0
}
