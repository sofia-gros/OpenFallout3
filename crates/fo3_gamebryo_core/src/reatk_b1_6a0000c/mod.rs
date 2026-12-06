//! Wave B1-3c draft crate (category B rows, body size 100-199 lines).
//! Integration is done by a finisher; see PLACEMENT.md.
pub mod c01;
pub mod c02;
pub mod c03;
pub mod c04;
pub mod c05;
pub mod c06;
pub mod c07;
pub mod c08;

/// Simple 3-component float vector used by several rows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3f {
    pub fn sub(self, other: Vec3f) -> Vec3f {
        Vec3f { x: self.x - other.x, y: self.y - other.y, z: self.z - other.z }
    }
    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
    pub fn dot(self, other: Vec3f) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
}

/// Linked-list node view: `item` is the payload, and a trailing entry with
/// no item acts as the sentinel that stops iteration in the original code.
/// Whether a following node exists is derived from the slice position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ListEntry<T> {
    pub item: Option<T>,
}
