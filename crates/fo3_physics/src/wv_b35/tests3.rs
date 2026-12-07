use crate::wv_b35::m3::*;

#[test]
fn forwards_and_adjust() {
    let mut sink = Vec::new();
    shared_forward(7, &mut sink);
    assert_eq!(sink, vec![(7, 0)]);
    let mut count = 3u32;
    let mut forwarded = Vec::new();
    count_adjust(&mut count, 1, &mut forwarded);
    assert_eq!(count, 2);
    count_adjust(&mut count, 2, &mut forwarded);
    assert_eq!(count, 3);
    count_adjust(&mut count, 9, &mut forwarded);
    assert_eq!(count, 3);
    assert_eq!(forwarded.len(), 3);
}

#[test]
fn slot_and_virtual() {
    assert_eq!(slot_offset(Some(0x100), 0x20), Some(0x120));
    assert_eq!(slot_offset(None, 0x20), None);
    let mut sink = Vec::new();
    assert_eq!(call_slot12(5, &mut sink), 5);
    let mut events = Vec::new();
    serialize_visit(0x99, &mut events);
    assert_eq!(events[1], ("Child", 0x99));
}

#[test]
fn any_match_paths() {
    let no = |_: i32, _: i32| false;
    let c = |_: i32, i: i32, _: i32| if i == 2 { 1 } else { 0 };
    assert_eq!(any_match(1, 5, &no, &no, &c, &|| 0), 1);
    assert_eq!(any_match(1, 2, &no, &no, &c, &|| 1), 1);
    assert_eq!(any_match(1, 2, &no, &no, &c, &|| 0), 0);
    let yes = |_: i32, _: i32| true;
    assert_eq!(any_match(1, 0, &yes, &no, &c, &|| 0), 1);
}

#[test]
fn release_paths() {
    let mut events = Vec::new();
    array_release(16, 1, 3, 10, &mut events);
    assert_eq!(events, vec![("free_buffer", 128), ("push_list", 0)]);
    let mut events2 = Vec::new();
    array_release(16 | i32::MIN, 1, 10, 10, &mut events2);
    assert_eq!(events2, vec![("flush_list", 2)]);
}

#[test]
fn guard_and_remove() {
    let mut counter = 0;
    let mut sink = Vec::new();
    guarded_call(&mut counter, (1, 2, 3), &mut sink);
    assert_eq!(counter, 0);
    assert_eq!(sink, vec![(1, 2, 3)]);
    let mut entries = vec![
        ReleaseEntry { flag: 1, counter: 1 },
        ReleaseEntry { flag: 0, counter: 5 },
        ReleaseEntry { flag: 1, counter: 3 },
    ];
    let mut released = Vec::new();
    entry_remove(&mut entries, 0, &mut released);
    assert_eq!(released, vec![1]);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].counter, 3);
}

#[test]
fn partial_copy_skips_w() {
    let mut dst = CopyDst { vec: [0.0, 0.0, 0.0, 9.0], ..Default::default() };
    let src = CopySrc { vec: [1.0, 2.0, 3.0, 4.0], aux: [5.0, 6.0, 7.0, 8.0], int_field: 3, byte_field: 2 };
    partial_copy(&mut dst, &src);
    assert_eq!(dst.vec, [1.0, 2.0, 3.0, 9.0]);
    assert_eq!(dst.aux, [5.0, 6.0, 7.0, 8.0]);
}

#[test]
fn support_and_grid() {
    assert_eq!(translated_support([1.0, 2.0, 3.0], [1.0, 0.0, 0.0], 10.0), 11.0);
    assert_eq!(grid_get(2, 3, &|x, y| (x * 10 + y) as usize), Some(23));
    assert_eq!(grid_get(-1, 3, &|x, y| (x * 10 + y) as usize), None);
}
