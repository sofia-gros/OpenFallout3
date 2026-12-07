use crate::wv_b27::m1::*;

#[test]
fn small_bodies() {
    assert_eq!(forward_value(2.5, &|v| v * 2.0), 5.0);
    assert_eq!(identity_i64(-7), -7);
    let mut ev = vec![];
    task_dispatch(&mut ev);
    assert_eq!(ev, vec!["task_slot04"]);
}

#[test]
fn visibility() {
    let mut ev = vec![];
    // hidden (old = false), level in range -> new true, change notified
    assert!(visibility_update(5, &|| true, &|| 0, &|| 10, true, &mut ev));
    assert_eq!(ev, vec!["set_bit", "notify_callback"]);
    // no change -> no events
    let mut ev = vec![];
    assert!(visibility_update(5, &|| false, &|| 0, &|| 10, true, &mut ev));
    assert!(ev.is_empty());
    // out of range, no callback registered
    let mut ev = vec![];
    assert!(!visibility_update(50, &|| false, &|| 0, &|| 10, false, &mut ev));
    assert_eq!(ev, vec!["set_bit"]);
}

#[test]
fn teardown_and_construct() {
    let mut parts = OwnedParts { has_node: true, has_owned: false, has_user_data: true };
    let mut ev = vec![];
    teardown(&mut parts, &mut ev);
    assert_eq!(ev, vec!["release_node", "delete_owned", "delete_user_data"]);
    assert!(!parts.has_node && !parts.has_user_data);
    let mut ev = vec![];
    let tp = two_point_construct([0.0; 3], &mut ev);
    assert_eq!(tp.first, [0.0; 3]);
    assert_eq!(ev, vec!["base_construct_from_global"]);
}

#[test]
fn init() {
    let mut state = InitState::default();
    state.table = [9; 24];
    let mut ev = vec![];
    global_init(&mut state, 1, 2, 3, 4, 0xdead, 77, &mut ev);
    assert_eq!(state.bytes, [1, 2, 3, 4]);
    assert_eq!(state.callback, 0xdead);
    assert!(state.table.iter().all(|t| *t == 0));
    assert_eq!(state.tail, 77);
    assert_eq!(ev, vec!["reset_call"]);
}
