use crate::vv101_a0000::m12::*;

#[test]
fn t_save_a6ba0() {
    let mut ptrs = [10, 20, 30, 40, 50, 60, 70];
    let mut log = vec![];
    let r = save_record_a6ba0(true, &mut ptrs, [Some(1), None, Some(3), Some(4), Some(5), Some(6), Some(7)], 0, 99, true, &mut log);
    assert!(r);
    assert_eq!(ptrs, [10, 20, 30, 40, 50, 60, 70]); // all restored
    assert_eq!(log.iter().filter(|l| *l == "data_preprocess").count(), 1);
    assert_eq!(log.iter().filter(|l| *l == "data_postprocess").count(), 1);
    // restore order: 70(0), 74(1), 9C(5), A0(6), 84(2), 88(3), 98(4)
    let restores: Vec<&String> = log.iter().filter(|l| l.starts_with("restore")).collect();
    assert_eq!(restores, ["restore(field0)", "restore(field1)", "restore(field5)", "restore(field6)", "restore(field2)", "restore(field3)", "restore(field4)"]);
    assert!(log.contains(&"save_tag_text(0x314d414e,name,1)".to_string()));
    assert!(log.contains(&"save_tag(0x4d414e56,99)".to_string()));
    // non-empty name -> sub-save; no endian -> no pre/post process
    let mut ptrs = [0; 7];
    let mut log = vec![];
    assert!(!save_record_a6ba0(false, &mut ptrs, [None; 7], 5, 0, false, &mut log));
    assert!(log.contains(&"name_save(0x314d414e,0x324d414e)".to_string()));
    assert!(!log.iter().any(|l| l.contains("process")));
}

#[test]
fn t_strip_arrow_nodes() {
    // no root -> returned as-is
    let mut log = vec![];
    assert_eq!(strip_arrow_nodes(None, false, 0, 10, None, &[], &mut log), None);
    // start == 1 path: single node removal + post call
    let mut log = vec![];
    assert_eq!(strip_arrow_nodes(Some(5), false, 0, 10, Some(8), &[], &mut log), Some(5));
    assert!(log.contains(&"parent_remove_child(arrow)".to_string()));
    assert!(log.contains(&"call_00900500(root)".to_string()));
    // start >= count: nothing happens
    let mut log = vec![];
    strip_arrow_nodes(Some(5), true, 10, 10, None, &[], &mut log);
    assert_eq!(log, ["call_004b2df0(ref,flag)", "extra_query"]);
    // numbered path: nodes at i=3 and i=5 removed, i=4 absent
    let mut log = vec![];
    strip_arrow_nodes(Some(5), true, 3, 6, None, &[Some(1), None, Some(2)], &mut log);
    assert!(log.contains(&"parent_remove_child(Arrow3)".to_string()));
    assert!(!log.contains(&"parent_remove_child(Arrow4)".to_string()));
    assert!(log.contains(&"parent_remove_child(Arrow5)".to_string()));
    assert!(!log.iter().any(|l| l.contains("00900500")));
}

#[test]
fn t_oscillation_value() {
    // no positive amplitude -> exactly 1.0 regardless of the constant
    assert_eq!(oscillation_value(2.0, 0.0, 3.0, 999.0), 1.0);
    assert_eq!(oscillation_value(2.0, -1.0, 3.0, 999.0), 1.0);
    // sin(0.5 * pi/2 * 1) * 2 = sin(pi/4)*2
    let v = oscillation_value(std::f32::consts::FRAC_PI_2, 2.0, 1.0, 0.5);
    assert!((v - std::f32::consts::SQRT_2).abs() < 1e-6);
    // t = 0 -> sin(0) = 0
    assert_eq!(oscillation_value(0.0, 5.0, 3.0, 1.7), 0.0);
}

fn effect_base() -> ActivationEffectSeams {
    ActivationEffectSeams {
        dst_present: true,
        dst_v100: true,
        src_z: 10.0,
        dst_z: 0.0,
        dst_height: 5.0,
        dst_top_offset: 1.0,
        src_v218: false,
        permitted: true,
        has_callback: false,
        dst_is_player: false,
        can_activate: true,
        follow_arg: 0,
        has_settings: false,
        position_from_node: false,
        effect_flags: 0,
        has_f80: false,
        kind: 0,
    }
}

#[test]
fn t_activate_with_effect() {
    // mode: src_z 10 > z = 0+5-1 = 4 -> mode 1
    let mut log = vec![];
    assert!(activate_with_effect(&effect_base(), &mut log));
    assert!(log.contains(&"set_activation_mode(1)".to_string()));
    assert!(log.contains(&"set_activation_mode(-1)".to_string()));
    // not permitted with callback -> false, and nothing after teardown
    let mut log = vec![];
    let s = ActivationEffectSeams { permitted: false, has_callback: true, has_settings: true, ..effect_base() };
    assert!(!activate_with_effect(&s, &mut log));
    assert_eq!(log.last().unwrap(), "set_activation_mode(-1)");
    // player + permitted + settings: special effect path with flag merge
    let mut log = vec![];
    let s = ActivationEffectSeams { dst_is_player: true, has_settings: true, effect_flags: 0x10, position_from_node: true, has_f80: true, kind: 2, ..effect_base() };
    assert!(activate_with_effect(&s, &mut log));
    assert!(log.contains(&"effect_create(flags=0x40000112)".to_string()));
    assert!(log.contains(&"player_transform_apply(effect)".to_string()));
    assert!(log.contains(&"call_006c3bb0(src,true)".to_string()));
    // no dst: only settings/callback/final run
    let mut log = vec![];
    let s = ActivationEffectSeams { dst_present: false, has_callback: true, ..effect_base() };
    assert!(activate_with_effect(&s, &mut log));
    assert_eq!(log, ["callback_v124(src,dst,a,b,c)", "call_0044e120(src,dst)"]);
    // can_activate false -> follow call inside the guarded block
    let mut log = vec![];
    let s = ActivationEffectSeams { can_activate: false, follow_arg: 77, ..effect_base() };
    activate_with_effect(&s, &mut log);
    assert!(log.contains(&"dst_follow(src,77)".to_string()));
}

