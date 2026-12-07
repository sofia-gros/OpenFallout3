//! NB6 segment A drafts, core side: the 3D tile initialization,
//! the geometry wrapper factory and the melee combat procedure
//! runner. Unported callees are seam closures.

/// Initializes a 3D tile: the base tile init, six trait values
/// (five at 255.0, one at 1.0, all forced), tile type 3, then the
/// global timer enable and update with the current tick.
pub fn init_tile(
    base_init: &mut dyn FnMut(),
    set: &mut dyn FnMut(u32, f32, bool),
    set_type: &mut dyn FnMut(i32),
    timer_enable: &mut dyn FnMut(),
    tick: &mut dyn FnMut() -> u32,
    timer_update: &mut dyn FnMut(u32),
) {
    base_init();
    set(0xff5, 255.0, true);
    set(0xfb2, 255.0, true);
    set(0xfb3, 255.0, true);
    set(0xfb4, 255.0, true);
    set(0xfa9, 255.0, true);
    set(0xfa3, 1.0, true);
    set_type(3);
    timer_enable();
    let now = tick();
    timer_update(now);
}

/// Creates a wrapper around geometry built from the arguments
/// (the root token inserted as the fourth build argument); a null
/// geometry yields no wrapper.
pub fn create_wrapper_from_geometry(
    args: [i32; 9],
    root_token: i32,
    build: &mut dyn FnMut([i32; 8]) -> Option<i32>,
    wrap: &mut dyn FnMut(i32, i32, i32) -> i32,
) -> Option<i32> {
    let geometry = build([args[0], args[1], args[2], root_token, args[3], args[4], args[7], args[8]]);
    match geometry {
        Some(g) => Some(wrap(g, args[5], args[6])),
        None => None,
    }
}

/// Runs the melee combat procedure: fetch the attacker, run the
/// base procedure, then the attacker's two shell steps (the second
/// with a false flag).
pub fn run_combat_procedure(
    get_attacker: &mut dyn FnMut() -> i32,
    run_procedure: &mut dyn FnMut(),
    attacker_step_a: &mut dyn FnMut(i32),
    attacker_step_b: &mut dyn FnMut(i32, bool),
) {
    let attacker = get_attacker();
    run_procedure();
    attacker_step_a(attacker);
    attacker_step_b(attacker, false);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapper_none() {
        let mut build = |_: [i32; 8]| None;
        let mut wrap = |_: i32, _: i32, _: i32| 9;
        assert_eq!(create_wrapper_from_geometry([0; 9], 1, &mut build, &mut wrap), None);
    }
}
