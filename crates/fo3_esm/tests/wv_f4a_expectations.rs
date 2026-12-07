// ---- tests (scratch) ----
mod section_0 {
use fo3_esm::wv_f4a_g1::*;
use fo3_esm::wv_f4a_g2::*;
use fo3_esm::wv_f4a_g2b::*;
use std::cell::Cell;

#[test]
fn flag_getters() {
    assert_eq!(flag_bit30(0x4000_0000), 1);
    assert_eq!(flag_bit30(0x8000_0000), 0);
    assert_eq!(flag_bit30(0xFFFF_FFFF), 1);
    assert!(flag_byte64_bit1(2));
    assert!(!flag_byte64_bit1(1));
    assert!(flag_byte64_bit2(4));
    assert!(!flag_byte64_bit2(2));
    assert_eq!(flag_word08_bit28(0x1000_0000), 1);
    assert_eq!(flag_word08_bit28(0), 0);
    assert_eq!(flag_word08_bit13(0x2000), 1);
    assert!(flag_byte84_bit2(0b100));
    assert!(!flag_byte84_bit2(0b1000));
    assert!(flag_byte84_bit3(0b1000));
    assert!(flag_byte84_bit4(0b1_0000));
}

#[test]
fn flag_setter_and_payload() {
    let mut b = 0u8;
    set_byte84_bit3(&mut b, true);
    assert_eq!(b, 8);
    let mut b = 0xFFu8;
    set_byte84_bit3(&mut b, false);
    assert_eq!(b, 0xF7);
    let mut p = PayloadBlock { payload: [7; 0x2c] };
    clear_payload(&mut p);
    assert_eq!(p.payload, [0; 0x2c]);
}

#[test]
fn text_and_global_seams() {
    let mut sink = TextSink::default();
    assign_text(&mut sink, "abc");
    assert_eq!(sink.assigned, vec![("abc".to_string(), 0)]);
    let mut g = GlobalEvents::default();
    destroy_global_object(&mut g);
    assert_eq!(g.destroyed, vec!["global_object"]);
}

#[test]
fn blend_flag5_path() {
    let mut this = BlendValue { flag5: 1, ..Default::default() };
    let src = BlendSource { kind: 4, current: 42, flag4: 3, flag5: 0, byte6: 9 };
    blend_value(&mut this, Some(&src), 1, 1.0, &|x| x);
    assert_eq!(this.flag4, 3);
    assert_eq!(this.applied_bytes, vec![9]);
    assert_eq!(this.set_values, vec![42]);
}

#[test]
fn blend_kind_gate() {
    let mut this = BlendValue::default();
    let src = BlendSource { kind: 3, current: 42, flag4: 3, flag5: 0, byte6: 9 };
    blend_value(&mut this, Some(&src), 1, 1.0, &|x| x);
    assert!(this.applied_bytes.is_empty() && this.set_values.is_empty());
    blend_value(&mut this, None, 1, 1.0, &|x| x);
    assert!(this.applied_bytes.is_empty());
}

#[test]
fn blend_mix_tail() {
    // this zeroed; source byte 10 > 0: Set(current) runs, then the mix
    // tail: mix(0,10)=1000, mix(10,0)=100, s=1100, *0.5 = 550 -> 38.
    let mut this = BlendValue::default();
    let src = BlendSource { kind: 4, current: 7, flag4: 0, flag5: 0, byte6: 10 };
    blend_value(&mut this, Some(&src), 1, 0.5, &|x| x);
    assert_eq!(this.set_values, vec![7]);
    assert_eq!(this.applied_bytes, vec![38]);
}

#[test]
fn drain_list_trace() {
    let mut nodes = vec![
        ListNode { item: Some(11), next: Some(1) },
        ListNode { item: Some(22), next: Some(2) },
        ListNode { item: Some(33), next: None },
    ];
    let mut owner = ListOwner {
        head: 0,
        owns_items: true,
        count: 5,
        freed_nodes: vec![],
        destroyed_nodes: vec![],
        deleted_items: vec![],
    };
    drain_list(&mut nodes, &mut owner);
    assert_eq!(owner.destroyed_nodes, vec![1, 2]);
    assert_eq!(owner.freed_nodes, vec![1, 2]);
    assert_eq!(owner.deleted_items, vec![11, 22, 33]);
    assert_eq!(owner.count, 0);
    assert_eq!(nodes[0].item, None);
}

#[test]
fn init_once_traces() {
    let mut ev = InitEvents::default();
    let out = init_once(true, Some(9), -1, None, &mut ev);
    assert_eq!(out, Some(9));
    assert!(!ev.model_inited && ev.flag_sets.is_empty());

    let mut ev = InitEvents::default();
    let out = init_once(false, Some(9), -1, None, &mut ev);
    assert_eq!(out, None);
    assert!(ev.model_inited);
    assert_eq!(ev.register_calls, vec![(9, -1)]);
    assert_eq!(ev.created_with, vec![9]);
    assert_eq!(ev.error_ids, vec![9]);
    assert_eq!(ev.flag_sets, vec![true]);
}

fn ring() -> Vec<PolyNode> {
    vec![
        PolyNode { value: 10, next: Some(1) },
        PolyNode { value: 20, next: Some(2) },
        PolyNode { value: 30, next: Some(3) },
        PolyNode { value: 40, next: None },
    ]
}

#[test]
fn polygon_scan() {
    let nodes = ring();
    assert!(polygon_has_crossing(&nodes, 0, 4, false, &|a, b, c, d| {
        (a, b, c, d) == (10, 20, 30, 40)
    }));
    assert!(!polygon_has_crossing(&nodes, 0, 4, false, &|_, _, _, _| false));
    assert!(!polygon_has_crossing(&nodes, 0, 3, false, &|_, _, _, _| true));
    // closed ring wraps d back to the head for a != head
    assert!(polygon_has_crossing(&nodes, 0, 4, true, &|a, b, c, d| {
        (a, b, c, d) == (20, 30, 40, 10)
    }));
}

#[test]
fn handler_gate_short_circuit() {
    let special_calls = Cell::new(0);
    let handler_calls = Cell::new(0);
    let r = handler_gate(
        true,
        true,
        &|| true,
        &|| 77,
        77,
        &|| true,
        &|| {
            special_calls.set(special_calls.get() + 1);
            false
        },
        &|_, _| {
            handler_calls.set(handler_calls.get() + 1);
            false
        },
        1,
        2,
    );
    assert!(r);
    assert_eq!(special_calls.get(), 0);
    assert_eq!(handler_calls.get(), 0);

    let r = handler_gate(
        true,
        true,
        &|| false,
        &|| 77,
        77,
        &|| true,
        &|| false,
        &|a, b| a + b == 3,
        1,
        2,
    );
    assert!(r);
    assert!(!handler_gate(false, true, &|| true, &|| 0, 0, &|| true, &|| true, &|_, _| true, 0, 0));
}

#[test]
fn lookup_item_traces() {
    let (mut set_log, mut notify) = (vec![], vec![]);
    assert!(!lookup_item(36, true, None, true, &mut set_log, &mut notify));
    assert!(set_log.is_empty());
    assert!(!lookup_item(
        37,
        false,
        Some(LookupItem { data_value: Some(42) }),
        true,
        &mut set_log,
        &mut notify
    ));
    assert_eq!(set_log, vec![false]);
    assert!(lookup_item(
        37,
        true,
        Some(LookupItem { data_value: Some(42) }),
        true,
        &mut set_log,
        &mut notify
    ));
    assert_eq!(set_log, vec![false, true]);
    assert_eq!(notify, vec![42]);
}

#[test]
fn resolve_copy_and_apply() {
    let mut ev = vec![];
    assert_eq!(resolve_and_copy_field84(None, &mut ev), None);
    assert!(ev.is_empty());
    assert_eq!(resolve_and_copy_field84(Some(5), &mut ev), Some(5));
    assert_eq!(ev, vec!["register_input", "refresh"]);

    let mut t = ApplyTarget::default();
    assert!(!cast_and_apply(false, 7, 3, 5, &mut t));
    assert!(!cast_and_apply(true, 0, 3, 5, &mut t));
    assert!(cast_and_apply(true, 7, 3, 5, &mut t));
    assert_eq!(t.applied, vec![(7, 5, 3)]);

    let mut ev = vec![];
    let mut t2 = ApplyTarget::default();
    assert!(cast_then_apply(&mut ev, true, 7, 3, 5, &mut t2));
    assert_eq!(ev, vec!["resolve_object"]);
    assert_eq!(t2.applied, vec![(7, 5, 3)]);
}

#[test]
fn pair_insert_and_lookup_finish() {
    let (mut ev, mut inserted) = (vec![], vec![]);
    let src = FloatPair { first: 1.5, second: -2.5 };
    insert_pair_copy(9, &src, 3, &mut ev, &mut inserted);
    assert_eq!(ev, vec!["pair_default_init"]);
    assert_eq!(inserted, vec![(9, src, 3)]);

    let mut ev = vec![];
    let (r, active, ctx) = lookup_apply_finish(
        55,
        8,
        &|_k, slot| *slot = Some(99),
        &|v| v == 99,
        &mut ev,
    );
    assert!(r);
    assert_eq!(active, 0);
    assert_eq!(ctx, 55);
    assert_eq!(ev, vec!["finish"]);

    let mut ev = vec![];
    let (r, _, _) = lookup_apply_finish(55, 8, &|_k, _slot| {}, &|_| true, &mut ev);
    assert!(!r);
    assert_eq!(ev, vec!["finish"]);
}

#[test]
fn relation_evaluation() {
    let target = FormRef { id: 1, form_type: 8 };
    let base = FormRef { id: 2, form_type: 0x2a };
    // no target -> false
    assert!(!evaluate_relation(None, Some(base), base, true, None, 10, true, false, &|_, _| 99));
    // target == base -> true
    assert!(evaluate_relation(Some(base), Some(base), base, true, None, 10, false, false, &|_, _| 0));
    // ammo + actor, relation below limit -> false
    assert!(!evaluate_relation(Some(target), Some(base), base, true, None, 10, true, false, &|_, _| 5));
    // relation at/above limit -> true
    assert!(evaluate_relation(Some(target), Some(base), base, true, None, 10, true, false, &|_, _| 15));
    // not forced and no state value -> false even when relation passes
    assert!(!evaluate_relation(Some(target), Some(base), base, true, None, 10, false, false, &|_, _| 15));
    // state value zero -> false; nonzero -> passes the state gate
    assert!(!evaluate_relation(Some(target), Some(base), base, true, Some(0.0), 10, false, false, &|_, _| 15));
    assert!(evaluate_relation(Some(target), Some(base), base, true, Some(1.0), 10, false, false, &|_, _| 15));
}

#[test]
fn validate_fallback_and_misc() {
    let mut ev = vec![];
    validate_or_fallback(true, &|| true, &|| panic!("pair seam must not run"), &mut ev);
    assert!(ev.is_empty());
    validate_or_fallback(false, &|| true, &|| false, &mut ev);
    assert_eq!(ev, vec!["fallback"]);
    let mut ev = vec![];
    validate_or_fallback(false, &|| true, &|| true, &mut ev);
    assert!(ev.is_empty());

    let mut ev = vec![];
    cast_and_register(false, &mut ev);
    assert!(ev.is_empty());
    cast_and_register(true, &mut ev);
    assert_eq!(ev, vec!["register_object"]);

    let mut ev = vec![];
    let (vt, member) = construct_globe(&mut ev);
    assert_eq!(vt, "globe_vtable");
    assert!(member);
    assert_eq!(ev, vec!["base_init", "member_init"]);
}

}

