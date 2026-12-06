//! Test expectations (part 2: modules m05..m08), derived from the traces
//! before implementation.

use fo3_gamebryo_core::reatk_b1_6a0000a::m05::*;
use fo3_gamebryo_core::reatk_b1_6a0000a::m06::*;
use fo3_gamebryo_core::reatk_b1_6a0000a::m07::*;
use fo3_gamebryo_core::reatk_b1_6a0000a::m08::*;
use fo3_gamebryo_core::reatk_b1_6a0000a::m09::*;
use fo3_gamebryo_core::reatk_b1_6a0000a::Events;

// ---------- m05 ----------

#[test]
fn shader_effect_player_flag_and_duration() {
    // 0x006b5c50: player = target is the player AND its state exists AND the
    // state flags bit0 is clear; the state getter is called twice in that
    // case (short-circuit: once when the first result is absent).
    let calls = std::cell::Cell::new(0);
    let get_state = || {
        calls.set(calls.get() + 1);
        Some(0u8)
    };
    let fx = construct_shader_effect(true, -2.0, 88.0, Some(7), &[], &get_state, &mut Events::new());
    assert!(fx.player);
    assert_eq!(calls.get(), 2);
    assert_eq!(fx.duration, 88.0); // negative time -> default seam
    assert_eq!(fx.value_60, 1.0);
    assert_eq!(fx.value_64, 1.0);
    let calls2 = std::cell::Cell::new(0);
    let none_state = || {
        calls2.set(calls2.get() + 1);
        None
    };
    let fx2 = construct_shader_effect(true, 3.0, 88.0, Some(7), &[], &none_state, &mut Events::new());
    assert!(!fx2.player);
    assert_eq!(calls2.get(), 1);
    assert_eq!(fx2.duration, 3.0);
    let fx3 = construct_shader_effect(false, 3.0, 88.0, Some(7), &[], &get_state, &mut Events::new());
    assert!(!fx3.player);
}

#[test]
fn shader_effect_notifies_owner_list_until_sentinel() {
    // 0x006b5c50 tail: walk the shader owner's list, notify each entry id,
    // stop at the sentinel node (no next and no data).
    let get_state = || None;
    let nodes = vec![
        ShaderNode { has_next: true, id: Some(11) },
        ShaderNode { has_next: true, id: Some(22) },
        ShaderNode { has_next: false, id: None },
    ];
    let mut ev: Events = Vec::new();
    construct_shader_effect(false, 1.0, 9.0, Some(7), &nodes, &get_state, &mut ev);
    assert_eq!(ev, vec!["base", "notify:11:0:1:0:0:0", "notify:22:0:1:0:0:0"]);
}

#[test]
fn derived_getter_validity() {
    // 0x006b6c70 / 0x006b6c90
    assert_eq!(derived_or_none(true), Some(()));
    assert_eq!(derived_or_none(false), None);
    assert_eq!(pick_full_or_mc(true, 100, 200), 100);
    assert_eq!(pick_full_or_mc(false, 100, 200), 200);
}

#[test]
fn list_search_predicates() {
    // 0x006b6d00: id match, enabled unless any, and not blocked.
    let items = vec![
        SearchItem { id: 1, enabled: false, blocked: false },
        SearchItem { id: 2, enabled: true, blocked: true },
        SearchItem { id: 3, enabled: true, blocked: false },
    ];
    assert!(find_in_list(&items, 3, false));
    assert!(!find_in_list(&items, 1, false));
    assert!(find_in_list(&items, 1, true));
    assert!(!find_in_list(&items, 2, true));
    assert!(!find_in_list(&items, 9, true));
}

#[test]
fn uniqueness_count_excludes_self() {
    // 0x006b6d50: excluded blocked -> false immediately; otherwise unique
    // means zero other active, unblocked, same-key entries.
    let entries = vec![
        UniqueItem { key: 5, active: true, blocked: false },
        UniqueItem { key: 5, active: false, blocked: false },
        UniqueItem { key: 6, active: true, blocked: false },
    ];
    assert!(is_unique(5, false, &entries, 0));
    assert!(!is_unique(5, false, &entries, 1));
    assert!(!is_unique(5, true, &entries, 0));
    assert!(is_unique(7, false, &entries, 0));
}

