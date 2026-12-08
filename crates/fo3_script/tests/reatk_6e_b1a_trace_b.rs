use fo3_script::reatk_6e_b1a::m05::*;
use fo3_script::reatk_6e_b1a::m06::*;
use fo3_script::reatk_6e_b1a::m07::*;
use fo3_script::reatk_6e_b1a::m08::*;
use fo3_script::reatk_6e_b1a::Log;

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

// ---------- m05 ----------

#[test]
fn manager_value_paths() {
    let mut log: Log = vec![];
    // VV-143: the caller passes the enclosing-record token (object - 0x9C);
    // the target seam must receive exactly that token as its third argument.
    let r = manager_value(5, 844, true, 33, &mut log, &mut |f, v, t| (f as i32 + v + t as i32) as f32, &mut |_| 0);
    assert_eq!(r, 882.0);
    assert_eq!(log, strings(&["manager_fields(first=33,third=844)", "manager_target(33,5,third)->882"]));
    let mut log: Log = vec![];
    let r = manager_value(5, 1000, false, 33, &mut log, &mut |_, _, _| 0.0, &mut |v| v * 2);
    assert_eq!(r, 10.0);
    assert_eq!(log, strings(&["fallback_virt0(5)->10"]));
}

#[test]
fn set_and_notify_order() {
    let mut log: Log = vec![];
    set_and_notify(7, 1.5, &mut log);
    assert_eq!(log, strings(&["member_af30(7,1.5)", "notify(0x400000)"]));
}

#[test]
fn actor_predicate_paths() {
    let st = ActorPred { flag140: 1, has_process: false, has_base: true };
    let mut log: Log = vec![];
    assert!(actor_predicate(&st, &mut log, &mut || None, &mut || 0, &mut || false, &mut || false, &mut || false));
    // package kind 0x12 + faction + base a8a0 false -> call faction, return false
    let st = ActorPred { flag140: 0, has_process: true, has_base: true };
    let mut log: Log = vec![];
    let r = actor_predicate(&st, &mut log, &mut || Some(Package { kind: 0x12, flags: 0 }), &mut || 9, &mut || false, &mut || true, &mut || false);
    assert!(!r);
    assert_eq!(log, strings(&["get_package()", "get_faction()->9", "base_a8a0()->false", "faction_995e0(9)"]));
    // no package, check218 true, package on second fetch with flag 18
    let mut calls = 0;
    let mut log: Log = vec![];
    let r = actor_predicate(&st, &mut log, &mut || { calls += 1; if calls == 1 { None } else { Some(Package { kind: 0x30, flags: 1 << 18 }) } }, &mut || 0, &mut || false, &mut || false, &mut || true);
    assert!(r);
    // no package, check218 false -> base a880
    let mut log: Log = vec![];
    let r = actor_predicate(&st, &mut log, &mut || None, &mut || 0, &mut || false, &mut || true, &mut || false);
    assert!(r);
}

#[test]
fn clear_two_flags_cases() {
    let mut c = FlagChain { mid_present: true, target_flags: Some(0xFFFF) };
    clear_two_flags(&mut c);
    assert_eq!(c.target_flags, Some(0xCFFF));
    let mut c = FlagChain { mid_present: false, target_flags: Some(0xFFFF) };
    clear_two_flags(&mut c);
    assert_eq!(c.target_flags, Some(0xFFFF));
}

#[test]
fn set_child_value_cases() {
    let mut c = ValueChain { link_present: true, child: Some((0.0, 0)) };
    set_child_value(&mut c, 3.5);
    assert_eq!(c.child, Some((3.5, 0x2000)));
    let mut c = ValueChain { link_present: false, child: Some((0.0, 0)) };
    set_child_value(&mut c, 3.5);
    assert_eq!(c.child, Some((0.0, 0)));
}

#[test]
fn ratio_or_one_cases() {
    let mut log: Log = vec![];
    assert_eq!(ratio_or_one(&mut log, &mut |_| 4, &mut |_| 10.0), 2.5);
    let mut log: Log = vec![];
    assert_eq!(ratio_or_one(&mut log, &mut |_| 0, &mut |_| 10.0), 1.0);
    assert_eq!(log, strings(&["holder_count(0x16)->0"]));
}

