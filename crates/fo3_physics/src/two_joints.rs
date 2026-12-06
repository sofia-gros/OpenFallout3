// 0x00957310: two-joint IK solve — hinge (length) correction, then direction correction.
// Pose access, axis-angle construction and the damped shortest-rotation builder are seams
// (their bodies are absent from the recovered file). Monitor emissions are recorded in order.

use crate::ik_common::*;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct TwoJointsSetup {
    pub first_joint_idx: i16, pub second_joint_idx: i16, pub end_bone_idx: i16,
    pub hinge_axis_ls: Vec4, pub cosine_max_hinge: f32, pub cosine_min_hinge: f32,
    pub first_gain: f32, pub second_gain: f32, pub end_target_ms: Vec4,
}

pub struct Pose<'a> {
    pub translations: &'a [Vec4],
    pub rotations: &'a mut [Quat],
    pub access_log: &'a mut Vec<i16>,
}

pub fn two_joints_solve(
    setup: &TwoJointsSetup, pose: &mut Pose,
    axis_angle: &mut dyn FnMut(Vec4, f32) -> Quat,
    shortest_damped: &mut dyn FnMut(f32, Vec4, Vec4) -> Quat,
    monitor: &mut dyn FnMut(&str),
) -> bool {
    monitor("begin:TWOJOINTSOLVER/INIT");
    monitor("FIXLENGTH");
    {
        let first_pos = pose.translations[setup.first_joint_idx as usize];
        let second_pos = pose.translations[setup.second_joint_idx as usize];
        let end_pos = pose.translations[setup.end_bone_idx as usize];
        let v1_raw = sub4(second_pos, first_pos);
        let v2_raw = sub4(end_pos, second_pos);
        let i_to_g = sub4(setup.end_target_ms, first_pos);
        let d_sqr = length_squared3(i_to_g);
        let l1_sqr = length_squared3(v1_raw);
        let l2_sqr = length_squared3(v2_raw);
        let l1 = l1_sqr.sqrt();
        let l2 = l2_sqr.sqrt();
        // Canon clamp order: max2(cosineMax, min2(cosineMin, x)).
        let inner = (d_sqr - l1_sqr - l2_sqr) / (-2.0 * l1 * l2);
        let cos_angle = setup.cosine_max_hinge.max(setup.cosine_min_hinge.min(inner));
        let desired_hinge = cos_angle.acos();
        let v1 = neg3(normalize3(v1_raw));
        let v2 = normalize3(v2_raw);
        let current_hinge = dot3(v1, v2).acos();
        let diff_angle = desired_hinge - current_hinge;
        pose.access_log.push(setup.second_joint_idx);
        let current_rot = pose.rotations[setup.second_joint_idx as usize];
        let axis = rotated_dir(current_rot, setup.hinge_axis_ls);
        let extra = axis_angle(axis, setup.second_gain * diff_angle);
        let new_rot = quat_normalize(quat_mul(extra, current_rot));
        pose.rotations[setup.second_joint_idx as usize] = new_rot;
    }
    monitor("FIXDIRECTION");
    {
        let init_ms = pose.translations[setup.first_joint_idx as usize];
        let end_ms = pose.translations[setup.end_bone_idx as usize];
        let goal_ms = setup.end_target_ms;
        let i_to_e_n = normalize3(sub4(end_ms, init_ms));
        let i_to_g_n = normalize3(sub4(goal_ms, init_ms));
        let extra = shortest_damped(setup.first_gain, i_to_e_n, i_to_g_n);
        pose.access_log.push(setup.first_joint_idx);
        let current_rot = pose.rotations[setup.first_joint_idx as usize];
        let new_rot = quat_normalize(quat_mul(extra, current_rot));
        pose.rotations[setup.first_joint_idx as usize] = new_rot;
    }
    monitor("end");
    true
}
