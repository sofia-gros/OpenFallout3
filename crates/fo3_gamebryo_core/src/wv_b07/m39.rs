//! m39: scene apply variant, biped slot processing, indexed adjustment.
use crate::common::*;

// ---- 00542210: recursive scene apply (flag-swapped variant) ----

pub enum SceneNode {
    Group(Vec<SceneNode>),
    Leaf(bool),
    Empty,
}

/// Null object returns. A node recurses into its children. A geometry
/// looks its key up; a hit applies the context with flag 1, then the
/// context's C8 field with flag 0.
pub fn apply_scene(node: &SceneNode, trace: &mut Trace) {
    match node {
        SceneNode::Group(children) => {
            for child in children {
                apply_scene(child, trace);
            }
        }
        SceneNode::Leaf(found) => {
            if *found {
                ev(trace, "apply:context:1".into());
                ev(trace, "apply:c8:0".into());
            }
        }
        SceneNode::Empty => {}
    }
}

// ---- 00542f90: biped slot processing ----

pub struct SlotInput {
    pub present: bool,
    pub found_state: u8, // 0 missing/root, 1 reaches ancestor, 2 reaches root only
    pub geometries: Vec<bool>, // per geometry: has attachment
}

/// For each of the 15 slots (skipping the excluded slot and empty
/// slots): find the slot's named object under the root; skip when
/// missing or the root itself; walk its parent chain — only a chain
/// passing the ancestor proceeds. Processing walks the node's
/// children (or the object itself when no node), applying each
/// geometry attachment with (slot, true).
pub fn process_biped_slots(
    excluded: i32,
    has_node: bool,
    slots: &[SlotInput],
    trace: &mut Trace,
) {
    for (slot, input) in slots.iter().enumerate().take(15) {
        if slot as i32 == excluded || !input.present {
            continue;
        }
        if input.found_state != 1 {
            continue;
        }
        if has_node {
            for (gi, has_attachment) in input.geometries.iter().enumerate() {
                if *has_attachment {
                    ev(trace, format!("apply-attachment:{}:{}", slot, gi));
                }
            }
        } else if input.geometries.first().copied().unwrap_or(false) {
            ev(trace, format!("apply-attachment:{}:0", slot));
        }
    }
}

// ---- 005503c0: indexed value adjustment ----

/// Read the indexed value through the values vtable, add delta, and
/// set it back through this object's vtable.
pub fn adjust_indexed_value(current: f32, delta: f32, trace: &mut Trace) -> f32 {
    let value = current + delta;
    ev(trace, format!("set-indexed:{}", value));
    value
}
