// Inline closest-point helper of the sphere-capsule agent at 0x009c9120.
// The segment closest-point callee is a named seam: it receives the sphere
// centre and the two world-space capsule edge points and returns the point
// on the edge. Everything else is canon trace.

use crate::sc_vec::{perpendicular, transform_points, Transform, Vec4};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct ContactPoint { pub position: Vec4, pub normal: Vec4 }
// normal.w carries the distance once set (canon separating-normal w).

pub fn get_closest_point(
    pos_a: &Vec4,
    radius_a: f32,
    capsule_vertices: &[Vec4; 2],
    radius_b: f32,
    transform_b: &Transform,
    tolerance: f32,
    closest_on_segment: &mut dyn FnMut(&Vec4, &Vec4, &Vec4) -> Vec4,
) -> Option<ContactPoint> {
    let mut caps_b = [Vec4::default(); 2];
    transform_points(transform_b, capsule_vertices, &mut caps_b);
    let point_on_edge = closest_on_segment(pos_a, &caps_b[0], &caps_b[1]);
    let a_minus_b = pos_a.sub4(&point_on_edge);
    let radius_sum = radius_a + radius_b;
    let ref_dist = radius_sum + tolerance;
    let dist_squared = a_minus_b.length_squared3();
    if dist_squared >= ref_dist * ref_dist {
        return None;
    }
    let mut cp = ContactPoint::default();
    let dist;
    if dist_squared > 0.0 {
        dist = dist_squared.sqrt();
        cp.normal = a_minus_b;
    } else {
        dist = 0.0;
        let edge = caps_b[1].sub4(&caps_b[0]);
        cp.normal = perpendicular(&edge);
    }
    cp.normal.normalize3();
    // Position uses the normal BEFORE its w is overwritten with the distance.
    cp.position = pos_a.add_mul4(&cp.normal, radius_b - dist);
    cp.normal.w = dist - radius_sum;
    Some(cp)
}
