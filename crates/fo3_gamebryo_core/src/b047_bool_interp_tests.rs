//! b047_bool_interp のテスト（期待値は台帳トレース由来の独立リテラル）。

use crate::b047_bool_interp::*;


#[test]
fn channel_count_is_five() {
    assert_eq!(bool_channel_count(0), 5);
    assert_eq!(bool_channel_count(7), 5);
}

#[test]
fn default_value_is_sentinel() {
    let interp = BoolInterpolator::default();
    assert_eq!(interp.bool_value, 2);
    assert_eq!(interp.is_valid_value(), 0);
}

#[test]
fn set_bool_value_clears_data() {
    let mut interp = BoolInterpolator::default();
    interp.data = Some(BoolData::new(true));
    interp.set_bool_value(true);
    assert!(interp.data.is_none());
    assert_eq!(interp.bool_value, 1);
    assert_eq!(interp.is_valid_value(), 1);
}

#[test]
fn data_words_default_zero() {
    let interp = BoolInterpolator::default();
    assert_eq!(interp.data_word_at_8(), 0);
    assert_eq!(interp.data_word_at_c(), 0);
}

#[test]
fn finalize_constant_keys_detaches_data() {
    let mut interp = BoolInterpolator::default();
    let mut data = BoolData::new(false);
    data.add_boolean_key(0.0, 1.0);
    data.add_boolean_key(1.0, 1.0);
    data.request_type = 1;
    interp.data = Some(data);
    interp.finalize_bool_value();
    assert!(interp.data.is_none());
    assert_eq!(interp.bool_value, 1);
}

#[test]
fn finalize_empty_keys_sets_sentinel() {
    let mut interp = BoolInterpolator::default();
    interp.data = Some(BoolData::new(false));
    interp.bool_value = 1;
    interp.finalize_bool_value();
    assert!(interp.data.is_none());
    assert_eq!(interp.bool_value, INVALID_BOOL_VALUE);
}

#[test]
fn update_value_uses_cached_time() {
    let mut interp = BoolInterpolator::default();
    interp.set_bool_value(true);
    interp.last_time = 2.0;
    let mut out = 0u8;
    assert!(interp.update_value(2.0, &mut out));
    assert_eq!(out, 1);
}

#[test]
fn interpolate_single_key() {
    let keys = vec![BoolKey { time: 0.0, value: 1 }];
    let mut idx = 0u32;
    assert!(interpolate_boolean_key(0.5, &keys, 0, 1, &mut idx, 5));
}

#[test]
fn bool_data_ctor_stores_flag() {
    let data = BoolData::new(true);
    assert!(data.flag);
    assert!(data.keys.is_empty());
    assert_eq!(data.num_keys, 0);
}

#[test]
fn save_and_load_round_trip_value() {
    let mut interp = BoolInterpolator::default();
    interp.set_bool_value(true);
    let mut bytes = Vec::new();
    interp.save_binary(&mut bytes, 0);
    let mut loaded = BoolInterpolator::default();
    let mut cursor: &[u8] = &bytes;
    assert!(loaded.load_binary(&mut cursor, &|_| None));
    assert_eq!(loaded.bool_value, 1);
    assert!(loaded.data.is_none());
}
