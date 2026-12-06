//! Expectations derived from the ledger traces alone, written before the
//! m03 implementations.
use fo3_gamebryo_core::b109_m03::*;
use fo3_gamebryo_core::b109_prelude::Mem;

// Line 573 point side: r = (x1-x2)*(y3-y1) - (y1-y2)*(x3-x1); negative
// -> 1, positive -> -1, zero -> 0.
#[test]
fn point_side_cases() {
    assert_eq!(get_point_side(0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0), 1);
    assert_eq!(get_point_side(1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0), -1);
    assert_eq!(get_point_side(0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 2.0, 2.0, 0.0), 0);
}

// Line 575 point-in-triangle with the trace's cross-product formula:
// triangle A(0,0) B(0,10) C(10,0) contains (1,1) but not (9,9).
#[test]
fn point_in_triangle_cases() {
    let pts = vec![[0.0f32, 0.0], [0.0, 10.0], [10.0, 0.0]];
    assert!(point_in_triangle(&pts, 1.0, 1.0, 0, 1, 2));
    assert!(!point_in_triangle(&pts, 9.0, 9.0, 0, 1, 2));
}

// Line 572 polygon area: the 2x2 square gives 4.0.
#[test]
fn polygon_area_square() {
    let pts = vec![[0.0f32, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];
    assert_eq!(polygon_area(&pts), 4.0);
}

// Line 590 find item index.
#[test]
fn find_item_index_cases() {
    assert_eq!(find_item_index(&[5, 7, 9], 7), 1);
    assert_eq!(find_item_index(&[5, 7, 9], 4), -1);
}

// Line 591 entry value: index beyond the count -> 0; a -1 table entry
// -> 0; otherwise the entry at the table offset.
#[test]
fn get_entry_value_cases() {
    let mut o = Mem::new(0x100);
    o.set_u32(0xb0, 3);
    assert_eq!(get_entry_value(&o, 5, &[0, 1, 2], &[10, 20, 30]), 0);
    assert_eq!(get_entry_value(&o, 1, &[0, -1, 2], &[10, 20, 30]), 0);
    assert_eq!(get_entry_value(&o, 2, &[0, -1, 2], &[10, 20, 30]), 30);
}

// Line 528 process entries: a zero mask returns true immediately; a
// plane classified 1 clears its bit and the completed loop returns
// true; a classification of 2 breaks and returns false.
#[test]
fn process_entries_cases() {
    let mut e = Mem::new(0x70);
    assert!(process_entries(&mut e, &|_, _| 0));
    e.set_u32(0x60, 0b1);
    assert!(process_entries(&mut e, &|_, _| 1));
    assert_eq!(e.u32_at(0x60), 0);
    let mut e2 = Mem::new(0x70);
    e2.set_u32(0x60, 0b1);
    assert!(!process_entries(&mut e2, &|_, _| 2));
}

// Line 583 push type: the old type is stored at the count slot, the
// count increments, and the new type replaces the current one.
#[test]
fn push_type_case() {
    let mut o = Mem::new(0x10);
    o.set_i32(0, 11);
    let mut arr = [0i32; 4];
    let mut count = 0usize;
    push_type(&mut o, &mut arr, &mut count, 22);
    assert_eq!(arr[0], 11);
    assert_eq!(count, 1);
    assert_eq!(o.i32_at(0), 22);
}

// Line 584 pop type: the count at +0xbc decrements first, then the
// stored type at that slot becomes current at +0x90.
#[test]
fn pop_type_case() {
    let mut o = Mem::new(0x100);
    o.set_i32(0xbc, 2);
    // array base at +0x94: slot 1 holds 77.
    o.set_i32(0x94 + 4, 77);
    pop_type(&mut o);
    assert_eq!(o.i32_at(0xbc), 1);
    assert_eq!(o.i32_at(0x90), 77);
}
