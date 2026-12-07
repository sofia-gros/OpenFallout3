//! Camera smoothing, the timed drain, a sized deleting destructor, a
//! normalized value, two describes, a guarded clear, and the bound
//! recompute of the 00aa0000 block.

use crate::wv_b27::m2::{string_append, StrArray};

/// Static state of the 00aaeff0 camera smoothing.
#[derive(Default)]
pub struct FarState {
    pub initialized: bool,
    pub far: f32,
}

/// 00aaeff0: smooths the camera far plane toward the current far
/// value: outside the dt band nothing happens; inside, the goal is
/// interpolated by the normalized rate and the smoothed value moves
/// when the gap exceeds 10, pushing a frustum update through the
/// seam.
pub fn far_smooth(
    state: &mut FarState,
    enabled: bool,
    dt: f32,
    rate_a: f32,
    rate_b: f32,
    base: f64,
    current_far: &dyn Fn() -> f32,
    events: &mut Vec<f32>,
) {
    if !enabled {
        return;
    }
    if !state.initialized {
        state.far = current_far();
        state.initialized = true;
    }
    if dt > 1.0 / rate_a || dt < 1.0 / rate_b {
        let cur = current_far();
        let base_f = base as f32;
        let mut g = base_f;
        let t = (1.0 / dt - rate_a) / rate_b;
        if t > 1.0 {
            g = cur;
        } else if t > 0.0 {
            g = base_f + (cur - base_f) * t;
        }
        let d = g - state.far;
        if d.abs() > 10.0 {
            state.far += d * dt;
            events.push(state.far);
        }
    }
}

/// List state for the 00aaadc0 drain.
#[derive(Default)]
pub struct DrainList {
    pub count: u32,
    pub capacity: u16,
}

