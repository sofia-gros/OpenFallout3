// Expected values are from MAPPING.md's derivation table (written from the trace alone).
use crate::ik_common::*;
use crate::two_joints::*;
use crate::foot_placement::*;

fn approx(a: f32, b: f32) -> bool { (a - b).abs() <= 1e-5 }
fn setup_57310(target: Vec4, cos_min: f32, cos_max: f32, g1: f32, g2: f32) -> TwoJointsSetup {
    TwoJointsSetup { first_joint_idx: 0, second_joint_idx: 1, end_bone_idx: 2,
        hinge_axis_ls: [0.0, 0.0, 1.0, 0.0], cosine_max_hinge: cos_max, cosine_min_hinge: cos_min,
        first_gain: g1, second_gain: g2, end_target_ms: target }
}

#[test]
fn hinge_a() {
    let translations = [[0.0; 4], [1.0, 0.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.0]];
    let mut rotations = [[0.0, 0.0, 0.0, 1.0]; 3];
    let mut log: Vec<i16> = Vec::new();
    let mut seam: Vec<(Vec4, f32)> = Vec::new();
    let mut damped: Vec<(f32, Vec4, Vec4)> = Vec::new();
    let mut monitor_log: Vec<String> = Vec::new();
    let result = {
        let mut pose = Pose { translations: &translations, rotations: &mut rotations, access_log: &mut log };
        two_joints_solve(&setup_57310([2.0, 0.0, 0.0, 0.0], 0.5, -0.5, 1.0, 0.5), &mut pose,
            &mut |axis, angle| { seam.push((axis, angle)); [0.0, 0.0, 0.0, 1.0] },
            &mut |g, a, b| { damped.push((g, a, b)); [0.0, 0.0, 0.0, 1.0] },
            &mut |s| monitor_log.push(s.to_string()))
    };
    assert!(result);
    assert_eq!(seam.len(), 1);
    assert_eq!(seam[0].0, [0.0, 0.0, 1.0, 0.0]);
    assert!(approx(seam[0].1, -0.5235988), "angle {}", seam[0].1);
    assert_eq!(damped.len(), 1);
    assert!(approx(damped[0].0, 1.0));
    assert_eq!(damped[0].1, [1.0, 0.0, 0.0, 0.0]);
    assert_eq!(damped[0].2, [1.0, 0.0, 0.0, 0.0]);
    assert_eq!(monitor_log, ["begin:TWOJOINTSOLVER/INIT", "FIXLENGTH", "FIXDIRECTION", "end"]);
    assert_eq!(log, [1, 0]);
}

#[test]
fn hinge_b() {
    let translations = [[0.0; 4], [1.0, 0.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.0]];
    let mut rotations = [[0.0, 0.0, 0.0, 1.0]; 3];
    let mut log: Vec<i16> = Vec::new();
    let mut seam: Vec<f32> = Vec::new();
    let mut pose = Pose { translations: &translations, rotations: &mut rotations, access_log: &mut log };
    two_joints_solve(&setup_57310([1.0, 0.0, 0.0, 0.0], 2.0, 0.75, 1.0, 1.0), &mut pose,
        &mut |_, angle| { seam.push(angle); [0.0, 0.0, 0.0, 1.0] },
        &mut |_, _, _| [0.0, 0.0, 0.0, 1.0],
        &mut |_| {});
    assert_eq!(seam.len(), 1);
    assert!(approx(seam[0], -2.4188584), "angle {}", seam[0]);
}

fn foot_setup() -> FootSetup {
    FootSetup { hip_index: 0, knee_index: 1, ankle_index: 2,
        knee_axis_ls: [0.0, 0.0, 1.0, 0.0], foot_end_ls: [1.0, 0.0, 0.0, 0.0],
        world_up_ws: [0.0, 1.0, 0.0, 0.0], model_up_ms: [0.0, 1.0, 0.0, 0.0],
        original_ground_height_ms: 0.0, foot_planted_ankle_height_ms: 1.0,
        foot_raised_ankle_height_ms: 3.0, max_ankle_height_ms: 10.0, min_ankle_height_ms: -10.0,
        cosine_max_knee: 1.0, cosine_min_knee: -1.0,
        raycast_distance_up: 1.0, raycast_distance_down: 1.0, use_foot_locking: false }
}
fn foot_input(on: bool, original_y: f32, on_off_gain: f32) -> FootInput {
    FootInput { original_ankle_ms: QsTransform { translation: [0.0, original_y, 0.0, 0.0],
            rotation: [0.0, 0.0, 0.0, 1.0], scale: [1.0, 1.0, 1.0, 0.0] },
        world_from_model: QsTransform { translation: [0.0; 4], rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0, 1.0, 1.0, 0.0] },
        foot_placement_on: on, on_off_gain, ground_ascending_gain: 1.0, ground_descending_gain: 1.0,
        foot_planted_gain: 1.0, foot_raised_gain: 0.0, foot_unlock_gain: 0.0 }
}
struct RunOut { solver: FootSolver, output: FootOutput, solves: Vec<TwoJointsSetup> }
fn run(solver: FootSolver, input: &FootInput, ankle: Vec4,
    ray: impl FnMut(Vec4, Vec4, f32) -> (bool, f32, Vec4)) -> RunOut {
    let mut solver = solver;
    let mut output = FootOutput::default();
    let mut solves: Vec<TwoJointsSetup> = Vec::new();
    let ankle_t = QsTransform { translation: ankle, rotation: [0.0, 0.0, 0.0, 1.0], scale: [1.0, 1.0, 1.0, 0.0] };
    let mut ray = ray;
    foot_placement(&mut solver, input, &mut output, ankle_t, &mut |_| {},
        &mut |t| t, &mut |_, p| p, &mut ray,
        &mut |s| solves.push(*s), &mut |_, _| [0.0, 0.0, 0.0, 1.0]);
    RunOut { solver, output, solves }
}
fn base_solver() -> FootSolver {
    FootSolver { setup: foot_setup(), ..Default::default() }
}