#[test]
fn value_search_flag_gate() {
    // 0x006b6dc0
    let items = vec![
        ValueItem { value: 5, flag: false },
        ValueItem { value: 6, flag: true },
    ];
    assert!(!find_value(&items, 5, false));
    assert!(find_value(&items, 5, true));
    assert!(find_value(&items, 6, false));
}

#[test]
fn menu_search_stops_at_empty_node() {
    // 0x006b6e10
    let nodes = vec![
        MenuNode { has_next: true, id: Some(1) },
        MenuNode { has_next: false, id: None },
        MenuNode { has_next: false, id: Some(3) },
    ];
    assert!(menu_find(&nodes, 1));
    assert!(!menu_find(&nodes, 3));
}

#[test]
fn notify_matching_filters() {
    // 0x006b7070: skip inactive, category must match, filter (when given)
    // must match, owner must match; sentinel stops the walk.
    let items = vec![
        NotifyItem { id: 1, inactive: false, category: 7, owner: 9, filter: 3 },
        NotifyItem { id: 2, inactive: true, category: 7, owner: 9, filter: 3 },
        NotifyItem { id: 3, inactive: false, category: 8, owner: 9, filter: 3 },
        NotifyItem { id: 4, inactive: false, category: 7, owner: 8, filter: 3 },
    ];
    let mut nodes: Vec<NotifyNode> = items.iter().map(|it| NotifyNode { has_next: true, item: Some(it) }).collect();
    nodes.push(NotifyNode { has_next: false, item: None });
    let mut ev: Events = Vec::new();
    notify_matching(&nodes, 9, 7, Some(3), &mut ev);
    assert_eq!(ev, vec!["notify:1:1"]);
    let mut ev2: Events = Vec::new();
    notify_matching(&nodes, 9, 7, None, &mut ev2);
    assert_eq!(ev2, vec!["notify:1:1"]);
}

#[test]
fn notify_by_owner_only() {
    // 0x006b71f0: no filter -> nothing at all.
    let items = vec![
        NotifyItem { id: 1, inactive: false, category: 0, owner: 9, filter: 0 },
        NotifyItem { id: 2, inactive: false, category: 0, owner: 8, filter: 0 },
    ];
    let mut nodes: Vec<NotifyNode> = items.iter().map(|it| NotifyNode { has_next: true, item: Some(it) }).collect();
    nodes.push(NotifyNode { has_next: false, item: None });
    let mut ev: Events = Vec::new();
    notify_by_owner(&nodes, None, 4, &mut ev);
    assert!(ev.is_empty());
    notify_by_owner(&nodes, Some(9), 4, &mut ev);
    assert_eq!(ev, vec!["notify:1:4"]);
}

// ---------- m06 ----------

#[test]
fn clear_first_match_zeroes_value() {
    // 0x006b7330: matches target rule (0 = any) and form rule (form key must
    // NOT compare equal); first match has its value zeroed and stops.
    let mut items = vec![
        ClearItem { removed: false, kind: 1, target: 5, key: 10, value: 3.0 },
        ClearItem { removed: false, kind: 1, target: 5, key: 20, value: 4.0 },
    ];
    let mut nodes: Vec<ClearNode> = Vec::new();
    nodes.push(ClearNode { has_next: true, item: 0 });
    nodes.push(ClearNode { has_next: true, item: 1 });
    nodes.push(ClearNode { has_next: false, item: usize::MAX });
    let eq = |a: i64, b: i64| a == b;
    assert!(clear_first_match(&mut items, &nodes, 1, 5, Some(10), &eq));
    // form key 10 equals item 0's key -> match rule rejects it; item 1 wins
    assert_eq!(items[0].value, 3.0);
    assert_eq!(items[1].value, 0.0);
    let mut items2 = vec![ClearItem { removed: false, kind: 1, target: 5, key: 10, value: 3.0 }];
    let nodes2 = vec![
        ClearNode { has_next: true, item: 0 },
        ClearNode { has_next: false, item: usize::MAX },
    ];
    assert!(clear_first_match(&mut items2, &nodes2, 1, 0, None, &eq));
    assert_eq!(items2[0].value, 0.0);
}

