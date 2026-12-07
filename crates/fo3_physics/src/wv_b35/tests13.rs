use crate::wv_b35::m13::*;

fn kinds(events: &[(&'static str, String)]) -> Vec<&'static str> {
    events.iter().map(|e| e.0).collect()
}

#[test]
fn short_circuits() {
    let mut events = Vec::new();
    member_write(&MemberDesc { flags: 0x400, name: "x".to_string(), ..Default::default() }, &mut events);
    assert_eq!(kinds(&events), vec!["ignored"]);
    let mut events2 = Vec::new();
    member_write(&MemberDesc { member_type: 20, subtype: 2, value_is_null: true, name: "s".to_string(), ..Default::default() }, &mut events2);
    assert_eq!(kinds(&events2), vec!["null_member"]);
}

#[test]
fn scalar_loop_and_enum() {
    let mut events = Vec::new();
    member_write(&MemberDesc { member_type: 1, count: 3, stride_total: 12, name: "v".to_string(), ..Default::default() }, &mut events);
    assert_eq!(kinds(&events), vec!["open", "bracket", "value", "space_sep", "value", "space_sep", "value", "close"]);
    let mut events2 = Vec::new();
    member_write(&MemberDesc { member_type: 24, enum_number: 7, name: "e".to_string(), ..Default::default() }, &mut events2);
    assert!(events2.iter().any(|e| e.0 == "enum_number"));
}

#[test]
fn containers_and_default() {
    let mut events = Vec::new();
    member_write(&MemberDesc { member_type: 22, array_size: 5, name: "a".to_string(), ..Default::default() }, &mut events);
    assert_eq!(kinds(&events), vec!["open", "size_attr", "bracket", "array_values", "close"]);
    let mut events2 = Vec::new();
    member_write(&MemberDesc { member_type: 99, name: "z".to_string(), ..Default::default() }, &mut events2);
    assert!(events2.iter().any(|e| e.0 == "error_report"));
    let mut events3 = Vec::new();
    member_write(&MemberDesc { member_type: 31, flag_names: vec!["A".to_string(), "B".to_string()], name: "f".to_string(), ..Default::default() }, &mut events3);
    assert_eq!(events3.iter().filter(|e| e.0 == "flag_name").count(), 2);
}
