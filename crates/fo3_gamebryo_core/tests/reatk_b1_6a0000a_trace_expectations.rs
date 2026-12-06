//! Test expectations derived from the original traces BEFORE implementation.
//! Each expectation states only what the trace computes: order of calls,
//! condition order, iteration counts, assignments and constants.

use fo3_gamebryo_core::reatk_b1_6a0000a::m01::*;
use fo3_gamebryo_core::reatk_b1_6a0000a::m02::*;
use fo3_gamebryo_core::reatk_b1_6a0000a::m03::*;
use fo3_gamebryo_core::reatk_b1_6a0000a::m04::*;
use fo3_gamebryo_core::reatk_b1_6a0000a::m05::*;
use fo3_gamebryo_core::reatk_b1_6a0000a::m06::*;
use fo3_gamebryo_core::reatk_b1_6a0000a::m07::*;
use fo3_gamebryo_core::reatk_b1_6a0000a::m08::*;
use fo3_gamebryo_core::reatk_b1_6a0000a::Events;
use std::cell::RefCell;

// ---------- m01 ----------

#[test]
fn pages_reported_in_batches_of_five_with_commas() {
    // 0x006a0170: batches of 5; ", " appended while more names remain overall.
    let names: Vec<String> = (0..7).map(|i| format!("p{i}")).collect();
    let refs: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let mut out: Vec<String> = Vec::new();
    report_pages(&refs, &mut |s| out.push(s.to_string()));
    assert_eq!(out, vec!["p0, p1, p2, p3, p4, ".to_string(), "p5, p6".to_string()]);
    let mut out2: Vec<String> = Vec::new();
    report_pages(&[], &mut |s| out2.push(s.to_string()));
    assert!(out2.is_empty());
}

#[test]
fn save_entry_writes_key_index_kind_then_patches_length() {
    // 0x006a1280: key (or 0 when no source), index byte, kind, marker=position,
    // nested save, then length patch = position - start.
    let mut w = SaveWriter::default();
    save_entry(&mut w, Some(9), 3, 0x55, &mut |ww| {
        ww.position += 4;
    });
    assert_eq!(
        w.events,
        vec![
            "write_key:9:0".to_string(),
            "write_bytes:3:1".to_string(),
            "write_kind:85".to_string(),
            "patch:4".to_string()
        ]
    );
    let mut w2 = SaveWriter::default();
    save_entry(&mut w2, None, 0, 1, &mut |_ww| {});
    assert_eq!(w2.events[0], "write_key:0:0");
}

#[test]
fn effect_construction_field_order_and_condition_flag() {
    // 0x006a13f0: flag byte block [1,0,0,0], floats from the two getters,
    // condition flag 0x80 only when effect present and conditions non-empty.
    let s = construct_effect(11, 22, 33, true, 7, 40, 50, true);
    assert_eq!(s.field_30, -1);
    assert_eq!(s.flag_bytes, [1, 0, 0, 0]);
    assert_eq!(s.item, 22);
    assert_eq!(s.effect, 33);
    assert_eq!(s.spell_type, 7);
    assert_eq!(s.value_a, 40.0);
    assert_eq!(s.value_b, 50.0);
    assert_eq!(s.caster, 11);
    assert_eq!(s.field_18, 0x80);
    let s2 = construct_effect(11, 22, 33, true, 7, 40, 50, false);
    assert_eq!(s2.field_18, 0);
    let s3 = construct_effect(11, 22, 0, false, 7, 40, 50, true);
    assert_eq!(s3.field_18, 0);
}

