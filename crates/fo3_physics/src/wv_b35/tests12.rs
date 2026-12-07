use crate::wv_b35::m12::*;

#[test]
fn indent_grows_and_shrinks() {
    let mut indent = Indent::default();
    let mut events = Vec::new();
    indent_adjust(&mut indent, 1, &mut events);
    assert_eq!(indent.tabs.len(), 1);
    indent_adjust(&mut indent, 1, &mut events);
    assert_eq!(indent.tabs.len(), 2);
    indent_adjust(&mut indent, -1, &mut events);
    assert_eq!(indent.tabs.len(), 1);
    assert!(events.iter().all(|e| *e >= 2));
}

#[test]
fn object_and_tags() {
    let mut indent = Indent::default();
    let mut events = Vec::new();
    let result = object_write_xml(&mut indent, 2, &|_, log| log.push("member"), &mut events);
    assert_eq!(result, 0);
    assert_eq!(events, vec!["open_line", "member", "member", "close_line"]);
    let mut out = String::new();
    let mut grow = Vec::new();
    tag_open(&mut indent, true, "hkobject", &[("name", "x")], &mut out, &mut grow);
    assert!(out.contains("<hkobject name=\"x\">"));
    assert_eq!(indent.tabs.len(), 1);
    tag_close(&mut indent, true, "hkobject", &mut out, &mut grow);
    assert!(out.ends_with("</hkobject>"));
    assert_eq!(indent.tabs.len(), 0);
}

#[test]
fn array_layouts() {
    let mut indent = Indent::default();
    let mut events = Vec::new();
    array_values_write(&mut indent, 30, 0, &mut events);
    assert!(events.is_empty());
    array_values_write(&mut indent, 30, 3, &mut events);
    let spaces = events.iter().filter(|e| e.0 == "space").count();
    assert_eq!(spaces, 2);
    let mut events2 = Vec::new();
    array_values_write(&mut indent, 29, 3, &mut events2);
    assert_eq!(events2.iter().filter(|e| e.0 == "space").count(), 0);
    let mut events3 = Vec::new();
    array_values_write(&mut indent, 28, 2, &mut events3);
    assert_eq!(events3.iter().filter(|e| e.0 == "pair").count(), 2);
}
