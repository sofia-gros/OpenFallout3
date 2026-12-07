use std::cell::RefCell;
use std::rc::Rc;
use fo3_script::vv133_520000::part01::*;
use fo3_script::vv133_520000::part02::*;

#[test]
fn drain_derived_completion_processes_then_ends() {
    let mut outer = vec![OuterNodeState { item: Some(3), next: None }];
    // No preset completion flag exists: the pending node's completion is
    // derived from its fields. It starts with an item present (not
    // complete), the loop clears the item, and the derived test then
    // ends the loop; the head node is destroyed and freed afterwards.
    let mut queue = vec![QueueNodeState { item: Some(0), next: None }];
    let mut objects = vec![QueueObjectState::default()];
    let events = Rc::new(RefCell::new(Vec::new()));
    let ev = events.clone();
    let mut extract = |_e: &mut i32, _a: &mut i32, _s: &mut i32| true;
    let mut entry_pending = |_entry: usize| Some(0usize);
    let mut destroy = move |id: usize| ev.borrow_mut().push(("destroy", id));
    let ev2 = events.clone();
    let mut pool_free = move |id: usize| ev2.borrow_mut().push(("free", id));
    let mut print = |_b: bool| {};
    let ok = drain_queues(
        &mut extract,
        &mut entry_pending,
        &mut destroy,
        &mut pool_free,
        false,
        &mut print,
        &mut outer,
        0,
        &mut queue,
        &mut objects,
    );
    assert!(ok);
    assert_eq!(*events.borrow(), vec![("destroy", 0), ("free", 0)]);
    assert_eq!(objects[0].changed_calls, vec![0x8000_0000]);
    assert!(queue[0].item.is_none() && queue[0].next.is_none());
}

#[test]
fn drain_splice_recomputes_completion_after_each_splice() {
    let mut outer = vec![OuterNodeState { item: Some(3), next: None }];
    // Head node holds object 0 and points at a following node holding
    // object 1. First pass splices the following node in (destroyed and
    // freed), second pass clears the head item, and only then does the
    // derived completion test (next none && item none) end the loop.
    let mut queue = vec![
        QueueNodeState { item: Some(0), next: Some(1) },
        QueueNodeState { item: Some(1), next: None },
    ];
    let mut objects = vec![QueueObjectState::default(), QueueObjectState::default()];
    let events = Rc::new(RefCell::new(Vec::new()));
    let ev = events.clone();
    let mut extract = |_e: &mut i32, _a: &mut i32, _s: &mut i32| true;
    let mut entry_pending = |_entry: usize| Some(0usize);
    let mut destroy = move |id: usize| ev.borrow_mut().push(("destroy", id));
    let ev2 = events.clone();
    let mut pool_free = move |id: usize| ev2.borrow_mut().push(("free", id));
    let mut print = |_b: bool| {};
    let ok = drain_queues(
        &mut extract,
        &mut entry_pending,
        &mut destroy,
        &mut pool_free,
        false,
        &mut print,
        &mut outer,
        0,
        &mut queue,
        &mut objects,
    );
    assert!(ok);
    assert_eq!(
        *events.borrow(),
        vec![("destroy", 1), ("free", 1), ("destroy", 0), ("free", 0)]
    );
    assert_eq!(objects[0].changed_calls, vec![0x8000_0000]);
    assert_eq!(objects[1].changed_calls, vec![0x8000_0000]);
    assert!(objects[0].first_flag && objects[0].second_flag);
    assert!(objects[1].first_flag && objects[1].second_flag);
}

