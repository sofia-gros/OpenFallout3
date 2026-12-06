use crate::wv_b15_m27::*;

#[test]
fn cross_refs() {
    let k = |id: i32, index: u16, extra: i32| Key3 { id, index, extra };
    let vars = vec![
        VarEntry { kind: 4, index08: 3, word0c: 30, reference: k(1, 1, 1) },
        VarEntry { kind: 5, index08: 3, word0c: 31, reference: k(2, 2, 2) },
        VarEntry { kind: 4, index08: 0xffff, word0c: 32, reference: k(3, 3, 3) },
        VarEntry { kind: 4, index08: 4, word0c: 33, reference: k(9, 9, 9) },
    ];
    let mut records = vec![];
    let mut primary = vec![k(9, 9, 9)];
    let mut secondary = vec![];
    let mut ev = vec![];
    build_cross_references(&vars, &mut records, &mut primary, &mut secondary, &mut ev);
    assert_eq!(records.len(), 2);
    // var 1: k1 not in primary -> secondary; k2 (0,3,30) -> primary
    // var 4: k1 (9,9,9) found at primary 0 -> id 0 recorded; k2 (0,4,33) -> primary
    // after: ids [0] sorted; primary[0] removed -> removes (9,9,9)
    assert_eq!(secondary, vec![k(1, 1, 1)]);
    assert_eq!(primary, vec![k(0, 3, 30), k(0, 4, 33)]);
    assert!(ev.contains(&("primary_remove", 0)));
}

fn info(token: u64, bounds: Option<bool>, deleted: Option<bool>) -> ValidateInfo {
    ValidateInfo { token, bounds_contains: bounds, mesh_deleted: deleted }
}

#[test]
fn validate() {
    let mut ev = vec![];
    assert_eq!(validate_location(true, true, false, true, &|| panic!("no collect"), &|| panic!("no graph"), &mut ev), (false, None, false));
    let mut ev = vec![];
    assert_eq!(validate_location(false, false, false, false, &|| panic!("no collect"), &|| panic!("no graph"), &mut ev).0, false);
    let mut ev = vec![];
    assert_eq!(validate_location(false, true, true, false, &|| panic!("no collect"), &|| panic!("no graph"), &mut ev).0, false);
    let mut ev = vec![];
    assert_eq!(validate_location(false, true, false, false, &|| panic!("no collect"), &|| panic!("no graph"), &mut ev).0, true);
    // bounds hit adopts the single info
    let mut ev = vec![];
    let (ok, adopted, valid) = validate_location(false, false, false, true, &|| {
        vec![info(1, Some(false), None), info(2, Some(true), None), info(3, None, None)]
    }, &|| panic!("no graph"), &mut ev);
    assert!(ok && valid);
    assert_eq!(adopted, Some(2));
    // deleted mesh pruned; two survivors -> graph check
    let mut ev = vec![];
    let (ok, adopted, _) = validate_location(false, false, false, true, &|| {
        vec![info(1, None, Some(true)), info(2, None, Some(false)), info(3, None, None)]
    }, &|| true, &mut ev);
    assert!(ok);
    assert_eq!(adopted, None);
    assert_eq!(ev, vec![("remove_info", 1), ("graph_check", 1)]);
    // one survivor after pruning -> adopted
    let mut ev = vec![];
    let (ok, adopted, _) = validate_location(false, false, false, true, &|| {
        vec![info(1, None, Some(true)), info(2, None, Some(false))]
    }, &|| panic!("no graph"), &mut ev);
    assert!(ok);
    assert_eq!(adopted, Some(2));
}