#[test]
fn copy_vector_identity() {
    assert_eq!(copy_vector([1.0, 2.0, 3.0]), [1.0, 2.0, 3.0]);
}

#[test]
fn condition_value_paths() {
    let mut st = ConditionState { process: Some(ProcessCond { level: 1, cached_present: true }), cached: Some((0.0, 0)) };
    let mut log: Log = vec![];
    let r = condition_value(&mut st, &mut log, &mut || Some(EntryCond { form: 7, condition_raw: 50.0 }), &mut |_, _| None, &mut |f, c| f as f32 + c);
    assert_eq!(r, 7.5);
    assert_eq!(st.cached, Some((7.5, 8)));
    assert_eq!(log, strings(&["process_entry()", "combine(form=7,cond=0.5)->7.5", "cached_store(7.5,flags|=8)"]));
    // inventory path deletes the entry
    let mut st = ConditionState { process: None, cached: None };
    let mut log: Log = vec![];
    let r = condition_value(&mut st, &mut log, &mut || None, &mut |_, _| Some(EntryCond { form: 3, condition_raw: 100.0 }), &mut |f, c| f as f32 * c);
    assert_eq!(r, 3.0);
    assert_eq!(log, strings(&["inventory_entry(5,0)", "entry_delete()", "combine(form=3,cond=1)->3"]));
}

// ---------- m06 ----------

#[test]
fn set_flag_notify_cases() {
    let mut st = FlagNotify { link_present: true, child_flags: Some(0) };
    let mut log: Log = vec![];
    set_flag_notify(true, &mut st, &mut log);
    assert_eq!(st.child_flags, Some(0x1000_0000));
    assert_eq!(log, strings(&["member_b530(true)", "notify(0x80000000)"]));
    set_flag_notify(false, &mut st, &mut log);
    assert_eq!(st.child_flags, Some(0));
}

#[test]
fn pickup_sound_cases() {
    let obj = SoundObj { form_type: 0x28, is_sounds: false, pickup: None, putdown: None, c8_sound: None };
    assert_eq!(pickup_sound_name(Some(&obj), true, false, &mut || 0), Some("UIItemGunsBigUp".into()));
    assert_eq!(pickup_sound_name(Some(&obj), false, false, &mut || 3), Some("UIItemMeleeDown".into()));
    assert_eq!(pickup_sound_name(Some(&obj), true, false, &mut || 1), Some("UIItemGenericUp".into()));
    let obj2 = SoundObj { form_type: 0x2f, is_sounds: false, pickup: None, putdown: None, c8_sound: None };
    assert_eq!(pickup_sound_name(Some(&obj2), true, true, &mut || 0), None);
    let obj3 = SoundObj { form_type: 0x10, is_sounds: true, pickup: Some("Pick".into()), putdown: None, c8_sound: None };
    assert_eq!(pickup_sound_name(Some(&obj3), true, false, &mut || 0), Some("Pick".into()));
    assert_eq!(pickup_sound_name(None, true, false, &mut || 0), None);
}

#[test]
fn settle_owner_paths() {
    let mut out = 0;
    let mut log: Log = vec![];
    let r = settle_owner(10, 20, &mut out, &mut log, &mut || Some(30), &mut || 40);
    assert_eq!(r, 40);
    assert_eq!(out, 30);
    assert_eq!(log, strings(&[
        "list_add(form=20,actor=10)", "actor_mark(10,0x80000000)", "list_entry()",
        "form_actor()->40", "form_actor()->40", "container_dispatch(40)",
    ]));
    let mut out = 0;
    let mut log: Log = vec![];
    let r = settle_owner(10, 20, &mut out, &mut log, &mut || None, &mut || 40);
    assert_eq!(r, 10);
    assert_eq!(out, 0);
}

#[test]
fn set_extra_value_paths() {
    let mut log: Log = vec![];
    let mut calls = 0;
    set_extra_value(3, -1, &mut log, &mut || { calls += 1; if calls == 1 { None } else { Some(8) } });
    assert_eq!(log, strings(&["mark_changed(0x80000000)", "list_get()", "list_create()", "list_get()", "entry_set(8,3,-1)"]));
    let mut log: Log = vec![];
    set_extra_value(3, -1, &mut log, &mut || None);
    assert_eq!(log, strings(&["mark_changed(0x80000000)", "list_get()", "list_create()", "list_get()"]));
}

