use fo3_gamebryo_core::reatk_b1_7e0000b::b02::*;
use fo3_gamebryo_core::reatk_b1_7e0000b::b03::*;

#[test]
fn vv86_1aa0_rotate_max_double_precision() {
    let mut h = Handler1aa0 { state: 1, move_mode: 0, delta: [0.0; 3], last_delta: 0.0,
        zero_point: [0.0; 3], computed: false, waiting: false, ignore_look: false,
        ignore_timer: 0.0, rotate_timer: 0.0 };
    let s = Seams1aa0 { immobile: false, mover70: false, mover71: false, mover73: false,
        mover_mode: 0, heading_step: 0.0, zero_point: [0.0; 3],
        look_target: Some([1000.0, 0.0, 0.0]), look_blocked: false, current_angle: 0.0,
        firing_pos: [0.0; 3], actor_pos: [0.0; 3], range: 100.0, rotation: [0.0; 3],
        turn_speed: 259.0, is_player: false, combat: false, settings: [1.0; 4],
        rotate_setting: 1.0, wrap_angle: &|v| v, angle_between: &|_a, _b| (1.0, 1.0),
        angle_of_vec: &|_v| 0.0 };
    let mut log = Vec::new();
    let r = v007e1aa0(&mut h, 0.008, &s, &mut log);
    assert_eq!(r, 0);
    // rotate_max via the double chain is 0.036163222; a float chain gives
    // 0.036163226 (case found by search: turn_speed 259, dt 0.008).
    assert!(log.iter().any(|x| x == "heading:0.036163222"), "{:?}", log);
    assert!(!log.iter().any(|x| x == "heading:0.036163226"));
}

#[test]
fn vv86_8950_angle_and_bend_double() {
    let s = Seams8950 { third_person: true, anim_normal_group: Some(1), anim_first_group: 1,
        self_move: false, anim_delta: [0.0, 10.0, 0.0], collision_disabled: false,
        has_controller: false, listener_stuck: false, dying: false,
        side: [3.0, 4.0, 0.0], speed_factor: 1.0, anim_action: 0, pos: [0.0; 3],
        cell_interior: None, ground_height: None };
    let mut log = Vec::new();
    let (delta, _p) = v007e8950(5, 0.5, &s, &mut log);
    // After side projection delta = [6, 8, 0]; displacement = 3 * 0.5 * 1 = 1.5.
    let angle = ((1.5f32 / 8.0f32) as f64 * 0.7853981852531433) as f32;
    let bend = (((1.5707963705062866f64 - angle as f64).cos() * 8.0f64).abs()) as f32;
    assert_eq!(delta[0], 6.0 - bend);
    assert_eq!(delta[1], angle.cos() * 8.0);
}