#[test]
fn drain_already_complete_head_skips_processing() {
    let mut outer = vec![OuterNodeState { item: Some(3), next: None }];
    // Pending node already satisfies the derived test (next none &&
    // item none) from its fields, so no object is processed; the head
    // is still destroyed and freed.
    let mut queue = vec![QueueNodeState { item: None, next: None }];
    let mut objects = vec![QueueObjectState::default()];
    let events = Rc::new(RefCell::new(Vec::new()));
    let ev = events.clone();
    let mut extract = |_e: &mut i32, _a: &mut i32, _s: &mut i32| true;
    let mut entry_pending = |_entry: usize| Some(0usize);
    let mut destroy = move |id: usize| ev.borrow_mut().push(("destroy", id));
    let ev2 = events.clone();
    let mut pool_free = move |id: usize| ev2.borrow_mut().push(("free", id));
    let mut print = |_b: bool| {};
    let ok = drain_queues(
        &mut extract,
        &mut entry_pending,
        &mut destroy,
        &mut pool_free,
        false,
        &mut print,
        &mut outer,
        0,
        &mut queue,
        &mut objects,
    );
    assert!(ok);
    assert_eq!(*events.borrow(), vec![("destroy", 0), ("free", 0)]);
    assert!(objects[0].changed_calls.is_empty());
}

#[test]
fn axis_notify_sign_extends_axis_and_promotes_value_to_double() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sn = seen.clone();
    let mut extract = |axis: &mut i8, value: &mut f32| {
        *axis = -1;
        *value = 1.5;
        true
    };
    let mut is_valid = |_r: usize| true;
    let mut print_debug = |_s: &str| {};
    let mut data_check = |_id: u32| true;
    let mut print_error = |_a: &str, _b: u32, _c: &str, _d: u32| {};
    let mut info_of = |_id: usize| FormInfo { editor: String::new(), id: 0 };
    let mut notify = move |_r: Option<usize>, axis: i8, value: f64| {
        sn.borrow_mut().push((axis, value));
    };
    let mut apply = |_r: Option<usize>, _axis: u8, _value: f32| {
        panic!("apply must not run on the counter > 1 path");
    };
    assert!(set_axis_value(
        &mut extract,
        None,
        &mut is_valid,
        false,
        &mut print_debug,
        &mut data_check,
        &mut print_error,
        &mut info_of,
        0,
        2,
        &mut notify,
        &mut apply,
    ));
    // Signed-char axis stays -1 (sign extension), float value arrives
    // promoted to double.
    assert_eq!(*seen.borrow(), vec![(-1i8, 1.5f64)]);
}

#[test]
fn axis_apply_keeps_unsigned_byte_and_float() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sa = seen.clone();
    let mut extract = |axis: &mut i8, value: &mut f32| {
        *axis = -1;
        *value = 1.5;
        true
    };
    let mut is_valid = |_r: usize| true;
    let mut print_debug = |_s: &str| {};
    let mut data_check = |_id: u32| true;
    let mut print_error = |_a: &str, _b: u32, _c: &str, _d: u32| {};
    let mut info_of = |_id: usize| FormInfo { editor: String::new(), id: 0 };
    let mut notify = |_r: Option<usize>, _axis: i8, _value: f64| {
        panic!("notify must not run on the counter <= 1 path");
    };
    let mut apply = move |_r: Option<usize>, axis: u8, value: f32| {
        sa.borrow_mut().push((axis, value));
    };
    assert!(set_axis_value(
        &mut extract,
        None,
        &mut is_valid,
        false,
        &mut print_debug,
        &mut data_check,
        &mut print_error,
        &mut info_of,
        0,
        1,
        &mut notify,
        &mut apply,
    ));
    assert_eq!(*seen.borrow(), vec![(255u8, 1.5f32)]);
}

#[test]
fn speak_linked_null_result_does_not_speak() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let cs = calls.clone();
    let mut extract = |value: &mut i32| {
        *value = 42;
    };
    let mut is_actor = |_id: usize| true;
    let mut is_creature = |_id: usize| false;
    let mut is_active = |_id: usize| true;
    let mut base_talking_actor = |_id: usize| -> Option<usize> { None };
    let mut linked_null = |_id: usize| -> Option<usize> { None };
    let mut speak = move |actor: usize, value: i32| {
        cs.borrow_mut().push((actor, value));
    };
    assert!(speak_action(
        &mut extract,
        Some(1),
        0,
        &mut is_actor,
        &mut is_creature,
        &mut is_active,
        &mut base_talking_actor,
        &mut linked_null,
        &mut speak,
    ));
    assert!(calls.borrow().is_empty());
}

