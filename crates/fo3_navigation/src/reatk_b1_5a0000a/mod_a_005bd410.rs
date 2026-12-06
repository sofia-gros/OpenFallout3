// ---------- 0x005bd410 ----------
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub fn find_nearest_open_edge(
    location: Point3,
    radius: f32,
    flip_for_start_node: bool,
    triangles: &[u16], // per-triangle edge-set flags (bits per edge)
    endpoints: impl Fn(u16, i32) -> (Point3, Point3),
) -> Option<(u16, i32)> {
    let mut best_triangle: u16 = 0;
    let mut best_edge: i32 = -1;
    let mut best_dist_sq: f32 = f32::MAX;
    let radius_squared = radius * radius;
    let mut min_z = location.z - 64.0;
    let mut max_z = location.z + 180.0;
    if flip_for_start_node {
        min_z = location.z - 180.0;
        max_z = location.z + 64.0;
    }
    for i in 0..triangles.len() {
        for edge in 0..3i32 {
            if triangles[i] & (1u16 << edge) == 0 {
                let (a, b) = endpoints(i as u16, edge);
                let center = Point3 {
                    x: (a.x + b.x) * 0.5,
                    y: (a.y + b.y) * 0.5,
                    z: (a.z + b.z) * 0.5,
                };
                let delta = Point3 {
                    x: center.x - location.x,
                    y: center.y - location.y,
                    z: center.z - location.z,
                };
                let xy_squared = delta.x * delta.x + delta.y * delta.y;
                let z_squared = delta.z * delta.z;
                let distance_squared = xy_squared + z_squared;
                if xy_squared < best_dist_sq
                    && ((center.z < max_z && center.z > min_z)
                        || distance_squared <= radius_squared - z_squared)
                {
                    best_triangle = i as u16;
                    best_edge = edge;
                    best_dist_sq = distance_squared;
                }
            }
        }
    }
    if best_edge == -1 {
        None
    } else {
        Some((best_triangle, best_edge))
    }
}

