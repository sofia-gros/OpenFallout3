//! Module m07: the tree constructor at 0x00bbeb20. Members initialize
//! in declaration order (the base camera first, then each member's
//! own constructor where it has one), the body stores 0.25 into the
//! dimensions value, overwrites the seed with the argument, and
//! recomputes the bounds: lower = -(float)(width * 45.0),
//! upper = +(float)(width * 45.0), depth = height * 2.

use crate::{ev, Events};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dimensions {
    pub width: f32,
    pub height: f32,
    pub field_08: f32,
    pub lower: f32,
    pub upper: f32,
    pub depth: f32,
    pub value: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tree {
    pub scale_x: f32,
    pub scale_y: f32,
    pub threshold: f32,
    pub phase: f32,
    pub enabled: u8,
    pub seed: u32,
    pub mode: u32,
    pub field_58: u32,
    pub field_d4: u32,
    pub active: u8,
    pub ratio: f32,
    pub weight: f32,
    pub frequency: f32,
    pub offset: f32,
    pub range: f32,
    pub kind: u32,
    pub dimensions: Dimensions,
}

pub fn construct_tree(source: u32, width: f32, height: f32, events: &mut Events) -> Tree {
    ev(events, "base_ctor");
    ev(events, "ctor:control");
    ev(events, "ctor:branch");
    ev(events, "vec_ctor:first");
    ev(events, "vec_ctor:second");
    ev(events, "ctor:config");
    ev(events, "ctor:dimensions");
    let mut tree = Tree {
        scale_x: 1.0,
        scale_y: 1.0,
        threshold: -1.0,
        phase: 0.0,
        enabled: 1,
        seed: 0,
        mode: 6,
        field_58: 0,
        field_d4: 0,
        active: 0,
        ratio: 0.5,
        weight: 1.0,
        frequency: 0.3,
        offset: 0.0,
        range: 0.05,
        kind: 1,
        dimensions: Dimensions {
            width,
            height,
            ..Default::default()
        },
    };
    tree.dimensions.value = 0.25;
    tree.seed = source;
    // UpdateBounds: the height read is volatile in the original.
    let h = tree.dimensions.height * 2.0;
    let w = (tree.dimensions.width as f64 * 45.0) as f32;
    tree.dimensions.lower = -w;
    tree.dimensions.upper = w;
    tree.dimensions.depth = h;
    ev(events, "update_bounds");
    tree
}
