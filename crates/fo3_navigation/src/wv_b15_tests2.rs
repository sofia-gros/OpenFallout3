use crate::wv_b15_m1::ArrayHeader;
use crate::wv_b15_m2::*;

#[test]
fn grow_slots() {
    // zero capacity allocates 4
    let mut a = ArrayHeader::default();
    let mut ev = vec![];
    assert_eq!(grow_slot_a(&mut a, &mut ev), 0);
    assert_eq!((a.size, a.capacity), (1, 4));
    assert_eq!(ev, vec![("allocate", 4)]);
    // below boundary: double
    a.size = 4;
    let mut ev = vec![];
    assert_eq!(grow_slot_a(&mut a, &mut ev), 4);
    assert_eq!(a.capacity, 8);
    assert_eq!(ev, vec![("resize", 8)]);
    // above boundary: +1024
    let (mut s, mut c) = (2000u32, 2000u32);
    let mut ev = vec![];
    assert_eq!(grow_slot_b(&mut s, &mut c, &mut ev), 2000);
    assert_eq!(c, 3024);
    // not full: no growth
    let (mut s, mut c) = (1u32, 4u32);
    let mut ev = vec![];
    assert_eq!(grow_slot_c(&mut s, &mut c, &mut ev), 1);
    assert!(ev.is_empty());
    // exactly 1024 doubles (not > 1024)
    let (mut s, mut c) = (1024u32, 1024u32);
    let mut ev = vec![];
    grow_slot_b(&mut s, &mut c, &mut ev);
    assert_eq!(c, 2048);
    // 1025 adds
    let (mut s, mut c) = (1025u32, 1025u32);
    let mut ev = vec![];
    grow_slot_b(&mut s, &mut c, &mut ev);
    assert_eq!(c, 2049);
}

#[test]
fn bounds_flag_cases() {
    assert!(!bounds_flag([0.0, 0.0, 0.0], [10.0, 10.0, 47.9]));
    assert!(!bounds_flag([0.0, 0.0, 0.0], [15.0, 15.0, 50.0]));
    assert!(bounds_flag([0.0, 0.0, 0.0], [16.0, 15.0, 50.0]));
    assert!(bounds_flag([0.0, 0.0, 0.0], [1.0, 1.0, 96.0]));
    // z == 48 is not < 48, but the second clause (z<96, x<16, y<16) clears it
    assert!(!bounds_flag([0.0, 0.0, 0.0], [1.0, 1.0, 48.0]));
    assert!(bounds_flag([0.0, 0.0, 0.0], [16.0, 1.0, 48.0]));
}

#[test]
fn find_activate() {
    let mut ev = vec![];
    assert_eq!(find_and_activate(3, &|_, _| false, &|| panic!("no finish"), &mut ev), 0);
    assert!(ev.is_empty());
    let mut ev = vec![];
    let r = find_and_activate(
        3,
        &|f, l| {
            *f = 1;
            *l = 2;
            true
        },
        &|| true,
        &mut ev,
    );
    assert_eq!(r, 2);
    assert_eq!(
        ev,
        vec![("reset", 0), ("reset", 1), ("reset", 2), ("activate", 1), ("activate", 2)]
    );
    let mut ev = vec![];
    let r = find_and_activate(0, &|f, l| {
        *f = 2;
        *l = 1;
        true
    }, &|| false, &mut ev);
    assert_eq!(r, -1);
    assert!(ev.is_empty());
}

#[test]
fn streams() {
    let mut log = vec![];
    write_owner_stream(true, &[1, 2, 3], &mut log);
    assert_eq!(log, vec![1, 4]);
    let mut log = vec![];
    write_owner_stream(false, &[1, 2, 3], &mut log);
    assert_eq!(log, vec![1, 4, 3, 1, 1, 1]);

    let (out, ok) = update_cosines([0.0, 90.0, 180.0]);
    assert!(ok);
    assert!((out[0] - 1.0).abs() < 1e-6);
    assert!(out[1].abs() < 1e-6);
    assert!((out[2] + 1.0).abs() < 1e-6);

    let mut log = vec![];
    write_state_stream(0, &mut log);
    assert_eq!(log, vec![1, 4, 4, 12]);
    let mut log = vec![];
    write_state_stream(1, &mut log);
    assert_eq!(log, vec![1, 4, 4, 12, 12]);
}

#[test]
fn reads() {
    let mut bytes = vec![1u8];
    bytes.extend_from_slice(&7u32.to_le_bytes());
    bytes.extend_from_slice(&8u32.to_le_bytes());
    bytes.extend_from_slice(&1.0f32.to_le_bytes());
    bytes.extend_from_slice(&2.0f32.to_le_bytes());
    bytes.extend_from_slice(&3.0f32.to_le_bytes());
    bytes.extend_from_slice(&4.0f32.to_le_bytes());
    bytes.extend_from_slice(&5.0f32.to_le_bytes());
    bytes.extend_from_slice(&6.0f32.to_le_bytes());
    let mut cur = ReadCursor::new(&bytes);
    let f = read_typed_record(&mut cur);
    assert_eq!(f.kind, 1);
    assert_eq!((f.first, f.second), (7, 8));
    assert_eq!(f.position, [1.0, 2.0, 3.0]);
    assert_eq!(f.direction, [4.0, 5.0, 6.0]);
    assert_eq!(cur.sizes, vec![1, 4, 4, 12, 12]);

    // type != 1: no direction read
    let mut bytes = vec![2u8];
    bytes.extend_from_slice(&7u32.to_le_bytes());
    bytes.extend_from_slice(&8u32.to_le_bytes());
    bytes.extend_from_slice(&[0u8; 12]);
    let mut cur = ReadCursor::new(&bytes);
    let f = read_typed_record(&mut cur);
    assert_eq!(cur.sizes, vec![1, 4, 4, 12]);
    assert_eq!(f.direction, [0.0; 3]);

    // byte array: kind 0 reads count + bytes
    let mut bytes = vec![0u8];
    bytes.extend_from_slice(&9u32.to_le_bytes());
    bytes.extend_from_slice(&[10, 20, 30]);
    let mut cur = ReadCursor::new(&bytes);
    let mut buf = vec![];
    let mut ev = vec![];
    let (kind, tail) = read_byte_array(&mut cur, &|_| 3, &mut buf, &mut ev);
    assert_eq!((kind, tail), (0, 9));
    assert_eq!(buf, vec![10, 20, 30]);
    assert_eq!(ev, vec![("resize", 3)]);
}

#[test]
fn dispatch() {
    assert!(!dispatch_by_key(None, 0, &|_| true, &|| true));
    assert!(!dispatch_by_key(Some(5), 0xffff, &|_| true, &|| true));
    assert!(!dispatch_by_key(Some(5), 0, &|_| false, &|| true));
    assert!(dispatch_by_key(Some(5), 0, &|k| k == 5, &|| true));
    assert!(!dispatch_by_key(Some(5), 0, &|_| true, &|| false));
}
