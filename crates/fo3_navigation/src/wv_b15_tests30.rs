use crate::wv_b15_m30::*;

#[test]
fn construct_from_object() {
    let mut ev = vec![];
    let (v, k) = construct_location_from_object(Some(5), 3, false, None, &|| panic!("no mgr"), &|v| v.unwrap_or(0) + 100, &mut ev);
    assert_eq!((v, k), (105, 3));
    // player fallback: manager value present
    let mut ev = vec![];
    let (v, k) = construct_location_from_object(None, 0, true, Some(8), &|| panic!("no mgr key"), &|v| v.unwrap_or(0), &mut ev);
    assert_eq!((v, k), (8, 0));
    // player fallback: manager key
    let mut ev = vec![];
    let (v, k) = construct_location_from_object(None, 0, true, None, &|| 42, &|v| v.unwrap_or(0), &mut ev);
    assert_eq!((v, k), (0, 42));
    // not player: no fallback
    let mut ev = vec![];
    let (_, k) = construct_location_from_object(None, 0, false, Some(8), &|| panic!("no mgr"), &|v| v.unwrap_or(0), &mut ev);
    assert_eq!(k, 0);
}

fn qstate(current: Option<usize>, array: bool) -> QueryState {
    QueryState { raw: 0, index: 0xffff, origin: [0.0; 3], current, has_array: array }
}

#[test]
fn flag_q() {
    // blocked bit
    let mut s = qstate(Some(0), false);
    s.raw = 2;
    let mut ev = vec![];
    assert!(!flag_query(&mut s, false, None, &[], None, &|_| panic!("prep"), &|| panic!("graph"), &mut ev));
    // current disabled
    let mut s = qstate(Some(0), false);
    let mut ev = vec![];
    assert!(!flag_query(&mut s, true, None, &[], None, &|_| panic!("prep"), &|| panic!("graph"), &mut ev));
    // current resolves index
    let mut s = qstate(Some(0), false);
    let mut ev = vec![];
    assert!(flag_query(&mut s, false, Some(QueryResource { disabled: false, triangle: 33 }), &[], None, &|_| panic!("prep"), &|| panic!("graph"), &mut ev));
    assert_eq!(s.index, 33);
    // type 6: second entry hits
    let entries = vec![
        QueryEntry { disabled: false, candidate: None, resource: Some(QueryResource { disabled: false, triangle: 0xffff }) },
        QueryEntry { disabled: false, candidate: None, resource: Some(QueryResource { disabled: false, triangle: 21 }) },
    ];
    let mut s = qstate(None, true);
    let mut ev = vec![];
    assert!(flag_query(&mut s, false, None, &entries, Some(true), &|_| panic!("prep"), &|| panic!("graph"), &mut ev));
    assert_eq!(s.current, Some(1));
    assert_eq!(s.index, 21);
    assert_eq!(s.raw & 1, 1);
    // type 6 fallback to prepare: fails, origin restored
    let no_hit = vec![
        QueryEntry { disabled: false, candidate: None, resource: Some(QueryResource { disabled: false, triangle: 0xffff }) },
    ];
    let mut s = qstate(None, true);
    s.origin = [5.0, 0.0, 0.0];
    let mut ev = vec![];
    let ok = flag_query(&mut s, false, None, &no_hit, Some(true), &|st| {
        st.origin = [99.0, 0.0, 0.0];
        false
    }, &|| panic!("graph"), &mut ev);
    assert!(!ok);
    assert_eq!(s.origin, [5.0, 0.0, 0.0]);
    assert_eq!(s.index, 0xffff);
    // candidate contains branch
    let entries = vec![
        QueryEntry { disabled: false, candidate: Some(QueryCandidate { contains: false, delta: [1.0; 3] }), resource: None },
        QueryEntry { disabled: false, candidate: Some(QueryCandidate { contains: true, delta: [1.0; 3] }), resource: None },
    ];
    let mut s = qstate(None, true);
    let mut ev = vec![];
    assert!(flag_query(&mut s, false, None, &entries, Some(false), &|_| panic!("prep"), &|| panic!("graph"), &mut ev));
    assert_eq!(s.current, Some(1));
    // fallback: best candidate within 16384
    let entries = vec![
        QueryEntry { disabled: false, candidate: Some(QueryCandidate { contains: false, delta: [10.0, 0.0, 0.0] }), resource: None },
        QueryEntry { disabled: false, candidate: None, resource: None },
    ];
    let mut s = qstate(None, true);
    let mut ev = vec![];
    assert!(flag_query(&mut s, false, None, &entries, None, &|_| panic!("prep"), &|| panic!("graph"), &mut ev));
    assert_eq!(s.current, Some(0));
    assert_eq!(s.index, 0xffff);
    // fallback: candidate too far -> candidate-less entry + graph check
    let entries = vec![
        QueryEntry { disabled: false, candidate: Some(QueryCandidate { contains: false, delta: [200.0, 0.0, 0.0] }), resource: None },
        QueryEntry { disabled: false, candidate: None, resource: None },
    ];
    let mut s = qstate(None, true);
    let mut ev = vec![];
    assert!(flag_query(&mut s, false, None, &entries, None, &|_| panic!("prep"), &|| true, &mut ev));
    assert_eq!(s.current, Some(1));
    assert_eq!(s.raw & 1, 1);
}
