//! B052 下書きのテスト。期待値は台帳トレースから独立に置いたリテラル。
use crate::b052_globalfunc::*;
use crate::b052_pathcontroller::*;
use crate::b052_psysdata::*;
use crate::b052_texture_effect::*;

#[test]
fn fade_scan_finds_flagged() {
    let nodes = [
        FadeNode { next: Some(1), flag: 0 },
        FadeNode { next: Some(2), flag: 0 },
        FadeNode { next: None, flag: 7 },
    ];
    assert_eq!(find_next_flagged(&nodes, 0), Some(2));
    assert_eq!(find_next_flagged(&nodes, 2), None);
    assert_eq!(lookup_in_map(false, 3, &mut |_| 99), 0);
    assert_eq!(lookup_in_map(true, 3, &mut |k| (k * 2) as i64), 6);
}

#[test]
fn endian_swap_twelve() {
    let mut b: [u32; 12] = [0x01020304; 12];
    endian_swap_block(1, Some(&mut b));
    assert_eq!(b[0], 0x01020304);
    endian_swap_block(0, Some(&mut b));
    assert_eq!(b[0], 0x04030201);
    assert_eq!(b[11], 0x04030201);
}

#[test]
fn description_strings_scale_point() {
    let mut list = Vec::new();
    append_description_strings(&mut list, [1.0, 2.0, 3.0], 2.0,
        &mut || "a".to_string(), &mut || "b".to_string(),
        &mut |p| format!("{},{},{}", p[0], p[1], p[2]));
    assert_eq!(list, vec!["a".to_string(), "b".to_string(), "2,4,6".to_string()]);
}

#[test]
fn derivative_length_is_sqrt_of_squares() {
    let v = key_derivative_length(true, 0, 4, 1, 2, 0.5, &mut |_, _, _, _| [3.0, 4.0, 0.0]);
    assert_eq!(v, 5.0);
    let s = integrate_segment(&[0.0; 5], &[1.0; 5], 2.0, &mut |_| 1.5);
    assert_eq!(s, 15.0);
}

#[test]
fn total_length_accumulates() {
    let (total, lengths) = total_length(-1.0, 3, &mut |a, _| if a == 0 { 2.0 } else { 3.0 });
    assert_eq!(lengths, vec![0.0, 2.0, 5.0]);
    assert_eq!(total, 5.0);
    let (t2, l2) = total_length(9.0, 3, &mut |_, _| 1.0);
    assert_eq!((t2, l2.len()), (9.0, 0));
}

#[test]
fn find_keys_time_zero_and_one() {
    let lengths = [0.0, 1.0, 3.0];
    let mut seg = |_: u32, _: u32, t: f32| t;
    let mut der = |_: u32, _: u32, _: f32| 1.0;
    assert_eq!(find_keys_for_time(0.0, 3, 3.0, &lengths, 0.001, &mut seg, &mut der), (0, 1, 0.0));
    assert_eq!(find_keys_for_time(1.0, 3, 3.0, &lengths, 0.001, &mut seg, &mut der), (1, 2, 1.0));
}

#[test]
fn find_keys_by_key_time_bounds() {
    let times = [0.0, 1.0, 3.0];
    let kt = |i: usize| times[i];
    assert_eq!(find_keys_by_key_time(0.0, 3, 0, &kt), (0, 1, 0.0, 0));
    assert_eq!(find_keys_by_key_time(3.0, 3, 0, &kt), (1, 2, 1.0, 0));
}

#[test]
fn spawned_defaults_match_trace() {
    let s = create_spawned(true, 42.0).unwrap();
    assert_eq!((s.f34, s.f60, s.f4c), (3, 1, 42.0));
    assert!(create_spawned(false, 42.0).is_none());
    assert_eq!(load_step_order(0x0a000102)[1], LoadStep::Field34);
    assert_eq!(load_step_order(0x0a000101)[1], LoadStep::LegacyFlags);
    assert_eq!(raw_load_layout()[0], (0x34, 2));
}

#[test]
fn texture_strings_match_trace() {
    assert_eq!(texture_mode_string("m", 2), "m = ENVIRONMENT_MAP");
    assert_eq!(texture_mode_string("m", 9), "");
    assert_eq!(projection_mode_string("p", 4), "p = DIFFUSE_CUBE_MAP");
    assert_eq!(projection_mode_string("p", 9), "p = UNKNOWN!!!");
    let mut names = ["".to_string(), "".to_string(), "".to_string(), "".to_string()];
    initialize_effect_names(&mut names, "", &mut |_| {});
    assert_eq!(names[0], "ProjectedLight");
    assert_eq!(names[3], "FogMap");
    let mut out = 99u32;
    assert!(find_type_index(&["a", "b", "c", "d"], "c", &mut out));
    assert_eq!(out, 2);
}

#[test]
fn projection_type2_builds_from_rotation() {
    let mut st = ProjectionState {
        coord_gen_type: 2,
        world_rotation: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0],
        world_translation: [1.0, 0.0, 0.0],
        model_plane_normal: [1.0, 0.0, 0.0],
        ..Default::default()
    };
    update_world_projection(&mut st, &mut |_| ([0.0; 9], [9.0; 3]));
    assert_eq!(st.projection_translation, [0.5, 0.5, 0.0]);
    assert_eq!(st.world_projection[0], 1.5);
    assert_eq!(st.world_projection[3], -1.0);
    assert_eq!(st.revision, 1);
    assert_eq!(st.world_plane_normal, [1.0, 4.0, 7.0]);
}

#[test]
fn particle_next_index_and_clamp() {
    let mut st = ParticleState { num_vertices: 10, active: 4, ..Default::default() };
    assert_eq!(next_particle_index(&mut st), 4);
    assert_eq!(st.num_particles, 4);
    assert_eq!(st.num_active, 1);
    let mut stored = 0u16;
    set_active_count(&mut stored, 5, 9);
    assert_eq!(stored, 5);
    set_active_count(&mut stored, 5, 3);
    assert_eq!(stored, 3);
}

#[test]
fn particle_equal_and_load_steps() {
    let a = ParticleState { active: 1, infos: vec![[1.0; 4]], ..Default::default() };
    let b = a.clone();
    assert!(particle_data_equal(true, &a, &b));
    assert!(!particle_data_equal(false, &a, &b));
    let steps = psys_load_steps(0x14000002, 0x12, false, true, false);
    assert!(steps.contains(&PsysLoadStep::ReadSpeeds));
    assert!(steps.contains(&PsysLoadStep::ReadNumParticles));
}

#[test]
fn arm_init_and_gated_traversal() {
    let mut order = Vec::new();
    let init = init_arm_indices(true, true, &mut |name| { order.push(name.to_string()); 7 },
        &|a: &ArmIndices| a.upper == 7);
    assert!(init.result);
    assert_eq!(order.len(), 6);
    assert_eq!(order[0], "Bip01 L UpperArm");
    assert_eq!(init.arms[1].state, 0);
    assert!(!gated_traversal(false, true, true, false, false, &mut |_| {}));
    assert!(gated_traversal(true, true, false, false, false, &mut |_| {}));
}
