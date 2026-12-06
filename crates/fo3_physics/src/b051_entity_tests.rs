//! 実体群のテスト。
use super::*;
#[test]
fn island_state_bits() { assert_eq!(island_state(None), 0); assert_eq!(island_state(Some(0b1010)), 2); assert_eq!(island_state(Some(0b0100)), 1); }
#[test]
fn shape_key_split() { let primary: Vec<i32> = (0..64).collect(); assert_eq!(shape_key_entry(1, 4, &primary, &[100, 101]), 12); assert_eq!(shape_key_entry(5, 4, &primary, &[100, 101]), 101); }
#[test]
fn key_lookup() { let items = [KeyValue { key: 3, value: 30 }, KeyValue { key: 5, value: 50 }]; assert_eq!(find_key_value(&items, 5), 50); assert_eq!(find_key_value(&items, 9), 0); assert_eq!(caller_double_lookup(&items, 3), 30); }
