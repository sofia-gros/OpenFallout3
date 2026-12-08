use fo3_script::reatk_6e_b1c::m02::*;
use fo3_script::reatk_6e_b1c::m05::*;
use fo3_script::reatk_6e_b1c::m07::*;
use fo3_script::reatk_6e_b1c::m09::*;
use fo3_script::reatk_6e_b1c::m10::*;
use fo3_script::reatk_6e_b1c::m11::*;

// 006e3520: the lock is acquired at entry and released on every path, and
// the enabled branch adds the object unconditionally.
#[test]
fn vv142_enqueue_locks_and_adds_unconditionally() {
    let mut s = EnqueueState { items: vec![], capacity: 4, grow_by: 2, enabled: true, checker_bit1: false, log: Vec::new() };
    enqueue_or_release(&mut s, None);
    assert_eq!(s.items, vec![0]);
    assert_eq!(s.log, vec!["lock_acquire".to_string(), "lock_release".to_string()]);
    let mut s2 = EnqueueState { items: vec![3], capacity: 4, grow_by: 2, enabled: true, checker_bit1: false, log: Vec::new() };
    enqueue_or_release(&mut s2, Some(3));
    assert_eq!(s2.log, vec!["lock_acquire".to_string(), "lock_release".to_string()]);
    assert_eq!(s2.items, vec![3]);
}

// 006e4510: the tail call really runs with (flag_a || flag_b || own_byte)
// and its result is returned.
#[test]
fn vv142_frame_tick_returns_final_call_result() {
    let env = TickEnv {
        gate_a: false, gate_b: false, object_present: false, object_byte_clear: false,
        fetched_present: false, fetched_predicate: false, counter: 0,
        second_object_byte: false, flag_a: false, flag_b: true, own_byte: false,
    };
    let mut log = Vec::new();
    let mut seen = None;
    let r = frame_tick(&env, &mut |c| { seen = Some(c); false }, &mut log);
    assert!(!r);
    assert_eq!(seen, Some(true));
    assert!(log.contains(&"final_service:true".to_string()));
}

// 006e5bd0: when the first global flag is set it is really cleared before
// the second is set.
#[test]
fn vv142_scene_update_clears_first_flag() {
    let mut env = SceneEnv {
        mode_global: 4, time: 0.0, reset_viewport: false, high_culler: false,
        flag_in_a: true, use_secondary_in: false, use_primary_in: false,
        mode_object: None, mode_value: 0, node_translation: [0.0; 3],
    };
    let mut log = Vec::new();
    let out = scene_update(&mut env, &mut log);
    assert!(!env.flag_in_a);
    assert!(out.flag_b);
}

// 006e7db0: coordinates parse with atol semantics (leading whitespace,
// sign, digit prefix), unlike a whole-string parse.
#[test]
fn vv142_atol_like_matches_c_atol() {
    assert_eq!(atol_like("12x"), 12);
    assert_eq!(atol_like(" 12"), 12);
    assert_eq!(atol_like("\t-7q"), -7);
    assert_eq!(atol_like("+42"), 42);
    assert_eq!(atol_like("x12"), 0);
    assert_eq!(atol_like(""), 0);
}

#[test]
fn vv142_starting_cell_uses_atol_for_coords() {
    let env = StartCellEnv {
        name_arg: None, starting_cell: String::new(),
        starting_x: " 3x".into(), starting_y: "4".into(), starting_world: String::new(),
        cell_by_name: None, world_for_cell: None,
        world_list: vec![(9, "w".into())],
        cell_at_coords: Some(5), containing_cell_strict: None, containing_cell_loose: None,
        interior: false, cell_pos: (0, 0), parent_world: 9,
    };
    let mut pos = [0.0; 3];
    let mut log = Vec::new();
    starting_cell(&env, &mut pos, &mut log);
    assert!(log.contains(&"get_cell_at_coords:9:3:4".to_string()));
}

// 006e80e0: the rotation comes from the global, not a fixed zero triple.
#[test]
fn vv142_teleport_player_uses_global_rotation() {
    let env = TeleportEnv { world_cell: true, grid_cell: false, grid_key: 0, global_rot: [0.1, 0.2, 0.3] };
    let mut log = Vec::new();
    teleport_player([1.0, 2.0, 3.0], &env, &mut log);
    assert!(log.iter().any(|l| l.contains("0.3") && l.starts_with("set_angle_z")));
    assert!(log.iter().any(|l| l.starts_with("cell_place") && l.contains("0.1")));
}

// 006ec680: the leading reset block runs first when the reset global is
// present (cleanup only when its reset flag is set, then the mode-3 call).
#[test]
fn vv142_frame_present_reset_block_comes_first() {
    let base = PresentEnv {
        captured_state: false, setup_result: None, renderer_flag200_zero: false,
        visible: true, skip: true, blocker_flag: true, global_blocker: true,
        active_present: false, active_flagged: false, have_sizes: false,
        width: 0, height: 0, scale_base: 0.0, scale_global: 0.0, camera_fov: 0.0,
        hud_manager_ok: false, menu_mode: 1, hud_global: false, aux_flag: false,
        aux_count_flag: 0, aux_list_count: 0, player_ref_present: false,
        renderer_present: false, argument_present: false, aux_children: false,
        aux_blocked: false, reset_global: Some(true),
    };
    let mut log = Vec::new();
    frame_present(&base, false, &mut log);
    assert_eq!(log[0], "reset_cleanup");
    assert_eq!(log[1], "reset_call:3");
    let mut env2 = base;
    env2.reset_global = Some(false);
    let mut log2 = Vec::new();
    frame_present(&env2, false, &mut log2);
    assert_eq!(log2[0], "reset_call:3");
    let mut env3 = env2;
    env3.reset_global = None;
    let mut log3 = Vec::new();
    frame_present(&env3, false, &mut log3);
    assert_eq!(log3[0], "capture_state");
}
