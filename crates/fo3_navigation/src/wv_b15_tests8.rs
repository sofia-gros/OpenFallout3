use crate::wv_b15_m1::Lock;
use crate::wv_b15_m2::ReadCursor;
use crate::wv_b15_m8::*;

#[test]
fn bind() {
    let mut ev = vec![];
    // flag bit set -> no resolve, cache cleared
    assert_eq!(bind_entry(9, 0x10, &|| panic!("no resolve"), &mut ev), 0);
    // resolve fails -> cleared
    assert_eq!(bind_entry(9, 0, &|| None, &mut ev), 0);
    assert!(ev.is_empty());
    // resolve succeeds -> cached kept, bind + release events
    let mut ev = vec![];
    assert_eq!(bind_entry(9, 0, &|| Some(3), &mut ev), 9);
    assert_eq!(ev, vec!["bind_object", "release_object"]);
}

#[test]
fn locked_store() {
    let mut lock = Lock { owner: 5, count: 1 };
    let mut items = vec![];
    let (mut s, mut c) = (0u32, 0u32);
    let mut ev = vec![];
    locked_slot_store(&mut lock, &mut items, &mut s, &mut c, 42, &mut ev);
    assert_eq!(items, vec![42]);
    assert_eq!(lock.count, 0);
    assert_eq!(lock.owner, 0);
    assert_eq!(ev, vec!["lock", "release_owner"]);
}

#[test]
fn location_set() {
    // world path
    let loc = set_location(
        Some(9),
        None,
        0,
        &|| 123,
        &|_, k| {
            assert_eq!(k, 123);
            Some((1, 500, 600))
        },
        &|_| panic!("no cell meshes"),
        &|| panic!("no cell world"),
        &|| panic!("no pair key"),
    );
    assert_eq!(loc.world, Some(9));
    assert_eq!(loc.key, 123);
    assert_eq!(loc.mesh, Some(500));
    assert_eq!(loc.meshes, None);
    assert_eq!(loc.state, 1);
    assert_eq!(loc.triangle, 0xffff);
    // cell path with world extraction
    let loc = set_location(
        None,
        Some(9),
        0,
        &|| panic!("no point key"),
        &|_, _| panic!("no world meshes"),
        &|_| Some((2, 500, 600)),
        &|| 33,
        &|| 44,
    );
    assert_eq!(loc.world, Some(33));
    assert_eq!(loc.key, 44);
    assert_eq!(loc.cell, None);
    assert_eq!(loc.mesh, None);
    assert_eq!(loc.meshes, Some(600));
    assert_eq!(loc.state, 0);
    // cell kept when flags bit set
    let loc = set_location(None, Some(9), 1, &|| 0, &|_, _| None, &|_| None, &|| 0, &|| 0);
    assert_eq!(loc.cell, Some(9));
    assert_eq!(loc.world, None);
    assert_eq!(loc.key, 0xdead_dead);
}

#[test]
fn track() {
    assert_eq!(track_lookup(10, &[], &|_| Some(0)), None);
    let starts = |k: u64| Some((k * 10) as u32);
    // starts: key1 -> 10, key2 -> 20, key3 -> 30
    let keys = [1u64, 2, 3];
    // time 15: first start > 15 is key2 (20) at i=1 -> offset 15-10=5, out key1
    assert_eq!(track_lookup(15, &keys, &starts), Some((5, Some(1))));
    // time 5: first start 10 > 5 at i=0 -> out is the out-of-bounds slot (None)
    assert_eq!(track_lookup(5, &keys, &starts), Some((5, None)));
    // time 35: loop completes -> offset 35-30=5, out last key
    assert_eq!(track_lookup(35, &keys, &starts), Some((5, Some(3))));
    // map miss -> None
    assert_eq!(track_lookup(15, &keys, &|_| None), None);
}

#[test]
fn map_load() {
    let mut bytes = vec![];
    bytes.extend_from_slice(&7u32.to_le_bytes());
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&2u32.to_le_bytes());
    bytes.extend_from_slice(&3u32.to_le_bytes());
    let mut cur = ReadCursor::new(&bytes);
    let mut ev = vec![];
    let fields = load_map_entries(&mut cur, &|_| 2, &mut ev);
    assert_eq!(fields, [1, 2, 3]);
    assert_eq!(
        ev,
        vec![
            ("create_entry", 0),
            ("load_entry", 7),
            ("insert", 7),
            ("create_entry", 0),
            ("load_entry", 0),
            ("delete_entry", 0),
            ("load_member", 0),
        ]
    );
}

#[test]
fn list_clear() {
    let mut nodes = vec![
        ClearNode { next: Some(1), item: Some(0) },
        ClearNode { next: Some(2), item: None },
        ClearNode { next: None, item: None },
    ];
    let mut counts = vec![1];
    let mut ev = vec![];
    clear_list(&mut nodes, 0, &mut counts, &mut ev);
    assert_eq!(nodes[0].next, None);
    assert_eq!(nodes[0].item, None);
    assert_eq!(
        ev,
        vec![
            ("destroy_contents", 1),
            ("free_node", 1),
            ("destroy_contents", 2),
            ("free_node", 2),
            ("destroy_item", 0),
        ]
    );
    assert_eq!(counts, vec![0]);
}
