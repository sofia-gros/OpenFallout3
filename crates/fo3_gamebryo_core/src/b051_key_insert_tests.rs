//! キー挿入群のテスト。
use super::*;
#[test]
fn insert_middle() { let mut keys = vec![TimedKey { time: 0.0, value: 10 }, TimedKey { time: 2.0, value: 30 }]; let ok = insert_key(&mut keys, 1.0, &|_k, _t| Some(1), &|_k, _t| 20, &mut |_k| {}); assert!(ok); assert_eq!(keys.len(), 3); assert_eq!(keys[1], TimedKey { time: 1.0, value: 20 }); }
#[test]
fn insert_not_found() { let mut keys: Vec<TimedKey<i32>> = vec![]; assert!(!insert_key(&mut keys, 1.0, &|_k, _t| None, &|_k, _t| 0, &mut |_k| {})); }
#[test]
fn load_and_allocate() { assert_eq!(allocate_elements(3, 7i32), vec![7, 7, 7]); let mut seen = Vec::new(); let items: Vec<i32> = load_elements(2, &mut |v: &mut i32| { *v = 5; seen.push(1); }); assert_eq!(items, vec![5, 5]); assert_eq!(seen.len(), 2); }
#[test]
fn remove_seq() { let mut m = SequenceManager { sequences: vec![1, 2], pointer_map: vec![("a".into(), 2)], playing: vec![2, 1] }; let mut rel = Vec::new(); let out = remove_sequence(&mut m, 2, &mut |v| rel.push(v), &mut |_v| {}); assert_eq!(out, 2); assert_eq!(m.sequences, vec![1]); assert!(m.pointer_map.is_empty()); assert_eq!(m.playing, vec![1]); assert_eq!(remove_sequence(&mut m, 9, &mut |_v| {}, &mut |_v| {}), 0); }
