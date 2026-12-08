use fo3_script::reatk_6e_b1c2::m01::*;
use fo3_script::reatk_6e_b1c2::m02::*;
use fo3_script::reatk_6e_b1c2::m03::*;
use fo3_script::reatk_6e_b1c2::m04::*;
use fo3_script::reatk_6e_b1c2::m05::*;
use fo3_script::reatk_6e_b1c2::m06::*;
use fo3_script::reatk_6e_b1c2::m07::*;
use fo3_script::reatk_6e_b1c2::m08::*;

#[test]
fn geometry_fallback_order() {
    assert_eq!(geometry_fallback(Some(7), Some(9), || 11), 7);
    assert_eq!(geometry_fallback(None, Some(9), || 11), 9);
    assert_eq!(geometry_fallback(None, None, || 11), 11);
}

#[test]
fn set_value_then_refresh() {
    let mut log = Vec::new();
    set_value_and_refresh(true, 5, &mut log);
    assert_eq!(log, vec!["set:5", "refresh"]);
    let mut log = Vec::new();
    set_value_and_refresh(false, 5, &mut log);
    assert!(log.is_empty());
}

#[test]
fn actor_value_branches() {
    // found and av-0x20 > 0xd -> value
    assert_eq!(actor_value_compute(0x40, 3.0, true, 8.0, 0, false, false, || (false, 0.0)), 8.0);
    // is_a and bit12 -> base
    assert_eq!(actor_value_compute(0, 3.0, false, 8.0, 1 << 12, true, false, || (false, 0.0)), 3.0);
    // no bits 11/7 and not is_b -> base
    assert_eq!(actor_value_compute(0, 3.0, false, 8.0, 0, false, false, || (false, 0.0)), 3.0);
    // else arm: fallback fails -> base (replaced by value when found and in range)
    assert_eq!(actor_value_compute(0x25, 3.0, true, 8.0, 1 << 11, false, false, || (false, 0.0)), 8.0);
    // else arm: fallback produces, bit6 set -> out + base
    assert_eq!(actor_value_compute(0, 3.0, false, 8.0, (1 << 11) | (1 << 6), false, false, || (true, 10.0)), 13.0);
}

#[test]
fn publish_variants() {
    let mut s = PublishState { value: 0.0, flags: 0 };
    assert_eq!(read_and_publish(2.5, Some(&mut s)), 2.5);
    assert_eq!((s.value, s.flags), (2.5, 0x1000));
    let mut t = DerivedTarget { field: 0.0, flags: 0 };
    assert_eq!(derived_publish(1.5, Some(&mut t)), 1.5);
    assert_eq!((t.field, t.flags), (1.5, 0x2000));
}

#[test]
fn process_value_branches() {
    let s = ProcessValueSeams { f_a: 1.0, f_b: 2.0, f_c: 3.0, f_d: 4.0, f_e: 5.0, f_process_arg: 6.0, f_plain_44c: 7.0, f_process_arg2: 8.0, f_plain_448: 9.0 };
    assert_eq!(process_value_select(true, false, 0x200 | 0x800, false, false, false, &s), 1.0);
    assert_eq!(process_value_select(true, false, 0x2000, false, false, false, &s), 2.0);
    assert_eq!(process_value_select(true, false, 0, false, false, false, &s), 5.0);
    assert_eq!(process_value_select(false, false, 0, true, false, true, &s), 7.0); // no process -> plain seam
    assert_eq!(process_value_select(true, true, 0, true, false, true, &s), 6.0); // process + flag2c -> process seam
    assert_eq!(process_value_select(false, false, 0, false, false, false, &s), 9.0);
}

#[test]
fn action_dispatch_paths() {
    let mut log = Vec::new();
    action_dispatch(0, true, true, 2, false, true, Some(3), 0, false, &mut log);
    assert_eq!(log, vec!["set_action:2"]); // high-level early path: exactly one call
    let mut log = Vec::new();
    action_dispatch(4, true, true, 7, false, true, None, 0x8b, true, &mut log);
    assert_eq!(log, vec!["set_action:7"]); // else-if early path
    let mut log = Vec::new();
    action_dispatch(0, true, true, 3, false, true, None, 0x8b, true, &mut log);
    assert_eq!(log, vec!["reset_group2", "reset_group2_first", "set_action:3"]);
}

#[test]
fn small_getters() {
    assert_eq!(indexed_value(false, Some(4)), -100);
    assert_eq!(indexed_value(true, None), -100);
    assert_eq!(indexed_value(true, Some(4)), 4);
    assert_eq!(actor_value_or_zero(None), 0.0);
    assert_eq!(context_value(Some(1.25)), 1.25);
    assert_eq!(held_item_field(None), 0);
    assert_eq!(record_flag(false, Some(3)), 0);
    assert_eq!(record_flag(true, None), 0);
    assert_eq!(record_flag(true, Some(3)), 3);
    assert!(state_gate(1, Some(20)));
    assert!(!state_gate(4, Some(1)));
    assert!(!state_gate(1, Some(21)));
    assert!(!state_gate(1, None));
}