#[test]
fn duplicate_effect_scan_and_ignore_override() {
    // 0x006a1520: scan stops at first match; spell-type 7 entries compare via
    // their potion spell against the cast result; ignore clears a found match.
    let effects = vec![
        EffectLink { spell: 5, active: true, spell_type: 1, potion_spell: None },
        EffectLink { spell: 6, active: true, spell_type: 7, potion_spell: Some(99) },
        EffectLink { spell: 7, active: true, spell_type: 1, potion_spell: None },
    ];
    assert!(has_duplicate_effect(false, false, 0, Some(99), true, Some(42), &effects));
    assert!(!has_duplicate_effect(false, false, 0, Some(1234), true, Some(42), &effects));
    // direct spell match
    let e2 = vec![EffectLink { spell: 42, active: true, spell_type: 1, potion_spell: None }];
    assert!(has_duplicate_effect(false, false, 0, None, true, Some(42), &e2));
    // inactive entries are skipped
    let e3 = vec![EffectLink { spell: 42, active: false, spell_type: 1, potion_spell: None }];
    assert!(!has_duplicate_effect(false, false, 0, None, true, Some(42), &e3));
    // ignore (actor value 0x48 > 0) overrides a match
    assert!(!has_duplicate_effect(true, true, 5, None, true, Some(42), &e2));
    // no magic or no target: no scan
    assert!(!has_duplicate_effect(false, false, 0, None, false, Some(42), &e2));
}

#[test]
fn boundary_update_gates_and_pending_clear() {
    // 0x006a1630: needs flag bit7 or trigger; unchanged rounded value returns
    // early; valid + inactive + ready + not blocked clears pending and ready.
    let mut st = BoundaryState {
        current: 10.0,
        flags: 0x80,
        trigger: false,
        source_present: true,
        active: false,
        pending: true,
        ready: true,
        blocked: false,
    };
    let calls = RefCell::new(0);
    boundary_update(&mut st, 0.0, false, 2.0, &mut || {
        *calls.borrow_mut() += 1;
        true
    }, &|v| v.round(), &mut || true, &|| false);
    // no change in evaluated value -> early return, active untouched
    assert!(!st.active);
    assert!(st.pending);
    boundary_update(&mut st, 3.0, false, 2.0, &mut || true, &|v| v.round(), &mut || true, &|| false);
    assert!(st.active);
    assert!(!st.pending);
    assert!(!st.ready);
    // no bit and no trigger: nothing happens, source getter never called
    let mut st2 = BoundaryState { flags: 0, ..st };
    let before = *calls.borrow();
    boundary_update(&mut st2, 3.0, false, 2.0, &mut || {
        *calls.borrow_mut() += 1;
        true
    }, &|v| v.round(), &mut || true, &|| false);
    assert_eq!(*calls.borrow(), before);
}

#[test]
fn record_size_wrapping_and_debug_event() {
    // 0x006a1f70: base 6 when manager check passes, +2 always, per node
    // size + extra(2 when version>=42) + 5; sentinel node ends the walk.
    let nodes = vec![
        ListNode { has_next: true, size: Some(10) },
        ListNode { has_next: true, size: Some(20) },
        ListNode { has_next: false, size: None },
    ];
    let mut ev: Events = Vec::new();
    let total = record_total_size(true, 42, &nodes, None, &mut ev);
    assert_eq!(total, 6 + 2 + (10 + 2 + 5) + (20 + 2 + 5));
    let total2 = record_total_size(false, 41, &nodes, None, &mut ev);
    assert_eq!(total2, 2 + (10 + 0 + 5) + (20 + 0 + 5));
    let dbg = DebugRecord { form_id: 0x1234, tail: 9, describe: "F".into() };
    let mut ev2: Events = Vec::new();
    let t3 = record_total_size(false, 41, &nodes, Some(&dbg), &mut ev2);
    assert_eq!(ev2, vec![format!("debug:{}:4660:9:F", t3)]);
}

// ---------- m02 ----------

#[test]
fn save_list_counts_only_present_items() {
    // 0x006a2690: marker first, save each present item, patch with the count.
    let mut ev: Events = Vec::new();
    save_list(&[Some(1), None, Some(2)], &mut ev);
    assert_eq!(ev, vec!["mark", "save:1", "save:2", "patch:2"]);
}

#[test]
fn load_list_adds_present_items_with_callback() {
    // 0x006a2e20: base load, read count, load each, add present ones.
    let mut ev: Events = Vec::new();
    load_list(3, &[Some(10), None, Some(30)], &mut ev);
    assert_eq!(ev, vec!["base", "add:10", "add:30"]);
}

#[test]
fn name_fallback_rule() {
    // 0x006a3050
    assert_eq!(name_or_default(true, Some("abc".into())), Some("abc".into()));
    assert_eq!(name_or_default(true, None), None);
    assert_eq!(name_or_default(false, Some("abc".into())), None);
}

