use super::*;

#[test]
fn destroy_only_when_flagged() {
    let mut proxy = FlaggedProxy::default();
    let mut freed = Vec::new();
    assert!(!destroy_proxy_if_flagged(&mut proxy, 2, &mut |s| freed.push(s)));
    assert!(proxy.base_destroyed);
    assert!(freed.is_empty());
    assert!(destroy_proxy_if_flagged(&mut proxy, 1, &mut |s| freed.push(s)));
    assert_eq!(freed, vec![0x54]);
}

#[test]
fn hash_map_37_shape() {
    let map = construct_hash_map_37();
    assert_eq!(map.hash_size, 37);
    assert_eq!(map.table.len(), 37);
    assert!(map.table.iter().all(|e| e.is_none()));
    assert_eq!(map.count, 0);
}

#[test]
fn formatted_value_is_lazy_decimal() {
    let mut holder = FormattedValueHolder { value: 123, formatted: None };
    assert_eq!(holder.get_formatted_value(), "123");
    holder.value = 7;
    assert_eq!(holder.get_formatted_value(), "123");
}

#[test]
fn legacy_keys_have_extra_tail() {
    let keys = build_legacy_float_keys(1.0, 0.5, 3).unwrap();
    assert_eq!(keys.keys, vec![(1.0, 0.0), (1.5, 1.0), (2.0, 2.0), (2.5, 2.0)]);
    assert_eq!(keys.range_end, 2.5);
    assert!(build_legacy_float_keys(0.0, 1.0, 0).is_none());
}

#[test]
fn flip_position_clamps_to_last() {
    let mut time = 0.0;
    let out = flip_update_position(false, 9.0, false, true, true, Some(10.7), 0.5, 4, &mut time);
    assert_eq!(out, FlipUpdateOutcome::Position(3));
    let out = flip_update_position(false, 9.0, true, true, false, Some(0.0), 0.0, 4, &mut time);
    assert_eq!(out, FlipUpdateOutcome::EarlyReturn);
}

#[test]
fn save_ops_order() {
    assert_eq!(
        flip_save_ops(2),
        vec![FlipSaveOp::SaveBase, FlipSaveOp::SaveResultField, FlipSaveOp::WriteCount(2), FlipSaveOp::SaveLink(0), FlipSaveOp::SaveLink(1)]
    );
}
