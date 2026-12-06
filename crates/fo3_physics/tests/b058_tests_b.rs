use fo3_physics::b058_linear_cast::*;
use fo3_physics::b058_linear_cast2::*;

#[test]
fn capsule_shape_values() {
    let c = create_capsule_shape(2.0, 0.5);
    assert_eq!(c.top, [0.0, 0.0, 1.0, 0.0]);
    assert_eq!(c.bottom, [0.0, 0.0, -1.0, 0.0]);
    assert_eq!(c.radius, 0.5);
}

#[test]
fn nearest_hit_rules() {
    let hits = [
        HitCandidate { valid: false, hit_distance: 0.1, object_id: 1 },
        HitCandidate { valid: true, hit_distance: 3.0, object_id: 2 },
        HitCandidate { valid: true, hit_distance: 3.0, object_id: 3 },
        HitCandidate { valid: true, hit_distance: 2.0, object_id: 4 },
    ];
    assert_eq!(find_nearest_hit(&hits), Some(4));
    assert_eq!(find_nearest_hit(&[]), None);
}

#[test]
fn total_hits_sum() {
    assert_eq!(get_total_hits(3, &|i| (i as i32) + 1), 6);
}

#[test]
fn ray_cast_no_hit_output() {
    let out = ray_cast_wheel_no_hit(1.5, [1.0, 2.0, 3.0, 0.0], [0.0, 0.0, -1.0, 0.0]);
    assert_eq!(out.contact_friction, 1.5);
    assert_eq!(out.separating_normal, [0.0, 0.0, 1.0, 1.5]);
    assert_eq!(out.value_at_50, 1.0);
}

#[test]
fn update_all_wheels_flow() {
    let mut order = Vec::new();
    let results = update_all_wheels(
        2,
        &mut |i| {
            order.push(i as u32);
            if i == 0 { (1, 42) } else { (0, 0) }
        },
        &mut |_, _| {},
        &mut |_| {},
        &mut |_| {},
    );
    assert_eq!(results, vec![WheelOutcome::HitApplied, WheelOutcome::NoHitApplied]);
}

#[test]
fn build_commands_counts() {
    let mut c = LinearCastWheelCollide::default();
    let p = new_phantom();
    p.borrow_mut().overlapping = vec![10, 20];
    c.wheel_states = vec![WheelState { phantom: Some(p), ..Default::default() }];
    let cmds = build_linear_cast_commands(&c, true, &mut |_| {});
    assert_eq!(cmds.len(), 2);
    assert_eq!(cmds[0].result_count, 1);
    assert_eq!(cmds[1].result_buffer, 1);
}

#[test]
fn cast_wheel_hit_flag() {
    let mut c = LinearCastWheelCollide::default();
    c.wheel_states = vec![WheelState::default()];
    let mut notified = Vec::new();
    let hit = cast_wheel(
        &c,
        0,
        CastConstants { eps_a: 0.1, eps_b: 0.2, filter_token: 7 },
        &mut |_, input| {
            input.hit_flag = 1;
            input.hit_data = 99;
        },
        &mut |d| notified.push(d),
    );
    assert_eq!(hit, 1);
    assert_eq!(notified, vec![99]);
}