fn lock_base() -> LockpickSeams {
    LockpickSeams {
        actor_present: true,
        target_is_player: false,
        authorized: true,
        lock_present: false,
        lock_flagged: false,
        has_key: false,
        key_found: false,
        global_busy: false,
        state_present: false,
        level_check_five: false,
        level_other: false,
        has_effect: false,
        source_present: true,
        source_has_node: false,
        kind_is_one: false,
        has_action: false,
        actor_active: false,
        can_activate: true,
        source_flag: false,
        has_unlockable: false,
    }
}

#[test]
fn t_lockpick_activate() {
    let mut log = vec![];
    assert!(!lockpick_activate(&LockpickSeams { actor_present: false, ..lock_base() }, &mut log));
    // player target, kind 1 -> callback dispatch
    let mut log = vec![];
    let s = LockpickSeams { target_is_player: true, kind_is_one: true, ..lock_base() };
    assert!(lockpick_activate(&s, &mut log));
    assert_eq!(log, ["callback_activate(source,actor)"]);
    // locked, player has the key -> unlock path returns true
    let mut log = vec![];
    let s = LockpickSeams { target_is_player: true, lock_present: true, lock_flagged: true, has_key: true, key_found: true, state_present: true, ..lock_base() };
    assert!(lockpick_activate(&s, &mut log));
    assert!(log.contains(&"play_sound(UILockpickingUnlock,0x121)".to_string()));
    assert_eq!(log.last().unwrap(), "global_lockpick_source=0");
    // locked, player without key, level check five -> padlock message, false
    let mut log = vec![];
    let s = LockpickSeams { target_is_player: true, lock_present: true, lock_flagged: true, state_present: true, level_check_five: true, ..lock_base() };
    assert!(!lockpick_activate(&s, &mut log));
    assert!(log.iter().any(|l| l.contains("padlock")));
    // locked, non-player without key -> guarded activation, false
    let mut log = vec![];
    let s = LockpickSeams { lock_present: true, lock_flagged: true, authorized: false, has_unlockable: true, ..lock_base() };
    assert!(!lockpick_activate(&s, &mut log));
    assert!(log.contains(&"actor_activate(actor,0,2,1,0,1)".to_string()));
    // authorized bypasses the lock branch entirely
    let mut log = vec![];
    let s = LockpickSeams { lock_present: true, lock_flagged: true, authorized: true, has_action: true, ..lock_base() };
    assert!(lockpick_activate(&s, &mut log));
    assert!(log.contains(&"source_action(action,0,extra,0,0,actor,0,0,1,0)".to_string()));
    assert!(!log.iter().any(|l| l.contains("inventory_query")));
    // global busy suppresses the no-key branch
    let mut log = vec![];
    let s = LockpickSeams { target_is_player: true, lock_present: true, lock_flagged: true, global_busy: true, ..lock_base() };
    assert!(!lockpick_activate(&s, &mut log));
    assert!(!log.iter().any(|l| l.contains("00619dd0")));
}

#[test]
fn t_select_random_target() {
    // no reference -> nothing
    let s = SelectionSeams { ref_present: false, extra_target: None, parent_cell: None, items: vec![], rng: vec![], previous_index: -1, select_results: vec![] };
    let mut log = vec![];
    assert_eq!(select_random_target(&s, &mut log), (None, None));
    // no target (no extra, exterior cell) -> nothing
    let s = SelectionSeams { ref_present: true, extra_target: None, parent_cell: Some(false), items: vec![Some(1)], rng: vec![0], previous_index: -1, select_results: vec![] };
    let mut log = vec![];
    assert_eq!(select_random_target(&s, &mut log), (None, None));
    // single item, selection succeeds -> returned, index stored
    let s = SelectionSeams { ref_present: true, extra_target: Some(9), parent_cell: None, items: vec![Some(42)], rng: vec![0], previous_index: -1, select_results: vec![(Some(42), false)] };
    let mut log = vec![];
    assert_eq!(select_random_target(&s, &mut log), (Some(42), Some(0)));
    // previous-index match defers: result cleared, loop ends by attempts
    let s = SelectionSeams { ref_present: true, extra_target: Some(9), parent_cell: None, items: vec![Some(42)], rng: vec![0], previous_index: 0, select_results: vec![(Some(42), false)] };
    let mut log = vec![];
    assert_eq!(select_random_target(&s, &mut log), (None, Some(0)));
    // visited re-roll: first roll repeats a visited index
    let s = SelectionSeams {
        ref_present: true,
        extra_target: Some(9),
        parent_cell: None,
        items: vec![Some(10), Some(20)],
        rng: vec![0, 0, 1],
        previous_index: -1,
        select_results: vec![(None, false), (Some(20), false)],
    };
    let mut log = vec![];
    assert_eq!(select_random_target(&s, &mut log), (Some(20), Some(1)));
    assert_eq!(log.iter().filter(|l| l.starts_with("rng_roll")).count(), 3);
}