#[test]
fn fetch_and_dispatch_store() {
    let mut st = FetchStore { node_present: true, target: Some((0.0, 0)) };
    let mut log: Log = vec![];
    assert_eq!(fetch_and_store(&mut st, &mut log, &mut || 2.5), 2.5);
    assert_eq!(st.target, Some((2.5, 0x10)));
    let mut st = DispatchStore { parent_present: true, target: Some((0.0, 0)) };
    let mut log: Log = vec![];
    assert_eq!(dispatch_store(&mut st, &mut log, &mut |i| { assert_eq!(i, 15); 4.0 }), 4.0);
    assert_eq!(st.target, Some((4.0, 0x80)));
}

#[test]
fn flags_predicate_cases() {
    let mut log: Log = vec![];
    assert!(!flags_predicate(&mut log, &mut || 0));
    assert!(flags_predicate(&mut log, &mut || 0x100));
    assert!(flags_predicate(&mut log, &mut || 0x40));
    assert!(!flags_predicate(&mut log, &mut || 0x0203));
}

#[test]
fn cached_owner_value_paths() {
    let st = CachedOwner { has_field: true, is_player: false };
    let mut log: Log = vec![];
    let r = cached_owner_value(&st, &mut log, &mut || 0, &mut |_| {}, &mut || 0, &mut || 12, &mut || 0, &mut |_, _| 0, &mut |o, _, _| o + 1);
    assert_eq!(r, 13);
    assert_eq!(log, strings(&["field_get()->0", "self_owner()->12", "get_holder()->0", "global_lookup(12,0xdcb25c,1)->13", "field_set(13)"]));
    let mut log: Log = vec![];
    let r = cached_owner_value(&st, &mut log, &mut || 5, &mut |_| {}, &mut || 0, &mut || 0, &mut || 0, &mut |_, _| 0, &mut |_, _, _| 0);
    assert_eq!(r, 5);
    let st2 = CachedOwner { has_field: false, is_player: false };
    let mut log: Log = vec![];
    assert_eq!(cached_owner_value(&st2, &mut log, &mut || 5, &mut |_| {}, &mut || 0, &mut || 0, &mut || 0, &mut |_, _| 0, &mut |_, _, _| 0), 0);
}

// ---------- m07 ----------

#[test]
fn dispatch_variants() {
    let mut log: Log = vec![];
    assert_eq!(dispatch_child_or_table(Some(1), &mut log, &mut || 10, &mut || 20), 10);
    let mut log: Log = vec![];
    assert_eq!(dispatch_child_or_table(Some(0), &mut log, &mut || 10, &mut || 20), 20);
    let mut log: Log = vec![];
    assert_eq!(dispatch_child_or_table_b(None, &mut log, &mut || 10, &mut || 20), 20);
    let mut log: Log = vec![];
    assert_eq!(dispatch_child_or_table_c(Some(2), &mut log, &mut || 10, &mut || 20), 10);
}

#[test]
fn forward_or_virtual_cases() {
    let mut log: Log = vec![];
    forward_or_virtual(Some(3), &mut log);
    assert_eq!(log, strings(&["owner_forward(sub)"]));
    let mut log: Log = vec![];
    forward_or_virtual(Some(0), &mut log);
    assert_eq!(log, strings(&["sub_virtual10()"]));
    let mut log: Log = vec![];
    forward_or_virtual(None, &mut log);
    assert_eq!(log, strings(&["sub_virtual10()"]));
}

#[test]
fn context_or_cache_cases() {
    let mut log: Log = vec![];
    assert_eq!(context_or_cache(Some(5), &mut log, &mut || 1, &mut || 2), 1);
    let mut log: Log = vec![];
    assert_eq!(context_or_cache(Some(0), &mut log, &mut || 1, &mut || 2), 2);
    let mut log: Log = vec![];
    assert_eq!(context_or_cache(None, &mut log, &mut || 1, &mut || 2), 2);
}

#[test]
fn process_or_values_cases() {
    let mut log: Log = vec![];
    assert_eq!(process_or_values(Some(true), &mut log, &mut || 1.5, &mut || 2.5), 1.5);
    let mut log: Log = vec![];
    assert_eq!(process_or_values(Some(false), &mut log, &mut || 1.5, &mut || 2.5), 2.5);
}

