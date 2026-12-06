//! Draft modules for the remaining ten rows of the 0x006a0000 canon
//! block (wave B-04): the eight switch-bearing rows an earlier trace-only
//! lane had to hold, plus two rows outside that lane's set. Each function
//! mirrors the computation trace of its original body: condition
//! evaluation order, iteration order, assignment/call order, side effects
//! and constants. Unported or cross-file callees and globals are exposed
//! as named seams (input fields / event callbacks); callees already
//! drafted by earlier lanes are referenced through the same seams.

pub mod m01_small;
pub mod m02_load;
pub mod m03_load_game;
pub mod m04_update;
pub mod m05_projectile;
pub mod m06_add_target;
pub mod m07_cast;
pub mod m08_cast_fn;
pub mod m09_music;

/// Shared event log used by seam callbacks in tests and drafts.
pub type Events = Vec<String>;

pub fn ev(events: &mut Events, text: &str) {
    events.push(text.to_string());
}

/// A 3-component float point, as read from the original structures.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Point3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}
