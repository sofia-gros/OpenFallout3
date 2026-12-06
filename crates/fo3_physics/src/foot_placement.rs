// 0x0095c070: foot-placement IK solve, with its castFoot helper from the same body file.
// Raycast, transform inversion / transformed-position, the nested two-joint solve and the
// shortest-rotation builder are seams. All branch order and state updates follow canon.

use crate::ik_common::*;
use crate::two_joints::TwoJointsSetup;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct FootSetup {
    pub hip_index: i16, pub knee_index: i16, pub ankle_index: i16,
    pub knee_axis_ls: Vec4, pub foot_end_ls: Vec4,
    pub world_up_ws: Vec4, pub model_up_ms: Vec4,
    pub original_ground_height_ms: f32, pub foot_planted_ankle_height_ms: f32,
    pub foot_raised_ankle_height_ms: f32, pub max_ankle_height_ms: f32, pub min_ankle_height_ms: f32,
    pub cosine_max_knee: f32, pub cosine_min_knee: f32,
    pub raycast_distance_up: f32, pub raycast_distance_down: f32,
    pub use_foot_locking: bool,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct FootInput {
    pub original_ankle_ms: QsTransform, pub world_from_model: QsTransform,
    pub foot_placement_on: bool,
    pub on_off_gain: f32, pub ground_ascending_gain: f32, pub ground_descending_gain: f32,
    pub foot_planted_gain: f32, pub foot_raised_gain: f32, pub foot_unlock_gain: f32,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct FootOutput { pub vertical_error: f32, pub hit_something: bool }

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct FootSolver {
    pub setup: FootSetup,
    pub current_weight: f32, pub previous_ground_height_ws: f32,
    pub previous_ground_normal_ws: Vec4, pub previous_vertical_displacement: f32,
    pub is_foot_locked: bool, pub locked_foot_position_ws: Vec4,
    pub locked_foot_end_position_ws: Vec4, pub foot_unlocking_offset: Vec4,
}

pub type CastRay<'a> = dyn FnMut(Vec4, Vec4, f32) -> (bool, f32, Vec4) + 'a;

// Canon castFoot helper. First ray fraction starts at 3.40282e+38 (f32 max).
// Canon's second-ray fraction is uninitialised before the call; the seam returns it.
pub fn cast_foot(setup: &FootSetup, foot_ws: Vec4, foot_end_ws: Vec4, cast_ray: &mut CastRay)
    -> Option<(Vec4, Vec4)> {
    let ray_up = setup.raycast_distance_up;
    let ray_down = setup.raycast_distance_down;
    let ray_length = ray_up + ray_down;
    let mut first_fraction = f32::MAX;
    let foot_to = add_mul4(foot_ws, setup.world_up_ws, -ray_down);
    let foot_from = add_mul4(foot_ws, setup.world_up_ws, ray_up);
    let (first_hit, frac, first_normal) = cast_ray(foot_from, foot_to, first_fraction);
    first_fraction = frac;
    let mut second_hit = false;
    let mut second_fraction = f32::MAX;
    let mut second_normal: Vec4 = [0.0; 4];
    if !equals3(foot_end_ws, foot_ws) {
        let end_to = add_mul4(foot_end_ws, setup.world_up_ws, -ray_down);
        let end_from = add_mul4(foot_end_ws, setup.world_up_ws, ray_up);
        let (hit, end_fraction, normal) = cast_ray(end_from, end_to, 0.0);
        second_hit = hit; second_normal = normal;
        if second_hit {
            let cos_angle = dot3(second_normal, setup.world_up_ws);
            if cos_angle <= 0.0 {
                second_hit = false;
            } else {
                let ray = sub4(end_to, end_from);
                let hit_point = add_mul4(end_from, ray, end_fraction);
                let d = -dot3(hit_point, second_normal);
                let foot_from2 = add_mul4(foot_ws, setup.world_up_ws, ray_up);
                let vd = -ray_length * cos_angle;
                let vo = -(dot3(second_normal, foot_from2) + d);
                second_fraction = vo / vd;
            }
        }
    }
    if !first_hit && !second_hit { return None; }
    let (shortest, normal) = if !first_hit || first_fraction > second_fraction {
        (second_fraction, second_normal)
    } else {
        (first_fraction, first_normal)
    };
    let vertical_distance_out = shortest * ray_length - ray_up;
    let projected = add_mul4(foot_ws, setup.world_up_ws, -vertical_distance_out);
    Some((projected, normal))
}

fn fallback_values(foot_current_t: Vec4, world_up_ms: Vec4, prev_disp: f32,
    foot_current_pos_ws: Vec4, world_up_ws: Vec4, desired_height: f32) -> (Vec4, f32, f32) {
    let target = add_mul4(foot_current_t, world_up_ms, prev_disp);
    let actual = dot3(foot_current_pos_ws, world_up_ws) + prev_disp - desired_height;
    (target, actual, actual)
}

pub fn foot_placement(
    solver: &mut FootSolver, input: &FootInput, output: &mut FootOutput,
    ankle_current: QsTransform, set_ankle_rotation: &mut dyn FnMut(Quat),
    inverse: &mut dyn FnMut(QsTransform) -> QsTransform,
    transformed_pos: &mut dyn FnMut(QsTransform, Vec4) -> Vec4,
    cast_ray: &mut CastRay,
    solve: &mut dyn FnMut(&TwoJointsSetup),
    shortest_rotation: &mut dyn FnMut(Vec4, Vec4) -> Quat,
) {
    let setup = solver.setup;
    let world_from_model = input.world_from_model;
    let model_from_world = inverse(world_from_model);
    let world_up_ms = rotated_dir(model_from_world.rotation, setup.world_up_ws);
    output.hit_something = true;
    let desired_height = dot3(input.original_ankle_ms.translation, setup.model_up_ms);
    let original_foot_rotation = input.original_ankle_ms.rotation;
    let mut foot_current_ms = ankle_current;
    let mut foot_current_pos_ws = transformed_pos(world_from_model, foot_current_ms.translation);
    let mut foot_placement_on = input.foot_placement_on;
    let mut ground_normal_ws: Vec4;
    let mut foot_target_pos_ms: Vec4 = [0.0; 4];
    let mut actual_height: f32;
    let mut blended_height: f32;
    if !foot_placement_on {
        output.hit_something = false;
        ground_normal_ws = solver.previous_ground_normal_ws;
        let (t, a, b) = fallback_values(foot_current_ms.translation, world_up_ms,
            solver.previous_vertical_displacement, foot_current_pos_ws, setup.world_up_ws, desired_height);
        foot_target_pos_ms = t; actual_height = a; blended_height = b;
        output.vertical_error = 0.0;
        solver.is_foot_locked = false;
    } else {
        let was_locked = solver.is_foot_locked;
        if setup.use_foot_locking {
            solver.is_foot_locked = false;
            if desired_height < setup.foot_planted_ankle_height_ms {
                if was_locked {
                    foot_current_pos_ws = solver.locked_foot_position_ws;
                    foot_current_ms.translation = transformed_pos(model_from_world, foot_current_pos_ws);
                } else {
                    solver.locked_foot_position_ws = foot_current_pos_ws;
                    let end_ms = transformed_pos(foot_current_ms, setup.foot_end_ls);
                    solver.locked_foot_end_position_ws = transformed_pos(world_from_model, end_ms);
                }
                solver.is_foot_locked = true;
            }
        }
        let foot_end_pos_ws = {
            let end_ms = transformed_pos(foot_current_ms, setup.foot_end_ls);
            if setup.use_foot_locking && solver.is_foot_locked {
                solver.locked_foot_end_position_ws
            } else {
                transformed_pos(world_from_model, end_ms)
            }
        };
        match cast_foot(&setup, foot_current_pos_ws, foot_end_pos_ws, cast_ray) {
            None => {
                output.hit_something = false;
                foot_placement_on = false;
                ground_normal_ws = solver.previous_ground_normal_ws;
                let (t, a, b) = fallback_values(foot_current_ms.translation, world_up_ms,
                    solver.previous_vertical_displacement, foot_current_pos_ws, setup.world_up_ws, desired_height);
                foot_target_pos_ms = t; actual_height = a; blended_height = b;
                output.vertical_error = 0.0;
                solver.is_foot_locked = false;
            }
            Some((projected_pos_ws, normal_ws)) => {
                ground_normal_ws = normal_ws;
                if solver.is_foot_locked {
                    solver.locked_foot_position_ws = projected_pos_ws;
                    foot_current_pos_ws = projected_pos_ws;
                    foot_current_ms.translation = transformed_pos(model_from_world, foot_current_pos_ws);
                    let end_ms = transformed_pos(foot_current_ms, setup.foot_end_ls);
                    solver.locked_foot_end_position_ws = transformed_pos(world_from_model, end_ms);
                }
                output.hit_something = true;
                actual_height = dot3(projected_pos_ws, setup.world_up_ws);
                output.vertical_error = actual_height
                    - (dot3(world_from_model.translation, setup.world_up_ws) + setup.original_ground_height_ms);
                ground_normal_ws[3] = 0.0;
                let mut non_vertical_ws = add_mul4(projected_pos_ws, setup.world_up_ws, -actual_height);
                // Canon keeps f64 intermediates for the plant weight and the blended height.
                let mut plant_weight = (1.0f64 - (desired_height as f64
                    - setup.foot_planted_ankle_height_ms as f64)
                    / (setup.foot_raised_ankle_height_ms as f64
                        - setup.foot_planted_ankle_height_ms as f64)) as f32;
                if plant_weight < input.foot_raised_gain { plant_weight = input.foot_raised_gain; }
                if plant_weight > input.foot_planted_gain { plant_weight = input.foot_planted_gain; }
                if solver.current_weight == 0.0 {
                    blended_height = actual_height;
                } else {
                    let factor = if actual_height < solver.previous_ground_height_ws {
                        input.ground_descending_gain
                    } else { input.ground_ascending_gain };
                    let gain = plant_weight * factor;
                    blended_height = ((actual_height as f64 - solver.previous_ground_height_ws as f64)
                        * gain as f64 + solver.previous_ground_height_ws as f64) as f32;
                }
                if setup.use_foot_locking {
                    if solver.is_foot_locked {
                        solver.foot_unlocking_offset = [0.0; 4];
                    } else {
                        if was_locked {
                            let mut off = sub4(solver.locked_foot_position_ws, non_vertical_ws);
                            off = sub_mul4(off, setup.world_up_ws, dot3(off, setup.world_up_ws));
                            solver.foot_unlocking_offset = off;
                        }
                        non_vertical_ws = add4(non_vertical_ws, solver.foot_unlocking_offset);
                        solver.foot_unlocking_offset =
                            mul4(solver.foot_unlocking_offset, 1.0 - input.foot_unlock_gain);
                    }
                }
                let damped_ws = add_mul4(non_vertical_ws, setup.world_up_ws, blended_height);
                let damped_ms = transformed_pos(model_from_world, damped_ws);
                foot_target_pos_ms = add_mul4(damped_ms, world_up_ms,
                    desired_height - setup.original_ground_height_ms);
                {
                    let foot_height = dot3(foot_target_pos_ms, setup.model_up_ms);
                    if foot_height > setup.max_ankle_height_ms {
                        foot_target_pos_ms = add_mul4(foot_target_pos_ms, setup.model_up_ms,
                            setup.max_ankle_height_ms - foot_height);
                    }
                    if foot_height < setup.min_ankle_height_ms {
                        // Canon quirk: this fallback does NOT clear the foot-lock flag.
                        output.hit_something = false;
                        foot_placement_on = false;
                        ground_normal_ws = solver.previous_ground_normal_ws;
                        let (t, a, b) = fallback_values(foot_current_ms.translation, world_up_ms,
                            solver.previous_vertical_displacement, foot_current_pos_ws,
                            setup.world_up_ws, desired_height);
                        foot_target_pos_ms = t; actual_height = a; blended_height = b;
                        output.vertical_error = 0.0;
                    }
                    let diff_ms = sub4(foot_target_pos_ms, foot_current_ms.translation);
                    solver.previous_vertical_displacement = dot3(diff_ms, setup.model_up_ms);
                }
            }
        }
    }
    let target_weight = if foot_placement_on { 1.0 } else { 0.0 };
    solver.current_weight += (target_weight - solver.current_weight) * input.on_off_gain;
    if solver.current_weight < 0.01 { solver.current_weight = 0.0; }
    if solver.current_weight > 0.0 {
        let ik_setup = TwoJointsSetup {
            first_joint_idx: setup.hip_index, second_joint_idx: setup.knee_index,
            end_bone_idx: setup.ankle_index, hinge_axis_ls: setup.knee_axis_ls,
            end_target_ms: foot_target_pos_ms,
            cosine_min_hinge: setup.cosine_min_knee, cosine_max_hinge: setup.cosine_max_knee,
            first_gain: solver.current_weight, second_gain: solver.current_weight,
        };
        solve(&ik_setup);
        let world_up_ms2 = rotated_dir(model_from_world.rotation, setup.world_up_ws);
        let desired_up_ms = rotated_dir(model_from_world.rotation, ground_normal_ws);
        let extra = shortest_rotation(world_up_ms2, desired_up_ms);
        let new_rotation = quat_mul(extra, original_foot_rotation);
        let blended = quat_normalize(interpolate4(original_foot_rotation, new_rotation, solver.current_weight));
        set_ankle_rotation(blended);
    } else {
        output.vertical_error = 0.0;
    }
    solver.previous_ground_normal_ws = ground_normal_ws;
    solver.previous_ground_height_ws = blended_height;
}
