use crate::wv_b15_m25::*;

fn entry(flags: u8, has_flag: bool, ready: bool) -> ClassifyEntry {
    ClassifyEntry { flags, point: [0.0; 3], has_flag, ready }
}

#[test]
fn classify() {
    // interpolate path within limit
    let entries = vec![entry(0, false, false), entry(2, false, false)];
    let mut ev = vec![];
    let r = classify_entry(&entries, 0, 5, 10.0, &[], &|_| Some([1.0; 3]), &|| panic!("no classify"), &|| panic!("no build"), &mut ev);
    assert_eq!(r, 1);
    assert_eq!(ev, vec![("copy_into_entry", 0), ("store_output", 0)]);
    // past limit: next flag 4 set -> no interpolate; entry unflagged -> 2
    let entries = vec![entry(0, false, false), entry(4, false, false)];
    let mut ev = vec![];
    let r = classify_entry(&entries, 0, 0, 10.0, &[], &|_| panic!("no interp"), &|| panic!("no classify"), &|| panic!("no build"), &mut ev);
    assert_eq!(r, 2);
    // last entry, flagged, has flag, ready -> plain store
    let entries = vec![entry(2, true, true)];
    let mut ev = vec![];
    let r = classify_entry(&entries, 0, 5, 10.0, &[], &|_| None, &|| panic!("no classify"), &|| panic!("no build"), &mut ev);
    assert_eq!(r, 1);
    // classify 2 with a matching item (diff = (-3, -4, 100): xy 25 < 100, z in range)
    let entries = vec![entry(2, true, false)];
    let items = vec![ClassifyItem { pos: [3.0, 4.0, -100.0], field0: 77, field4: 1 }];
    let mut ev = vec![];
    let r = classify_entry(&entries, 0, 5, 10.0, &items, &|_| None, &|| 2, &|| panic!("no build"), &mut ev);
    assert_eq!(r, 1);
    assert_eq!(ev, vec![("construct_found", 77), ("store_output", 0)]);
    // classify 2, item z out of range (diff z = -100) -> build
    let items = vec![ClassifyItem { pos: [3.0, 4.0, 100.0], field0: 77, field4: 1 }];
    let mut ev = vec![];
    let r = classify_entry(&entries, 0, 5, 10.0, &items, &|_| None, &|| 2, &|| 42, &mut ev);
    assert_eq!(r, 42);
    // classify default -> 2; classify 1 -> store
    let mut ev = vec![];
    assert_eq!(classify_entry(&entries, 0, 5, 10.0, &[], &|_| None, &|| 7, &|| panic!("no build"), &mut ev), 2);
    let mut ev = vec![];
    assert_eq!(classify_entry(&entries, 0, 5, 10.0, &[], &|_| None, &|| 1, &|| panic!("no build"), &mut ev), 1);
    assert_eq!(ev, vec![("store_output", 0)]);
    // no flag -> 2
    let entries = vec![entry(2, false, false)];
    let mut ev = vec![];
    assert_eq!(classify_entry(&entries, 0, 5, 10.0, &[], &|_| None, &|| panic!("no classify"), &|| panic!("no build"), &mut ev), 2);
}

#[test]
fn verify() {
    // short path, run ok, check ok
    let mut ev = vec![];
    let ok = verify_path(10, 0, 10, 0, true, [0.0; 3], [1.0; 3], &|flag| {
        assert!(flag);
        VerifyRun { ok: true, a_count: 1, b: vec![] }
    }, &|_, _, _, _| true, &mut ev);
    assert!(ok);
    assert!(ev.is_empty());
    // resize events with clamping
    let mut ev = vec![];
    let ok = verify_path(4, 25, 2, 3, false, [0.0; 3], [1.0; 3], &|flag| {
        assert!(!flag);
        VerifyRun { ok: false, a_count: 0, b: vec![] }
    }, &|_, _, _, _| panic!("no check"), &mut ev);
    assert!(!ok);
    assert_eq!(ev, vec![("resize_a", 10), ("resize_b", 3)]);
    // long path: middle check fails -> dest flag
    let b = vec![
        VerifyElem { obj: 1, obj_pos: [1.0, 0.0, 0.0], pos: [1.0, 0.0, 0.0] },
        VerifyElem { obj: 2, obj_pos: [2.0, 0.0, 0.0], pos: [2.0, 0.0, 0.0] },
        VerifyElem { obj: 3, obj_pos: [3.0, 0.0, 0.0], pos: [3.0, 0.0, 0.0] },
    ];
    let mut ev = vec![];
    let ok = verify_path(10, 0, 10, 0, true, [0.0; 3], [9.0; 3], &|_| VerifyRun { ok: true, a_count: 4, b: vec![
        VerifyElem { obj: 1, obj_pos: [1.0, 0.0, 0.0], pos: [1.0, 0.0, 0.0] },
        VerifyElem { obj: 2, obj_pos: [2.0, 0.0, 0.0], pos: [2.0, 0.0, 0.0] },
        VerifyElem { obj: 3, obj_pos: [3.0, 0.0, 0.0], pos: [3.0, 0.0, 0.0] },
    ] }, &|from, _, _, _| from[0] < 2.0, &mut ev);
    assert!(!ok);
    assert_eq!(ev, vec![("set_dest_flag", 0)]);
    let _ = b;
    // long path all pass -> returns run ok (false here)
    let mut ev = vec![];
    let ok = verify_path(10, 0, 10, 0, true, [0.0; 3], [9.0; 3], &|_| VerifyRun { ok: false, a_count: 2, b: vec![
        VerifyElem { obj: 1, obj_pos: [1.0, 0.0, 0.0], pos: [1.0, 0.0, 0.0] },
    ] }, &|_, _, _, _| true, &mut ev);
    assert!(!ok);
    assert!(ev.is_empty());
}
