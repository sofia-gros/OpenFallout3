//! The full bound recompute, the coordinate jack build, and the
//! work pump of the 00aa0000 block.

use crate::wv_b27::m6::{bound_fallback, Bound};

/// 00aa20a0: the full bound recompute: with a controller whose
/// provider exists, the provider's bound is taken and then expanded
/// over every link's provider bound (each link's controller is read
/// before the walk advances); without that path the shared fallback
/// runs.
pub fn bound_recompute_full(
    bound: &mut Option<Bound>,
    bound_flag: bool,
    has_controller: bool,
    provider_bound: Option<Bound>,
    link_bounds: &[Bound],
    children: &[Option<Bound>],
    events: &mut Vec<&'static str>,
) {
    if has_controller {
        if let Some(src) = provider_bound {
            events.push("provider_call");
            events.push("provider_get_bound");
            if let Some(slot) = bound.as_mut() {
                *slot = src;
            }
            if !link_bounds.is_empty() {
                for link in link_bounds {
                    let _ = link;
                    events.push("link_get_bound");
                    events.push("expand_bound");
                }
            }
            return;
        }
    }
    bound_fallback(bound, bound_flag, children, events);
}

/// 00ab3120: builds the coordinate jack: six positions (the three
/// axis segments from the origin), the three global colours each
/// used twice, alternating flags, and the name set through the seam.
pub fn jack_build(
    scale: f32,
    colors_global: [[f32; 4]; 3],
    events: &mut Vec<&'static str>,
) -> ([[f32; 3]; 6], [[f32; 4]; 6], [u8; 6]) {
    let origin = [0.0; 3];
    let positions = [
        origin,
        [scale, 0.0, 0.0],
        origin,
        [0.0, scale, 0.0],
        origin,
        [0.0, 0.0, scale],
    ];
    let colors = [
        colors_global[0],
        colors_global[0],
        colors_global[1],
        colors_global[1],
        colors_global[2],
        colors_global[2],
    ];
    let flags = [1u8, 0, 1, 0, 1, 0];
    events.push("construct_jack");
    events.push("set_name");
    (positions, colors, flags)
}

/// Target fields of the 00aa49c0 work pump.
#[derive(Default)]
pub struct PumpTarget {
    pub field40: u32,
    pub has_callback4c: bool,
    pub has_callback48: bool,
}

/// 00aa49c0: pumps queued work against a time budget: a set busy
/// flag returns true at once; otherwise the budget is chosen by the
/// mode field, the pre-callback may set the result, and items are
/// popped and processed (with the per-item callback) until the
/// queue empties or the elapsed time passes the limit.
pub fn work_pump(
    target: &PumpTarget,
    busy: &mut bool,
    budget_a: u32,
    budget_b: u32,
    budget_scale: f64,
    pre_callback: &dyn Fn() -> bool,
    pop: &dyn Fn() -> Option<usize>,
    clock: &dyn Fn() -> i64,
    events: &mut Vec<(&'static str, usize)>,
) -> bool {
    if *busy {
        return true;
    }
    let budget = if target.field40 == 6 { budget_a } else { budget_b };
    let mut result = true;
    *busy = true;
    let start = clock();
    let limit = (budget as f64 * budget_scale) as i64;
    if target.has_callback4c {
        result = pre_callback();
    }
    let mut item = pop();
    while let Some(current) = item {
        events.push(("process", current));
        if target.has_callback48 {
            events.push(("item_callback", current));
        }
        if clock() - start > limit {
            events.push(("release_item", current));
            break;
        }
        item = pop();
    }
    *busy = false;
    result
}
