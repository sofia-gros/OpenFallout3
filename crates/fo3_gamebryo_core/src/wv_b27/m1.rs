//! Small bodies of the 00aa0000 block: identity wrappers, a task
//! dispatch, a visibility update, a destructor, a two-point construct,
//! and a global state init.

/// 004579e0: forwards its argument through the rounding seam and
/// returns the result.
pub fn forward_value(value: f32, seam: &dyn Fn(f32) -> f32) -> f32 {
    seam(value)
}

/// 00aa2eb0: identity on a 64-bit value.
pub fn identity_i64(value: i64) -> i64 {
    value
}

/// 00aa48a0: invokes the task's slot-04 handler (seam event).
pub fn task_dispatch(events: &mut Vec<&'static str>) {
    events.push("task_slot04");
}

/// 00aa98d0: recomputes a node's visibility for a level: the new state
/// is `low <= level <= high`; on a change the bit is written and the
/// registered callback (when present) is notified.
pub fn visibility_update(
    level: u8,
    is_hidden: &dyn Fn() -> bool,
    low: &dyn Fn() -> u8,
    high: &dyn Fn() -> u8,
    has_callback: bool,
    events: &mut Vec<&'static str>,
) -> bool {
    let old = !is_hidden();
    let new = level >= low() && level <= high();
    if old != new {
        events.push("set_bit");
        if has_callback {
            events.push("notify_callback");
        }
    }
    new
}

/// State destroyed by the 00c51df0 destructor body.
#[derive(Default)]
pub struct OwnedParts {
    pub has_node: bool,
    pub has_owned: bool,
    pub has_user_data: bool,
}

/// 00c51df0: destructor body: assigns zero to the node pointer, then
/// deletes the owned object, then deletes the user data, in that
/// order; all three steps run unconditionally.
pub fn teardown(parts: &mut OwnedParts, events: &mut Vec<&'static str>) {
    events.push("release_node");
    parts.has_node = false;
    events.push("delete_owned");
    parts.has_owned = false;
    events.push("delete_user_data");
    parts.has_user_data = false;
}

/// A two-point value.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct TwoPoints {
    pub first: [f32; 3],
    pub second: [f32; 3],
}

/// 00ab0e00: constructs the two-point value: the base is constructed
/// from the shared global object (seam event) and both points are set
/// to the zero point.
pub fn two_point_construct(zero: [f32; 3], events: &mut Vec<&'static str>) -> TwoPoints {
    events.push("base_construct_from_global");
    TwoPoints { first: zero, second: zero }
}

/// Global state written by the 00aa5e70 init body.
#[derive(Clone)]
pub struct InitState {
    pub bytes: [u8; 4],
    pub callback: usize,
    pub table: [u32; 24],
    pub tail: u32,
}

impl Default for InitState {
    fn default() -> Self {
        InitState { bytes: [0; 4], callback: 0, table: [0; 24], tail: 0 }
    }
}

/// 00aa5e70: runs the reset seam, stores the four bytes and the
/// callback, zeroes the 24-entry table, and copies the source global
/// into the tail field.
pub fn global_init(
    state: &mut InitState,
    a: u8,
    b: u8,
    c: u8,
    d: u8,
    callback: usize,
    tail_source: u32,
    events: &mut Vec<&'static str>,
) {
    events.push("reset_call");
    state.bytes = [a, b, c, d];
    state.callback = callback;
    for entry in state.table.iter_mut() {
        *entry = 0;
    }
    state.tail = tail_source;
}