// ---- tests2 (scratch) ----
mod section_1 {
use fo3_esm::wv_f4a_g3::*;

#[test]
fn cast_or_true_traces() {
    // unresolved source -> true, check seam not consulted
    assert!(cast_or_true_a(false, &|| panic!("check must not run")));
    assert!(cast_or_true_b(false, &|| panic!("check must not run")));
    assert!(cast_or_true_c(false, &|| panic!("check must not run")));
    assert!(cast_or_true_a(true, &|| 1));
    assert!(!cast_or_true_a(true, &|| 0));
}

#[test]
fn cast_register_values() {
    let mut ev = vec![];
    cast_and_register_value(false, &mut ev);
    cast_and_register_other(false, &mut ev);
    assert!(ev.is_empty());
    cast_and_register_value(true, &mut ev);
    cast_and_register_other(true, &mut ev);
    assert_eq!(ev, vec!["register_value", "register_other"]);
}

#[test]
fn grass_save_swap_roundtrip() {
    let mut data = GrassData {
        unk00: 0x1122_3344,
        units_from_surface: 0x5566,
        water_state: 0x0102_0304,
        flags_1c: 0xAABB_CCDD,
        ..Default::default()
    };
    let original = data;
    let mut ev = GrassEvents::default();
    save_grass(&mut data, true, &mut ev);
    assert_eq!(ev.order, vec!["reset", "model_begin", "finish"]);
    assert_eq!(ev.written.len(), 1);
    assert_eq!(ev.written[0].water_state, 0x0403_0201);
    assert_eq!(ev.written[0].units_from_surface, 0x6655);
    // fields outside the swap set stay as-is in the written snapshot
    assert_eq!(ev.written[0].unk00, 0x1122_3344);
    assert_eq!(ev.written[0].flags_1c, 0xAABB_CCDD);
    // and the in-memory data is swapped back afterwards
    assert_eq!(data, original);

    let mut ev = GrassEvents::default();
    save_grass(&mut data, false, &mut ev);
    assert_eq!(ev.written[0], original);
}

#[test]
fn record_tag_and_release() {
    let mut ev = vec![];
    write_record_tag(&mut ev);
    assert_eq!(ev, vec![("prepare", 0), ("write_tag", 0x5457_4452)]);
    let mut ev = vec![];
    release_if_present(false, &mut ev);
    assert!(ev.is_empty());
    release_if_present(true, &mut ev);
    assert_eq!(ev, vec!["heap_release"]);
}

#[test]
fn angle_body() {
    let mut v = Vec3 { x: 9.0, y: 0.0, z: 3.0 };
    let r = angle_from_z(&mut v, &|_| 6.0);
    assert_eq!(v.x, 0.5);
    // 正典は f32 格納後に倍精度 acos を適用し f32 へ狭める
    assert_eq!(r, (0.5f64).acos() as f32);
}

#[test]
fn angle_body_double_precision_acos() {
    // x = 0.003999 では f32 acos と倍精度 acos の狭化が 1 ulp 異なる
    // （実測: f32 = 1.5667973, 倍精度→狭化 = 1.5667974）。
    let mut v = Vec3 { x: 9.0, y: 0.0, z: 0.003999 };
    let r = angle_from_z(&mut v, &|_| 1.0);
    assert_eq!(v.x, 0.003999);
    assert_eq!(r, (0.003999f64).acos() as f32);
}

#[test]
fn entry_add_gate() {
    let mut ev = vec![];
    assert!(!add_entry_if_enabled(None, &mut ev));
    let off = ListEntry { enabled: 0, text: Some("x") };
    assert!(!add_entry_if_enabled(Some(&off), &mut ev));
    let empty = ListEntry { enabled: 1, text: Some("") };
    assert!(!add_entry_if_enabled(Some(&empty), &mut ev));
    let notext = ListEntry { enabled: 1, text: None };
    assert!(!add_entry_if_enabled(Some(&notext), &mut ev));
    let ok = ListEntry { enabled: 1, text: Some("x") };
    assert!(add_entry_if_enabled(Some(&ok), &mut ev));
    assert_eq!(ev, vec!["list_add_with_fixup"]);
}

#[test]
fn flag_notify() {
    let mut flags = 0u32;
    let mut ev = vec![];
    set_flag_bit30_notify(&mut flags, true, &mut ev);
    assert_eq!(flags, 0x4000_0000);
    set_flag_bit30_notify(&mut flags, false, &mut ev);
    assert_eq!(flags, 0);
    assert_eq!(ev, vec![1, 1]);
}

#[test]
fn name_percent_format() {
    let s = format_name_percent(Some("Gun"), &|| None, &|| "?", 0.5, &|f| f as i32);
    assert_eq!(s, "Gun50");
    let s = format_name_percent(None, &|| Some("FB"), &|| "?", 0.25, &|f| f as i32);
    assert_eq!(s, "FB25");
    let s = format_name_percent(None, &|| None, &|| "Last", 1.0, &|f| f as i32);
    assert_eq!(s, "Last100");
}

}

