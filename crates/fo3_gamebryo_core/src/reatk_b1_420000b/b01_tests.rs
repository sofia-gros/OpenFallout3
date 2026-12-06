//! b01 テスト。期待値は各本体の計算トレースだけから導いた。
use super::*;
use crate::reatk_b1_420000b::chain::Chain;

// ---------- 0x0042b500 add_setting_if_unique ----------

#[test]
fn setting_added_to_empty_list_without_unique_check() {
    let mut list = Chain::new();
    let mut keys: Vec<String> = Vec::new();
    let mut ctx = 0i32;
    let mut log = Vec::new();
    assert!(add_setting_if_unique(&mut list, &mut keys, "Foo", &mut ctx, &mut log));
    assert_eq!(list.items, vec![1]);
    assert_eq!(keys, vec!["Foo".to_string()]);
    assert!(log.is_empty());
    assert_eq!(ctx, 0); // ガード復元
}

#[test]
fn setting_duplicate_case_insensitive_rejected_and_logged() {
    let mut list = Chain::from_items(vec![1]);
    let mut keys = vec!["Foo".to_string()];
    let mut ctx = 5i32;
    let mut log = Vec::new();
    assert!(!add_setting_if_unique(&mut list, &mut keys, "fOO", &mut ctx, &mut log));
    assert_eq!(list.items, vec![1]);
    assert_eq!(keys.len(), 1);
    assert_eq!(
        log,
        vec!["DEFAULT: Setting key 'fOO' already used in list.\nSetting keys must be unique.\n".to_string()]
    );
    assert_eq!(ctx, 5);
}

#[test]
fn setting_unique_prepends_head_swap() {
    let mut list = Chain::from_items(vec![1]);
    let mut keys = vec!["A".to_string()];
    let mut ctx = 0i32;
    let mut log = Vec::new();
    assert!(add_setting_if_unique(&mut list, &mut keys, "B", &mut ctx, &mut log));
    // head-swap: 旧先頭が2番目へ、先頭が新規
    assert_eq!(list.items, vec![2, 1]);
}

// ---------- 0x004391f0 clear_chain_and_load_settings ----------

#[test]
fn clear_deletes_in_chain_order_then_loads_nonempty_in_order() {
    let mut nodes = vec![
        ChainNode { next: 2 },
        ChainNode { next: 3 },
        ChainNode { next: 0 },
    ];
    let mut head = 1u32;
    let settings: [String; 8] = [
        "a".into(), "".into(), "c".into(), "".into(), "".into(), "f".into(), "".into(), "h".into(),
    ];
    let mut deleted = Vec::new();
    let mut loads = Vec::new();
    clear_chain_and_load_settings(&mut nodes, &mut head, &settings, &mut deleted, &mut loads);
    assert_eq!(deleted, vec![1, 2, 3]);
    assert_eq!(head, 0);
    assert_eq!(
        loads,
        vec![
            ("a".to_string(), 1, 1),
            ("c".to_string(), 1, 1),
            ("f".to_string(), 1, 1),
            ("h".to_string(), 1, 1),
        ]
    );
}

#[test]
fn clear_empty_chain_loads_nothing_when_all_empty() {
    let mut nodes: Vec<ChainNode> = Vec::new();
    let mut head = 0u32;
    let settings: [String; 8] = Default::default();
    let mut deleted = Vec::new();
    let mut loads = Vec::new();
    clear_chain_and_load_settings(&mut nodes, &mut head, &settings, &mut deleted, &mut loads);
    assert!(deleted.is_empty() && loads.is_empty());
}

// ---------- 0x004368e0 load_settings_and_release ----------

#[test]
fn load_four_in_order_and_release_last_ref_deletes() {
    let settings: [String; 4] = ["w".into(), "".into(), "y".into(), "z".into()];
    let mut objs = vec![RefCounted { ref_count: 1, delete_this_calls: 0 }];
    let mut held = 1u32;
    let mut loads = Vec::new();
    load_settings_and_release(&settings, &mut held, &mut objs, &mut loads);
    assert_eq!(
        loads,
        vec![("w".to_string(), 1, 1), ("y".to_string(), 1, 1), ("z".to_string(), 1, 1)]
    );
    assert_eq!(held, 0);
    assert_eq!(objs[0].ref_count, 0);
    assert_eq!(objs[0].delete_this_calls, 1);
}

#[test]
fn release_with_refs_remaining_does_not_delete() {
    let settings: [String; 4] = Default::default();
    let mut objs = vec![RefCounted { ref_count: 3, delete_this_calls: 0 }];
    let mut held = 1u32;
    let mut loads = Vec::new();
    load_settings_and_release(&settings, &mut held, &mut objs, &mut loads);
    assert_eq!(objs[0].ref_count, 2);
    assert_eq!(objs[0].delete_this_calls, 0);
    assert_eq!(held, 0);
}

