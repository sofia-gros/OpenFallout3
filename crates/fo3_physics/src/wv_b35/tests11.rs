use crate::wv_b35::m11::*;

#[test]
fn sniff_kinds() {
    let mut events = Vec::new();
    assert_eq!(sniff_format(&[0u8; 10], &mut events), 0);
    let mut binary = vec![0u8; 0x40];
    binary[0..4].copy_from_slice(&0x57e0e057i32.to_le_bytes());
    binary[4..8].copy_from_slice(&0x10c0c010i32.to_le_bytes());
    assert_eq!(sniff_format(&binary, &mut events), 2);
    let mut xml = vec![0u8; 0x40];
    xml[10..15].copy_from_slice(b"<?xml");
    assert_eq!(sniff_format(&xml, &mut events), 3);
    assert_eq!(sniff_format(&[7u8; 0x40], &mut events), 1);
}

#[test]
fn lookups_stored() {
    let mut events = Vec::new();
    let (a, b) = setup_lookups(3, 4, &|key, hint| key * 10 + hint, &mut events);
    assert_eq!((a, b), (29, 39));
}

#[test]
fn base64_shapes() {
    let mut out = Vec::new();
    let mut events = Vec::new();
    assert_eq!(base64_write(b"Man", &|| true, &mut out, &mut events), 0);
    assert_eq!(out, b"TWFu");
    let mut out2 = Vec::new();
    let mut events2 = Vec::new();
    assert_eq!(base64_write(b"Ma", &|| true, &mut out2, &mut events2), 0);
    assert_eq!(out2, b"TWE=");
    let mut out3 = Vec::new();
    let mut events3 = Vec::new();
    assert_eq!(base64_write(b"abcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabc", &|| true, &mut out3, &mut events3), 0);
    assert!(out3.contains(&b'\n'));
    let mut out4 = Vec::new();
    let mut events4 = Vec::new();
    assert_eq!(base64_write(b"Man", &|| false, &mut out4, &mut events4), 1);
}

#[test]
fn escaping() {
    let mut out = String::new();
    xml_escape(&[Some("a<b>&\"'\""), None, Some("x\x01y")], &mut out);
    assert_eq!(out, "a&lt;b&gt;&amp;&quot;&apos;&quot;&#9216;x&#1;y");
}

#[test]
fn raw_and_intern() {
    let mut events = Vec::new();
    assert_eq!(raw_data_write(12, 34, &|| 0, &mut events), 0);
    assert_eq!(events.len(), 5);
    let mut map = Vec::new();
    let mut formatted = Vec::new();
    intern_key(&mut map, 7, &mut formatted);
    intern_key(&mut map, 7, &mut formatted);
    intern_key(&mut map, 8, &mut formatted);
    assert_eq!(formatted, vec![0, 1, 1]);
}
