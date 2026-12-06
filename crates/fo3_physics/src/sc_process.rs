// processCollision of the sphere-capsule agent at 0x009c9120.
// Timer begin/end and the contact manager add/remove are named seams.
// Reserve/commit/abort follow the canon inline output behaviour:
// reserve returns the current free slot without advancing it, commit
// advances by the count, abort advances nothing.

use crate::sc_closest::{get_closest_point, ContactPoint};
use crate::sc_vec::{Transform, Vec4};

pub const INVALID_ID: u16 = 0xffff;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct CdPoint { pub contact: ContactPoint, pub contact_point_id: u32 }

#[derive(Clone, Debug, Default)]
pub struct CollisionOutput { pub points: Vec<CdPoint>, pub first_free: usize }

impl CollisionOutput {
    pub fn new(capacity: usize) -> Self {
        CollisionOutput { points: vec![CdPoint::default(); capacity], first_free: 0 }
    }
    // Returns the reserved slot index; does not advance first_free.
    pub fn reserve(&self) -> usize { self.first_free }
    pub fn commit(&mut self, n: usize) { self.first_free += n; }
    pub fn abort(&mut self, _n: usize) {}
}

pub struct SphereCapsuleAgent { pub contact_point_id: u16 }

pub fn process_collision(
    agent: &mut SphereCapsuleAgent,
    pos_a: &Vec4,
    radius_a: f32,
    capsule_vertices: &[Vec4; 2],
    radius_b: f32,
    transform_b: &Transform,
    tolerance: f32,
    output: &mut CollisionOutput,
    timer: &mut dyn FnMut(&'static str),
    closest_on_segment: &mut dyn FnMut(&Vec4, &Vec4, &Vec4) -> Vec4,
    add_contact: &mut dyn FnMut(&ContactPoint) -> u16,
    remove_contact: &mut dyn FnMut(u16),
) {
    timer("TtSphereCapsule");
    let slot = output.reserve();
    let mut point = CdPoint::default();
    let hit = get_closest_point(pos_a, radius_a, capsule_vertices, radius_b,
                                transform_b, tolerance, closest_on_segment);
    match hit {
        Some(cp) => {
            point.contact = cp;
            if agent.contact_point_id == INVALID_ID {
                agent.contact_point_id = add_contact(&point.contact);
            }
            if agent.contact_point_id != INVALID_ID {
                point.contact_point_id = agent.contact_point_id as u32;
                output.points[slot] = point;
                output.commit(1);
            } else {
                output.abort(1);
            }
        }
        None => {
            if agent.contact_point_id != INVALID_ID {
                remove_contact(agent.contact_point_id);
                agent.contact_point_id = INVALID_ID;
            }
        }
    }
    timer("Et");
}