#[test]
fn tick_all_flag_or_field() {
    // 0x006b7520: tick when (flags bit7) or the extra field is non-zero.
    let items = vec![
        TickItem { id: 1, flags: 0x80, extra: 0 },
        TickItem { id: 2, flags: 0, extra: 9 },
        TickItem { id: 3, flags: 0, extra: 0 },
        TickItem { id: 4, flags: 0x8000, extra: 0 },
    ];
    let mut ev: Events = Vec::new();
    tick_all(&items, &mut ev);
    assert_eq!(ev, vec!["tick:1:0:1", "tick:2:0:1"]);
}

#[test]
fn type_search_rules() {
    // 0x006b7560: object type must be 10, filter gate, enabled gate.
    let entries = vec![
        TypeEntry { object_type: Some(9), filter: 1, enabled: true },
        TypeEntry { object_type: Some(10), filter: 2, enabled: false },
        TypeEntry { object_type: Some(10), filter: 1, enabled: true },
    ];
    assert!(search_by_type(&entries, Some(1), false));
    assert!(!search_by_type(&entries, Some(2), false));
    assert!(search_by_type(&entries, Some(2), true));
    assert!(search_by_type(&entries, None, false));
}

#[test]
fn drain_list_emits_frees_then_clears() {
    // 0x006b7a20
    let nodes = vec![
        DrainNode { has_next: true, data: Some([1, 2, 3]) },
        DrainNode { has_next: true, data: None },
        DrainNode { has_next: true, data: Some([4, 5, 6]) },
        DrainNode { has_next: false, data: None },
    ];
    let mut ev: Events = Vec::new();
    drain_list(&nodes, &mut ev);
    assert_eq!(ev, vec!["emit:1:2:3", "free", "emit:4:5:6", "free", "clear_list"]);
}

#[test]
fn notify_by_type_stays_until_item_changes() {
    // 0x006b8530: on a match the node does NOT advance; the notify seam is
    // expected to change the item (here: disable it), then the walk moves on.
    let mut items = vec![
        TypeNotifyItem { id: 1, disabled: false, spell_type: Some(7), context: 3, flags: 0 },
        TypeNotifyItem { id: 2, disabled: false, spell_type: Some(7), context: 3, flags: 0 },
        TypeNotifyItem { id: 3, disabled: false, spell_type: Some(8), context: 3, flags: 0 },
    ];
    let nodes = vec![
        TypeNotifyNode { has_next: true, item: 0 },
        TypeNotifyNode { has_next: true, item: 1 },
        TypeNotifyNode { has_next: true, item: 2 },
        TypeNotifyNode { has_next: false, item: usize::MAX },
    ];
    let mut ev: Events = Vec::new();
    notify_by_type(&mut items, &nodes, 7, Some(3), &mut |it, ev2| {
        ev2.push(format!("notify:{}", it.id));
        it.disabled = true;
    }, &mut ev);
    assert_eq!(ev, vec!["notify:1", "notify:2"]);
    assert_eq!(items[0].flags, 0x8000_0000);
    assert_eq!(items[1].flags, 0x8000_0000);
    assert_eq!(items[2].flags, 0);
}

#[test]
fn door_or_container_classification() {
    // 0x006b8ee0
    assert!(is_door_or_container(Some(FormKind::Door)));
    assert!(is_door_or_container(Some(FormKind::Container)));
    assert!(!is_door_or_container(Some(FormKind::Other)));
    assert!(!is_door_or_container(None));
}