/// 00aaadc0: drains the global list under the lock against a time
/// budget: the deadline is the budget global plus the start clock
/// (plus 1000 when the count exceeds 200); entries are removed from
/// the tail while time remains; a fully drained list with capacity
/// above 100 is shrunk to 100.
pub fn timed_drain(
    list: &mut DrainList,
    budget: u32,
    clock: &dyn Fn() -> u32,
    events: &mut Vec<(&'static str, u32)>,
) {
    events.push(("lock_acquire", 0));
    let start = clock();
    let mut deadline = budget + start;
    let mut count = list.count;
    let mut now = 0u32;
    if count > 200 {
        deadline += 1000;
    }
    while count > 0 && now < deadline {
        events.push(("remove_tail", count - 1));
        now = clock();
        count -= 1;
    }
    list.count = count;
    if count == 0 && list.capacity > 100 {
        events.push(("shrink", 100));
        list.capacity = 100;
    }
    events.push(("lock_release", 0));
}

/// 00aae960: deleting destructor: the base teardown runs, and flag
/// bit 0 frees the object with its size (0xb8) through the sized
/// delete seam.
pub fn sized_deleting_destructor(flags: u32, events: &mut Vec<(&'static str, u32)>) {
    events.push(("base_teardown", 0));
    if flags & 1 != 0 {
        events.push(("sized_delete", 0xb8));
    }
}

/// 00aaedd0: returns the fixed constant when the flag is set;
/// otherwise the normalized interpolation of the input between the
/// two global endpoints (the body's local bounds are 0 and 1).
pub fn normalized_value(flag: bool, fixed: f32, lo: f32, hi: f32, x: f32) -> f32 {
    if flag {
        fixed
    } else {
        lo + (hi - lo) * ((x - 0.0) / (1.0f32 - 0.0))
    }
}

/// 00aa72f0: viewer describe: base seam, the label, the numeric
/// format of the value, and — when flag bit 0 is set — the boolean
/// line (whose text re-tests the same bit, so it is always "true"
/// on that path).
pub fn viewer_describe(
    strings: &mut StrArray,
    value: u32,
    flags: u32,
    label: &dyn Fn() -> usize,
    numeric: &dyn Fn(u32) -> usize,
    line: &dyn Fn(bool) -> usize,
    events: &mut Vec<&'static str>,
) {
    events.push("base_describe");
    string_append(strings, "append_label", label, events);
    string_append(strings, "append_numeric", &|| numeric(value), events);
    if flags & 1 != 0 {
        string_append(strings, "append_line", &|| line(flags & 1 != 0), events);
    }
}

/// Object state cleared by 00ab9920.
#[derive(Default)]
pub struct ClearObject {
    pub slots: [Option<usize>; 8],
    pub nodes: Vec<usize>,
    pub count: i32,
}

/// 00ab9920: guarded clear: the guard installs its table, each
/// present slot is freed and nulled, the node list is walked with
/// each node's link field zeroed before its free, the guard's
/// destruction zeroes count/head/tail, and the base table and base
/// destructor follow.
pub fn guarded_clear(object: &mut ClearObject, events: &mut Vec<(&'static str, usize)>) {
    events.push(("install_guard_table", 0));
    for slot in object.slots.iter_mut() {
        if let Some(p) = slot.take() {
            events.push(("free_slot", p));
        }
    }
    let nodes = std::mem::take(&mut object.nodes);
    for node in nodes {
        events.push(("zero_node_link", node));
        events.push(("free_node", node));
    }
    object.count = 0;
    events.push(("install_base_table", 0));
    events.push(("base_destruct", 0));
}

/// A bound: centre plus radius.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Bound {
    pub center: [f32; 3],
    pub radius: f32,
}

/// 00aaa580: recomputes a node's bound: a controller with a provider
/// takes the provider's bound through the seams and returns; the
/// fallback zeroes an existing flagged bound, adopts the first
/// child bound with a nonzero radius (allocating the bound when
/// missing), and expands it over the remaining qualifying children.
#[allow(clippy::too_many_arguments)]
pub fn bound_recompute(
    bound: &mut Option<Bound>,
    bound_flag: bool,
    has_controller: bool,
    has_provider: bool,
    provider_bound: Option<Bound>,
    children: &[Option<Bound>],
    events: &mut Vec<&'static str>,
) {
    if has_controller && has_provider {
        events.push("provider_call");
        events.push("provider_get_bound");
        if let (Some(slot), Some(src)) = (bound.as_mut(), provider_bound) {
            *slot = src;
        }
        return;
    }
    bound_fallback(bound, bound_flag, children, events);
}

/// The shared fallback of the two bound recompute bodies: zero a
/// flagged bound, adopt the first qualifying child bound, and
/// expand over the rest.
pub fn bound_fallback(
    bound: &mut Option<Bound>,
    bound_flag: bool,
    children: &[Option<Bound>],
    events: &mut Vec<&'static str>,
) {
    if let Some(b) = bound {
        if bound_flag {
            b.radius = 0.0;
        }
    }
    let mut i = 0usize;
    while i < children.len() {
        if let Some(child) = children[i] {
            if child.radius != 0.0 {
                if bound.is_none() {
                    events.push("alloc_bound");
                    *bound = Some(Bound { center: [0.0; 3], radius: 0.0 });
                }
                let src = child;
                let b = bound.as_mut().unwrap();
                b.center = src.center;
                b.radius = src.radius;
                i += 1;
                break;
            }
        }
        i += 1;
    }
    while i < children.len() {
        if let Some(child) = children[i] {
            if child.radius != 0.0 {
                // The union itself is the callee's body; only the
                // call is modelled here. (When a child has no bound
                // of its own the original substitutes the shared
                // default bound; the Option model folds that case
                // into the child's effective bound.)
                let _ = child;
                events.push("expand_bound");
            }
        }
        i += 1;
    }
}

/// 00aa5580: request describe: the head line is formatted by one of
/// three variants depending on entry/name presence (with the packed
/// fields masked), then each task's describe text is appended with
/// the separator when the task produces one. Always returns true.
pub fn request_describe(
    out: &mut String,
    has_entry: bool,
    name: Option<&str>,
    packed_size: u32,
    packed_offset: u32,
    tasks: &[Option<usize>],
    format_a: &dyn Fn(u32, u32) -> String,
    format_b: &dyn Fn(u32, u32) -> String,
    format_c: &dyn Fn() -> String,
    describe_task: &dyn Fn(usize) -> Option<String>,
    separator: &str,
) -> bool {
    if has_entry && name.is_some() {
        out.push_str(&format_a(packed_offset & 0x7fffffff, packed_size & 0x3fffffff));
    } else if has_entry {
        out.push_str(&format_b(packed_offset & 0x7fffffff, packed_size & 0x3fffffff));
    } else {
        out.push_str(&format_c());
    }
    for task in tasks.iter().flatten() {
        if let Some(text) = describe_task(*task) {
            out.push_str(separator);
            out.push_str(&text);
        }
    }
    true
}
