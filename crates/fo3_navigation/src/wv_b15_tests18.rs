use crate::wv_b15_m18::*;

#[test]
fn construct_loc() {
    let hint = LocationHint { mesh_info: Some(9), cell: Some(3), world: Some(4), pathing_flags: 7 };
    // mesh resolves and triangle found -> adopt hint fields
    let mut ev = vec![];
    let loc = construct_location_with_hint(&hint, &|| Some(1), &|_| 42, &|_, _| panic!("no cell seam"), &mut ev);
    assert_eq!(loc.triangle, 42);
    assert_eq!(loc.mesh_info, Some(9));
    assert_eq!(loc.cell, Some(3));
    assert!(!loc.via_set);
    assert_eq!(ev, vec!["install_vtable", "release_mesh"]);
    // triangle not found -> set path
    let mut ev = vec![];
    let loc = construct_location_with_hint(&hint, &|| Some(1), &|_| 0xffff, &|_, _| panic!("no cell seam"), &mut ev);
    assert!(loc.via_set);
    assert_eq!(ev, vec!["install_vtable", "set_location", "release_mesh"]);
    // no mesh, no cell -> world cell seam
    let hint2 = LocationHint { mesh_info: None, cell: None, world: Some(4), pathing_flags: 7 };
    let mut ev = vec![];
    let loc = construct_location_with_hint(&hint2, &|| None, &|_| panic!("no find"), &|w, f| {
        assert_eq!((w, f), (4, 7));
        Some(33)
    }, &mut ev);
    assert_eq!(loc.cell, Some(33));
    assert_eq!(ev, vec!["install_vtable", "set_location"]);
}

#[test]
fn store_table() {
    let mut table = vec![0u8; 8];
    let mut ev = vec![];
    // array path with min length
    let ok = store_value_table(Some(&mut table), &[9, 8, 7], false, &|| Some(1), &|_| Some(vec![1, 3]), &mut ev);
    assert!(ok);
    assert_eq!(table[1], 9);
    assert_eq!(table[3], 8);
    assert_eq!(ev, vec!["release_mesh"]);
    // valid empty -> 3s
    let mut table = vec![0u8; 8];
    let mut ev = vec![];
    assert!(store_value_table(Some(&mut table), &[], true, &|| Some(1), &|_| Some(vec![2, 4]), &mut ev));
    assert_eq!(table[2], 3);
    assert_eq!(table[4], 3);
    // invalid empty -> clear 0x7f only
    let mut table = vec![0x7fu8, 5, 0x7f];
    let mut ev = vec![];
    assert!(store_value_table(Some(&mut table), &[], false, &|| Some(1), &|_| Some(vec![0, 1, 2]), &mut ev));
    assert_eq!(table, vec![0, 5, 0]);
    // failures
    let mut ev = vec![];
    assert!(!store_value_table(None, &[], false, &|| Some(1), &|_| Some(vec![]), &mut ev));
    let mut table = vec![0u8; 4];
    let mut ev = vec![];
    assert!(!store_value_table(Some(&mut table), &[], false, &|| None, &|_| Some(vec![]), &mut ev));
    assert!(ev.is_empty());
    let mut ev = vec![];
    assert!(!store_value_table(Some(&mut table), &[], false, &|| Some(1), &|_| None, &mut ev));
    assert_eq!(ev, vec!["release_mesh"]);
}