#[test]
fn reanimate_construction_defaults() {
    // 0x006b91e0: base first, zeroed fields, origin point, identity quaternion.
    let mut ev: Events = Vec::new();
    let r = construct_reanimate(1, 2, 3, 0xEEEE, &mut ev);
    assert_eq!(ev, vec!["base:1:2:3"]);
    assert_eq!((r.field_48, r.field_4c), (0, 0));
    assert_eq!(r.field_50, 0.0);
    assert_eq!(r.point, [0.0, 0.0, 0.0]);
    assert_eq!(r.quat, [1.0, 0.0, 0.0, 0.0]);
    assert_eq!(r.table_tag, 0xEEEE);
}

// ---------- m07 ----------

#[test]
fn save_anim_version_window() {
    // 0x006ba030: below 0x2a no write happens and state becomes 1, so the
    // apply runs; at >=0x2a the state is written (2 bytes) first.
    let mut ev: Events = Vec::new();
    save_anim(0x29, true, 7, &mut ev);
    assert_eq!(ev, vec!["base", "apply"]);
    let mut ev2: Events = Vec::new();
    save_anim(0x2a, true, 7, &mut ev2);
    assert_eq!(ev2, vec!["base", "write_state:7:2", "apply"]);
    let mut ev3: Events = Vec::new();
    save_anim(0x2a, true, 0, &mut ev3);
    assert_eq!(ev3, vec!["base", "write_state:0:2"]);
    let mut ev4: Events = Vec::new();
    save_anim(0x2a, false, 7, &mut ev4);
    assert_eq!(ev4, vec!["base", "write_state:0:2"]);
}

#[test]
fn forward_update_child_gate() {
    // 0x006ba140
    let mut ev: Events = Vec::new();
    forward_update(9, true, &mut ev);
    assert_eq!(ev, vec!["base:9", "child_update"]);
    let mut ev2: Events = Vec::new();
    forward_update(9, false, &mut ev2);
    assert_eq!(ev2, vec!["base:9"]);
}

#[test]
fn script_effect_destroy_order() {
    // 0x006ba260: tag set, script destroyed (dtor then free), base cleanup last.
    let mut ev: Events = Vec::new();
    destroy_script_effect(true, 0x1234, &mut ev);
    assert_eq!(ev, vec!["tag:4660", "script_dtor", "script_free", "base_cleanup"]);
    let mut ev2: Events = Vec::new();
    destroy_script_effect(false, 0x1234, &mut ev2);
    assert_eq!(ev2, vec!["tag:4660", "base_cleanup"]);
}

#[test]
fn apply_value_routing() {
    // 0x006ba5e0: id 0x49 is excluded; kind 4 uses direct; otherwise the
    // config flag picks first vs second.
    let mut ev: Events = Vec::new();
    apply_value(true, 0x49, 1, 2.0, true, &mut ev);
    assert!(ev.is_empty());
    apply_value(true, 5, 4, 2.0, true, &mut ev);
    apply_value(true, 5, 1, 2.0, true, &mut ev);
    apply_value(true, 5, 1, 2.0, false, &mut ev);
    assert_eq!(ev, vec!["direct:5:2", "first:5:2:0", "second:5:2:0"]);
    let mut ev2: Events = Vec::new();
    apply_value(false, 5, 4, 2.0, true, &mut ev2);
    assert!(ev2.is_empty());
}

#[test]
fn small_tick_scaling_gate() {
    // 0x006ba6a0: config bit1 set suppresses; progress>0 or kind==4 required;
    // amount is scaled by speed before applying.
    let mut ev: Events = Vec::new();
    small_tick(2.0, 3.0, 0.5, 1, 0, Some(9), &mut ev);
    assert_eq!(ev, vec!["tick:2", "apply:9:6"]);
    let mut ev2: Events = Vec::new();
    small_tick(2.0, 3.0, 0.0, 1, 0, Some(9), &mut ev2);
    assert_eq!(ev2, vec!["tick:2"]);
    let mut ev3: Events = Vec::new();
    small_tick(2.0, 3.0, 0.0, 4, 0, Some(9), &mut ev3);
    assert_eq!(ev3, vec!["tick:2", "apply:9:6"]);
    let mut ev4: Events = Vec::new();
    small_tick(2.0, 3.0, 0.5, 1, 0b10, Some(9), &mut ev4);
    assert_eq!(ev4, vec!["tick:2"]);
}