#[test]
fn restricted_cases() {
    let mut log = Vec::new();
    let s = RestrictedSeams { is_self_player: true, inner_kind: 0, faction_result: None };
    assert!(!restricted_check(Some(0x16), false, &s, &mut log));
    assert_eq!(log, vec!["inner_action"]);
    let s = RestrictedSeams { is_self_player: false, inner_kind: 1, faction_result: Some(true) };
    let mut log = Vec::new();
    assert!(restricted_check(Some(0x16), false, &s, &mut log));
    assert!(!restricted_check(Some(5), true, &s, &mut log));
    assert!(restricted_check(Some(10), false, &s, &mut log));
    assert!(restricted_check(Some(0x13), false, &s, &mut log));
    assert!(restricted_check(Some(7), false, &s, &mut log));
    assert!(!restricted_check(None, false, &s, &mut log));
}

#[test]
fn shadow_pass_cases() {
    let mut st = ShadowPass { gate: true, word: 9, bit11: false, settings_bit1: None, shadow_flag: false, current_stage: 16 };
    let mut log = Vec::new();
    shadow_stage_pass(&mut st, &mut log);
    assert_eq!(log, vec!["word=1", "shadow_render", "word_restore:9"]);
    assert!(!st.shadow_flag); // restored
    let mut st = ShadowPass { gate: false, word: 0, bit11: false, settings_bit1: None, shadow_flag: false, current_stage: 14 };
    let mut log = Vec::new();
    shadow_stage_pass(&mut st, &mut log);
    assert_eq!(log, vec!["stage_off:15", "stage_on:15", "stage_off:16", "stage_on:16"]);
}

#[test]
fn startup_slot_loop() {
    let s = StartupSeams { has_reset_source: false, reset_flag: false, has_a3c0: false, concurrent: false, count_gt1: false, has_scene: false, has_ef94: false, skip: false, has_active: false, has_argument: false, scene_resource: 0, scene_retained: 0 };
    let mut log = Vec::new();
    let mut scene_state = (0, 0);
    startup_sequence(&s, &mut scene_state, &mut log);
    assert_eq!(log.iter().filter(|e| e.starts_with("stage_off:")).count(), 18); // 16 slots + slot 21 + slot 22 branch
    assert_eq!(log[0], "stage_off:1");
    assert_eq!(log[log.len() - 1], "finalize");
}

#[test]
fn pixel_and_bmp() {
    assert_eq!(swap_rb_groups(&[10, 20, 30, 99, 1, 2, 3, 88]), vec![30, 20, 10, 3, 2, 1]);
    // 2x2, stride 1-byte pixels modelled with stride=1: rows reversed
    let px = vec![0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110];
    let rows = bmp_rows(&px, 2, 2, 3);
    assert_eq!(rows.len(), 12);
    assert_eq!(&rows[0..3], &[80, 70, 60]);
    let h = bmp_header_fields(2, 2);
    assert_eq!(h, (0x4d42, 2 * 2 * 3 + 0x36, 0x36, 0x28, 24, 12));
}

#[test]
fn render_flag_words() {
    assert_eq!(render_flags(1, 0, 1, 0, true, 2), 0x10 | 1 | 4 | 0x20);
    assert_eq!(render_flags(1, 1, 1, 1, true, 1), 0x10 | 1 | 2 | 4 | 8);
    assert_eq!(extra_bits(true, true), 10);
    assert_eq!(extra_bits(false, false), 0);
}

#[test]
fn refresh_loops() {
    let mut log = Vec::new();
    owner_refresh(true, false, &mut log);
    assert_eq!(log.len(), 1 + 1 + 73 + 13);
    let mut log = Vec::new();
    owner_refresh(false, true, &mut log);
    assert_eq!(log, vec!["table_update"]);
}

#[test]
fn package_and_dispose() {
    let s = PackageSeams { has_process: false, process_data: None, process_data_test: false, extras_data: None, optional_descriptor: None, count: 70000, flags: (true, false, true, false) };
    let mut log = Vec::new();
    package_install(&s, &mut log);
    assert!(log.is_empty());
    let s = PackageSeams { has_process: true, process_data: None, process_data_test: false, extras_data: Some(1), optional_descriptor: None, count: 70000, flags: (true, false, true, false) };
    let mut log = Vec::new();
    package_install(&s, &mut log);
    assert!(log.contains(&"attach_data".to_string()));
    assert!(log.contains(&format!("details_counts:{}", 70000u32 as u16)));
    let d = DisposeSeams { identity_match: false, bit100: false, flag_bit6: false, owner_chain: [None, None], global_flag: false, checker_bit: None, list_size: 0, list_capacity: 0, list_grow_by: 0 };
    let mut log = Vec::new();
    object_dispose(&d, &mut log);
    assert_eq!(log, vec!["lock_acquire", "destroy", "lock_release"]);
    let d = DisposeSeams { identity_match: true, bit100: true, flag_bit6: true, owner_chain: [Some(true), Some(true)], global_flag: true, checker_bit: None, list_size: 4, list_capacity: 4, list_grow_by: 2 };
    let mut log = Vec::new();
    object_dispose(&d, &mut log);
    assert!(log.contains(&"list_grow:6".to_string()));
    assert!(log.contains(&"list_append:4".to_string()));
}

#[test]
fn activate_cases() {
    let s = ActivateSeams { manager_result: false, target_count: Some(1), table_valid: true, form_type: 42, suppressed: Some(true) };
    let mut log = Vec::new();
    activate_dispatch(&s, 7, &mut log);
    assert_eq!(log, vec!["target_activate", "member_call", "arg_call:7", "first_form:false"]);
    let s = ActivateSeams { manager_result: true, target_count: None, table_valid: false, form_type: 0, suppressed: None };
    let mut log = Vec::new();
    activate_dispatch(&s, 0, &mut log);
    assert_eq!(log, vec!["member_call", "arg_call:0"]);
}
