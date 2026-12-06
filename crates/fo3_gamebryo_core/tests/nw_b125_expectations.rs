// Expectations written from the canon traces alone, before implementation.
use fo3_gamebryo_core::nw_b125_actors::*;
use fo3_gamebryo_core::nw_b125_slots::*;
use fo3_gamebryo_core::nw_b125_values::*;

#[test]
fn reset_entries_zeroes_and_enables_all_73() {
    let mut s = ValueStore { entries: [ValueEntry { value: 9.0, enabled: false, pending: true, dirty: true }; 73] };
    reset_entries(&mut s);
    assert!(s.entries.iter().all(|e| e.value == 0.0 && e.enabled));
}

#[test]
fn set_value_bounds_and_pending_clear() {
    let mut s = ValueStore::default();
    set_value(&mut s, 72, 3.5);
    assert_eq!(s.entries[72].value, 3.5);
    assert!(!s.entries[72].pending);
    set_value(&mut s, 73, 9.0); // out of range: no write
    assert!(s.entries.iter().all(|e| e.value != 9.0));
}

#[test]
fn dependents_mark_dirty_only_in_range() {
    let mut s = ValueStore::default();
    mark_dependents(&mut s, &[0, 72, 73, -1], 4);
    assert!(s.entries[0].dirty && s.entries[72].dirty);
    assert_eq!(s.entries.iter().filter(|e| e.dirty).count(), 2);
    let mut s2 = ValueStore::default();
    mark_dependents(&mut s2, &[1], 0); // count 0: nothing
    assert!(!s2.entries[1].dirty);
}

#[test]
fn init_entries_flag_one_value_zero_and_returns_self_count() {
    let mut m = [ValueEntry::default(); 73];
    init_entries(&mut m);
    assert!(m.iter().all(|e| e.enabled && e.value == 0.0));
}

#[test]
fn default_pair_outputs() {
    let (mut pf, mut pi) = (None, None);
    assert!(default_pair(&mut pf, &mut pi));
    assert_eq!(pf, None); // null pointers stay null in the seam model
    let (mut f, mut i) = (Some(0.0f32), Some(7i32));
    assert!(default_pair(&mut f, &mut i));
    assert_eq!(i, Some(0));
    assert_eq!(f, Some(1.0));
}

#[test]
fn clamp_negative_float_holder() {
    assert_eq!(clamp_nonnegative(-2.0), 0.0);
    assert_eq!(clamp_nonnegative(2.5), 2.5);
}

#[test]
fn floor_to_int_rounds_down_for_negative_fraction() {
    assert_eq!(floor_f32_to_int(2.25), 2);
    assert_eq!(floor_f32_to_int(-2.25), -3);
    assert_eq!(floor_f32_to_int(3.0), 3);
}

#[test]
fn priority_scan_picks_highest_active() {
    let mut p = PrioritySet { active: [false; 6], values: [10, 11, 12, 13, 14, 15], current: 0, ready: true };
    p.active[2] = true; p.active[4] = true;
    rescan_priority(&mut p);
    assert_eq!(p.current, 14);
    assert!(!p.ready);
    assert_eq!(highest_active_value(&p), Some(14));
    assert_eq!(highest_active_index(&p.active), 4);
}

#[test]
fn any_flag_from_top_blocks() {
    let flags = [false, false, true, false, false, false];
    assert!(!no_flags_above_zero(&flags, true, 0.0));
    assert!(no_flags_above_zero(&[false; 6], false, -1.0));
    assert!(!no_flags_above_zero(&[false; 6], false, 1.0));
    assert!(all_flags_clear(&[false; 6]));
    assert!(!all_flags_clear(&flags));
}

#[test]
fn mode_names() {
    assert_eq!(mode_name(0), "DEFAULT");
    assert_eq!(mode_name(1), "ACTION");
    assert_eq!(mode_name(2), "SCRIPT");
    assert_eq!(mode_name(3), "COMBAT");
    assert_eq!(mode_name(4), "DIALOG");
    assert_eq!(mode_name(99), "NONE");
}

#[test]
fn prune_slots_clears_deleted_and_reselects() {
    let mut s = SlotSet { enabled: [true; 6], records: [Some(1), Some(2), Some(3), Some(4), Some(5), Some(6)], selected: Some(99), dirty: true };
    prune_slots(&mut s, |r| r == 6);
    assert!(!s.enabled[5] && s.records[5].is_none());
    assert_eq!(s.selected, Some(5));
    assert!(!s.dirty);
}

