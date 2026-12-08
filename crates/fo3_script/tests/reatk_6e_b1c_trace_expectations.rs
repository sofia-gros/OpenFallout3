// Trace-derived expectations, written before the implementations.
use fo3_script::reatk_6e_b1c::m01::*;
use fo3_script::reatk_6e_b1c::m02::*;
use fo3_script::reatk_6e_b1c::m03::*;
use fo3_script::reatk_6e_b1c::m04::*;
use fo3_script::reatk_6e_b1c::m06::*;
use fo3_script::reatk_6e_b1c::m07::*;
use fo3_script::reatk_6e_b1c::m10::*;
use fo3_script::reatk_6e_b1c::m11::*;

#[test]
fn facing_within_half_threshold() {
    // diff = |angle_wrap(self_heading=0, heading of delta)|; true iff diff < thr*0.5
    assert!(facing_check([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 0.0, |_d| 0.0, |a, _b, _o| a));
    assert!(!facing_check([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 0.0, |_d| 0.0, |_a, _b, _o| 0.6));
}

#[test]
fn flag_query_paths() {
    // table test fails -> true immediately
    assert!(flag_query(false, None, 0));
    // extra present -> its byte at +0xC
    assert!(flag_query(true, Some(true), 0));
    assert!(!flag_query(true, Some(false), 0xFFFF));
    // no extra -> (flags >> 13) & 1
    assert!(flag_query(true, None, 1 << 13));
    assert!(!flag_query(true, None, 1 << 12));
}

#[test]
fn cached_value_only_fills_on_minus_one() {
    // VV-143: the value is re-read through the getter after the store, and
    // also re-read on the normal path (getter runs twice in both cases).
    use std::cell::Cell;
    let stored = Cell::new(-1.0f32);
    let gets = Cell::new(0);
    let mut get = || {
        gets.set(gets.get() + 1);
        stored.get()
    };
    let compute_calls = Cell::new(0);
    let mut compute = || {
        compute_calls.set(compute_calls.get() + 1);
        42.0
    };
    let mut set = |v: f32| stored.set(v);
    let v = cached_value(&mut get, &mut compute, &mut set);
    assert_eq!(v, 42.0);
    assert_eq!(compute_calls.get(), 1);
    assert_eq!(gets.get(), 2);
    stored.set(3.5);
    let v2 = cached_value(&mut get, &mut compute, &mut set);
    assert_eq!(v2, 3.5);
    assert_eq!(compute_calls.get(), 1);
    assert_eq!(gets.get(), 4);
}

#[test]
fn process_range_two_to_six_inclusive() {
    assert!(!process_in_range(None));
    assert!(!process_in_range(Some(1)));
    assert!(process_in_range(Some(2)));
    assert!(process_in_range(Some(6)));
    assert!(!process_in_range(Some(7)));
}

#[test]
fn enqueue_dedup_and_release() {
    let mut s = EnqueueState { items: vec![7], capacity: 4, grow_by: 2, enabled: true, checker_bit1: false, log: Vec::new() };
    enqueue_or_release(&mut s, Some(7));
    assert_eq!(s.items, vec![7]); // duplicate: lock acquire/release only
    enqueue_or_release(&mut s, Some(9));
    assert_eq!(s.items, vec![7, 9]);
    let mut s2 = EnqueueState { items: vec![], capacity: 4, grow_by: 2, enabled: false, checker_bit1: false, log: Vec::new() };
    enqueue_or_release(&mut s2, Some(5));
    assert_eq!(s2.log, vec!["lock_acquire".to_string(), "release_fn:5".to_string(), "heap_free:5".to_string(), "lock_release".to_string()]);
    enqueue_or_release(&mut s2, None);
    assert_eq!(s2.log.len(), 6); // null target: nothing beyond the lock pair
}

#[test]
fn forward_when_count_below_two() {
    let mut log = Vec::new();
    ensure_package_item(1, &mut log);
    assert_eq!(log, vec!["create:27".to_string(), "flags_or:4".to_string(), "init:0".to_string(), "add:1:1".to_string()]);
    let mut log2 = Vec::new();
    ensure_package_item(2, &mut log2);
    assert!(log2.is_empty());
    // VV-143: the count comparison is signed; a negative count also runs.
    let mut log3 = Vec::new();
    ensure_package_item(-1, &mut log3);
    assert_eq!(log3.len(), 4);
}

#[test]
fn state_predicates() {
    assert!(state_is_nine(Some(9)));
    assert!(!state_is_nine(Some(8)));
    assert!(!state_is_nine(None));
    assert!(child_state_is_seven(Some(7)));
    assert!(!child_state_is_seven(Some(6)));
    assert!(!child_state_is_seven(None));
}

#[test]
fn scale_or_one_cases() {
    assert_eq!(scale_or_one(None), 1.0);
    assert_eq!(scale_or_one(Some((false, 2.5))), 1.0);
    assert_eq!(scale_or_one(Some((true, 2.5))), 2.5);
}

#[test]
fn gated_forward_only_for_zero_or_four() {
    let mut seen = Vec::new();
    gated_forward(0, 1.5, &mut seen); gated_forward(4, 2.5, &mut seen); gated_forward(1, 3.5, &mut seen);
    assert_eq!(seen, vec![1.5, 2.5]);
}

#[test]
fn modify_value_locked_is_noop() {
    let mut log = Vec::new();
    modify_value(true, false, 10.0, 5.0, 1.0, &mut log);
    assert!(log.is_empty());
    modify_value(false, true, 10.0, 5.0, 1.0, &mut log);
    // Original body 006f5450: Set(Base + delta) unconditionally (5 + 1 = 6);
    // previous is Current (=10) only when the presence test passes.
    assert_eq!(log, vec!["set:6".to_string(), "notify:prev=10:delta=1".to_string()]);
    let mut log2 = Vec::new();
    modify_value(false, false, 10.0, 5.0, 1.0, &mut log2);
    assert_eq!(log2, vec!["set:6".to_string(), "notify:prev=0:delta=1".to_string()]);
}

// ---- VV-143 additions ----

fn vv_owner() -> UpdateOwner {
    UpdateOwner {
        has_callback: false, state: 0, pending_callback: false,
        flag08: false, flag09: false, flag38: false,
        modes: vec![0, 0, 3], mode_count: 2,
        counter34: -1, message_timer: -1,
        difficulty_pending: false, pending_message1: false, pending_message2: false,
        player_difficulty: 0,
    }
}
fn vv_env() -> UpdateEnv {
    UpdateEnv {
        global_active: true, player_present: true, mode_update_log: vec![],
        pause_query: false, interface_present: false, interface_flag_bit0: false,
        difficulty_valid: false, difficulty: 0, setting_slot_value: 0,
        extra_check: false, busy_query_1001: false, log: vec![],
    }
}

#[test]
fn vv_owner_update_executes_poll_and_followup() {
    use std::cell::Cell;
    let followups = Cell::new(0);
    let mut owner = vv_owner();
    let mut env = vv_env();
    owner_update(&mut owner, &mut env, &mut || true, &mut || followups.set(followups.get() + 1));
    assert_eq!(followups.get(), 1);
    // Top is modes[count] = modes[2] = 3 -> mode_b (no clamping).
    assert_eq!(env.mode_update_log, vec!["mode_b".to_string()]);
    let mut owner2 = vv_owner();
    let mut env2 = vv_env();
    owner_update(&mut owner2, &mut env2, &mut || false, &mut || followups.set(followups.get() + 1));
    assert_eq!(followups.get(), 1);
}

#[test]
fn vv_owner_update_difficulty_needs_player() {
    let mut owner = vv_owner();
    owner.difficulty_pending = true;
    let mut env = vv_env();
    env.player_present = false;
    owner_update(&mut owner, &mut env, &mut || false, &mut || {});
    assert!(owner.difficulty_pending);
    assert!(!env.log.iter().any(|l| l == "renderer_refresh"));
}

#[test]
fn vv_forward_with_context_captures_resolution() {
    let mut log = vec![];
    let mut got: Vec<(u32, u32, u32, f32, u32)> = vec![];
    forward_with_context(None, (1, 2, 3, 4.5), &mut || 777, &mut |a, b, c, d, ctx| got.push((a, b, c, d, ctx)), &mut log);
    assert_eq!(got, vec![(1, 2, 3, 4.5, 777)]);
    let mut got2: Vec<(u32, u32, u32, f32, u32)> = vec![];
    forward_with_context(Some(55), (1, 2, 3, 4.5), &mut || 777, &mut |a, b, c, d, ctx| got2.push((a, b, c, d, ctx)), &mut log);
    assert_eq!(got2, vec![(1, 2, 3, 4.5, 55)]);
}

#[test]
fn vv_forward_six_captures_resolution_and_args() {
    let mut log = vec![];
    let mut got: Vec<(u32, u32, u32, f32, f32, u32)> = vec![];
    forward_six(1, 2, 3, 0.5, 0.25, None, &mut || 999, &mut |a, b, c, d, e, l| got.push((a, b, c, d, e, l)), &mut log);
    assert_eq!(got, vec![(1, 2, 3, 0.5, 0.25, 999)]);
}

#[test]
fn vv_collect_binds_only_when_aux_null() {
    use std::cell::Cell;
    let entries = [CollectEntry { count: 1, form_present: true, form_check_ok: true, payload_present: true, extra_present: true, extra_key: 4242 }];
    // Aux present -> no binds; extra key is the per-entry value.
    let mut log = vec![];
    collect_and_spawn(true, 9, &entries, false, &mut || Some(31), &mut |_| 0, &mut log);
    assert!(log.iter().any(|l| l == "extra_apply:4242"));
    assert!(!log.iter().any(|l| l.starts_with("record_bind")));
    // Aux null -> binds run; the value comes from re-querying the aux.
    let calls = Cell::new(0);
    let mut log2 = vec![];
    collect_and_spawn(true, 9, &entries, false, &mut || { let n = calls.get(); calls.set(n + 1); if n == 0 { None } else { Some(64) } }, &mut |a| a + 1, &mut log2);
    assert!(log2.iter().any(|l| l == "record_bind_payload"));
    assert!(log2.iter().any(|l| l == "record_bind_value:65"));
}

#[test]
fn vv_offset_position_uses_full_transforms() {
    // Object rotated +90 degrees about Z at translation (10,0,0); point
    // (0,2,0) -> rotation maps it to (-2,0,0) -> result (8,0,0).
    let rot_z90 = Xform { rotation: [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]], translation: [10.0, 0.0, 0.0] };
    let env = OffsetEnv { root_present: true, root_transform: Xform::identity(), thing_height: Some(2.0), process_present: true, object_from_process: Some(rot_z90), object_from_search: None };
    assert_eq!(offset_position(true, &env, |h| h), [8.0, 0.0, 0.0]);
    // Local space: root translated by (10,0,0) cancels the object translation.
    let env2 = OffsetEnv { root_present: true, root_transform: Xform { rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], translation: [10.0, 0.0, 0.0] }, thing_height: Some(2.0), process_present: true, object_from_process: Some(rot_z90), object_from_search: None };
    assert_eq!(offset_position(false, &env2, |h| h), [-2.0, 0.0, 0.0]);
}
