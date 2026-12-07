//! 滞留雑多群のテスト。
use super::*;
#[test]
fn box_tolerance() { assert!(box_contains([0.0; 3], [1.0; 3], [1.005, 0.0, 1.01])); assert!(!box_contains([0.0; 3], [1.0; 3], [1.02, 0.0, 0.0])); }
#[test]
fn format_values() { assert_eq!(format_setting_value(1, &SettingValue::Integer(-42)), "-42"); assert_eq!(format_setting_value(5, &SettingValue::Real(1.5)), "1.5000"); assert_eq!(format_setting_value(7, &SettingValue::Unsigned(0x00030201)), "0,3,2"); assert_eq!(format_setting_value(8, &SettingValue::Unsigned(0x04030201)), "4,3,2,1"); assert_eq!(format_setting_value(99, &SettingValue::Unsigned(77)), "77"); }
#[test]
fn format_union_reinterpret() { assert_eq!(format_setting_value(1, &SettingValue::Unsigned(0xffffffff)), "-1"); assert_eq!(format_setting_value(5, &SettingValue::Integer(0x3fc00000)), "1.5000"); assert_eq!(format_setting_value(5, &SettingValue::Unsigned(0x3fc00000)), "1.5000"); assert_eq!(format_setting_value(99, &SettingValue::Integer(-1)), "4294967295"); assert_eq!(format_setting_value(7, &SettingValue::Integer(0x00030201)), "0,3,2"); }
#[test]
fn stub_assign_deltas() { let mut cap = 2u16; let slots = [7u32, 0]; assert_eq!(stub_assign_core(0, &mut cap, &slots, 9, 0, 7).count_delta, 0); let mut cap2 = 2u16; assert_eq!(stub_assign_core(0, &mut cap2, &slots, 9, 7, 7).count_delta, 1); let mut cap3 = 1u16; let out = stub_assign_core(3, &mut cap3, &slots, 0, 0, 0); assert_eq!((out.count_delta, out.capacity), (0, 4)); }
#[test]
fn stub_assign_release_old() { let mut cap = 2u16; let slots = [7u32, 0]; assert!(stub_assign_core(0, &mut cap, &slots, 9, 0, 7).release_old); let mut cap = 2u16; assert!(!stub_assign_core(0, &mut cap, &slots, 7, 0, 7).release_old); let mut cap = 2u16; assert!(!stub_assign_core(0, &mut cap, &slots, 9, 0, 0).release_old); }
#[test]
fn ear_checks() { let verts = |_i: u32| [0.0f32, 0.0]; let inside = |_p: [f32; 2], _a: u32, _b: u32, _c: u32| false; assert!(ear_is_valid(1, 0, 2, None, &verts, &inside)); assert!(!ear_is_valid(1, 0, 2, Some(&[1u16]), &verts, &inside)); }
#[test]
fn register_and_flush() { let mut a = vec![1u32]; let mut b = vec![2u32, 3]; register_unique(&mut a, &mut b, 2); assert_eq!(a, vec![1, 2]); assert_eq!(b, vec![3]); let mut reg = Vec::new(); let mut rem = Vec::new(); flush_spawned(&mut a.clone(), &mut b.clone(), &mut |v| reg.push(v), &mut |v| rem.push(v)); assert_eq!(reg, vec![1, 2]); assert_eq!(rem, vec![3]); }
#[test]
fn register_unique_tail_found() { let mut a = vec![1u32, 2]; let mut b = vec![2u32, 5]; register_unique(&mut a, &mut b, 2); assert_eq!(a, vec![1, 2, 2]); assert_eq!(b, vec![5]); }
#[test]
fn register_unique_found_early() { let mut a = vec![2u32, 1]; let mut b = vec![2u32, 5]; register_unique(&mut a, &mut b, 2); assert_eq!(a, vec![2, 1]); assert_eq!(b, vec![2, 5]); }
#[test]
fn add_if_absent_fills_empty_slot() { let mut list = vec![1u32, 0, 3]; add_if_absent(&mut list, 2); assert_eq!(list, vec![1, 2, 3]); let mut full = vec![1u32, 3]; add_if_absent(&mut full, 2); assert_eq!(full, vec![1, 3, 2]); add_if_absent(&mut full, 3); assert_eq!(full, vec![1, 3, 2]); }
#[test]
fn find_or_create_gates() { let find_calls = std::cell::Cell::new(0u32); let mut find = || { find_calls.set(find_calls.get() + 1); None::<u32> }; let mut create = || 77u32; assert_eq!(find_or_create(true, true, false, &mut find, &mut create, true), Some(77)); assert_eq!(find_calls.get(), 0); assert_eq!(find_or_create(true, true, false, &mut find, &mut create, false), None); assert_eq!(find_or_create(false, true, true, &mut find, &mut create, true), None); assert_eq!(find_or_create(true, false, true, &mut find, &mut create, true), None); assert_eq!(find_calls.get(), 0); let mut find_hit = || Some(55u32); assert_eq!(find_or_create(true, true, true, &mut find_hit, &mut create, true), Some(55)); let mut find_miss = || None::<u32>; assert_eq!(find_or_create(true, true, true, &mut find_miss, &mut create, true), Some(77)); }
#[test]
fn write_setting_open_failure_skips_write_but_closes() { let setting = ProfileSetting { raw_type: 1, value: SettingValue::Integer(3) }; let mut writes: Vec<(String, String, String)> = Vec::new(); let mut closed = false; let result = write_profile_setting(&setting, false, &|t| t, &|_| "sec".to_string(), &|_| "k".to_string(), &mut |s, k, v| { writes.push((s.to_string(), k.to_string(), v.to_string())); true }, &mut || false, &mut || closed = true); assert!(!result); assert!(writes.is_empty()); assert!(closed); }
#[test]
fn write_setting_open_success_uses_seams() { let setting = ProfileSetting { raw_type: 7, value: SettingValue::Unsigned(0x00030201) }; let mut writes: Vec<(String, String, String)> = Vec::new(); let mut closed = false; let result = write_profile_setting(&setting, false, &|t| t, &|_| "sec".to_string(), &|_| "k".to_string(), &mut |s, k, v| { writes.push((s.to_string(), k.to_string(), v.to_string())); true }, &mut || true, &mut || closed = true); assert!(result); assert_eq!(writes, vec![("sec".to_string(), "k".to_string(), "0,3,2".to_string())]); assert!(closed); }
#[test]
fn write_setting_already_open_no_open_close() { let setting = ProfileSetting { raw_type: 1, value: SettingValue::Integer(3) }; let mut opened = false; let mut closed = false; let result = write_profile_setting(&setting, true, &|t| t, &|_| "sec".to_string(), &|_| "k".to_string(), &mut |_, _, _| true, &mut || { opened = true; true }, &mut || closed = true); assert!(result); assert!(!opened); assert!(!closed); }
#[test]
fn write_setting_type_zero_noop() { let setting = ProfileSetting { raw_type: 0, value: SettingValue::Integer(3) }; let mut opened = false; let result = write_profile_setting(&setting, false, &|t| t, &|_| "sec".to_string(), &|_| "k".to_string(), &mut |_, _, _| true, &mut || { opened = true; true }, &mut || {}); assert!(!result); assert!(!opened); }