#[test]
fn effect_update_branches() {
    // 0x006a5c80: base update always; inactive stops; global gate picks the
    // scaled path with clamping to [0,1] and inverted interpolation.
    let mut ev: Events = Vec::new();
    update_effect(false, false, 0, 50.0, 10.0, 20.0, 0.25, 0.75, &mut ev);
    assert_eq!(ev, vec!["get_actor", "base_update"]);
    let mut ev2: Events = Vec::new();
    update_effect(true, false, 0, 50.0, 10.0, 20.0, 0.25, 0.75, &mut ev2);
    assert_eq!(ev2, vec!["get_actor", "base_update", "fallback_update"]);
    let mut ev3: Events = Vec::new();
    // value 150 -> x=1.5 -> clamp z=1 -> inverted 0 -> a + (b-a)*0 = a = 2.0
    update_effect(true, true, 2, 150.0, 2.0, 6.0, 0.25, 0.75, &mut ev3);
    assert_eq!(ev3, vec!["get_actor", "base_update", "slot260:1", "slot224:1:2"]);
    let mut ev4: Events = Vec::new();
    // value -50 -> x=-0.5 -> y=0 -> z=0 -> inverted 1 -> b = 6.0
    update_effect(true, true, 2, -50.0, 2.0, 6.0, 0.25, 0.75, &mut ev4);
    assert_eq!(ev4[3], "slot224:1:6");
}

#[test]
fn amount_tick_accumulates_then_applies() {
    // 0x006a67c0
    let mut amount = 1.5f32;
    let mut ev: Events = Vec::new();
    tick_amount(&mut amount, 0.5, Some(7), &mut ev);
    assert_eq!(amount, 2.0);
    assert_eq!(ev, vec!["apply:7"]);
    let mut ev2: Events = Vec::new();
    tick_amount(&mut amount, 0.25, None, &mut ev2);
    assert_eq!(amount, 2.25);
    assert!(ev2.is_empty());
}

#[test]
fn factories_allocate_initialize_and_tag() {
    // 0x006a7520 / 0x006a8370 / 0x006a8a50: null allocation yields None;
    // otherwise initialize with the three args, set the table tag, return it.
    let mut ev: Events = Vec::new();
    assert!(make_effect(false, 1, 2, 3, 0xAAAA, &mut ev).is_none());
    assert_eq!(ev, vec!["alloc"]);
    let mut ev2: Events = Vec::new();
    let e = make_effect(true, 1, 2, 3, 0xAAAA, &mut ev2).unwrap();
    assert_eq!(e.args, (1, 2, 3));
    assert_eq!(e.table_tag, 0xAAAA);
    assert_eq!(ev2, vec!["alloc", "init:1:2:3", "tag:43690"]);
}

#[test]
fn candidate_flag_requires_both_and_byte() {
    // 0x006a7ce0
    let mut ev: Events = Vec::new();
    assert!(candidate_check(Some(1), 5, &mut ev));
    assert_eq!(ev, vec!["base"]);
    assert!(!candidate_check(Some(0), 5, &mut Events::new()));
    assert!(!candidate_check(None, 5, &mut Events::new()));
    assert!(!candidate_check(Some(1), 0, &mut Events::new()));
}

#[test]
fn load_active_reads_after_base() {
    // 0x006a7d80
    let mut ev: Events = Vec::new();
    let active = load_active(true, &mut ev);
    assert!(active);
    assert_eq!(ev, vec!["base", "read_active"]);
}

#[test]
fn clone_effect_copies_active_and_runs_copy() {
    // 0x006a7db0: initialize order is (third, first, second); the clone takes
    // the source active flag before the table copy runs.
    let src = CloneSource { first: 1, second: 2, third: 3, active: true };
    let mut ev: Events = Vec::new();
    let c = clone_effect(&src, true, 0xBBBB, &mut ev).unwrap();
    assert_eq!(c.args, (3, 1, 2));
    assert!(c.active);
    assert_eq!(ev, vec!["alloc", "init:3:1:2", "tag:48059", "copy"]);
    assert!(clone_effect(&src, false, 0xBBBB, &mut Events::new()).is_none());
}

