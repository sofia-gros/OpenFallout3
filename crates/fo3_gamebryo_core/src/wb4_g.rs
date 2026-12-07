//! WB4 core bundle, part G: the matrix axis-angle extraction, the
//! actor update check, and the blend controller update.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants
//! arrive as parameters.

/// Matrix axis-angle extraction: the angle is the arccosine of half
/// the trace minus one; the axis starts as the three antisymmetric
/// differences and normalizes when its length exceeds 1e-6. Otherwise,
/// for angles above 1, the axis is the square roots of the halved
/// diagonal-plus-one values, and up to two sign flips (z, then y) are
/// tried while the residual stays above 1e-6; for smaller angles the
/// axis defaults to (1, 0, 0).
pub fn matrix_axis_angle(m: &[[f32; 3]; 3], angle: &mut f32, axis: &mut [f32; 3]) {
    // entries are indexed [column][row] as stored: m[c][r] is the
    // field at byte offset (c * 3 + r) * 4 in the original layout used
    // by the trace (diagonal m[0][0], m[1][1], m[2][2]).
    let trace = m[0][0] + m[1][1] + m[2][2];
    let c = (trace - 1.0) * 0.5;
    *angle = c.acos();
    // axis differences use the transposed off-diagonals in the
    // original's field order: (m[1][2]-m[2][1], m[2][0]-m[0][2],
    // m[0][1]-m[1][0]) mapped through the stored offsets
    // (0x14-0x1c, 0x18-0x08, 0x04-0x0c).
    let flat = [
        m[0][0], m[1][0], m[2][0],
        m[0][1], m[1][1], m[2][1],
        m[0][2], m[1][2], m[2][2],
    ];
    // flat index = byte offset / 4: unk00=0, unk04=1, unk08=2,
    // unk0c=3, unk10=4, unk14=5, unk18=6, unk1c=7, unk20=8
    axis[0] = flat[5] - flat[7];
    axis[1] = flat[6] - flat[2];
    axis[2] = flat[1] - flat[3];
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if len > 1e-6 {
        let inv = 1.0 / len;
        axis[0] *= inv;
        axis[1] *= inv;
        axis[2] *= inv;
        return;
    }
    if *angle > 1.0 {
        axis[0] = ((flat[0] + 1.0) * 0.5).sqrt();
        axis[1] = ((flat[4] + 1.0) * 0.5).sqrt();
        axis[2] = ((flat[8] + 1.0) * 0.5).sqrt();
        let residual = |axis: &[f32; 3]| -> f32 {
            let t1 = (axis[0] * flat[0] + flat[1] * axis[1]) + flat[2] * axis[2] - axis[0];
            let t2 = (flat[3] * axis[0] + flat[4] * axis[1]) + flat[5] * axis[2] - axis[1];
            let t3 = (flat[6] * axis[0] + flat[7] * axis[1]) + flat[8] * axis[2] - axis[2];
            t1 * t1 + t2 * t2 + t3 * t3
        };
        if residual(axis) < 1e-6 {
            return;
        }
        axis[2] = -axis[2];
        if residual(axis) < 1e-6 {
            return;
        }
        axis[1] = -axis[1];
        if residual(axis) < 1e-6 {
            return;
        }
    } else {
        axis[0] = 1.0;
        axis[1] = 0.0;
        axis[2] = 0.0;
    }
}

/// Actor update check state.
#[derive(Default)]
pub struct ActorCheckState {
    pub pos: [f32; 3],
    pub last_time: i64,
    pub interval: i64,
    pub pending_id: i32,
    pub current_id: i32,
    pub state_code: i32,
    pub flag_004: bool,
    pub flag_284: bool,
    pub dist_threshold: f32,
    pub factor_280: f32,
}

