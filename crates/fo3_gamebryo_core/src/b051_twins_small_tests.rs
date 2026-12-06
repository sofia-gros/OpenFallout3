//! 双子小物群のテスト。
use super::*;
#[test]
fn scaled_pair() { assert_eq!(write_scaled_pair(2.0, 7.0, 3.0), (6.0, 7.0)); }
#[test]
fn ctors() { assert_eq!(construct_a(11).f4, 1); assert_eq!(construct_c(12).b, 1); assert_eq!(construct_b().f8, 0); }
#[test]
fn strcmp_like() { assert_eq!(string_compare(b"abc", b"abc"), 0); assert!(string_compare(b"abd", b"abc") > 0); assert!(string_compare(b"ab", b"abc") < 0); }
#[test]
fn consts() { assert_eq!(const_twenty(), 20); assert_eq!(const_four(), 4); }
#[test]
fn tables() { let t = init_function_table_a([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]); assert_eq!((t.at_00, t.at_2c, t.at_04, t.tail), (0, 1, 11, 1)); assert_eq!(init_function_table_b([1, 2, 3, 4]).byte16, 0); }
