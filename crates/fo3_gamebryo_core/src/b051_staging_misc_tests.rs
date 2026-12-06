//! 滞留雑多群のテスト。
use super::*;
#[test]
fn box_tolerance() { assert!(box_contains([0.0; 3], [1.0; 3], [1.005, 0.0, 1.01])); assert!(!box_contains([0.0; 3], [1.0; 3], [1.02, 0.0, 0.0])); }
#[test]
fn format_values() { assert_eq!(format_setting_value(1, &SettingValue::Integer(-42)), "-42"); assert_eq!(format_setting_value(5, &SettingValue::Real(1.5)), "1.5000"); assert_eq!(format_setting_value(7, &SettingValue::Unsigned(0x00030201)), "1,2,3"); assert_eq!(format_setting_value(8, &SettingValue::Unsigned(0x04030201)), "1,2,3,4"); assert_eq!(format_setting_value(99, &SettingValue::Unsigned(77)), "77"); }
#[test]
fn stub_assign_deltas() { let mut cap = 2u16; let slots = [7u32, 0]; assert_eq!(stub_assign_core(0, &mut cap, &slots, 9, 0, 7).count_delta, 0); let mut cap2 = 2u16; assert_eq!(stub_assign_core(0, &mut cap2, &slots, 9, 7, 7).count_delta, 1); let mut cap3 = 1u16; let out = stub_assign_core(3, &mut cap3, &slots, 0, 0, 0); assert_eq!((out.count_delta, out.capacity), (0, 4)); }
#[test]
fn ear_checks() { let verts = |_i: u32| [0.0f32, 0.0]; let inside = |_p: [f32; 2], _a: u32, _b: u32, _c: u32| false; assert!(ear_is_valid(1, 0, 2, None, &verts, &inside)); assert!(!ear_is_valid(1, 0, 2, Some(&[1u16]), &verts, &inside)); }
#[test]
fn register_and_flush() { let mut a = vec![1u32]; let mut b = vec![2u32, 3]; register_unique(&mut a, &mut b, 2); assert_eq!(a, vec![1, 2]); assert_eq!(b, vec![3]); let mut reg = Vec::new(); let mut rem = Vec::new(); flush_spawned(&mut a.clone(), &mut b.clone(), &mut |v| reg.push(v), &mut |v| rem.push(v)); assert_eq!(reg, vec![1, 2]); assert_eq!(rem, vec![3]); }