/// Actor update check: the distance to the waypoint transform is
/// computed; when the elapsed time exceeds the interval, or the
/// flag-and-distance condition holds, or a pending id exists, the
/// update runs — a pending id is consumed directly (state code 3,
/// result flag set, current id updated, pending cleared); otherwise
/// the position snaps to the waypoint and a search runs: a found id
/// below the threshold constant and different from the current id
/// becomes current (and, when valid, triggers the action with state
/// code 3 and the result flag), while the no-id and unchanged cases
/// clear the state code and result flag and set the done flag when
/// the result flag was clear. The time fields always refresh at the
/// end of an update: last time is now, the interval is the factor
/// field times the rate constant truncated to an integer.
#[allow(clippy::too_many_arguments)]
pub fn actor_update_check(
    state: &mut ActorCheckState,
    waypoint: &[f32; 3],
    now: i64,
    threshold_const: f32,
    rate_const: f64,
    result_flag: &mut bool,
    action: &mut dyn FnMut(i32),
    search: &mut dyn FnMut() -> i32,
) {
    let dx = state.pos[0] - waypoint[0];
    let dy = state.pos[1] - waypoint[1];
    let dz = state.pos[2] - waypoint[2];
    let len_sq = dx * dx + dy * dy + dz * dz;
    let dist = (len_sq as f64).sqrt() as f32;
    if now - state.last_time > state.interval
        || (state.flag_284 && dist > state.dist_threshold)
        || state.pending_id != -1
    {
        if state.pending_id != -1 {
            action(state.pending_id);
            state.state_code = 3;
            *result_flag = true;
            state.current_id = state.pending_id;
            state.pending_id = -1;
        } else {
            state.pos = *waypoint;
            let id = search();
            if (id as f32) < threshold_const && id != state.current_id {
                state.current_id = id;
                if id != -1 {
                    action(id);
                    state.state_code = 3;
                    *result_flag = true;
                } else if !*result_flag {
                    state.state_code = 0;
                    *result_flag = false;
                    state.flag_004 = true;
                }
            } else if !*result_flag {
                state.state_code = 0;
                *result_flag = false;
                state.flag_004 = true;
            }
        }
        let f = state.factor_280;
        state.last_time = now;
        state.interval = (f as f64 * rate_const) as i64;
    }
}

/// Blend controller update: past the duration, the end seam runs.
/// Otherwise the pose pipeline runs in order: the pose's local
/// transforms are built and converted to world; the mapped locals
/// are built and blended against the source through the first blend
/// call; each pose joint found in the ragdoll bone map has its
/// result rotation replaced by the blend-adjusted quaternion; the
/// result is remapped and blended to the destination through the
/// second blend call; the access finalizes.
#[allow(clippy::too_many_arguments)]
pub fn blend_controller_update(
    elapsed: i64,
    duration: i64,
    joint_count: i32,
    pose_joint_count: i32,
    blend: f32,
    end_seam: &mut dyn FnMut(),
    build_local: &mut dyn FnMut(),
    local_to_world: &mut dyn FnMut(),
    build_mapped: &mut dyn FnMut(),
    blend_pass: &mut dyn FnMut(i32),
    find_bone: &mut dyn FnMut(u16) -> i32,
    adjust_rotation: &mut dyn FnMut(i32, f32),
    remap_result: &mut dyn FnMut(),
    finalize: &mut dyn FnMut(),
) {
    if elapsed > duration {
        end_seam();
        return;
    }
    let _ = joint_count;
    build_local();
    local_to_world();
    build_mapped();
    blend_pass(2);
    for joint in 0..pose_joint_count {
        let matched = find_bone(joint as u16);
        if matched != -1 {
            adjust_rotation(joint, blend);
        }
    }
    remap_result();
    blend_pass(2);
    finalize();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axis_angle_identity() {
        let id = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let mut angle = 0.0;
        let mut axis = [0.0; 3];
        matrix_axis_angle(&id, &mut angle, &mut axis);
        assert!(angle.abs() < 1e-6);
        assert_eq!(axis, [1.0, 0.0, 0.0]);
    }
}
