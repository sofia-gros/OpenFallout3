//! WB4 core bundle, part E: the 3x3 matrix product, the ragdoll
//! update controller, the controller enable, and the ragdoll delta
//! computation.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants
//! arrive as parameters.

/// 3x3 matrix product in the original's entry layout: each output
/// entry [c][r] is the sum over k of a[k][r] * b[c][k], transcribed
/// entry by entry.
pub fn matrix3_mul(a: &[[f32; 3]; 3], b: &[[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut p = [[0.0f32; 3]; 3];
    p[0][0] = a[0][0] * b[0][0] + a[1][0] * b[1][0] + a[2][0] * b[2][0];
    p[1][0] = a[0][1] * b[0][0] + a[1][1] * b[1][0] + a[2][1] * b[2][0];
    p[2][0] = a[0][2] * b[0][0] + a[1][2] * b[1][0] + a[2][2] * b[2][0];
    p[0][1] = a[0][0] * b[0][1] + a[1][0] * b[1][1] + a[2][0] * b[2][1];
    p[1][1] = a[0][1] * b[0][1] + a[1][1] * b[1][1] + a[2][1] * b[2][1];
    p[2][1] = a[0][2] * b[0][1] + a[1][2] * b[1][1] + a[2][2] * b[2][1];
    p[0][2] = a[0][0] * b[0][2] + a[1][0] * b[1][2] + a[2][0] * b[2][2];
    p[1][2] = a[0][1] * b[0][2] + a[1][1] * b[1][2] + a[2][1] * b[2][2];
    p[2][2] = a[0][2] * b[0][2] + a[1][2] * b[1][2] + a[2][2] * b[2][2];
    p
}

/// Ragdoll controller state.
#[derive(Default)]
pub struct RagdollController {
    pub mode: i32,
    pub force_mode: bool,
    pub needs_init: bool,
    pub active: bool,
}

/// Ragdoll update controller: a forced mode saves the old mode and
/// switches to 1; a pending init updates entries by kind once. With
/// no input, the pose is filled from the global call, blended, and —
/// unless mode is 1 — passed through the second pose call. With
/// input, it is copied to the output. The mode switch then runs:
/// mode 3 enables behaviors, processes, and clears the mode; mode 2
/// deactivates the processor, and when the global threshold is
/// positive runs the processor query and scans bone velocities —
/// any bone whose squared velocity exceeds its squared scale limit
/// marks fast, stops the scan, and re-activates through the skeleton
/// call; mode 1 calls the skeleton directly. A forced mode restores
/// the old mode and clears the force flag at the end.
#[allow(clippy::too_many_arguments)]
pub fn ragdoll_update(
    ctrl: &mut RagdollController,
    count: i32,
    has_input: bool,
    threshold: f32,
    bones: &[(f32, f32)],
    call_global: &mut dyn FnMut(),
    blend: &mut dyn FnMut(),
    pose_pass: &mut dyn FnMut(),
    copy_input: &mut dyn FnMut(),
    enable_behaviors: &mut dyn FnMut(),
    process_skeleton: &mut dyn FnMut(),
    processor_off: &mut dyn FnMut(),
    processor_query: &mut dyn FnMut(),
    skeleton_activate: &mut dyn FnMut(),
    update_entries: &mut dyn FnMut(),
) {
    let old_mode = ctrl.mode;
    if ctrl.force_mode {
        ctrl.mode = 1;
    }
    if ctrl.needs_init {
        update_entries();
        ctrl.needs_init = false;
    }
    if !has_input {
        call_global();
        blend();
        if ctrl.mode != 1 {
            pose_pass();
        }
    } else {
        copy_input();
    }
    let _ = count;
    match ctrl.mode {
        3 => {
            enable_behaviors();
            process_skeleton();
            ctrl.mode = 0;
        }
        2 => {
            if ctrl.active {
                processor_off();
                ctrl.active = false;
            }
            if threshold > 0.0 {
                processor_query();
                let mut fast = false;
                for &(velocity_sq, scale_index) in bones {
                    if fast {
                        break;
                    }
                    let limit = scale_index * scale_index;
                    fast = velocity_sq > limit;
                }
                if fast {
                    skeleton_activate();
                    ctrl.active = true;
                }
            }
        }
        1 => {
            skeleton_activate();
        }
        _ => {}
    }
    if ctrl.force_mode {
        ctrl.mode = old_mode;
        ctrl.force_mode = false;
    }
}

/// Controller enable state.
#[derive(Default)]
pub struct ControllerEnableState {
    pub enabled: bool,
    pub active: bool,
}

/// Controller enable: a false argument returns at once (which makes
/// the disable path in the original unreachable, as written); when
/// already active the timer updates and the call returns. Otherwise
/// the enable seam runs, the timer begins, the velocity arrays are
/// zeroed, dynamic bodies' velocities are captured, then selected
/// bodies are switched (the enable branch: motion type 4 or quality
/// not 4 → dynamic with quality 4 and the flag cleared) and their
/// captured velocities reapplied. The active flag takes the argument.
#[allow(clippy::too_many_arguments)]
pub fn controller_enable(
    state: &mut ControllerEnableState,
    enable: bool,
    bodies: &[Option<(i32, i32, bool)>],
    selected: &[bool],
    timer_update: &mut dyn FnMut(),
    enable_seam: &mut dyn FnMut(bool),
    timer_begin: &mut dyn FnMut(),
    capture_velocity: &mut dyn FnMut(usize) -> ([f32; 4], [f32; 4]),
    set_dynamic: &mut dyn FnMut(usize, bool),
    apply_velocity: &mut dyn FnMut(usize, [f32; 4], [f32; 4]),
) {
    if !state.enabled {
        return;
    }
    if !enable && !state.active {
        return;
    }
    if state.active && enable {
        timer_update();
        return;
    }
    enable_seam(enable);
    if enable {
        timer_begin();
    }
    let count = bodies.len();
    let mut positions = vec![[0.0f32; 4]; count];
    let mut rotations = vec![[0.0f32; 4]; count];
    for i in 0..count {
        if let Some((_, _, is_dynamic)) = bodies[i] {
            if is_dynamic {
                let (lin, ang) = capture_velocity(i);
                positions[i] = lin;
                rotations[i] = ang;
            }
        }
    }
    for i in 0..count {
        if let Some((motion, quality, _)) = bodies[i] {
            if selected[i] {
                if enable {
                    if motion == 4 || quality != 4 {
                        set_dynamic(i, true);
                    }
                } else if motion != 4 || quality != 1 {
                    set_dynamic(i, false);
                }
            }
            apply_velocity(i, positions[i], rotations[i]);
        }
    }
    state.active = enable;
}

/// Ragdoll delta computation: walks root → first child node → its
/// first child node, failing silently at any null step; the info
/// lookup on the middle child decides weightlessness. When the
/// grandchild's flag is set or the info is weightless, the transform
/// comes from the rigid body (when its check passes) or the
/// grandchild's world transform; the z is replaced by the root local
/// z when updating or not weightless; the delta is the position minus
/// the root local translation, which then takes the position (and
/// the rotation too when weightless); an update triggers the node
/// update and the downward update with a zeroed update record.
#[allow(clippy::too_many_arguments)]
pub fn ragdoll_delta(
    root: usize,
    update: bool,
    as_node: &mut dyn FnMut(usize) -> usize,
    children_of: &dyn Fn(usize) -> Vec<usize>,
    child_count: &dyn Fn(usize) -> i32,
    info_of: &mut dyn FnMut(usize) -> Option<(f32, usize)>,
    grand_flag: &dyn Fn(usize) -> bool,
    body_transform: &mut dyn FnMut(usize) -> Option<([f32; 4], [f32; 4])>,
    grand_world: &dyn Fn(usize) -> ([f32; 4], [f32; 4]),
    root_local: &mut ([f32; 4], [f32; 4]),
    out_delta: &mut [f32; 4],
    node_update: &mut dyn FnMut(usize),
    update_downward: &mut dyn FnMut(usize),
) {
    if root == 0 {
        return;
    }
    let node = as_node(root);
    if node == 0 || child_count(node) <= 0 {
        return;
    }
    let child0 = children_of(node)[0];
    if child0 == 0 {
        return;
    }
    let child = as_node(child0);
    if child == 0 || child_count(child) <= 0 {
        return;
    }
    let child1 = children_of(child)[0];
    if child1 == 0 {
        return;
    }
    let grand = as_node(child1);
    if grand == 0 {
        return;
    }
    let (weight, body) = match info_of(child) {
        Some(v) => v,
        None => return,
    };
    let weightless = weight == 0.0;
    if grand_flag(grand) || weightless {
        let mut t = match body_transform(body) {
            Some(v) => v,
            None => grand_world(grand),
        };
        let old = *root_local;
        if update || !weightless {
            t.0[2] = old.0[2];
        }
        let pos = t.0;
        *out_delta = pos;
        out_delta[0] -= old.0[0];
        out_delta[1] -= old.0[1];
        out_delta[2] -= old.0[2];
        root_local.0 = pos;
        if weightless {
            root_local.1 = t.1;
        }
        if update {
            node_update(node);
            update_downward(node);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mat3_identity() {
        let id = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let b = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];
        assert_eq!(matrix3_mul(&id, &b), b);
    }

    #[test]
    fn controller_disabled_returns() {
        let mut state = ControllerEnableState::default();
        controller_enable(
            &mut state,
            true,
            &[],
            &[],
            &mut || panic!("must not run"),
            &mut |_| panic!("must not run"),
            &mut || panic!("must not run"),
            &mut |_| ([0.0; 4], [0.0; 4]),
            &mut |_, _| panic!("must not run"),
            &mut |_, _, _| panic!("must not run"),
        );
        assert!(!state.active);
    }
}
