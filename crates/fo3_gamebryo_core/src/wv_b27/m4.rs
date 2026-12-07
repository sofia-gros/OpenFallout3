//! Global string delete, an owner setter, the velocity update, two
//! describe bodies, a pool clear, a buffer destructor, and a counted
//! describe of the 00aa0000 block.

use crate::wv_b27::m2::{string_append, StrArray};

/// 00aa6130: deletes the global fixed-string object (its destructor
/// decrements the string refcount through the seam) and nulls the
/// global pointer.
pub fn global_string_delete(present: &mut bool, events: &mut Vec<&'static str>) {
    if *present {
        events.push("delete_global_string");
        *present = false;
    }
}

/// 00aa73d0: stores this as the owner and returns true.
pub fn owner_set(owner: &mut usize, this: usize) -> bool {
    *owner = this;
    true
}

/// Velocity tracker state.
#[derive(Clone, Copy, Default)]
pub struct VelocityState {
    pub velocity: [f32; 3],
    pub last_position: [f32; 3],
    pub last_time: f32,
    pub delta: f32,
    pub scale: f32,
}

/// 00ab9060: propagates a target's motion to the particles: on the
/// first sample (last position zero) the tracker seeds itself; later
/// samples compute the new velocity and add its change to every
/// particle velocity.
pub fn velocity_update(
    state: &mut VelocityState,
    time: f32,
    target: Option<[f32; 3]>,
    particles: &mut [[f32; 3]],
    events: &mut Vec<&'static str>,
) {
    if particles.is_empty() {
        return;
    }
    let target_pos = match target {
        Some(p) => p,
        None => {
            events.push("slot94");
            return;
        }
    };
    if state.last_position == [0.0; 3] {
        state.velocity = [0.0; 3];
        state.last_time = time;
        state.last_position = target_pos;
    }
    let position = target_pos;
    let dt = time - state.last_time;
    if dt != 0.0 {
        let next = [
            (position[0] - state.last_position[0]) * state.scale / dt,
            (position[1] - state.last_position[1]) * state.scale / dt,
            (position[2] - state.last_position[2]) * state.scale / dt,
        ];
        let change = [
            next[0] - state.velocity[0],
            next[1] - state.velocity[1],
            next[2] - state.velocity[2],
        ];
        if change != [0.0; 3] {
            for particle in particles.iter_mut() {
                particle[0] += change[0];
                particle[1] += change[1];
                particle[2] += change[2];
            }
        }
        state.velocity = next;
    }
    state.delta = dt;
    state.last_position = position;
    state.last_time = time;
}

/// 00aa1d60: bounds describe: the base describe runs, then the label,
/// the formatted centre, and the formatted half extents are appended.
pub fn bounds_describe(
    strings: &mut StrArray,
    label: &dyn Fn() -> usize,
    centre: &dyn Fn() -> usize,
    half: &dyn Fn() -> usize,
    events: &mut Vec<&'static str>,
) {
    events.push("base_describe");
    string_append(strings, "append_label", label, events);
    string_append(strings, "append_centre", centre, events);
    string_append(strings, "append_half", half, events);
}

/// 00aadd50: object describe: the base describe runs, then the label,
/// the formatted point, and the formatted scalar are appended.
pub fn object_describe(
    strings: &mut StrArray,
    label: &dyn Fn() -> usize,
    point: &dyn Fn() -> usize,
    scalar: &dyn Fn() -> usize,
    events: &mut Vec<&'static str>,
) {
    events.push("base_describe");
    string_append(strings, "append_label", label, events);
    string_append(strings, "append_point", point, events);
    string_append(strings, "append_scalar", scalar, events);
}

/// 00aa4080: clears the pool: for each item, a present node is
/// stepped until its link field clears and then freed; afterwards
/// the array itself is freed and the global unregister seam runs
/// with the owner's +4 field.
pub fn pool_clear(
    items: &[Option<usize>],
    node_linked: &dyn Fn(usize) -> bool,
    field04: u32,
    events: &mut Vec<(&'static str, usize)>,
) {
    for item in items {
        if let Some(node) = item {
            while node_linked(*node) {
                events.push(("node_step", *node));
            }
            events.push(("free_node", *node));
        }
    }
    events.push(("free_array", 0));
    events.push(("unregister", field04 as usize));
}

/// 00ab4cd0: owner destructor body: the buffer is released through
/// the free seam.
pub fn buffer_destruct(events: &mut Vec<&'static str>) {
    events.push("free_buffer");
}

/// 00aa7480: counted describe: appends the label, runs the count
/// seam, appends the formatted count, and returns it.
pub fn counted_describe(
    strings: &mut StrArray,
    label: &dyn Fn() -> usize,
    count_seam: &dyn Fn() -> u32,
    format: &dyn Fn(u32) -> usize,
    events: &mut Vec<&'static str>,
) -> u32 {
    string_append(strings, "append_label", label, events);
    let result = count_seam();
    let other = format(result);
    string_append(strings, "append_formatted", &|| other, events);
    result
}
