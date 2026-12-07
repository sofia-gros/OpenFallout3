use crate::wv_b35::m4::ChainNode;
use crate::wv_b35::m7::*;

#[test]
fn graph_build_events() {
    let mut cached = false;
    let words = [8, 1, 2, -1, 0, 0];
    let sections = vec![Some((0x1000usize, &words[..], 0, 24))];
    let mut events = Vec::new();
    graph_build(
        &mut cached, true, 5, &sections,
        &|_, _| "SomeClass".to_string(),
        &|_| 42,
        &|_| true,
        3, 2,
        &mut events,
    );
    assert!(cached);
    assert!(events.iter().any(|e| e.0 == "insert_class"));
    assert!(events.iter().any(|e| e.0 == "reserve_cached"));
    let mut events2 = Vec::new();
    graph_build(&mut cached, true, 5, &sections, &|_, _| "x".to_string(), &|_| 1, &|_| true, 0, 0, &mut events2);
    assert!(events2.is_empty());
}

#[test]
fn conditional_and_unload() {
    assert_eq!(conditional_load(false, &|| 0), 0);
    assert_eq!(conditional_load(true, &|| 0), 1);
    let data = [10, 0, 0, 20, 0, 0, -5, 0, 0];
    let mut events = Vec::new();
    assert_eq!(section_unload(&[1, 2], &[3], 32, &data, &mut events), 0);
    let dispatches = events.iter().filter(|e| e.0 == "dispatch_fixup").count();
    assert_eq!(dispatches, 2);
}

#[test]
fn buffer_load_paths() {
    let writes = vec![vec![(4, 8), (-1, 0)]];
    let mut events = Vec::new();
    assert_eq!(buffer_load(true, 1, 2, &writes, 0, 4, &|| 0, &mut events), 0);
    assert!(events.iter().any(|e| e.0 == "rebase_name"));
    let mut events2 = Vec::new();
    assert_eq!(buffer_load(false, 0, 5, &[], -1, -1, &|| 0, &mut events2), 1);
}

#[test]
fn triple_and_remap() {
    let mut items = Vec::new();
    let mut events = Vec::new();
    triple_push(&mut items, 0, (1, 2, 3), &mut events);
    assert_eq!(events, vec![0x18]);
    assert_eq!(items.len(), 1);
    let mut nodes = vec![
        ChainNode { value: 0, next: 1 },
        ChainNode { value: 0, next: -1 },
    ];
    let mut entries = vec![7, 8, 7];
    let mut log = Vec::new();
    remap(&mut nodes, 0, &mut entries, 7, 9, Some(3), &mut log);
    assert_eq!(nodes[1].value, 9);
    assert_eq!(entries, vec![9, 8, 9]);
    assert_eq!(log.len(), 3);
}
