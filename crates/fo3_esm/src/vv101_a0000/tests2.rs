use crate::vv101_a0000::m2::*;

#[test]
fn full_name_forward() {
    let mut log = SeamLog::new();
    forward_full_name_if_present("", &mut log);
    assert!(log.is_empty());
    forward_full_name_if_present("Name", &mut log);
    assert_eq!(log, ["register_name(Name,1,1)"]);
}

#[test]
fn bounds_save_swap() {
    let mut swapped = false;
    let mut log = SeamLog::new();
    save_bounds_with_swap(false, &mut swapped, &mut log);
    assert_eq!(log, ["save_tag_data(0x444e424f,bounds,12)"]);
    assert!(!swapped);
    let mut log = SeamLog::new();
    save_bounds_with_swap(true, &mut swapped, &mut log);
    assert_eq!(log.len(), 3);
    assert!(!swapped); // swapped twice = restored
}

#[test]
fn flag_d1_dispatch() {
    let mut log = SeamLog::new();
    dispatch_on_flag_d1(false, "X", &mut log);
    assert_eq!(log, ["call_004b2830(arg)"]);
    let mut log = SeamLog::new();
    dispatch_on_flag_d1(true, "X", &mut log);
    assert_eq!(log, ["register_name(X,1,1)"]);
}

#[test]
fn copy_bodies() {
    let (mut a, mut b) = (0, 0);
    let mut log = SeamLog::new();
    copy_placeable_water(&mut a, &mut b, None, &mut log);
    assert_eq!((a, b), (0, 0));
    copy_placeable_water(&mut a, &mut b, Some((3, 4)), &mut log);
    assert_eq!((a, b), (3, 4));
    assert_eq!(log, ["copy_base"]);
    // 004a59f0: fields are set before the base call; log has one entry.
    let (mut x, mut y) = (0, 0);
    let mut log = SeamLog::new();
    copy_movable_static(&mut x, &mut y, Some((8, 9)), &mut log);
    assert_eq!((x, y), (8, 9));
    // 004b3960: base copy is last.
    let mut dst = [0; 4];
    let mut log = SeamLog::new();
    copy_activator(&mut dst, Some((1, 2, 3, 4)), &mut log);
    assert_eq!(dst, [1, 2, 3, 4]);
    assert_eq!(log, ["other_v140", "copy_base"]);
}

#[test]
fn stream_actor_resolution() {
    let mut actor = 55;
    let mut log = SeamLog::new();
    load_stream_resolve_actor(0, &mut actor, 99, &mut log);
    assert_eq!(actor, 55);
    load_stream_resolve_actor(1 << 23, &mut actor, 99, &mut log);
    assert_eq!(actor, 99);
    let mut actor = 0;
    load_stream_resolve_actor(1 << 23, &mut actor, 99, &mut log);
    assert_eq!(actor, 0);
}

#[test]
fn ref_add_gate() {
    let mut log = SeamLog::new();
    maybe_add_reference(Some((0x16, true)), 7, &mut log);
    maybe_add_reference(Some((0x15, true)), 8, &mut log);
    maybe_add_reference(Some((0x16, false)), 9, &mut log);
    maybe_add_reference(None, 10, &mut log);
    assert_eq!(log, ["ref_list_add(7)"]);
}

#[test]
fn state_bit7() {
    let mut log = SeamLog::new();
    assert_eq!(set_object_state_bit7(None, true, &mut log), None);
    assert_eq!(set_object_state_bit7(Some(0x01), true, &mut log), Some(0x81));
    assert_eq!(set_object_state_bit7(Some(0xff), false, &mut log), Some(0x7f));
}

#[test]
fn extra_value_rules() {
    let mut log = SeamLog::new();
    apply_extra_value(2, true, &mut log);
    apply_extra_value(0, true, &mut log);
    apply_extra_value(2, false, &mut log);
    assert_eq!(log, ["extras_apply(-1)", "extras_apply(-2)"]);
    let mut log = SeamLog::new();
    apply_extra_value_guarded(false, 5, 5, 0, &mut log);
    assert!(log.is_empty());
    apply_extra_value_guarded(true, 5, 5, 0, &mut log);
    apply_extra_value_guarded(true, 5, 5, 2, &mut log);
    apply_extra_value_guarded(true, 6, 5, 0, &mut log);
    assert_eq!(log, ["extra_apply(-1)", "extra_apply(5)", "extra_apply(6)"]);
}

