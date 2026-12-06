use crate::wv_b15_m37::*;

#[test]
fn keyed() {
    let mut ev = vec![];
    process_keyed_list(None, true, true, &|| panic!("reload"), &|_| panic!("gather"), &mut ev);
    assert!(ev.is_empty());
    let entries = vec![
        KeyedEntry { active: true, handle: Some(9), comp: 1, items: vec![5] },
        KeyedEntry { active: false, handle: None, comp: 2, items: vec![] },
    ];
    let mut ev = vec![];
    process_keyed_list(Some(entries), true, true, &|| {
        vec![KeyedEntry { active: true, handle: None, comp: 1, items: vec![] }]
    }, &|_| Some(vec![8]), &mut ev);
    assert!(ev.contains(&("typed_add_21", 5)));
    assert!(ev.contains(&("call_target", 9)));
    assert!(ev.contains(&("holder_reset", 0)));
    assert!(ev.contains(&("typed_add_11", 8)));
    assert!(ev.contains(&("attach", 1)));
    assert!(ev.contains(&("release_list", 0)));
}

#[test]
fn drain() {
    let mut targets = vec![
        DrainTarget { key: 1, ready: false },
        DrainTarget { key: 2, ready: true },
        DrainTarget { key: 3, ready: true },
    ];
    let mut ev = vec![];
    let ok = drain_targets(&mut targets, &|k| if k == 2 { Some(vec![20]) } else { None }, &|_| Some(vec![21]), &mut ev);
    assert!(ok);
    // target 2 processed and removed; target 3's reset fails but it is still removed
    assert_eq!(targets.len(), 1);
    assert_eq!(targets[0].key, 1);
    assert!(ev.contains(&("typed_add_30", 21)));
    assert!(ev.contains(&("store_group", 2)));
    assert!(!ev.contains(&("store_group", 3)));
    assert!(ev.contains(&("list_remove", 3)));
    let mut empty: Vec<DrainTarget> = vec![];
    let mut ev = vec![];
    assert!(!drain_targets(&mut empty, &|_| None, &|_| None, &mut ev));
}

#[test]
fn record() {
    let items = vec![
        RecordItem { token: 1, wrap: 10, split: true },
        RecordItem { token: 2, wrap: 20, split: false },
    ];
    let mut ev = vec![];
    process_record(Some(items), &|| panic!("created"), true, &|w| w == 10, &|_| Some(vec![5]), &mut ev);
    assert!(ev.contains(&("submit_item", 1)));
    assert!(!ev.contains(&("submit_item", 2)));
    assert!(ev.contains(&("typed_add_10", 5)));
    assert!(ev.contains(&("attach", 2)));
    // creation path
    let mut ev = vec![];
    process_record(None, &|| vec![RecordItem { token: 9, wrap: 90, split: false }], false, &|_| false, &|_| None, &mut ev);
    assert!(ev.contains(&("create_entry", 0)));
    assert!(ev.contains(&("map_set", 90)));
}

#[test]
fn clear() {
    let groups = vec![ClearGroup {
        key: 7,
        items: vec![ClearItem { token: 1, resources: vec![Some(50), None] }],
    }];
    let mut valid = true;
    let mut ev = vec![];
    full_clear(&groups, &|_| false, true, &mut valid, &mut ev);
    assert!(!valid);
    assert!(ev.contains(&("attach_a", 1)));
    assert!(ev.contains(&("process_resource", 50)));
    assert!(ev.contains(&("clear_trailing", 0)));
    assert_eq!(ev.iter().filter(|e| e.0.starts_with("clear_map")).count(), 4);
    assert_eq!(ev.iter().filter(|e| e.0.starts_with("clear_nodes")).count(), 4);
    // key present in node list -> no attach
    let mut valid = false;
    let mut ev = vec![];
    full_clear(&groups, &|_| true, false, &mut valid, &mut ev);
    assert!(!ev.contains(&("attach_a", 1)));
}
