use crate::wv_b35::m1::*;

#[test]
fn call_logs_one() {
    let mut events = Vec::new();
    call_with_one(&mut events);
    assert_eq!(events, vec![1]);
}

#[test]
fn search_finds_and_misses() {
    let records = [10, 20, 30];
    let cmp = |a: &i32, b: &i32| a - b;
    assert_eq!(linear_search(&records, 20, &cmp), 1);
    assert_eq!(linear_search(&records, 99, &cmp), -1);
}

#[test]
fn version_pick() {
    assert_eq!(version_string(0x41, 7, 3, 100, 200), Some(7));
    assert_eq!(version_string(-1, 7, 1, 100, 200), Some(100));
    assert_eq!(version_string(-1, 7, 2, 100, 200), Some(200));
    assert_eq!(version_string(-1, 7, 3, 100, 200), None);
}

#[test]
fn reorder_drops_third() {
    let callee = |a: i32, b: i32, c: i32| a * 100 + b * 10 + c;
    assert_eq!(reorder_forward(1, 2, 9, 3, &callee), 132);
}

#[test]
fn delete_only_when_present() {
    let mut events = Vec::new();
    delete_held(None, &mut events);
    assert!(events.is_empty());
    delete_held(Some(5), &mut events);
    assert_eq!(events, vec![5]);
}

#[test]
fn warn_chain_order() {
    let mut log = Vec::new();
    let mut events = Vec::new();
    warn_build(&|| false, "NM", &|| "KIND".to_string(), ["<", ">", "!", "?"], &mut log, &mut events);
    assert_eq!(log[0].1, "<NM>KIND!");
    let mut log2 = Vec::new();
    let mut events2 = Vec::new();
    warn_build(&|| true, "NM", &|| "K".to_string(), ["", "", "", ""], &mut log2, &mut events2);
    assert!(log2.is_empty() && events2.is_empty());
}

#[test]
fn copy_and_construct_events() {
    let source = EightFields { fields: [1, 2, 3, 4, 5, 6, 7, 8] };
    assert_eq!(copy_eight(&source), source);
    let mut events = Vec::new();
    collection_construct(&[10, 20], &mut events);
    assert_eq!(events.len(), 6);
    assert_eq!(events[3], ("reserve", 2));
    assert_eq!(element_address(0x1000, 3), 0x1000 + 0x90);
    assert_eq!(sentinel_dispatch(&|| 42), 42);
}

#[test]
fn prefix_scan_and_map_set() {
    let cmp = |input: &str, entry: &str, len: usize| {
        if input.len() >= len && &input[..len] == entry { 0 } else { 1 }
    };
    assert!(has_known_prefix("foobar", &["zz", "foo"], &cmp));
    assert!(!has_known_prefix("bar", &["zz", "foo"], &cmp));
    let mut events = Vec::new();
    let state = map_set_construct([1, 2, 3], &mut events);
    assert_eq!(events.len(), 4);
    assert_eq!(state.first_inserts, vec![(1, -1), (2, -1), (3, -1)]);
    assert_eq!(state.field8c, -1);
    assert_eq!(placement_construct(0x1234), (0x1234, 1));
}

#[test]
fn record_write_layout() {
    let out = record_write([1.0, 2.0, 3.0, 4.0], 77, 0.5);
    assert_eq!(out[0], 0x18);
    assert_eq!(i32::from_le_bytes(out[16..20].try_into().unwrap()), 77);
    assert_eq!(f32::from_le_bytes(out[4..8].try_into().unwrap()), 2.0);
}
