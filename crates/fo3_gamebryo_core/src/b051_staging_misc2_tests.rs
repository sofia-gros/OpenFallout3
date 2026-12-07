//! 後半群のテスト。
use super::*;
#[test]
fn ctor_defaults() { assert_eq!(construct_master_particle().limit_ba, 20); assert_eq!(construct_master_particle().field_c4, -1); let mut g = 5u32; assert_eq!(construct_portal_graph(&mut g).root, 0); assert_eq!(g, 6); }
#[test]
fn request_state_zero() { let mut s = 0i64; let mut v = 0i32; assert!(request_try_set(&mut s, &mut v, 42, &mut || {}, &mut || {})); assert_eq!(v, 42); }
#[test]
fn request_prepare_mutates_state_still_true_no_notify() { let mut s = 1i64; let mut v = 0i32; let state_ptr: *mut i64 = &mut s; let mut notified = false; let ok = request_try_set(&mut s, &mut v, 42, &mut || unsafe { *state_ptr = 7 }, &mut || notified = true); assert!(ok); assert_eq!(v, 42); assert!(!notified); assert_eq!(s, 7); }
#[test]
fn request_transition_notifies() { let mut s = 1i64; let mut v = 0i32; let mut notified = false; let ok = request_try_set(&mut s, &mut v, 42, &mut || {}, &mut || notified = true); assert!(ok); assert_eq!(v, 42); assert!(notified); assert_eq!(s, 0); }
#[test]
fn request_state_three_false() { let mut s = 3i64; let mut v = 0i32; assert!(!request_try_set(&mut s, &mut v, 42, &mut || {}, &mut || {})); assert_eq!(v, 0); }
#[test]
fn collect_mode_node() { let root = CollectNode { id: 1, is_node: true, children: vec![CollectNode { id: 2, is_node: false, children: vec![] }] }; let mut out = Vec::new(); collect_objects(&root, None, 9, &|_| false, &|_| false, &mut out); assert_eq!(out, vec![1]); }
