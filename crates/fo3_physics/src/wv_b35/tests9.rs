use crate::wv_b35::m9::*;

#[test]
fn entry_and_version() {
    let mut entries = Vec::new();
    let mut last = (0, 0);
    let mut events = Vec::new();
    entry_push(&mut entries, 0, (10, 20, 3), &mut last, &mut events);
    assert_eq!(last, (10, 20));
    let mut class_version = 0;
    let mut contents = 0;
    let intern = |s: &str| s.len();
    assert_eq!(version_parse(Some("3"), Some("X"), &|s| s.parse().unwrap(), &intern, &mut class_version, &mut contents), 0);
    assert_eq!(class_version, 3);
    assert_eq!(version_parse(Some("9"), None, &|s| s.parse().unwrap(), &intern, &mut class_version, &mut contents), 1);
    assert_eq!(version_parse(None, None, &|s| s.parse().unwrap(), &intern, &mut class_version, &mut contents), 0);
    assert_eq!(contents, "Havok-3.0.0".len());
}

#[test]
fn create_paths() {
    let mut events = Vec::new();
    let result = object_create(5, &|_| 0, &|_| 7, &|_| 1, &|_| 42, 3, 1, 2, &mut events);
    assert_eq!(result, 42);
    assert_eq!(events.len(), 5);
    let mut events2 = Vec::new();
    assert_eq!(object_create(5, &|_| 9, &|_| 7, &|_| 1, &|_| 42, 3, 1, 2, &mut events2), 9);
    assert!(events2.is_empty());
}

#[test]
fn finish_paths() {
    let mut events = Vec::new();
    let top = top_level_finish(false, 0x70, &[10, 20], &|o| if o == 20 { Some("C".to_string()) } else { None }, &|_, _| Some(99), None, &mut events);
    assert_eq!(top, Some(0x70));
    assert!(events.iter().any(|e| e.0 == "track_object"));
}

#[test]
fn slot_and_chain() {
    let mut events = Vec::new();
    slot_fixups(Some(64), Some((16, 2)), &[(8, 1), (12, 2)], &|id| (id == 2, 500), &|_| 7, &|_, v| v + 1, &mut events);
    assert!(events.iter().any(|e| e.0 == "patch"));
    assert!(events.iter().any(|e| e.0 == "tracker_set"));
    let handles = vec![
        Handle { block: 0x100, next: 1 },
        Handle { block: 0x200, next: -1 },
    ];
    let mut writes = Vec::new();
    let mut log = Vec::new();
    handle_chain_write(&handles, 0xFF, 0, &mut writes, &mut log);
    assert_eq!(writes, vec![(0x100, 0xFF), (0x200, 0xFF)]);
    let mut writes2 = Vec::new();
    handle_chain_write(&handles, 0xFF, -1, &mut writes2, &mut log);
    assert!(writes2.is_empty());
}

#[test]
fn dispatch_paths() {
    let mut state = ReadState { depth: 0, read_objects: true, stop: false };
    let result = read_dispatch(0, &mut state, 1, true, false, true, false, false, &|| 5);
    assert_eq!(result, 5);
    let mut state2 = ReadState { depth: 0, read_objects: false, stop: false };
    let result2 = read_dispatch(0, &mut state2, 1, false, false, false, true, true, &|| 6);
    assert_eq!(result2, 6);
    assert_eq!(state2.depth, 0);
    let mut state3 = ReadState { depth: 2, read_objects: false, stop: false };
    read_dispatch(0, &mut state3, 2, false, false, false, false, false, &|| 0);
    assert_eq!(state3.depth, 1);
}
