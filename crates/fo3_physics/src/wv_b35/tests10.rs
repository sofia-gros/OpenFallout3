use crate::wv_b35::m10::*;

fn object_node() -> ScriptNode {
    ScriptNode {
        kind: 1,
        name: "object_tag".to_string(),
        attr_type: Some("SomeClass".to_string()),
        attr_name: Some("obj1".to_string()),
        ..Default::default()
    }
}

#[test]
fn object_flow() {
    let nodes = vec![object_node()];
    let mut events = Vec::new();
    let result = xml_object_read(
        &nodes, true, false,
        &|_, _| (0x100, "SomeClass".to_string()),
        &|_| 0,
        &|_, _| None,
        &|_, _, _| {},
        &|_| None,
        &[], &[],
        &mut events,
    );
    assert_eq!(result, 0);
    assert!(events.iter().any(|e| e.0 == "push_fixup"));
    assert!(events.iter().any(|e| e.0 == "set_root"));
}

#[test]
fn read_failure_returns_one() {
    let nodes = vec![object_node()];
    let mut events = Vec::new();
    let result = xml_object_read(
        &nodes, true, false,
        &|_, _| (0x100, "SomeClass".to_string()),
        &|_| 1,
        &|_, _| None,
        &|_, _, _| {},
        &|_| None,
        &[], &[],
        &mut events,
    );
    assert_eq!(result, 1);
}

#[test]
fn version_and_future() {
    let nodes = vec![
        ScriptNode { kind: 1, name: "version_tag".to_string(), ..Default::default() },
        ScriptNode { kind: 3, has_text: true, text_count: 1, ..Default::default() },
    ];
    let mut events = Vec::new();
    let futures = vec![("@name".to_string(), 0), ("#skip".to_string(), -1)];
    let root_entries = vec![(0x500usize, -1)];
    let result = xml_object_read(
        &nodes, false, false,
        &|_, _| (0, String::new()),
        &|_| 0,
        &|_, _| None,
        &|_, state, _| state.version = 5,
        &|_| None,
        &futures, &root_entries,
        &mut events,
    );
    assert_eq!(result, 0);
    assert!(events.iter().any(|e| e.0 == "register_import"));
    assert!(events.iter().any(|e| e.0 == "set_output_root"));
}

#[test]
fn unknown_element_fails() {
    let nodes = vec![ScriptNode { kind: 1, name: "mystery".to_string(), ..Default::default() }];
    let mut events = Vec::new();
    let result = xml_object_read(
        &nodes, true, false,
        &|_, _| (0, String::new()),
        &|_| 0,
        &|_, _| None,
        &|_, _, _| {},
        &|_| None,
        &[], &[],
        &mut events,
    );
    assert_eq!(result, 1);
}
