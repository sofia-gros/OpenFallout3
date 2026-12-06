use crate::wv_b15_m2::ReadCursor;
use crate::wv_b15_m4::*;
use std::collections::BTreeMap;

#[test]
fn cover_cmp() {
    let in_range = CoverItem { score: 5.0, angle: 0.0 };
    let out_range = CoverItem { score: 1.0, angle: 200.0 };
    assert_eq!(cover_compare(&in_range, &out_range), -1);
    assert_eq!(cover_compare(&out_range, &in_range), 1);
    let low = CoverItem { score: 1.0, angle: 0.0 };
    assert_eq!(cover_compare(&low, &in_range), -1);
    assert_eq!(cover_compare(&in_range, &low), 1);
    assert_eq!(cover_compare(&in_range, &in_range), 0);
    // boundaries are exclusive
    let edge = CoverItem { score: 0.0, angle: 180.0 };
    assert_eq!(cover_compare(&edge, &in_range), 1);
    let edge2 = CoverItem { score: 0.0, angle: -64.0 };
    assert_eq!(cover_compare(&edge2, &in_range), 1);
}

#[test]
fn initial_state() {
    let s = construct_initial_state([1.0, 2.0, 3.0], 55);
    assert_eq!(s.first, [1.0, 2.0, 3.0]);
    assert_eq!(s.second, [1.0, 2.0, 3.0]);
    assert_eq!(s.distance, 0.0);
    assert_eq!(s.scale, -f32::MAX);
    assert_eq!(s.table, 55);
    assert_eq!(s.fields, [0; 5]);
    assert!(!s.active);
}

#[test]
fn location_load() {
    let mut bytes = vec![];
    bytes.extend_from_slice(&1.0f32.to_le_bytes());
    bytes.extend_from_slice(&2.0f32.to_le_bytes());
    bytes.extend_from_slice(&3.0f32.to_le_bytes());
    bytes.extend_from_slice(&10u32.to_le_bytes()); // navmesh id
    bytes.extend_from_slice(&20u32.to_le_bytes()); // cell id
    bytes.extend_from_slice(&30u32.to_le_bytes()); // world id
    bytes.extend_from_slice(&7u32.to_le_bytes()); // flags
    bytes.extend_from_slice(&123u16.to_le_bytes()); // triangle (overwritten)
    bytes.push(4); // state
    bytes.push(1); // has meshes
    let mut cur = ReadCursor::new(&bytes);
    let loc = load_location(
        &mut cur,
        &|id| if id == 10 { Some(100) } else { None },
        &|id| id as u64 * 10,
        &|f| if f == 200 { Some(201) } else { None },
        &|f| if f == 300 { Some(301) } else { None },
        &|w, flags| w + flags as u64,
        &|c| c + 1,
    );
    assert_eq!(loc.position, [1.0, 2.0, 3.0]);
    assert_eq!(loc.navmesh, Some(100));
    assert_eq!(loc.cell, Some(201));
    assert_eq!(loc.world, Some(301));
    assert_eq!(loc.flags, 7);
    assert_eq!(loc.triangle, 65535);
    assert_eq!(loc.state, 4);
    assert_eq!(loc.meshes, Some(308)); // world path wins
    assert_eq!(cur.sizes, vec![12, 4, 4, 4, 4, 2, 1, 1]);

    // no world -> cell path; no meshes byte -> none
    let mut bytes2 = vec![];
    bytes2.extend_from_slice(&[0u8; 12]);
    bytes2.extend_from_slice(&0u32.to_le_bytes());
    bytes2.extend_from_slice(&20u32.to_le_bytes());
    bytes2.extend_from_slice(&30u32.to_le_bytes());
    bytes2.extend_from_slice(&0u32.to_le_bytes());
    bytes2.extend_from_slice(&0u16.to_le_bytes());
    bytes2.push(0);
    bytes2.push(1);
    let mut cur = ReadCursor::new(&bytes2);
    let loc = load_location(
        &mut cur,
        &|_| None,
        &|id| id as u64 * 10,
        &|f| if f == 200 { Some(201) } else { None },
        &|_| None,
        &|w, _| w,
        &|c| c + 1,
    );
    assert_eq!(loc.meshes, Some(202));
}

#[test]
fn slot_pair() {
    let mut entries: BTreeMap<(u64, u16), SlotEntry> = BTreeMap::new();
    let b = SlotRef { root: 1, word: 2, index: 1 };
    let d = SlotRef { root: 3, word: 4, index: 2 };
    let ok = set_slot_pair(10, 30, &b, &d, &|root, word| root as u16 + word + 100, &mut entries);
    assert!(ok);
    // first set: into a_root(10) at b.word(2), value = lookup(d.root=3, d.word=4) = 107
    let e = entries[&(10, 2)];
    assert_eq!(e.mask, 0b10);
    assert_eq!(e.slots[1], 107);
    // second set: into c_root(30) at d.word(4), value = lookup(b.root=1, b.word=2) = 103
    let e = entries[&(30, 4)];
    assert_eq!(e.mask, 0b100);
    assert_eq!(e.slots[2], 103);
}

#[test]
fn copy_and_count() {
    let other = PathingLocation {
        position: [1.0, 2.0, 3.0],
        navmesh: 1,
        info_array: 2,
        cell: 3,
        world: 4,
        flags: 5,
        triangle: 6,
        ui_flags: 7,
    };
    let mut this = PathingLocation::default();
    copy_location(&mut this, &other);
    assert_eq!(this, other);

    let mem: std::collections::HashMap<u64, u16> =
        [(106u64, 0xffffu16), (108, 5), (110, 0xffff)].into_iter().collect();
    assert_eq!(count_valid_slots(100, 0, &|a| mem[&a]), 1);
    assert_eq!(count_valid_slots(100, 0, &|_| 1), 3);
    assert_eq!(count_valid_slots(100, 0, &|_| 0xffff), 0);
}