// ---- tests3 (scratch) ----
mod section_2 {
use fo3_esm::wv_f4a_g4::*;

#[test]
fn block_copy_and_save_sequence() {
    let mut own = [0; 8];
    let mut ev = vec![];
    resolve_and_copy_block(None, &mut own, &mut ev);
    assert!(ev.is_empty() && own == [0; 8]);
    resolve_and_copy_block(Some([1, 2, 3, 4, 5, 6, 7, 8]), &mut own, &mut ev);
    assert_eq!(own, [1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(ev, vec!["register_resolved"]);

    let mut ev = vec![];
    save_sequence(&mut ev);
    assert_eq!(
        ev,
        vec![
            ("reset", 0),
            ("write_sub_30", 0),
            ("model_begin_a", 0x4C44_4F4D),
            ("model_begin_b", 0x5444_4F4D),
            ("model_begin_c", 0x5344_4F4D),
            ("finish", 0),
        ]
    );
}

#[test]
fn derived_and_byte_check() {
    let mut ev = vec![];
    copy_base_if_derived(false, &mut ev);
    assert!(ev.is_empty());
    copy_base_if_derived(true, &mut ev);
    assert_eq!(ev, vec!["copy_base"]);

    assert_eq!(cast_check_byte(false, &|| panic!("no check")), 1);
    assert_eq!(cast_check_byte(true, &|| 3), 1);
    assert_eq!(cast_check_byte(true, &|| 0), 0);
}

#[test]
fn field_and_packed_compare() {
    assert!(cast_check_field38(None, &|| panic!("no check"), 5));
    assert!(cast_check_field38(Some(5), &|| true, 5));
    assert!(!cast_check_field38(Some(5), &|| false, 5));
    assert!(cast_check_field38(Some(6), &|| false, 5));

    assert!(cast_check_packed2(None, &|| panic!("no check"), [1, 2]));
    assert!(cast_check_packed2(Some([1, 2]), &|| true, [1, 2]));
    assert!(!cast_check_packed2(Some([1, 2]), &|| false, [1, 2]));
    assert!(cast_check_packed2(Some([1, 3]), &|| false, [1, 2]));

    assert!(cast_or_true_d(false, &|| panic!("no check")));
    assert!(!cast_or_true_d(true, &|| 0));

    let mut ev = vec![];
    cast_and_register_resolved(true, &mut ev);
    assert_eq!(ev, vec!["register_resolved"]);
}

#[test]
fn notify_and_flag() {
    let mut ev = vec![];
    notify_player_form(true, 7, 7, &mut ev);
    assert_eq!(ev, vec![("notify", 1), ("handle", 0)]);
    let mut ev = vec![];
    notify_player_form(true, 8, 7, &mut ev);
    notify_player_form(false, 7, 7, &mut ev);
    assert!(ev.is_empty());

    let mut ev = vec![];
    ensure_flag_bit3(0, &mut ev);
    assert_eq!(ev, vec![1]);
    let mut ev = vec![];
    ensure_flag_bit3(8, &mut ev);
    assert!(ev.is_empty());
}

#[test]
fn constructors_and_misc() {
    let mut ev = vec![];
    assert_eq!(construct_form_16(&mut ev), (0x16, 0));
    assert_eq!(ev, vec!["register_form"]);
    let mut ev = vec![];
    assert_eq!(construct_form_27(&mut ev), (0x27, 0));
    assert_eq!(ev, vec!["register_form", "set_flag_1"]);

    assert_eq!(resolve_spell_item(&|slot| *slot = None, &|_| Some(1)), None);
    assert_eq!(resolve_spell_item(&|slot| *slot = Some(9), &|f| if f == 9 { Some(3) } else { None }), Some(3));
    assert_eq!(resolve_spell_item(&|slot| *slot = Some(9), &|_| None), None);

    assert_eq!(sub_byte_or_seven(Some(200)), 200);
    assert_eq!(sub_byte_or_seven(None), 7);

    let mut count = u32::MAX;
    let mut ev = vec![];
    list_add_count(&mut count, &mut ev);
    assert_eq!(count, 0);
    assert_eq!(ev, vec!["list_add"]);
}

#[test]
fn serialize_buffer_traces() {
    let mut ev = vec![];
    serialize_buffer(0, 1, [1, 2, 3, 4], &mut ev);
    assert_eq!(ev, vec![WriteEvent::EmitState]);
    let mut ev = vec![];
    serialize_buffer(2, 0xFE, [1, 2, 3, 4], &mut ev);
    assert_eq!(ev, vec![WriteEvent::EmitState, WriteEvent::WriteByte(0)]);
    let mut ev = vec![];
    serialize_buffer(0x8000_0002, 1, [5, 6, 7, 8], &mut ev);
    assert_eq!(
        ev,
        vec![
            WriteEvent::EmitState,
            WriteEvent::WriteByte(1),
            WriteEvent::WriteState([5, 6, 7, 8]),
        ]
    );
}

}

// ---- tests4 (scratch) ----
mod section_3 {
use fo3_esm::wv_f4a_g5::*;
use std::cell::Cell;

#[test]
fn unique_value() {
    let nodes = vec![
        ValueNode { value: 5, next: Some(1) },
        ValueNode { value: 9, next: None },
    ];
    let mut count = 2;
    let mut ev = vec![];
    assert!(!add_unique_value(&nodes, 0, 0, &mut count, &mut ev));
    assert!(!add_unique_value(&nodes, 0, 9, &mut count, &mut ev));
    assert!(add_unique_value(&nodes, 0, 7, &mut count, &mut ev));
    assert_eq!(count, 3);
    assert_eq!(ev, vec![7]);
}

#[test]
fn polygon_gate_short_circuit() {
    let calls = Cell::new(0);
    let seam = |_: u32| {
        calls.set(calls.get() + 1);
        0u8
    };
    assert!(!count_or_polygon_gate(true, 2, &seam));
    assert_eq!(calls.get(), 0);
    assert!(count_or_polygon_gate(true, 3, &seam));
    assert_eq!(calls.get(), 1);
    assert!(!count_or_polygon_gate(false, 9, &|_| 1));
}

#[test]
fn table_read_and_emits() {
    let calls = Cell::new(0);
    let table = || {
        calls.set(calls.get() + 1);
        Some([10, 11, 12, 13])
    };
    let mut ev = vec![];
    assert_eq!(link_and_read_table(&table, &mut ev), 13);
    assert_eq!(calls.get(), 2);
    assert_eq!(ev, vec!["link_sub", "set_flag_80000000"]);
    let mut ev = vec![];
    assert_eq!(link_and_read_table(&|| None, &mut ev), 0);

    let mut ev = vec![];
    emit_and_copy_member(&mut ev);
    assert_eq!(ev, vec!["emit_state", "copy_member_78"]);

    assert_eq!(cast_and_register_form(false, &|| panic!("no register")), None);
    assert_eq!(cast_and_register_form(true, &|| 42), Some(42));
}

#[test]
fn sizes_and_value_set() {
    assert_eq!(total_size(0, &|_| 10, &|_| 5), 15);
    assert_eq!(total_size(0x20, &|_| 10, &|_| 5), 16);
    assert_eq!(total_size(0, &|_| u16::MAX, &|_| 2), 1);

    let mut ev = vec![];
    set_value_with_manager(0x20, &mut ev);
    assert_eq!(
        ev,
        vec![("notify_global", 0x20), ("set_inner", 0x20), ("manager_write_c1", 1)]
    );
    let mut ev = vec![];
    set_value_with_manager(3, &mut ev);
    assert_eq!(ev.len(), 2);
}

#[test]
fn component_streams() {
    let mut ev = vec![];
    save_component(0x20, 77, &mut ev);
    assert_eq!(
        ev,
        vec![("save_self", 0x20), ("save_component", 0x20), ("manager_write_c1", 77)]
    );
    let mut ev = vec![];
    save_to_stream(0, 55, &mut ev);
    assert_eq!(ev, vec![("emit_state", 0), ("copy_member_84", 0)]);
    let mut ev = vec![];
    save_to_stream(0x20, 55, &mut ev);
    assert_eq!(ev[2], ("write_c1", 55));

    let mut byte = 0u8;
    let mut ev = vec![];
    load_from_stream(0x20, 99, &mut byte, &mut ev);
    assert_eq!(byte, 99);
    assert_eq!(ev, vec!["load_self", "load_component", "read_c1"]);
    let mut byte = 0u8;
    let mut ev = vec![];
    load_from_stream(0, 99, &mut byte, &mut ev);
    assert_eq!(byte, 0);
}

#[test]
fn percent_items() {
    let items = vec![Some((true, 10)), Some((false, 20)), Some((true, 30)), None, Some((true, 40))];
    let mut added = vec![];
    add_percent_items(50.0, 0.5, true, &items, &mut added);
    assert_eq!(added, vec![10, 30]);
    // out of range after normalization -> nothing
    let mut added = vec![];
    add_percent_items(150.0, 0.5, true, &items, &mut added);
    assert!(added.is_empty());
    // no owner -> nothing
    let mut added = vec![];
    add_percent_items(0.5, 0.5, false, &items, &mut added);
    assert!(added.is_empty());
    // boundary 100.0 -> 1.0 passes
    let mut added = vec![];
    add_percent_items(100.0, 100.0, true, &items, &mut added);
    assert_eq!(added, vec![10, 30]);
}

#[test]
fn unique_key_and_region_clear() {
    let mut ev = vec![];
    assert!(!add_unique_key(&[1, 2], 0, &mut ev));
    assert!(add_unique_key(&[1, 2], 2, &mut ev));
    assert!(ev.is_empty());
    assert!(add_unique_key(&[1, 2], 3, &mut ev));
    assert_eq!(ev, vec![3]);

    let mut nodes = vec![
        RegionNode { region: Some(11), next: Some(1) },
        RegionNode { region: Some(22), next: Some(2) },
        RegionNode { region: Some(33), next: None },
    ];
    let mut owner = RegionOwner {
        head: 0,
        mark_owned: true,
        released_nodes: vec![],
        freed_nodes: vec![],
        marked_regions: vec![],
    };
    clear_region_list(&mut nodes, &mut owner);
    assert_eq!(owner.released_nodes, vec![1, 2]);
    assert_eq!(owner.freed_nodes, vec![1, 2]);
    assert_eq!(owner.marked_regions, vec![11, 22, 33]);
    assert_eq!(nodes[0].region, None);
}

}

// ---- tests5 (scratch) ----
mod section_4 {
use fo3_esm::wv_f4a_g2::{BlendSource, BlendValue};
use fo3_esm::wv_f4a_g6::*;

#[test]
fn string_chunk_write() {
    let s = GameString { text: Some("abc".into()), stored_len: 0xffff, capacity: 0 };
    assert_eq!(s.length(), 3);
    let mut ev = vec![];
    write_string_chunk(&s, &mut ev);
    assert_eq!(ev, vec![("prepare", 0), ("write_chunk", 4)]);
    let s = GameString { text: Some("abc".into()), stored_len: 0, capacity: 0 };
    let mut ev = vec![];
    write_string_chunk(&s, &mut ev);
    assert_eq!(ev, vec![("prepare", 0)]);
    let s = GameString { text: None, stored_len: 5, capacity: 0 };
    assert_eq!(s.length(), 5);
}

#[test]
fn map_name_load() {
    let mut name = GameString { text: None, stored_len: 0, capacity: 0 };
    let mut ev = vec![];
    assert!(!load_map_name(None, &mut name, &mut ev));
    assert!(!load_map_name(Some((0x1234, "x")), &mut name, &mut ev));
    assert!(load_map_name(Some((0x504d_4452, "RegionA")), &mut name, &mut ev));
    assert_eq!(name.text.as_deref(), Some("RegionA"));
    assert_eq!(ev, vec!["read_chunk_data", "set_name"]);
}

#[test]
fn assign_value_paths() {
    let mut ev = vec![];
    // value != 0, inner absent -> result -1 -> assign runs, true
    assert!(assign_value(false, 5, &|_| panic!("no find"), &mut ev));
    assert_eq!(ev, vec![5]);
    // value == 0, inner absent -> fail
    let mut ev = vec![];
    assert!(!assign_value(false, 0, &|_| 0, &mut ev));
    assert!(ev.is_empty());
    // value == 0, inner present -> result 1 -> assign, true
    let mut ev = vec![];
    assert!(assign_value(true, 0, &|_| panic!("no find"), &mut ev));
    assert_eq!(ev, vec![0]);
    // find returns 0 -> false, no assign
    let mut ev = vec![];
    assert!(!assign_value(true, 5, &|_| 0, &mut ev));
    assert!(ev.is_empty());
    // find non-zero -> assign, true
    let mut ev = vec![];
    assert!(assign_value(true, 5, &|_| -3, &mut ev));
    assert_eq!(ev, vec![5]);
}

#[test]
fn region_name_and_copy() {
    let mut ev = vec![];
    let s = construct_region_name(&mut ev);
    assert_eq!(s.text.as_deref(), Some("Default Region Name"));
    assert_eq!(ev, vec!["set_name"]);

    assert_eq!(compare_name(&None, None), 0);
    assert_eq!(compare_name(&None, Some("a")), -1);
    assert_eq!(compare_name(&Some("a".into()), None), 1);
    assert_eq!(compare_name(&Some("AbC".into()), Some("aBc")), 0);
    assert_eq!(compare_name(&Some("b".into()), Some("a")), 1);

    let mut ev = vec![];
    let n = copy_name_from(Some("Src"), &mut ev);
    assert_eq!(n.text.as_deref(), Some("Src"));
    assert_eq!(ev, vec!["set_name"]);
    let mut ev = vec![];
    let n = copy_name_from(None, &mut ev);
    assert_eq!(n.text, None);
    assert!(ev.is_empty());
}

#[test]
fn product_and_blend7() {
    let mut ev = vec![];
    assert_eq!(make_product(9, 77, &mut ev), 77);
    assert_eq!(ev, vec![(9, 2)]);

    let mut this = BlendValue { flag5: 1, ..Default::default() };
    let src = BlendSource { kind: 4, current: 1, flag4: 1, flag5: 0, byte6: 1 };
    blend_value_7(&mut this, Some(&src), 1, 1.0, &|x| x);
    assert!(this.set_values.is_empty());
    let src = BlendSource { kind: 7, current: 1, flag4: 1, flag5: 0, byte6: 1 };
    blend_value_7(&mut this, Some(&src), 1, 1.0, &|x| x);
    assert_eq!(this.set_values, vec![1]);
}

}

// ---- tests6 (scratch) ----
mod section_5 {
use fo3_esm::wv_f4a_g2::ListNode;
use fo3_esm::wv_f4a_g7::*;

#[test]
fn drain_free_items() {
    let mut nodes = vec![
        ListNode { item: Some(11), next: Some(1) },
        ListNode { item: Some(22), next: None },
    ];
    let mut owner = DrainOwner {
        head: 0,
        destroyed_nodes: vec![],
        freed_nodes: vec![],
        freed_items: vec![],
    };
    assert_eq!(drain_list_free_items(&mut nodes, &mut owner), 1);
    assert_eq!(owner.freed_items, vec![11, 22]);
    assert_eq!(owner.destroyed_nodes, vec![1]);

    let mut nodes = vec![ListNode { item: None, next: None }];
    let mut owner = DrainOwner {
        head: 0,
        destroyed_nodes: vec![],
        freed_nodes: vec![],
        freed_items: vec![],
    };
    assert_eq!(drain_list_free_items(&mut nodes, &mut owner), 1);
}

#[test]
fn copy_and_watch() {
    let mut ev = vec![];
    copy_construct(&mut ev);
    assert_eq!(ev, vec!["base_copy", "member_copy_0"]);

    let mut counter = 0;
    let mut ev = vec![];
    load_with_warning_watch(1, 3, &mut counter, Some("North"), &mut ev);
    assert_eq!(counter, 0);
    assert_eq!(
        ev,
        vec![
            "load_list".to_string(),
            "Warnings were encountered while loading weather list chunk from region North".to_string(),
        ]
    );
    // no growth -> no warning; no region -> no warning
    let mut ev = vec![];
    load_with_warning_watch(3, 3, &mut counter, Some("North"), &mut ev);
    assert_eq!(ev, vec!["load_list".to_string()]);
    let mut ev = vec![];
    load_with_warning_watch(1, 3, &mut counter, None, &mut ev);
    assert_eq!(ev, vec!["load_list".to_string()]);
    // counter clamp: entering at -5 -> -4 (no clamp), leaving -> -5 -> clamped 0? trace: -5+1=-4 not <0? it is <0 -> set 0; then 0-1=-1 <0 -> 0
    let mut counter = -5;
    let mut ev = vec![];
    load_with_warning_watch(0, 0, &mut counter, None, &mut ev);
    assert_eq!(counter, 0);
}

#[test]
fn blend_member_variant() {
    // flag5 path: copy + member copy 0
    let mut this = BlendValue2 { flag5: 1, ..Default::default() };
    let src = BlendSource2 { kind: 3, flag4: 4, flag5: 0, byte6: 8 };
    blend_value_member(&mut this, Some(&src), 1, 1.0, &|x| x);
    assert_eq!(this.flag4, 4);
    assert_eq!(this.applied_bytes, vec![8]);
    assert_eq!(this.member_copies, vec![0]);

    // kind gate
    let mut this = BlendValue2::default();
    let src = BlendSource2 { kind: 4, flag4: 4, flag5: 0, byte6: 8 };
    blend_value_member(&mut this, Some(&src), 1, 1.0, &|x| x);
    assert!(this.member_copies.is_empty());

    // source flag5 set -> nothing
    let mut this = BlendValue2::default();
    let src = BlendSource2 { kind: 3, flag4: 4, flag5: 1, byte6: 8 };
    blend_value_member(&mut this, Some(&src), 1, 1.0, &|x| x);
    assert!(this.member_copies.is_empty() && this.applied_bytes.is_empty());

    // final else: member copy 1 first, then mixed byte.
    // a=0,b=10: mix=1000, mix(10,0)=100, t=1100, *0.5=550 -> byte 38.
    let mut this = BlendValue2::default();
    let src = BlendSource2 { kind: 3, flag4: 0, flag5: 0, byte6: 10 };
    blend_value_member(&mut this, Some(&src), 1, 0.5, &|x| x);
    assert_eq!(this.member_copies, vec![1]);
    assert_eq!(this.applied_bytes, vec![38]);
}

}

// ---- tests7 (scratch) ----
mod section_6 {
use fo3_esm::wv_f4a_g2::ListNode;
use fo3_esm::wv_f4a_g8::*;

#[test]
fn release_and_stream_bodies() {
    let mut ev = vec![];
    cast_and_register_input(true, &mut ev);
    assert_eq!(ev, vec!["register_input"]);
    let mut ev = vec![];
    release_two_fields(&mut ev);
    assert_eq!(ev, vec!["heap_release_14", "heap_release_18"]);

    let mut ev = vec![];
    load_stream_versioned(0, &|| 1, &mut ev);
    assert_eq!(ev, vec!["load_base"]);
    let mut ev = vec![];
    load_stream_versioned(0x8000_0000, &|| 13, &mut ev);
    assert_eq!(ev, vec!["load_base"]);
    let mut ev = vec![];
    load_stream_versioned(0x8000_0000, &|| 12, &mut ev);
    assert_eq!(ev, vec!["load_base", "read_byte"]);

    let mut field = 0;
    let mut ev = vec![];
    load_stream_field84(0, 42, &mut field, &mut ev);
    assert_eq!(field, 0);
    load_stream_field84(0x0080_0000, 42, &mut field, &mut ev);
    assert_eq!(field, 42);
    assert_eq!(ev, vec!["load_base", "load_base", "read_field84"]);
}

#[test]
fn create_and_casts() {
    let mut ev = vec![];
    assert_eq!(create_attach_apply(false, 9, &mut ev), None);
    assert!(ev.is_empty());
    assert_eq!(create_attach_apply(true, 9, &mut ev), Some(9));
    assert_eq!(ev, vec![("attach", 0), ("apply", 0)]);

    assert!(cast_or_true_e(false, &|| panic!("no check")));
    assert!(cast_or_true_e(true, &|| true));
    assert!(!cast_or_true_e(true, &|| false));
    assert!(cast_or_true_f(false, &|| panic!("no check")));
    assert!(!cast_or_true_f(true, &|| 0));
    assert_eq!(cast_check_offset(false, &|| panic!("no check")), 1);
    assert_eq!(cast_check_offset(true, &|| 2), 1);
    assert_eq!(cast_check_offset(true, &|| 0), 0);

    let mut ev = vec![];
    copy_if_collection(true, &mut ev);
    assert_eq!(ev, vec!["copy_form"]);
    let mut ev = vec![];
    save_self_and_member(&mut ev);
    assert_eq!(ev, vec!["save_self", "save_member_8c"]);
}

#[test]
fn handle_equality() {
    assert!(handle_equals(0, 0, &|_, _| panic!("no find")));
    assert!(!handle_equals(5, 0, &|_, _| 0));
    assert!(!handle_equals(0, 5, &|_, _| 0));
    assert!(handle_equals(5, 7, &|h, a| if h == 7 && a == 5 { 0 } else { 1 }));
    assert!(!handle_equals(5, 7, &|_, _| -1));
}

#[test]
fn drain_release() {
    let mut nodes = vec![
        ListNode { item: Some(11), next: Some(1) },
        ListNode { item: Some(22), next: None },
    ];
    let mut owner = ReleaseDrainOwner {
        head: 0,
        destroyed_nodes: vec![],
        freed_nodes: vec![],
        released_items: vec![],
        freed_items: vec![],
    };
    drain_with_release(&mut nodes, &mut owner);
    assert_eq!(owner.destroyed_nodes, vec![1]);
    assert_eq!(owner.released_items, vec![11, 22]);
    assert_eq!(owner.freed_items, vec![11, 22]);
    assert_eq!(nodes[0].item, None);
    assert_eq!(nodes[0].next, None);
}

}

// ---- tests8 (scratch) ----
mod section_7 {
use fo3_esm::wv_f4a_g9::*;

#[test]
fn constructions() {
    let f = construct_multi_base();
    assert_eq!(f.form_type, 0x1c);
    assert_eq!(f.field78 + f.field7c + f.field80 + f.field88 + f.field8c, 0);
    assert!(!f.active);
    let mut ev = vec![];
    let ip = construct_in_place(&mut ev);
    assert_eq!(ev, vec!["register_global", "install_vtable"]);
    assert_eq!((ip.active, ip.value14, ip.value0c), (0, 0, -1));
}

#[test]
fn dialogue_paths() {
    // player target + holder speaker -> subtitle, false
    let seams = DialogueSeams {
        holder_speaker: &|| Some(55),
        ref_is_actor: false,
        target_is_base: true,
        target_base_form: 0,
        speaker_package: &|| None,
    };
    let mut ev = vec![];
    assert!(!start_dialogue(10, 99, 99, 3, 2.5, &seams, &mut ev));
    assert_eq!(ev, vec!["subtitle:2.5".to_string()]);

    // actor reference, other target, no package -> start conversation
    let seams = DialogueSeams {
        holder_speaker: &|| None,
        ref_is_actor: true,
        target_is_base: true,
        target_base_form: 0,
        speaker_package: &|| None,
    };
    let mut ev = vec![];
    assert!(start_dialogue(10, 20, 99, 3, 2.5, &seams, &mut ev));
    assert_eq!(ev, vec!["start_conversation:20".to_string()]);

    // package already targeting the target form -> true, no start
    let seams = DialogueSeams {
        holder_speaker: &|| None,
        ref_is_actor: true,
        target_is_base: false,
        target_base_form: 42,
        speaker_package: &|| Some((0x1c, 42)),
    };
    let mut ev = vec![];
    assert!(start_dialogue(10, 20, 99, 3, 2.5, &seams, &mut ev));
    assert!(ev.is_empty());

    // non-actor reference: link + flag events precede; player target
    // with speaker -> menu + say
    let seams = DialogueSeams {
        holder_speaker: &|| Some(55),
        ref_is_actor: false,
        target_is_base: true,
        target_base_form: 0,
        speaker_package: &|| None,
    };
    let mut ev = vec![];
    assert!(!start_dialogue(10, 99, 99, 3, 2.5, &seams, &mut ev));
    assert_eq!(ev, vec!["subtitle:2.5".to_string()]);

    // non-actor reference, other target: link + flag, speaker from
    // holder, conversation starts
    let seams = DialogueSeams {
        holder_speaker: &|| Some(55),
        ref_is_actor: false,
        target_is_base: true,
        target_base_form: 0,
        speaker_package: &|| None,
    };
    let mut ev = vec![];
    assert!(start_dialogue(10, 20, 99, 3, 2.5, &seams, &mut ev));
    assert_eq!(
        ev,
        vec![
            "link_reference".to_string(),
            "set_flag_80000000".to_string(),
            "start_conversation:20".to_string(),
        ]
    );
}

#[test]
fn geometry() {
    let d = bound_diagonal(
        ShortPoint { x: 3, y: 4, z: 0 },
        ShortPoint { x: 0, y: 0, z: 0 },
        1.0,
    );
    assert!((d - 5.0).abs() < 1e-6);
    let m = rotation_x(0.0, &|a| (a.sin(), a.cos()));
    assert_eq!(m[1][1], 1.0);
    assert_eq!(m[2][1], 0.0);
    let m = rotation_x(std::f32::consts::FRAC_PI_2, &|a| (a.sin(), a.cos()));
    assert!((m[1][2] - 1.0).abs() < 1e-6);
    assert!((m[2][1] + 1.0).abs() < 1e-6);
}

#[test]
fn block_bodies() {
    let mut ev = vec![];
    model_open_sequence(&mut ev);
    assert_eq!(ev.len(), 5);
    assert_eq!(ev[1], ("model_begin_a", 0x4C44_4F4D));

    let mut ev = vec![];
    cast_and_copy_blocks(false, &mut ev);
    assert!(ev.is_empty());
    cast_and_copy_blocks(true, &mut ev);
    assert_eq!(ev.len(), 4);
    assert_eq!(ev[1], ("copy_block", 0x58, 0x5c));
    assert_eq!(ev[3], ("copy_block", 0x18, 0x40));

    let mut ev = vec![];
    copy_or_zero_blocks(false, &mut ev);
    assert_eq!(ev[0], ("zero_block", 0x58, 0x5c));
    let mut ev = vec![];
    copy_or_zero_blocks(true, &mut ev);
    assert_eq!(ev[0], ("copy_block", 0x58, 0x5c));

    let mut ev = vec![];
    write_component_sequence(&mut ev);
    assert_eq!(ev, vec!["reset", "write_component", "finish"]);
    let mut ev = vec![];
    create_extras(false, &mut ev);
    assert!(ev.is_empty());
    create_extras(true, &mut ev);
    assert_eq!(ev, vec![0x50]);
    let mut ev = vec![];
    add_if_flora(true, &mut ev);
    assert_eq!(ev, vec!["add_form"]);
}

#[test]
fn init_quiet() {
    let mut ev = vec![];
    assert_eq!(init_once_quiet(true, Some(4), -1, None, &mut ev), Some(4));
    assert!(ev.is_empty());
    let mut ev = vec![];
    assert_eq!(init_once_quiet(false, Some(4), -1, Some(8), &mut ev), Some(8));
    assert_eq!(ev, vec![("init_sub", 0), ("register", 4), ("set_flag", 1)]);
    let mut ev = vec![];
    assert_eq!(init_once_quiet(false, None, -1, None, &mut ev), None);
    assert_eq!(ev, vec![("init_sub", 0), ("set_flag", 1)]);
}

}

// ---- tests9 (scratch) ----
mod section_8 {
use fo3_esm::wv_f4a_g10::*;

#[test]
fn init_variants() {
    let mut ev = vec![];
    init_model_once(true, &mut ev);
    assert!(ev.is_empty());
    init_model_once(false, &mut ev);
    assert_eq!(ev, vec!["init_model", "set_flag_1"]);

    let mut ev = vec![];
    assert_eq!(construct_combat_style(&mut ev), 0x4A);
    assert_eq!(ev, vec!["init_defaults"]);

    let mut ev = vec![];
    init_combined(false, 0x1000, &mut ev);
    assert_eq!(ev, vec![("register", false), ("attach", true), ("set_flag", true)]);
    let mut ev = vec![];
    init_combined(false, 12, &mut ev);
    assert_eq!(ev[1], ("attach", false));

    let mut ev = vec![];
    init_sub_if_unset(8, &mut ev);
    assert!(ev.is_empty());
    init_sub_if_unset(0, &mut ev);
    assert_eq!(ev, vec!["init_sub_30", "set_flag_1"]);
}

#[test]
fn shader_equality() {
    assert_eq!(shader_equals(false, &|| panic!(), &|| panic!(), &|| panic!(), &|| panic!(), false), 1);
    assert_eq!(shader_equals(true, &|| true, &|| panic!(), &|| panic!(), &|| panic!(), false), 1);
    assert_eq!(shader_equals(true, &|| false, &|| false, &|| true, &|| panic!(), false), 1);
    assert_eq!(shader_equals(true, &|| false, &|| false, &|| false, &|| false, true), 0);
    assert_eq!(shader_equals(true, &|| false, &|| false, &|| false, &|| false, false), 1);
}

#[test]
fn resets_and_casts() {
    let f = reset_fields();
    assert_eq!(f.floats_9c, [0.0; 5]);
    assert_eq!(f.field_b0, 90.0);
    assert_eq!(f.field_b4, 1.0);
    assert_eq!(f.field_b8, 0);

    assert!(cast_or_true_g(false, &|| panic!()));
    assert!(cast_or_true_g(true, &|| 1));
    assert!(!cast_or_true_g(true, &|| 0));

    let mut ev = vec![];
    assert!(door_activation(&|a, _| a, true, false, &mut ev));
    assert_eq!(ev, vec!["lock_construct", "lock_destroy"]);
}

#[test]
fn point_add() {
    let mut b = PointBounds { min_x: 10.0, min_y: 10.0, max_x: 20.0, max_y: 20.0, count: 0 };
    let mut ev = vec![];
    assert!(!add_region_point(None, 1.0, false, &|| 0.0, &|_| false, &mut b, &mut ev));
    // too close to first point: distance 1.0 < 2^2
    assert!(!add_region_point(Some((0.0, 0.0)), 2.0, true, &|| 1.0, &|_| false, &mut b, &mut ev));
    assert!(ev.is_empty());
    // polygon seam true -> simplify, false, count unchanged
    let mut ev = vec![];
    assert!(!add_region_point(Some((5.0, 5.0)), 0.5, true, &|| 100.0, &|_| true, &mut b, &mut ev));
    assert_eq!(ev, vec!["add_point", "simplify"]);
    assert_eq!(b.count, 0);
    // normal add grows bounds
    let mut ev = vec![];
    assert!(add_region_point(Some((5.0, 25.0)), 0.5, true, &|| 100.0, &|_| false, &mut b, &mut ev));
    assert_eq!(b.count, 1);
    assert_eq!(b.min_x, 5.0);
    assert_eq!(b.max_y, 25.0);
}

#[test]
fn name_set() {
    let mut name = Some("old".to_string());
    let mut ev = vec![];
    set_name(&mut name, Some("new"), &mut ev);
    assert_eq!(name.as_deref(), Some("new"));
    assert_eq!(ev, vec![("heap_free_name", 0), ("heap_alloc", 4), ("copy_name", 4)]);
    let mut ev = vec![];
    set_name(&mut name, None, &mut ev);
    assert_eq!(name, None);
    assert_eq!(ev, vec![("heap_free_name", 0)]);
}

}

// ---- tests10 (scratch) ----
mod section_9 {
use fo3_esm::wv_f4a_g11::*;

#[test]
fn seam_pairs() {
    let mut ev = vec![];
    pair_a_4410(7, &mut ev);
    pair_b_a3a0(9, &mut ev);
    pair_a_c850(1, &mut ev);
    pair_b_c7e0(2, &mut ev);
    assert_eq!(
        ev,
        vec![
            ("self", 7),
            ("component", 7),
            ("notify_global", 9),
            ("set_inner", 9),
            ("self", 1),
            ("component", 1),
            ("notify_global", 2),
            ("set_inner", 2),
        ]
    );
}

#[test]
fn compare_family() {
    assert!(compare_addon(false, &|| panic!(), 0, 0, 0, 0, [0; 4], [0; 4]));
    assert!(!compare_addon(true, &|| false, 1, 1, 2, 2, [3; 4], [3; 4]));
    assert!(compare_addon(true, &|| false, 1, 1, 2, 2, [3; 4], [4; 4]));

    assert_eq!(compare_a4060(false, &|| panic!(), 0, 0, 0, 0), 1);
    assert_eq!(compare_a4060(true, &|| 0, 5, 5, 6, 6), 0);
    assert_eq!(compare_a4060(true, &|| 0, 5, 5, 6, 7), 1);
    assert_eq!(compare_a4060(true, &|| 2, 5, 5, 6, 6), 1);

    assert!(!compare_movable(true, &|| false, 1, 1, 2, 2));
    assert!(compare_movable(true, &|| false, 1, 9, 2, 2));

    assert!(compare_furniture(true, &|| false, 3, 4));
    assert!(!compare_furniture(true, &|| false, 3, 3));

    assert!(!compare_activator(true, 1, 1, 2, 2, 3, 3, 4, 4, &|| false));
    assert!(compare_activator(true, 1, 1, 2, 2, 3, 9, 4, 4, &|| panic!("check runs last")));
    assert!(compare_activator(true, 1, 1, 2, 2, 3, 3, 4, 4, &|| true));

    assert!(!compare_block178(true, &|| false, &[1, 2], &[1, 2]));
    assert!(compare_block178(true, &|| false, &[1, 2], &[1, 3]));
    assert!(!compare_word178(true, &|| false, [1; 4], [1; 4]));
    assert!(!compare_zone(true, &|| false, [1; 8], [1; 8]));
    assert!(compare_zone(true, &|| false, [1; 8], [2; 8]));
    assert!(!compare_container(true, &|| false, 1, 1, 2, 2, 3, 3));
    assert!(compare_container(true, &|| false, 1, 1, 2, 9, 3, 3));
}

#[test]
fn door_compare() {
    let nodes = vec![
        DoorNode { empty: false, contained: true },
        DoorNode { empty: false, contained: true },
    ];
    assert!(!compare_door(true, &|| false, [false; 4], 2, 2, &nodes));
    let nodes = vec![DoorNode { empty: false, contained: false }];
    assert!(compare_door(true, &|| false, [false; 4], 1, 1, &nodes));
    // count mismatch returns before the walk
    assert!(compare_door(true, &|| false, [false; 4], 1, 2, &[]));
    // empty node stops the walk
    let nodes = vec![
        DoorNode { empty: true, contained: false },
        DoorNode { empty: false, contained: false },
    ];
    assert!(!compare_door(true, &|| false, [false; 4], 2, 2, &nodes));
    // field difference
    assert!(compare_door(true, &|| false, [false, true, false, false], 0, 0, &[]));
}

}
