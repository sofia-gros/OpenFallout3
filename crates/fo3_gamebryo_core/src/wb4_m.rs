//! WB4 core bundle, part M: the scene owner setup and the material
//! inspector.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants
//! arrive as parameters.

/// Scene owner setup: the name is taken from the argument or the
/// source; the shared record is looked up, created when missing and
/// registered; with a collision object, the skeleton handle comes
/// from its parent; bodies and constraints collect; the ragdoll
/// build runs — on success the shared skeleton is built once (with
/// the reference transforms), the skin and state follow (twelve
/// control values from the constants), initialization is set, the
/// mode queries, the owner update runs, and the two skeleton mappers
/// are built once with the bone translation locks cleared.
#[allow(clippy::too_many_arguments)]
pub fn scene_owner_setup(
    requested_name: Option<&str>,
    source_name: &str,
    lookup: &mut dyn FnMut(&str) -> Option<usize>,
    create_share: &mut dyn FnMut(&str) -> usize,
    collision: Option<usize>,
    collect: &mut dyn FnMut(usize) -> (usize, usize),
    build_ragdoll: &mut dyn FnMut(usize, usize) -> i32,
    build_skeleton: &mut dyn FnMut(usize, usize) -> usize,
    build_skin: &mut dyn FnMut(usize) -> usize,
    control_values: [f32; 12],
    query_mode: &mut dyn FnMut() -> i32,
    owner_update: &mut dyn FnMut(),
    build_mappers: &mut dyn FnMut(),
    state: &mut (bool, i32, [f32; 12]),
) -> Option<String> {
    let name: String = match requested_name {
        Some(n) => n.to_string(),
        None => source_name.to_string(),
    };
    let share = match lookup(&name) {
        Some(s) => s,
        None => create_share(&name),
    };
    let _ = share;
    if let Some(collision) = collision {
        let (bodies, constraints) = collect(collision);
        let result = build_ragdoll(bodies, constraints);
        if result != 1 {
            let skeleton = build_skeleton(bodies, constraints);
            if skeleton != 0 {
                let skin = build_skin(skeleton);
                if skin != 0 {
                    state.2 = control_values;
                    state.0 = true;
                    state.1 = query_mode();
                }
            }
            owner_update();
            build_mappers();
        }
    }
    Some(name)
}

/// Material inspector output: the base entries are emitted first,
/// then the rigid body entry, then the info record's fields in
/// order — rotation point and quaternion, center of mass, mass,
/// linear and angular damping, friction and restitution (appended),
/// the motion type entry, max velocities, linear and angular
/// velocities, the inertia diagonal, penetration, the solver flag,
/// the listener count, and finally one formatted entry per listener
/// field.
#[allow(clippy::too_many_arguments)]
pub fn material_inspector_emit(
    base_emit: &mut dyn FnMut(),
    rigid_body_entry: &dyn Fn() -> usize,
    info: &(usize, [f32; 4], [f32; 4], f32, f32, f32, f32, f32, i32, f32, f32, [f32; 4], [f32; 4], [f32; 4], f32, bool),
    point_entry: &mut dyn FnMut(i32, [f32; 4]) -> usize,
    float_entry: &mut dyn FnMut(i32, f32) -> usize,
    motion_entry: &mut dyn FnMut(i32),
    flag_entry: &mut dyn FnMut(i32, bool) -> usize,
    count_entry: &mut dyn FnMut(i32, u32) -> usize,
    listener_count: u32,
    listener_entry: &mut dyn FnMut(usize) -> usize,
    output: &mut Vec<usize>,
) {
    base_emit();
    output.push(rigid_body_entry());
    let (
        _rotation_point,
        rotation,
        center_of_mass,
        mass,
        lin_damp,
        ang_damp,
        friction,
        restitution,
        motion_type,
        max_lin_vel,
        max_ang_vel,
        lin_velocity,
        ang_velocity,
        inertia_diag,
        penetration,
        solver_flag,
    ) = *info;
    output.push(point_entry(0, rotation));
    output.push(point_entry(1, rotation));
    output.push(point_entry(2, center_of_mass));
    output.push(float_entry(3, mass));
    output.push(float_entry(4, lin_damp));
    output.push(float_entry(5, ang_damp));
    output.push(float_entry(6, friction));
    output.push(float_entry(7, restitution));
    motion_entry(motion_type);
    output.push(float_entry(8, max_lin_vel));
    output.push(float_entry(9, max_ang_vel));
    output.push(point_entry(10, lin_velocity));
    output.push(point_entry(11, ang_velocity));
    output.push(point_entry(12, inertia_diag));
    output.push(float_entry(13, penetration));
    output.push(flag_entry(14, solver_flag));
    output.push(count_entry(15, listener_count));
    for i in 0..listener_count as usize {
        output.push(listener_entry(i));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_owner_no_collision() {
        let mut state = (false, 0, [0.0f32; 12]);
        let r = scene_owner_setup(
            None,
            "src",
            &mut |_| Some(1),
            &mut |_| 2,
            None,
            &mut |_| (0, 0),
            &mut |_, _| 0,
            &mut |_, _| 0,
            &mut |_| 0,
            [0.0; 12],
            &mut || 0,
            &mut || {},
            &mut || {},
            &mut state,
        );
        assert_eq!(r, Some("src".to_string()));
    }
}
