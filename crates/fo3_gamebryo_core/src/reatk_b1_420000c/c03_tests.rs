use super::*;
use crate::reatk_b1_420000c::chain::Chain;
use std::cell::RefCell;

#[test]
fn save_grid_writes_entries_then_cells() {
    let events = RefCell::new(Vec::new());
    let entries = Chain::from_items(vec![10, 0, 20]);
    let forms = [111u32, 999, 222];
    let values = [5i16, 0, -3];
    save_grid(&entries, &forms, &values, 2,
        &mut |x, y| if (x, y) == (0, 0) { Some(7) } else { None },
        &mut |id| id == 7,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec![
        "offset", "write_form:111", "write_value:5", "write_form:222", "write_value:-3",
        "patch_count:2", "write_size:2",
        "write_ref:7", "write_ref:0", "write_ref:0", "write_ref:0"]);
}

#[test]
fn grid_flag_set_clears_counter_only_when_previously_unset() {
    // entries: (holder_present, count_a6, has_holder, has_target, entry (flags, counter))
    let mut entries = vec![
        GridEntry { present: true, aux_count: 1, holder: Some(1), target: Some(2), flags: 0, counter: 9 },
        GridEntry { present: true, aux_count: 1, holder: Some(1), target: Some(2), flags: 0x100000, counter: 9 },
        GridEntry { present: false, aux_count: 1, holder: Some(1), target: Some(2), flags: 0, counter: 9 },
        GridEntry { present: true, aux_count: 0, holder: Some(1), target: Some(2), flags: 0, counter: 9 },
    ];
    grid_flag_op(Some(1), &mut entries, true, 0x100000,
        &mut |_| true);
    assert_eq!(entries[0].flags, 0x100000);
    assert_eq!(entries[0].counter, 0);
    assert_eq!(entries[1].counter, 9);
    assert_eq!(entries[2].flags, 0);
    assert_eq!(entries[3].flags, 0);
}

#[test]
fn grid_flag_clear_clears_counter_only_when_previously_set() {
    let mut entries = vec![
        GridEntry { present: true, aux_count: 2, holder: Some(1), target: Some(2), flags: 0x4000, counter: 7 },
        GridEntry { present: true, aux_count: 2, holder: Some(1), target: Some(2), flags: 0, counter: 7 },
    ];
    grid_flag_op(Some(1), &mut entries, false, 0x4000,
        &mut |_| true);
    assert_eq!(entries[0].flags, 0);
    assert_eq!(entries[0].counter, 0);
    assert_eq!(entries[1].counter, 7);
}

#[test]
fn grid_flag_no_slot_returns() {
    let mut entries = vec![GridEntry { present: true, aux_count: 1, holder: Some(1), target: Some(2), flags: 0, counter: 5 }];
    grid_flag_op(None, &mut entries, true, 0x4000, &mut |_| true);
    assert_eq!(entries[0].flags, 0);
}

#[test]
fn update_list_calls_each_non_null_until_end() {
    let calls = RefCell::new(Vec::new());
    update_list(&Chain::from_items(vec![1, 2, 0, 3]), &mut |i| calls.borrow_mut().push(i));
    // iteration stops at the node whose item is null (for condition checks item)
    assert_eq!(*calls.borrow(), vec![1, 2]);
}
