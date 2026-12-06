//! Expectations derived from the ledger traces alone, written before the
//! m02 implementations.
use fo3_gamebryo_core::b109_m02::*;
use fo3_gamebryo_core::b109_prelude::Mem;

// Line 512 shift elements, positive delta with clear: [1,2,3] len 3 cap 10,
// shift +2 -> copies land at indices 2..4, the clear loop (i from shift-1
// down to 1) zeroes index 1 only, length becomes 5.
#[test]
fn shift_positive_with_clear() {
    let mut a = ShiftArr { data: vec![1, 2, 3, 0, 0, 0, 0, 0, 0, 0], length: 3, capacity: 10 };
    shift_elements(&mut a, 2, true, &|_, _| {});
    assert_eq!(a.data[..5], [1, 0, 1, 2, 3]);
    assert_eq!(a.length, 5);
}

// Line 512 negative delta: [1,2,3] shift -1 -> [2,3] length 2; shift -5 on
// length 3 -> length 0.
#[test]
fn shift_negative() {
    let mut a = ShiftArr { data: vec![1, 2, 3], length: 3, capacity: 3 };
    shift_elements(&mut a, -1, false, &|_, _| {});
    assert_eq!(a.data[..2], [2, 3]);
    assert_eq!(a.length, 2);
    let mut b = ShiftArr { data: vec![1, 2, 3], length: 3, capacity: 3 };
    shift_elements(&mut b, -5, false, &|_, _| {});
    assert_eq!(b.length, 0);
}

// Line 512 growth: length 3 + shift 2 >= capacity 4 triggers the grow seam
// with old capacity + max(shift, 10) = 14.
#[test]
fn shift_grows_when_needed() {
    let seen = std::cell::RefCell::new(Vec::new());
    let mut a = ShiftArr { data: vec![1, 2, 3, 0], length: 3, capacity: 4 };
    shift_elements(&mut a, 2, false, &|arr, new_cap| {
        seen.borrow_mut().push(new_cap);
        arr.data.resize(new_cap as usize, 0);
        arr.capacity = new_cap;
    });
    assert_eq!(seen.borrow()[..], [14]);
}

// Line 519 compact entries: [4,6,9] -> the 4,6 pair is skipped, 9 moves to
// the front, count becomes 1.
#[test]
fn compact_entries_removes_pairs() {
    let mut types = vec![4, 6, 9];
    let mut count = 3i32;
    compact_entries(&mut types, &mut count);
    assert_eq!(count, 1);
    assert_eq!(types[0], 9);
}

// Line 514 count typed entries: matching entries (7 or 8) also skip the
// following slot. [7,1,8,7] -> 2; [7,7] -> 1; [1,2] -> 0.
#[test]
fn count_typed_entries_cases() {
    assert_eq!(count_typed_entries(&[7, 1, 8, 7]), 2);
    assert_eq!(count_typed_entries(&[7, 7]), 1);
    assert_eq!(count_typed_entries(&[1, 2]), 0);
}

// Line 463 range-name parse: "Node12-34" -> min 12 max 34; "abc" -> the
// suffix is empty so min 0 max 255; "x7" -> min 7 max 7.
#[test]
fn range_name_parse_cases() {
    let mut o = Mem::new(0x10);
    parse_range_name(&mut o, b"Node12-34");
    assert_eq!(o.u8_at(0), 12);
    assert_eq!(o.u8_at(1), 34);
    let mut o2 = Mem::new(0x10);
    parse_range_name(&mut o2, b"abc");
    assert_eq!(o2.u8_at(0), 0);
    assert_eq!(o2.u8_at(1), 255);
    let mut o3 = Mem::new(0x10);
    parse_range_name(&mut o3, b"x7");
    assert_eq!(o3.u8_at(0), 7);
    assert_eq!(o3.u8_at(1), 7);
}

// Lines 469/470: the global flag word: empty-check returns true exactly
// when the word is zero; the getter returns the word itself.
#[test]
fn global_word_accessors() {
    let mut g = Mem::new(0x40);
    assert!(global_word_is_empty(&g));
    g.set_i32(0x2c, 5);
    assert!(!global_word_is_empty(&g));
    assert_eq!(get_global_word(&g), 5);
}

// Line 473 append element: below capacity no grow happens and the old
// size is returned; at capacity the grow seam receives grow_by + size.
#[test]
fn append_element_cases() {
    let mut a = AppendArr { size: 2, max_size: 4, grow_by: 3, slots: vec![0; 4] };
    let idx = append_element(&mut a, 77, &|_, _| {});
    assert_eq!(idx, 2);
    assert_eq!(a.slots[2], 77);
    let seen = std::cell::RefCell::new(0u32);
    let mut b = AppendArr { size: 4, max_size: 4, grow_by: 3, slots: vec![0; 4] };
    let idx2 = append_element(&mut b, 9, &|arr, want| {
        *seen.borrow_mut() = want;
        arr.slots.resize(want as usize, 0);
        arr.max_size = want;
    });
    assert_eq!(idx2, 4);
    assert_eq!(*seen.borrow(), 7);
}

// Line 517 decision-tree walk: root node type 7 tests volume of the next
// node; true branch index leads to a type-2 node -> result true.
#[test]
fn decision_tree_walk() {
    let nodes = vec![
        TreeNode { kind: 7, true_index: 2, false_index: 3 },
        TreeNode { kind: 1, true_index: 0, false_index: 0 },
        TreeNode { kind: 2, true_index: 0, false_index: 0 },
        TreeNode { kind: 3, true_index: 0, false_index: 0 },
    ];
    let volumes = vec![100usize, 200];
    let mut o = Mem::new(0x20);
    // skip_bounds byte at 0 = 0, node count at 4, root index at 8.
    o.set_i32(4, 4);
    o.set_i32(8, 0);
    let r = decision_tree_query(
        &o,
        &nodes,
        &volumes,
        42,
        &|_| true,
        &|_, _| true,
        &|_, _| true,
    );
    assert!(r);
    let r2 = decision_tree_query(
        &o,
        &nodes,
        &volumes,
        42,
        &|_| true,
        &|_, _| false,
        &|_, _| true,
    );
    assert!(!r2);
}