#[test]
fn process_value_or_sub_cases() {
    let mut log: Log = vec![];
    let r = process_value_or_sub(Some(ProcVal { flags: 1 << 11, inner: 42 }), &mut log, &mut || Some(ProcVal { flags: 1 << 11, inner: 42 }), &mut || 7);
    assert_eq!(r, 42);
    let mut log: Log = vec![];
    let r = process_value_or_sub(Some(ProcVal { flags: 0, inner: 42 }), &mut log, &mut || Some(ProcVal { flags: 0, inner: 42 }), &mut || 7);
    assert_eq!(r, 7);
    // volatile re-read yields nothing -> 0
    let mut log: Log = vec![];
    let r = process_value_or_sub(Some(ProcVal { flags: 0, inner: 42 }), &mut log, &mut || None, &mut || 7);
    assert_eq!(r, 0);
}

#[test]
fn find_amount_cases() {
    let list = vec![Some((5, 100)), None, Some((9, 200))];
    assert_eq!(find_amount(&list, 100), 5.0);
    assert_eq!(find_amount(&list, 200), 0.0);
    assert_eq!(find_amount(&[], 1), 0.0);
}

// ---------- m08 ----------

#[test]
fn can_act_paths() {
    let st = CanAct { has_process: true, state: 0, is_player: false };
    let mut log: Log = vec![];
    assert!(!can_act(&st, &mut log, &mut || false, &mut |_| false, &mut || 12, &mut || false, &mut || false, &mut || false));
    let mut log: Log = vec![];
    assert!(can_act(&st, &mut log, &mut || false, &mut |_| false, &mut || 7, &mut || false, &mut || false, &mut || false));
    let st2 = CanAct { has_process: false, state: 5, is_player: false };
    let mut log: Log = vec![];
    assert!(!can_act(&st2, &mut log, &mut || false, &mut |_| false, &mut || 0, &mut || false, &mut || false, &mut || false));
}

#[test]
fn scaled_value_cases() {
    let st = ScaledValue { has_ref: true, ref_field: 3 };
    let mut log: Log = vec![];
    assert_eq!(scaled_value(1, &st, 2.0, &mut log, &mut || 1.5, &mut || 9.0, &mut || 9.0), 3.0);
    let mut log: Log = vec![];
    assert_eq!(scaled_value(0, &st, 2.0, &mut log, &mut || 1.5, &mut || 9.0, &mut || 4.0), 8.0);
    let st2 = ScaledValue { has_ref: true, ref_field: 0 };
    let mut log: Log = vec![];
    assert_eq!(scaled_value(1, &st2, 1.0, &mut log, &mut || 1.5, &mut || 6.0, &mut || 9.0), 6.0);
}

#[test]
fn rotated_point_cases() {
    let st = RotPoint { has_process: true, rot_z: 0.0, tls_owner: false, tls_node: 0, loaded_node: 5 };
    let mut pt = [1.0, 2.0, 3.0];
    let mut log: Log = vec![];
    let r = rotated_point(&mut pt, &st, &mut log, &mut || true, &mut || 6, &mut |_| true, &mut || false, &mut || Some(9), &mut |_| (0.0, 1.0));
    assert!(r);
    assert_eq!(pt, [1.0, 2.0, 3.0]);
    assert_eq!(log, strings(&["transform_point(node=5,flag=false)", "extra_flags(9)|=0x1000"]));
    let st2 = RotPoint { has_process: false, rot_z: 0.0, tls_owner: false, tls_node: 0, loaded_node: 5 };
    let mut pt = [1.0, 2.0, 3.0];
    let mut log: Log = vec![];
    assert!(!rotated_point(&mut pt, &st2, &mut log, &mut || true, &mut || 0, &mut |_| true, &mut || true, &mut || None, &mut |_| (0.0, 1.0)));
}

#[test]
fn accumulate_scale_cases() {
    let st = AccumScale { kind_is_nine: true, has_helper: true, helper_field: 2 };
    let mut log: Log = vec![];
    let r = accumulate_scale(2.0, &st, &mut log, &mut || 3.0, &mut || 9.0, &mut |v, nine| if nine { v + 1.0 } else { v }, &mut || true, &mut || 0.5);
    // v = (3+1)*2 = 8; w = 0.5*2 = 1; total 9
    assert_eq!(r, 9.0);
    assert_eq!(log.last().unwrap(), "store_6120(0x10,9)");
}