#[test]
fn small_field_ops() {
    assert_eq!(or_fields(0b1010, 0b0101), 0b1111);
    let mut v: i32 = 0b1111;
    and_not_mask(&mut v, 0b0011);
    assert_eq!(v, 0b1100);
    let mut f = 1.5f32;
    add_float(&mut f, 0.5);
    assert_eq!(f, 2.0);
    sub_float(&mut f, 0.25);
    assert_eq!(f, 1.75);
    assert_eq!(mask_hit(0b1010, 0b0010), 1);
    assert_eq!(mask_hit(0b1010, 0b0100), 0);
    assert_eq!(max_float(1.0, 2.0), 2.0);
    assert_eq!(state_bump(false, 4), 4);
    assert_eq!(state_bump(true, 4), 5);
    assert_eq!(state_bump(true, 9), 10);
    assert_eq!(state_bump(true, 3), 3);
}

#[test]
fn list_search_by_key() {
    let nodes = [ListNode { key: 1, item: 10 }, ListNode { key: 2, item: 20 }];
    assert_eq!(find_in_list(&nodes, true, 2), 20);
    assert_eq!(find_in_list(&nodes, true, 9), 0);
    assert_eq!(find_in_list(&nodes, false, 1), 0);
    assert_eq!(key_in_list(&nodes, true, 1), true);
    assert_eq!(key_in_list(&nodes, true, 7), false);
}

#[test]
fn cached_value_formula() {
    // cached = base + m6 + m4 + m5, evaluated in that order
    let v = compute_cached(-1.0, |idx, has| { *has = true; assert_eq!(idx, 0x12); 10.0 }, |which, idx| { assert_eq!(idx, 0x12); match which { 6 => 1.0, 4 => 2.0, _ => 3.0 } });
    assert_eq!(v, 16.0);
    let v2 = compute_cached(5.0, |_, _| panic!("must not be called"), |_, _| panic!("must not be called"));
    assert_eq!(v2, 5.0);
}

#[test]
fn process_state_transitions() {
    let mut st = ProcState { state: 6, value: 2.0, reset_value: 9 };
    set_proc_state(&mut st, 1);
    assert_eq!(st.state, 6); // states 6 and 5 return early
    let mut st2 = ProcState { state: 0, value: 2.0, reset_value: 9 };
    set_proc_state(&mut st2, 1);
    assert_eq!(st2.state, 3);
    assert_eq!(st2.reset_value, 0);
    assert_eq!(st2.value, 0.0);
    let mut st3 = ProcState { state: 0, value: 0.5, reset_value: 9 };
    set_proc_state(&mut st3, 0);
    assert_eq!(st3.state, 1);
    assert_eq!(st3.value, 0.5);
}

#[test]
fn start_state_transitions() {
    let mut st = StartState { state: 5, value: 0, context: None };
    start_state(&mut st, Some(7), 1);
    assert_eq!(st.state, 5);
    let mut st2 = StartState { state: 0, value: 0, context: None };
    start_state(&mut st2, Some(7), 0);
    assert_eq!(st2.state, 2);
    assert_eq!(st2.context, Some(7));
    assert_eq!(st2.value, 1);
}

#[test]
fn clear_value_if_equal_and_child_create_once() {
    let mut holder = EqHolder { value: 5 };
    clear_if_equal(&mut holder, 5);
    assert_eq!(holder.value, 0);
    clear_if_equal(&mut holder, 5);
    assert_eq!(holder.value, 0);
    let mut made = 0;
    let mut child: Option<(i32, i32)> = None;
    create_child_once(&mut child, 1, 2, || { made += 1; (1, 2) });
    create_child_once(&mut child, 3, 4, || { made += 1; (3, 4) });
    assert_eq!(made, 1);
    assert_eq!(child, Some((1, 2)));
}

#[test]
fn seam_getters() {
    assert_eq!(inner_target_or_zero(Some(42)), 42);
    assert_eq!(inner_target_or_zero(None), 0);
    assert_eq!(context_get_or_false(Some(true)), true);
    assert_eq!(context_get_or_false(None), false);
    assert_eq!(inner_value_or_one(Some(2.5)), 2.5);
    assert_eq!(inner_value_or_one(None), 1.0);
    assert_eq!(nested_flag(Some(Some(3))), true);
    assert_eq!(nested_flag(Some(None)), false);
    assert_eq!(nested_flag(None), false);
    assert_eq!(payload_plus4(10), 14);
    assert_eq!(typed_or_null(Some(8), true), Some(8));
    assert_eq!(typed_or_null(Some(8), false), None);
    assert_eq!(typed_or_null(None, true), None);
}