#[test]
fn foot_off() {
    let mut s = base_solver();
    s.previous_vertical_displacement = 0.25;
    s.previous_ground_normal_ws = [0.0, 1.0, 0.0, 0.0];
    let r = run(s, &foot_input(false, 5.0, 1.0), [1.0, 2.0, 3.0, 0.0],
        |_, _, _| (false, 0.0, [0.0; 4]));
    assert!(!r.output.hit_something);
    assert!(approx(r.output.vertical_error, 0.0));
    assert!(approx(r.solver.previous_ground_height_ws, -2.75));
    assert_eq!(r.solver.previous_ground_normal_ws, [0.0, 1.0, 0.0, 0.0]);
    assert!(!r.solver.is_foot_locked);
    assert!(r.solves.is_empty());
}

#[test]
fn foot_on_no_hit() {
    let r = run(base_solver(), &foot_input(true, 2.0, 1.0), [0.0, 2.0, 0.0, 0.0],
        |_, _, _| (false, 0.0, [0.0; 4]));
    assert!(!r.output.hit_something);
    assert!(approx(r.solver.previous_ground_height_ws, 0.0));
    assert!(r.solves.is_empty());
}

#[test]
fn foot_on_hit() {
    let r = run(base_solver(), &foot_input(true, 2.0, 0.5), [0.0, 2.0, 0.0, 0.0],
        |_, _, _| (true, 0.5, [0.0, 1.0, 0.0, 0.0]));
    assert!(r.output.hit_something);
    assert!(approx(r.output.vertical_error, 2.0));
    assert!(approx(r.solver.previous_ground_height_ws, 2.0));
    assert!(approx(r.solver.previous_vertical_displacement, 2.0));
    assert_eq!(r.solves.len(), 1);
    assert_eq!(r.solves[0].end_target_ms, [0.0, 4.0, 0.0, 0.0]);
    assert!(approx(r.solves[0].first_gain, 0.5) && approx(r.solves[0].second_gain, 0.5));
}

#[test]
fn foot_on_hit_min() {
    let mut s = base_solver();
    s.setup.min_ankle_height_ms = 5.0;
    let r = run(s, &foot_input(true, 2.0, 0.5), [0.0, 2.0, 0.0, 0.0],
        |_, _, _| (true, 0.5, [0.0, 1.0, 0.0, 0.0]));
    assert!(!r.output.hit_something);
    assert!(approx(r.solver.previous_ground_height_ws, 0.0));
    assert!(approx(r.solver.previous_vertical_displacement, 0.0));
    assert!(r.solves.is_empty());
}

#[test]
fn cast_both_miss() {
    let s = foot_setup();
    let mut ray = |_: Vec4, _: Vec4, _: f32| (false, 0.0, [0.0; 4]);
    assert!(cast_foot(&s, [0.0, 2.0, 0.0, 0.0], [1.0, 2.0, 0.0, 0.0], &mut ray).is_none());
}

#[test]
fn cast_second_plane() {
    let mut s = foot_setup();
    s.raycast_distance_down = 3.0;
    let mut calls = 0;
    let mut ray = move |_: Vec4, _: Vec4, _: f32| {
        calls += 1;
        if calls == 1 { (false, 0.0, [0.0; 4]) } else { (true, 0.25, [0.0, 1.0, 0.0, 0.0]) }
    };
    let out = cast_foot(&s, [0.0, 2.0, 0.0, 0.0], [1.0, 2.0, 0.0, 0.0], &mut ray).unwrap();
    assert_eq!(out.0, [0.0, 2.0, 0.0, 0.0]);
    assert_eq!(out.1, [0.0, 1.0, 0.0, 0.0]);
}

#[test]
fn cast_second_backface() {
    let mut calls = 0;
    let mut ray = move |_: Vec4, _: Vec4, _: f32| {
        calls += 1;
        if calls == 1 { (false, 0.0, [0.0; 4]) } else { (true, 0.25, [0.0, -1.0, 0.0, 0.0]) }
    };
    assert!(cast_foot(&foot_setup(), [0.0, 2.0, 0.0, 0.0], [1.0, 2.0, 0.0, 0.0], &mut ray).is_none());
}

#[test]
fn cast_first_hit() {
    let mut ray = |_: Vec4, _: Vec4, _: f32| (true, 0.5, [0.0, 1.0, 0.0, 0.0]);
    let out = cast_foot(&foot_setup(), [0.0, 2.0, 0.0, 0.0], [0.0, 2.0, 0.0, 0.0], &mut ray).unwrap();
    assert_eq!(out.0, [0.0, 2.0, 0.0, 0.0]);
    assert_eq!(out.1, [0.0, 1.0, 0.0, 0.0]);
}