#[test]
fn process_trigger_branches() {
    // 0x006ba7d0: idle process path queries first; busy path sets the flag;
    // the actor is cleared afterwards; an active toggle is switched off last.
    let mut st = TriggerState {
        actor: Some(ActorProc { process_state: Some(0), query_result: false }),
        source_value: Some(4),
        active: true,
        has_toggle: true,
    };
    let mut ev: Events = Vec::new();
    trigger_process(&mut st, &mut ev);
    assert_eq!(
        ev,
        vec!["query:0", "apply_zero", "process_run", "penalty:4:1", "toggle_off"]
    );
    assert_eq!(st.actor, None);
    assert!(!st.active);
    let mut st2 = TriggerState {
        actor: Some(ActorProc { process_state: Some(0), query_result: true }),
        source_value: Some(4),
        active: false,
        has_toggle: false,
    };
    let mut ev2: Events = Vec::new();
    trigger_process(&mut st2, &mut ev2);
    assert_eq!(ev2, vec!["query:0", "process_run", "penalty:4:1"]);
    let mut st3 = TriggerState {
        actor: Some(ActorProc { process_state: None, query_result: false }),
        source_value: Some(4),
        active: false,
        has_toggle: false,
    };
    let mut ev3: Events = Vec::new();
    trigger_process(&mut st3, &mut ev3);
    assert_eq!(ev3, vec!["penalty:4:1", "set_flag:1"]);
}

#[test]
fn saved_form_resolution() {
    // 0x006ba9d0: zero id does nothing; unresolved id fires the immediate event.
    let mut st = SavedForm { form_id: 0 };
    let mut ev: Events = Vec::new();
    resolve_saved_form(&mut st, 9, &mut |_id| Some(55), &mut ev);
    assert_eq!(ev, vec!["base:9"]);
    let mut st2 = SavedForm { form_id: 77 };
    let mut ev2: Events = Vec::new();
    resolve_saved_form(&mut st2, 9, &mut |_id| Some(55), &mut ev2);
    assert_eq!(st2.form_id, 55);
    assert_eq!(ev2, vec!["base:9"]);
    let mut st3 = SavedForm { form_id: 77 };
    let mut ev3: Events = Vec::new();
    resolve_saved_form(&mut st3, 9, &mut |_id| None, &mut ev3);
    assert_eq!(st3.form_id, 0);
    assert_eq!(ev3, vec!["base:9", "immediate:true"]);
}

#[test]
fn load_fields2_version_gate() {
    // 0x006bb780: first read lands in field58 via the local; fields 50/54 only
    // at version >= 0x40.
    let mut vals = vec![111, 222, 333].into_iter();
    let mut ev: Events = Vec::new();
    let f = load_fields2(0x40, &mut || vals.next().unwrap(), &mut ev);
    assert_eq!(ev, vec!["base", "read:4", "read:4", "read:4"]);
    assert_eq!((f.field_58, f.field_50, f.field_54), (111, 222, 333));
    let mut vals2 = vec![111].into_iter();
    let f2 = load_fields2(0x3f, &mut || vals2.next().unwrap(), &mut Events::new());
    assert_eq!((f2.field_50, f2.field_54), (0, 0));
}

// ---------- m08 ----------