#[test]
fn state_transition_to_two() {
    let mut st = Transition { state: 0, has_process: true, process_field28: 0, tls_owner: false, tls_node: 0, holder_node: 8 };
    let mut log: Log = vec![];
    state_transition(2, &mut st, false, &mut log, &mut || None, None, &mut || true, &mut || 5, &mut || 6, &mut || 3);
    assert_eq!(st.state, 2);
    assert_eq!(log, strings(&[
        "extra_flagged()", "controller_df740()", "get_anim()->5", "anim_reset(1,1)", "extra_entry()->6", "entry_c030(self)",
        "extra_read(locals)", "locals_0140()", "locals_03b0()", "extra_write(locals)", "renderer_f630(node=8,0,0)",
        "sit_state()->3", "process_fd20(self,0)", "set_flag(0x400)", "state_fb820()",
    ]));
}

#[test]
fn state_transition_remap_to_six_then_zero() {
    let mut st = Transition { state: 1, has_process: false, process_field28: 0, tls_owner: false, tls_node: 0, holder_node: 0 };
    let mut log: Log = vec![];
    // global flag + flagged(bit1 set) + new=1 -> 6; check5830 false -> 0
    state_transition(1, &mut st, true, &mut log, &mut || Some(0b10), None, &mut || false, &mut || 0, &mut || 0, &mut || 0);
    assert_eq!(st.state, 0);
    assert_eq!(log, strings(&["extra_flagged()", "extra_flagged()", "check5830()->false", "set_flag(0x400)"]));
}

#[test]
fn delayed_action_paths() {
    let mut st = Delayed { state: 4, has_process: true, process_field28: 0, timer: 0.0, delay: 0.0, is_player: false, mode: 0 };
    let mut log: Log = vec![];
    delayed_action(true, true, &mut st, &mut log, &mut |_| false, &mut || false, &mut || false, &mut || 0.0, &mut || 0.0, &mut || 0.0, &mut || 0.0, 1000.0, &mut || false);
    assert!(log.is_empty());
    // timer gate: delay < timer and timer - setting < delay -> early return
    let mut st = Delayed { state: 0, has_process: true, process_field28: 0, timer: 10.0, delay: 8.0, is_player: false, mode: 0 };
    let mut log: Log = vec![];
    delayed_action(true, false, &mut st, &mut log, &mut |_| false, &mut || false, &mut || false, &mut || 3.0, &mut || 0.0, &mut || 0.0, &mut || 0.0, 1000.0, &mut || false);
    assert_eq!(log, strings(&["setting_main()->3"]));
    assert_eq!(st.timer, 10.0);
    // full path for the player
    let mut st = Delayed { state: 0, has_process: true, process_field28: 0, timer: 0.0, delay: 2.0, is_player: true, mode: 0 };
    let mut log: Log = vec![];
    delayed_action(true, true, &mut st, &mut log, &mut |_| false, &mut || false, &mut || false, &mut || 5.0, &mut || 7.0, &mut || 0.25, &mut || 1.5, 1000.0, &mut || false);
    assert_eq!(st.timer, 7.0);
    assert_eq!(log, strings(&["setting_main()->5", "sound_2700(dec0(7,0))", "input_9c50(1.5,1.5,250,0,0,0,false)", "manager_cbc0(self,0,2,2,0,0)"]));
}

#[test]
fn height_within_cases() {
    let st = HeightCheck { tls_owner: false, tls_node: 0, holder_node: 4 };
    let mut log: Log = vec![];
    assert!(height_within(10.0, &st, &mut log, &mut || true, &mut |_| Some([0.0, 0.0, 5.0]), &mut || [0.0, 0.0, 1.0]));
    let mut log: Log = vec![];
    assert!(!height_within(3.0, &st, &mut log, &mut || true, &mut |_| Some([0.0, 0.0, 5.0]), &mut || [0.0, 0.0, 1.0]));
    let mut log: Log = vec![];
    assert!(height_within(0.0, &st, &mut log, &mut || false, &mut |_| None, &mut || [0.0; 3]));
}