#[test]
fn speak_linked_present_result_speaks() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let cs = calls.clone();
    let mut extract = |value: &mut i32| {
        *value = 42;
    };
    let mut is_actor = |_id: usize| true;
    let mut is_creature = |_id: usize| false;
    let mut is_active = |_id: usize| true;
    let mut base_talking_actor = |_id: usize| -> Option<usize> { None };
    let mut linked_some = |_id: usize| -> Option<usize> { Some(7) };
    let mut speak = move |actor: usize, value: i32| {
        cs.borrow_mut().push((actor, value));
    };
    assert!(speak_action(
        &mut extract,
        Some(1),
        0,
        &mut is_actor,
        &mut is_creature,
        &mut is_active,
        &mut base_talking_actor,
        &mut linked_some,
        &mut speak,
    ));
    assert_eq!(*calls.borrow(), vec![(7usize, 42i32)]);
}

#[test]
fn colour_uses_double_division_then_float() {
    let mut extract = |r: &mut i32, g: &mut i32, b: &mut i32| {
        *r = 128;
        *g = 0;
        *b = 255;
        true
    };
    let mut resolve = || None;
    let mut lights: Vec<Colour> = Vec::new();
    let mut global = Colour::default();
    assert!(set_light_colour(&mut extract, false, &mut resolve, &mut lights, &mut global));
    assert_eq!(global.r, (128f64 / 255.0) as f32);
    assert_eq!(global.g, 0.0);
    assert_eq!(global.b, 1.0);
    assert_eq!(global.a, 1.0);
}

#[test]
fn colour_out_of_range_writes_nothing() {
    let mut extract = |r: &mut i32, _g: &mut i32, _b: &mut i32| {
        *r = 256;
        true
    };
    let mut resolve = || None;
    let mut lights: Vec<Colour> = Vec::new();
    let mut global = Colour::default();
    assert!(set_light_colour(&mut extract, false, &mut resolve, &mut lights, &mut global));
    assert_eq!(global, Colour::default());
}

#[test]
fn find_named_item_matches_first_equal() {
    let links = vec![
        NamedListLink { item: Some(0), next: Some(1) },
        NamedListLink { item: Some(1), next: Some(2) },
        NamedListLink { item: None, next: None },
    ];
    let names = ["alpha", "beta"];
    let mut name_of = |id: usize| names[id].to_string();
    let mut compare = |a: &str, b: &str| if a == b { 0 } else { 1 };
    let mut out = None;
    assert!(find_named_item(&links, 0, Some("beta"), &mut name_of, &mut compare, &mut out));
    assert_eq!(out, Some(1));
    let mut out2 = None;
    assert!(!find_named_item(&links, 0, None, &mut name_of, &mut compare, &mut out2));
}

#[test]
fn construct_owner_clears_only_three_arrays() {
    let owner = construct_array_owner();
    assert_eq!(owner.field_c0, -1);
    assert_eq!(owner.field_68, 0.0);
    assert_eq!(owner.arr74.grow, 1);
    assert_eq!(owner.arr_a4.grow, 1);
}

#[test]
fn membership_list_form_breaks_on_hit() {
    let nodes = vec![
        FormListNodeData { item: Some(10), next: Some(1) },
        FormListNodeData { item: Some(11), next: Some(2) },
        FormListNodeData { item: None, next: None },
    ];
    let mut extract = |f: &mut Option<usize>| {
        *f = Some(5);
        true
    };
    let mut form_type = |_f: usize| 0x55u8;
    let mut head_of = |_f: usize| 0usize;
    let mut is_actor = |_i: usize| false;
    let mut check = |_a: Option<usize>, _m: u32| true;
    let mut result = 0.0f64;
    assert!(test_form_membership(
        &mut extract,
        &mut form_type,
        &nodes,
        &mut head_of,
        &mut is_actor,
        true,
        true,
        &mut check,
        &mut result
    ));
    assert_eq!(result, 1.0);
}