#[test]
fn adjust_value_ranges_and_flag() {
    // 0x006bc860: flag bit7 returns the value; type in [5,45] and value<=0
    // consults the parent member query; negative sum refunds the difference.
    let mut calls = 0;
    let mut ty = || {
        calls += 1;
        10u32
    };
    let r = adjust_value(-3.0, 0, &mut ty, Some(5.0));
    assert_eq!(r, -3.0); // sum = 2.0 >= 0
    let r2 = adjust_value(-3.0, 0, &mut || 10, Some(1.0));
    assert_eq!(r2, -1.0); // sum = -2.0 -> value - sum = -1.0
    let r3 = adjust_value(-3.0, 0x80, &mut || 10, Some(1.0));
    assert_eq!(r3, -3.0);
    let r4 = adjust_value(-3.0, 0, &mut || 46, Some(1.0));
    assert_eq!(r4, -3.0);
    let r5 = adjust_value(3.0, 0, &mut || 10, Some(1.0));
    assert_eq!(r5, 3.0);
}

#[test]
fn owner_update_paths() {
    // 0x006bcc80: main gate applies the adjusted amount; kind 54 + second
    // flag runs the process update and the player refresh; finish always runs.
    let mut st = OwnerUpdate {
        amount: 4.0,
        mode: 2,
        kind: 54,
        enabled: false,
        def_first: false,
        def_second: true,
        context_count: 0,
        actor: Some(ActorUp { process: true, values16: 5.0, is_player: true }),
        target: None,
    };
    let mut ev: Events = Vec::new();
    owner_update(&mut st, &mut ev);
    assert_eq!(
        ev,
        vec!["adjust:4", "apply:4:-1", "process_update:4", "player_refresh", "finish"]
    );
    // gate closed (mode 1, count nonzero): only finish
    let mut st2 = OwnerUpdate { mode: 1, kind: 1, context_count: 3, def_second: false, ..st.clone() };
    let mut ev2: Events = Vec::new();
    owner_update(&mut st2, &mut ev2);
    assert_eq!(ev2, vec!["finish"]);
    // kind 7 with low value stat pulls the other target in
    let mut st3 = OwnerUpdate {
        amount: -2.0,
        kind: 7,
        def_second: false,
        actor: Some(ActorUp { process: false, values16: 0.5, is_player: false }),
        target: Some(12),
        ..st.clone()
    };
    let mut ev3: Events = Vec::new();
    owner_update(&mut st3, &mut ev3);
    assert_eq!(ev3, vec!["adjust:-2", "apply:-2:-1", "apply_other:12:0", "finish"]);
}

#[test]
fn apply_to_target_routing() {
    // 0x006bd020: ready+active+enabled uses slot 232 and returns; enabled
    // uses slot 230; otherwise combat/event side effects precede slot 234.
    let base = TargetState {
        ready: true,
        combat: false,
        combat_blocked: false,
    };
    let mut ctx = ApplyCtx {
        mode: 4,
        flag7: false,
        data_enabled: true,
        marker: 1,
        marker_check: true,
        other: Some((8, true)),
        target_id: 7,
        default_kind: 3,
        player: 1,
        manager: 2,
    };
    let mut ev: Events = Vec::new();
    apply_to_target(Some(&base), 2.0, -1, &ctx, &mut ev);
    assert_eq!(ev, vec!["slot232:3:2"]);
    ctx.data_enabled = true;
    let not_ready = TargetState { ready: false, ..base };
    let mut ev2: Events = Vec::new();
    apply_to_target(Some(&not_ready), 2.0, -1, &ctx, &mut ev2);
    assert_eq!(ev2, vec!["slot230:3:2:8"]);
    ctx.data_enabled = false;
    let mut ev3: Events = Vec::new();
    apply_to_target(Some(&not_ready), -5.0, 16, &ctx, &mut ev3);
    assert_eq!(ev3, vec!["slot234:16:-5:8", "event:4460:5"]);
    let with_combat = TargetState { ready: false, combat: true, combat_blocked: false };
    let mut ev4: Events = Vec::new();
    apply_to_target(Some(&with_combat), -5.0, 16, &ctx, &mut ev4);
    assert_eq!(ev4, vec!["combat:1:5", "slot234:16:-5:8", "event:4460:5"]);
    // self-target suppresses the combat branch
    let mut ctx2 = ApplyCtx { other: None, ..ctx };
    let mut ev5: Events = Vec::new();
    apply_to_target(Some(&with_combat), -5.0, 16, &ctx2, &mut ev5);
    assert_eq!(ev5, vec!["slot234:16:-5:0", "event:4460:5"]);
    let mut ev6: Events = Vec::new();
    apply_to_target(None, -5.0, 16, &ctx, &mut ev6);
    assert!(ev6.is_empty());
}