#[test]
fn differs_rules() {
    assert!(record_differs(None));
    assert!(!record_differs(Some((false, false, false))));
    assert!(record_differs(Some((true, false, false))));
    assert!(record_differs(Some((false, true, false))));
    assert!(record_differs(Some((false, false, true))));
    assert!(form_differs(None));
    assert!(!form_differs(Some((false, [0; 4], [0; 4], [0; 4], [0; 4], [0; 4], [0; 4]))));
    assert!(form_differs(Some((false, [0; 4], [0; 4], [0; 4], [0; 4], [1; 4], [0; 4]))));
}

#[test]
fn swap_header16_order() {
    // Distinct values: swapping bytes must apply to every field exactly once.
    let mut f = [0x0102u16, 0x0304, 0x0506, 0x0708, 0x090a, 0x0b0c];
    swap_header16(&mut f);
    assert_eq!(f, [0x0201, 0x0403, 0x0605, 0x0807, 0x0a09, 0x0c0b]);
}

#[test]
fn bounds_chunk_read() {
    let mut bounds = [0u16; 6];
    let mut log = SeamLog::new();
    read_bounds_chunk(0x1234, true, [1, 2, 3, 4, 5, 6], &mut bounds, &mut log);
    assert_eq!(bounds, [0; 6]);
    read_bounds_chunk(0x444e424f, false, [1, 2, 3, 4, 5, 6], &mut bounds, &mut log);
    assert_eq!(bounds, [1, 2, 3, 4, 5, 6]);
    read_bounds_chunk(0x444e424f, true, [0x0102, 0, 0, 0, 0, 0], &mut bounds, &mut log);
    assert_eq!(bounds[0], 0x0201);
}

#[test]
fn nested_and_index() {
    let mut log = SeamLog::new();
    assert_eq!(nested_lookup(false, 3, 9, &mut log), 0);
    assert_eq!(nested_lookup(true, 3, 9, &mut log), 9);
    assert_eq!(log, ["transform_key", "sub_query(3)"]);
    let mut f = 0;
    let mut log = SeamLog::new();
    ensure_computed_index(&mut f, 42, &mut log);
    assert_eq!(f, 42);
    ensure_computed_index(&mut f, 43, &mut log);
    assert_eq!(f, 42);
    let items = [10u32, 20, 30];
    assert_eq!(indexed_item_or_default(0xff, 3, &items, 99), 99);
    assert_eq!(indexed_item_or_default(1, 0, &items, 99), 99);
    assert_eq!(indexed_item_or_default(2, 3, &items, 99), 30);
    assert_eq!(indexed_item_or_default(5, 3, &items, 99), 30); // 5 % 3 = 2
}

#[test]
fn timed_value_store() {
    let (mut f24, mut f28) = (0, 0);
    let mut log = SeamLog::new();
    store_timed_value(&mut f24, 0, &mut f28, 100, 50, &mut log);
    assert_eq!((f24, f28), (100, 0));
    store_timed_value(&mut f24, 10, &mut f28, 100, 50, &mut log);
    assert_eq!(f28, 100); // 100-10=90 > 50
    store_timed_value(&mut f24, 10, &mut f28, 40, 50, &mut log);
    assert_eq!(f28, 100); // 30 <= 50, unchanged
}

#[test]
fn scale_level_cases() {
    assert_eq!(scale_level(3, 5, false, 1.0), 5);
    assert_eq!(scale_level(3, 5, true, 1.0), 3);
    assert_eq!(scale_level(15, 5, false, 0.5), 10); // (15-5)*0.5+5
    assert_eq!(scale_level(5, 5, false, 0.5), 5);
}