#[test]
fn register_only_when_absent() {
    // 0x006a8620
    let mut reg = Registry { present: false, events: Vec::new() };
    register_if_absent(Some(9), Some(&mut reg));
    assert_eq!(reg.events, vec!["lookup:9", "register:9:1"]);
    let mut reg2 = Registry { present: true, events: Vec::new() };
    register_if_absent(Some(9), Some(&mut reg2));
    assert_eq!(reg2.events, vec!["lookup:9"]);
    let mut reg3 = Registry { present: false, events: Vec::new() };
    register_if_absent(None, Some(&mut reg3));
    assert!(reg3.events.is_empty());
}

#[test]
fn sound_playback_loop_and_handle_takeover() {
    // 0x006a17d0: no name or mode 4 -> nothing. Looping playback stores the
    // produced handle after stopping the previous one.
    let mut st = SoundState {
        sound_name: Some(77),
        has_ref: true,
        controller_mode: 1,
        actor: Some(5),
        info_flags: 0,
        desc_class: Some(3),
        handle: (9, 1, 2),
        handle_busy: true,
        target: None,
    };
    let mut ev: Events = Vec::new();
    play_sound(&mut st, &mut ev);
    assert_eq!(
        ev,
        vec![
            "barrier",
            "play_actor:5:77:true:274",
            "handle_check",
            "handle_stop_a",
            "handle_stop_b"
        ]
    );
    assert_eq!(st.handle, (100, 3, 4));
    // non-looping: handle untouched
    let mut st2 = SoundState { desc_class: Some(0), ..st };
    st2.handle = (9, 1, 2);
    let mut ev2: Events = Vec::new();
    play_sound(&mut st2, &mut ev2);
    assert_eq!(ev2, vec!["barrier", "play_actor:5:77:false:258"]);
    assert_eq!(st2.handle, (9, 1, 2));
    // no actor: manager path at position
    let mut st3 = SoundState { actor: None, target: Some(8), ..st2 };
    let mut ev3: Events = Vec::new();
    play_sound(&mut st3, &mut ev3);
    assert_eq!(
        ev3,
        vec!["barrier", "play_at:8:77:258", "set_pos:1:2:3", "set_loop:false"]
    );
    // mode 4 suppresses everything after the barrier
    let mut st4 = SoundState { controller_mode: 4, ..st3 };
    let mut ev4: Events = Vec::new();
    play_sound(&mut st4, &mut ev4);
    assert_eq!(ev4, vec!["barrier"]);
}

// ---------- m03 ----------

#[test]
fn size_formula_version_bands() {
    // 0x006aa6f0: base+8, +0x20 at version>=0x30, +6, +4 per node, +4 at >=0x71.
    assert_eq!(form_size(100, 0x2f, 3), 100 + 8 + 6 + 12);
    assert_eq!(form_size(100, 0x30, 3), 100 + 8 + 0x20 + 6 + 12);
    assert_eq!(form_size(100, 0x71, 0), 100 + 8 + 0x20 + 6 + 4);
}

#[test]
fn apply_selected_only_with_target() {
    // 0x006adbd0
    let mut ev: Events = Vec::new();
    assert!(apply_selected(true, 10, 20, &mut ev));
    assert_eq!(ev, vec!["add:10:20:false"]);
    let mut ev2: Events = Vec::new();
    assert!(!apply_selected(false, 10, 20, &mut ev2));
    assert!(ev2.is_empty());
}

#[test]
fn cast_setup_order() {
    // 0x006afe60: set target (only when present), set selected, launch with 0.0.
    let mut ev: Events = Vec::new();
    cast_setup(true, 5, true, 2.5, false, &mut ev);
    assert_eq!(ev, vec!["set_target", "set_selected:5", "launch:0:true:2.5:false"]);
    let mut ev2: Events = Vec::new();
    cast_setup(false, 5, true, 2.5, false, &mut ev2);
    assert_eq!(ev2, vec!["set_selected:5", "launch:0:true:2.5:false"]);
}

#[test]
fn hit_effect_construction_defaults() {
    // 0x006b19d0: duration is FLT_MAX, elapsed 0, finished false, cell copied
    // only when the source object is present.
    let h = construct_hit_effect(Some(0xC0FFEE), 42, 0xDDDD);
    assert_eq!(h.duration, f32::MAX);
    assert_eq!(h.elapsed, 0.0);
    assert!(!h.finished);
    assert_eq!(h.cell, Some(0xC0FFEE));
    assert_eq!(h.effect, 42);
    let h2 = construct_hit_effect(None, 42, 0xDDDD);
    assert_eq!(h2.cell, None);
}