#[test]
fn refresh_effect_version_window() {
    // 0x006bd1e0: only versions 0x5f..0x62 run the body; direct uses the
    // negated amount, modify uses the amount, id queried twice.
    let mut ev: Events = Vec::new();
    refresh_effect(0x5e, true, true, true, true, 2.0, Some(6), &mut ev);
    assert_eq!(ev, vec!["base"]);
    let mut ev2: Events = Vec::new();
    refresh_effect(0x60, true, true, true, true, 2.0, Some(6), &mut ev2);
    assert_eq!(ev2, vec!["base", "id", "direct:-2", "id", "modify:2:6"]);
    let mut ev3: Events = Vec::new();
    refresh_effect(0x62, true, true, true, true, 2.0, Some(6), &mut ev3);
    assert_eq!(ev3, vec!["base"]);
}

#[test]
fn sound_range_box_check() {
    // 0x006bd800: per-axis box with max = attenuation * 100.
    assert!(sound_in_range(Some(2), Some([0.0, 0.0, 0.0]), [150.0, 0.0, 0.0]));
    assert!(!sound_in_range(Some(2), Some([0.0, 0.0, 0.0]), [250.0, 0.0, 0.0]));
    assert!(!sound_in_range(None, Some([0.0, 0.0, 0.0]), [0.0, 0.0, 0.0]));
    assert!(!sound_in_range(Some(2), None, [0.0, 0.0, 0.0]));
}

#[test]
fn music_start_rules() {
    // 0x006bdcd0: same track while playing -> false; missing default -> false;
    // null track recurses into the default; empty path uses mode 3.
    let default_track = Track { id: 9, path_len: 5, path: "a.mp3".into(), resolved: "r/a.mp3".into() };
    let mut st = MusicState { current: None, playing: false, active: 0 };
    let mut ev: Events = Vec::new();
    assert!(start_music(&mut st, Some(&default_track), &|| Some(default_track.clone()), &mut ev));
    assert_eq!(st.current, Some(9));
    assert_eq!(st.active, 1);
    assert_eq!(ev, vec!["stream:0:r/a.mp3:0"]);
    // same track while playing
    st.playing = true;
    let mut ev2: Events = Vec::new();
    assert!(!start_music(&mut st, Some(&default_track), &|| Some(default_track.clone()), &mut ev2));
    assert!(ev2.is_empty());
    // null track -> default recursion
    let mut st2 = MusicState { current: None, playing: false, active: 0 };
    let mut ev3: Events = Vec::new();
    assert!(start_music(&mut st2, None, &|| Some(default_track.clone()), &mut ev3));
    assert_eq!(st2.current, Some(9));
    // empty path
    let empty = Track { id: 4, path_len: 0, path: String::new(), resolved: String::new() };
    let mut st3 = MusicState { current: None, playing: false, active: 0 };
    let mut ev4: Events = Vec::new();
    assert!(start_music(&mut st3, Some(&empty), &|| Some(default_track.clone()), &mut ev4));
    assert_eq!(ev4, vec!["stream:3:none:0"]);
    // no default available
    let mut st4 = MusicState { current: None, playing: false, active: 0 };
    assert!(!start_music(&mut st4, Some(&empty), &|| None, &mut Events::new()));
}

#[test]
fn type_name_lookup() {
    // 0x006be890: type other than 5 clears the destination and fails; type 5
    // succeeds even when the lookup finds nothing.
    let mut dest = Some("x".to_string());
    assert!(!name_for_type(&mut dest, 4, &mut Events::new()));
    assert_eq!(dest, Some(String::new()));
    let mut dest2 = Some(String::new());
    let mut ev: Events = Vec::new();
    assert!(name_for_type(&mut dest2, 5, &mut ev));
    assert_eq!(ev, vec!["lookup:10", "set_global", "copy_name"]);
    assert_eq!(dest2, Some("resolved-name".to_string()));
    let mut dest3: Option<String> = None;
    assert!(!name_for_type(&mut dest3, 5, &mut Events::new()));
}

