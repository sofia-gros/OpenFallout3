use super::*;

#[test]
fn advance_respects_limit_and_truncates() {
    let mut state = AdvanceState { position: 250, data_field4: 0, data_limit: 300 };
    assert_eq!(state.try_advance(10), 0);
    assert_eq!(state.position, 4);
    let mut blocked = AdvanceState { position: 290, data_field4: 20, data_limit: 300 };
    assert_eq!(blocked.try_advance(0), 1);
    assert_eq!(blocked.position, 290);
}

#[test]
fn decrement_skips_sentinel() {
    let mut bytes = [0xff, 5, 3, 9];
    decrement_bytes_above_value(&mut bytes, 4);
    assert_eq!(bytes, [0xff, 4, 3, 8]);
}

#[test]
fn property_offsets() {
    assert_eq!(property_block_offset(2), 0x30 + 64);
    assert_eq!(property_block_offset_variable(1, 3, 2), Some(0x30 + 32 + 6));
    assert_eq!(property_block_offset_variable(1, 3, 0xff), None);
}

#[test]
fn contact_properties_math() {
    let props = compute_contact_properties(1, 2, 4.0, 9.0, 0.25, 0.16, 100.0, 1, &[10, 11], &[20], 2, 1, 10);
    assert_eq!(props.slip_angle, 6.0);
    assert_eq!(props.elasticity, 20);
    assert_eq!(props.contact_data, vec![10, 11, 20]);
    assert_eq!(props.body, 1);
}

#[test]
fn add_point_capacity_and_impulse() {
    let mut out = ContactPointPropertiesOut::default();
    let (outcome, _, _) = add_contact_point_core(8, 3, 10, 5, [0.0; 3], [0.0; 3], [1.0, 0.0, 0.0], 0.0, 1.0, 1.0, 1.0, 1.0, 0.0, (0, 0), 0, 0, &mut out);
    assert_eq!(outcome, AddPointOutcome::Rejected);
    let (outcome, _, callback) = add_contact_point_core(0, 1, 10, 5, [2.0, 0.0, 0.0], [0.0; 3], [1.0, 0.0, 0.0], 0.0, 3.0, 0.5, 1.0, 1.0, -0.25, (0, 0), 0, 7, &mut out);
    assert_eq!(outcome, AddPointOutcome::Added(5));
    assert!(!callback);
    assert!((out.accumulated_impulse - 0.5) < 1e-6);
    assert_eq!(out.distance, -0.25);
}

#[test]
fn remove_point_returns_remaining() {
    let mut state = RemovePointState { index_table: vec![0, 1, 2], num_points: 3, atom_flags: 0, properties: vec![[0xff; 16]; 3] };
    let (remaining, info) = remove_contact_point(&mut state, 1, false, &mut |_| {}, &mut || false, &mut |_| {}, &mut || {});
    assert_eq!(remaining, 2);
    assert_eq!(info, ConstraintInfoAdd::OddPoints(0x30, 1, 1));
    assert_eq!(state.index_table[1], 0xff);
    assert_eq!(state.atom_flags, 5);
    assert_eq!(state.properties[1][0xf] & 2, 0);
}