#[test]
fn load_fields_version_gated_tail() {
    // 0x006b1af0: reads field20 (4), field24 (1), field08 (4) only at >=0x72;
    // the two arguments are stored last.
    let mut ev: Events = Vec::new();
    let f = load_anim_fields(0x72, &[0x11111111, 0x7f, 0x22222222], 5, 6, &mut ev);
    assert_eq!(ev, vec!["read:4", "read:1", "read:4"]);
    assert_eq!(f.field_20, 0x11111111);
    assert_eq!(f.field_24, 0x7f);
    assert_eq!(f.field_08, 0x22222222);
    assert_eq!((f.field_18, f.field_1c), (5, 6));
    let mut ev2: Events = Vec::new();
    let f2 = load_anim_fields(0x71, &[1, 2], 5, 6, &mut ev2);
    assert_eq!(ev2, vec!["read:4", "read:1"]);
    assert_eq!(f2.field_08, 0);
}

#[test]
fn light_attachment_teardown_order() {
    // 0x006b21b0: detach via parent first, then registry release.
    let mut ev: Events = Vec::new();
    teardown_light(true, true, 33, &mut ev);
    assert_eq!(ev, vec!["detach:33", "release:33"]);
    let mut ev2: Events = Vec::new();
    teardown_light(false, true, 33, &mut ev2);
    assert_eq!(ev2, vec!["release:33"]);
}

#[test]
fn load_object_registers_when_query_resolves() {
    // 0x006b2790
    let mut ev: Events = Vec::new();
    let o = load_object(Some(Some(64)), &mut ev);
    assert!(o.loaded);
    assert_eq!(o.value, 1000);
    assert_eq!(ev, vec!["base", "read_value", "load_name", "register:64:5:0:0:1:0:0"]);
    let mut ev2: Events = Vec::new();
    load_object(None, &mut ev2);
    assert_eq!(ev2, vec!["base", "read_value", "load_name"]);
}

#[test]
fn model_hit_construction_resolves_object() {
    // 0x006b28e0: base first, refs cleared twice, object from item 0, inactive.
    let mut ev: Events = Vec::new();
    let s = construct_model_hit(0xABC, &mut ev);
    assert_eq!(s.object, 0xABC);
    assert!(!s.active);
    assert!(!s.ready);
    assert_eq!(ev, vec!["base", "get_item:0"]);
}

#[test]
fn timed_model_hit_duration_rule() {
    // 0x006b29b0: negative time uses the default-duration seam.
    let s = construct_timed_hit(9, -1.0, 123.5);
    assert_eq!(s.duration, 123.5);
    assert_eq!(s.context, 9);
    let s2 = construct_timed_hit(9, 2.0, 123.5);
    assert_eq!(s2.duration, 2.0);
}

// ---------- m04 ----------

#[test]
fn hit_tick_gating_and_sequence_stop() {
    // 0x006b2e30: target/get/sub-update gates; sequence window check uses the
    // swapped start/end accessors; playing expires after particle + 2.0.
    let mut st = HitTick {
        target_present: true,
        target_valid: true,
        retained_object: Some(3),
        playing: false,
        time: 1.0,
        particle: 0.0,
    };
    let seq = SeqState { start_field: 1.0, end_field: 5.0, active: true, state: 2 };
    let mut ev: Events = Vec::new();
    assert!(tick_hit(&mut st, 0.1, true, Some(&seq), &mut ev));
    assert_eq!(ev, vec!["sub_update", "update", "find_seq", "stop_seq"]);
    assert!(st.playing);
    assert_eq!(st.particle, 1.0);
    // expired: time > particle + 2
    let mut st2 = HitTick { time: 3.5, particle: 1.0, playing: true, ..st };
    assert!(!tick_hit(&mut st2, 0.1, true, None, &mut Events::new()));
    // gate failure
    let mut st3 = HitTick { target_valid: false, ..st };
    assert!(!tick_hit(&mut st3, 0.1, true, None, &mut Events::new()));
}