#[test]
fn audio_poll_flag_semantics() {
    // 0x006be910: bit value 2 gates the call; the flag cleared at the end is
    // bit value 4; an early return (zero counter / no object) keeps the flags.
    let mut g = AudioGlobals::default();
    g.flags = 2;
    g.counter = 3;
    g.object_present = true;
    let mut ev: Events = Vec::new();
    poll_audio(&mut g, &mut ev);
    assert_eq!(ev, vec!["method"]);
    assert_eq!(g.flags, 2); // bit2 (value 4) was not set; bit1 stays
    let mut g2 = AudioGlobals { flags: 6, counter: 0, ..Default::default() };
    poll_audio(&mut g2, &mut Events::new());
    assert_eq!(g2.flags, 6);
    let mut g3 = AudioGlobals { flags: 4, counter: 0, ..Default::default() };
    poll_audio(&mut g3, &mut Events::new());
    assert_eq!(g3.flags, 0);
}

#[test]
fn volume_curve_and_output_gate() {
    // 0x006be9e0: clamp, override seam, square, log10 scale; output only when
    // flag bit0 and an output exists; quiet levels send -10000.
    let mut g = AudioGlobals { flags: 1, output_present: true, settings_gain: 1.0, ..Default::default() };
    let mut ev: Events = Vec::new();
    set_volume(&mut g, 0.5, false, 10000.0, &mut ev);
    // level .5 -> squared .25 -> log10(.25)*10000 = -6020.59.. -> -6020
    assert_eq!(ev, vec!["set_level:-6020"]);
    assert_eq!(g.current_level, 0.5);
    let mut g2 = AudioGlobals { flags: 1, output_present: true, settings_gain: 1.0, ..Default::default() };
    let mut ev2: Events = Vec::new();
    set_volume(&mut g2, 0.05, false, 10000.0, &mut ev2);
    assert_eq!(ev2, vec!["set_level:-10000"]); // squared .0025 < .01
    let mut g3 = AudioGlobals { flags: 0, output_present: true, ..Default::default() };
    let mut ev3: Events = Vec::new();
    set_volume(&mut g3, 0.5, true, 10000.0, &mut ev3);
    assert!(ev3.is_empty());
    assert_eq!(g3.saved_level, 0.5);
}

#[test]
fn playback_tick_sequence() {
    // 0x006bebf0: gates first; clock advance consumes the pending time;
    // state >= 0 sets flag bit value 2; code 8/9 override the level; the
    // trailing volume call is skipped when bits 8 and 0x10 are both set.
    let mut g = AudioGlobals {
        flags: 1,
        clock_present: true,
        player_present: true,
        pending_time: 1.5,
        player_state: 0,
        code: 0,
        ..Default::default()
    };
    let mut ev: Events = Vec::new();
    playback_tick(&mut g, true, 10000.0, &mut ev);
    assert_eq!(ev, vec!["advance:1.5", "volume"]);
    assert_eq!(g.pending_time, 0.0);
    assert_eq!(g.flags & 2, 2);
    let mut g2 = AudioGlobals { flags: 0, ..g };
    let mut ev2: Events = Vec::new();
    playback_tick(&mut g2, true, 10000.0, &mut ev2);
    assert!(ev2.is_empty());
    let mut g3 = AudioGlobals {
        flags: 1 | 4 | 8 | 0x10,
        clock_present: true,
        player_present: true,
        player_state: -1,
        ..Default::default()
    };
    let mut ev3: Events = Vec::new();
    playback_tick(&mut g3, true, 10000.0, &mut ev3);
    assert_eq!(ev3, vec!["player_update"]);
}