#[test]
fn extra_size_follows_info_chain() {
    // 0x006b3110
    assert_eq!(extra_size(10, None, &mut Events::new()), 12);
    let mut ev: Events = Vec::new();
    assert_eq!(extra_size(10, Some(Some(7)), &mut ev), 19);
    assert_eq!(ev, vec!["lookup", "size_of:7"]);
    assert_eq!(extra_size(10, Some(None), &mut Events::new()), 12);
}

#[test]
fn save_fields_version_bands() {
    // 0x006b3a30: base, ref A, ref B, field 9c, then 88 at >=0x48, 84 at >=0x64.
    let f = SaveFields { field_9c: 90, field_88: 88, field_84: 84 };
    let mut ev: Events = Vec::new();
    save_fields(&f, 5, 0x47, &mut ev);
    assert_eq!(ev, vec!["base:5", "write:1001:4", "write:1002:4", "write:90:4"]);
    let mut ev2: Events = Vec::new();
    save_fields(&f, 5, 0x64, &mut ev2);
    assert_eq!(
        ev2,
        vec!["base:5", "write:1001:4", "write:1002:4", "write:90:4", "write:88:4", "write:84:4"]
    );
}

#[test]
fn load_fields_mirror_bands() {
    // 0x006b3ad0
    let mut vals = vec![11, 22, 33, 44, 55].into_iter();
    let mut ev: Events = Vec::new();
    let f = load_fields(1, 2, 0x64, &mut || vals.next().unwrap(), &mut ev);
    assert_eq!(ev, vec!["base:1:2", "read:4", "read:4", "read:4", "read:4", "read:4"]);
    assert_eq!((f.field_8c, f.field_90, f.field_9c, f.field_88, f.field_84), (11, 22, 33, 44, 55));
    let mut vals2 = vec![11, 22, 33].into_iter();
    let f2 = load_fields(1, 2, 0x47, &mut || vals2.next().unwrap(), &mut Events::new());
    assert_eq!((f2.field_88, f2.field_84), (0, 0));
}

#[test]
fn refresh_refs_sequence_and_selector_fallback() {
    // 0x006b3b70
    let mut st = RefState { field_8c: Some(1), field_90: Some(2), field_94: 0, field_98: 0 };
    let mut ev: Events = Vec::new();
    refresh_refs(&mut st, 3, 4, &mut ev);
    assert_eq!(
        ev,
        vec![
            "resolve_a:1",
            "resolve_b:2",
            "entry:2:0",
            "get:0",
            "slot:0",
            "base:3:4",
            "notify_a:501",
            "notify_b:501:0:0:0"
        ]
    );
    assert_eq!((st.field_94, st.field_98), (700, 800));
    let mut st2 = RefState { field_8c: None, field_90: Some(2), field_94: 0, field_98: 0 };
    let mut ev2: Events = Vec::new();
    refresh_refs(&mut st2, 3, 4, &mut ev2);
    assert_eq!(ev2.last().unwrap(), "select_self");
}

#[test]
fn forward_through_base_slot() {
    // 0x006b4240
    assert_eq!(forward_value(21, &|v| v * 2), 42);
}

#[test]
fn array_append_returns_grown_index() {
    // 0x006b5880
    let mut a: Vec<Option<i64>> = vec![Some(1)];
    let idx = array_append(&mut a, 99, &mut Events::new());
    assert_eq!(idx, 1);
    assert_eq!(a, vec![Some(1), Some(99)]);
}

#[test]
fn array_destroy_releases_then_optional_free() {
    // 0x006b5930 / 0x006b5990
    let mut st = ArrayState { data: Some(5), size: 3, reserved: 8 };
    let mut ev: Events = Vec::new();
    destroy_array(&mut st, 0, 0x1111, &mut ev);
    assert_eq!(ev, vec!["tag:4369", "release:5:3", "free_data:5"]);
    assert_eq!((st.data, st.size, st.reserved), (None, 0, 0));
    let mut st2 = ArrayState { data: None, size: 0, reserved: 0 };
    let mut ev2: Events = Vec::new();
    destroy_array(&mut st2, 1, 0x2222, &mut ev2);
    assert_eq!(ev2, vec!["tag:8738", "free_self"]);
}
