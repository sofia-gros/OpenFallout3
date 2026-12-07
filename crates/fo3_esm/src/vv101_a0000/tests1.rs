use crate::vv101_a0000::m1::*;

#[test]
fn noop_dtors_do_nothing() {
    // 004a5a90 etc.: canon bodies are empty; calling them must be a no-op.
    destroy_noop_a5a90();
    destroy_noop_ab6c0();
    destroy_noop_aed90();
    destroy_noop_b1b50();
    destroy_noop_b5730();
    destroy_noop_b6100();
    destroy_noop_ba680();
    destroy_noop_a0e90();
    destroy_noop_a3900();
    destroy_noop_a9540();
    destroy_noop_ae2c0();
    destroy_noop_af280();
    destroy_noop_b6c80();
    construct_noop_bb570();
    construct_noop_bb5f0();
}

#[test]
fn base_only_dtors_log_one_call() {
    let mut log = SeamLog::new();
    destroy_base_only(&mut log);
    assert_eq!(log, ["base_dtor"]);
    let mut log = SeamLog::new();
    destroy_via_sibling(&mut log);
    assert_eq!(log, ["call_004a18f0"]);
    let mut log = SeamLog::new();
    destroy_via_base_part(&mut log);
    assert_eq!(log, ["call_004a4700"]);
    let mut log = SeamLog::new();
    destroy_member(&mut log);
    assert_eq!(log, ["member_slot04_dtor"]);
    let mut log = SeamLog::new();
    destroy_member88(&mut log);
    assert_eq!(log, ["member88_dtor"]);
}

#[test]
fn destroy_heap_ptr_record_order() {
    // 004a0510: free only when nonzero; zero order ptr, 0e, 0c.
    let mut rec = HeapPtrRecord { ptr08: 7, short0c: 3, short0e: 4 };
    let mut log = SeamLog::new();
    destroy_heap_ptr_record(&mut rec, &mut log);
    assert_eq!(log, ["heap_release(7)"]);
    assert_eq!(rec, HeapPtrRecord::default());
    let mut rec = HeapPtrRecord::default();
    let mut log = SeamLog::new();
    destroy_heap_ptr_record(&mut rec, &mut log);
    assert!(log.is_empty());
}

#[test]
fn destroy_heap_tail_order() {
    // 004aaa00: free when nonzero, then ptr=0, aa=0, a8=0.
    let mut rec = HeapTailRecord { ptr_a4: 9, half_a8: 1, half_aa: 2 };
    let mut log = SeamLog::new();
    destroy_heap_tail(&mut rec, &mut log);
    assert_eq!(log, ["heap_free(9)"]);
    assert_eq!(rec, HeapTailRecord::default());
}

#[test]
fn clear_pair_and_tail() {
    // 004aa530: memset of the pair precedes the free sequence.
    let mut rec = HeapTailRecord { ptr_a4: 5, half_a8: 1, half_aa: 1 };
    let mut pair = [3u32, 4];
    let mut log = SeamLog::new();
    clear_pair_and_destroy_tail(&mut rec, &mut pair, &mut log);
    assert_eq!(pair, [0, 0]);
    assert_eq!(log, ["memset_pair9c_0", "heap_free(5)"]);
}

#[test]
fn clone_and_child() {
    // 004a0590 / 004a1050: copy construction duplicates the record.
    let src = vec![1u32, 2, 3];
    assert_eq!(clone_record(&src), src);
    // 004a0a30: child is produced from the source by the seam factory.
    let child = construct_child_from(&41u32, |s| *s + 1);
    assert_eq!(child, 42);
}

#[test]
fn ash_global_string() {
    let mut g = None;
    let mut log = SeamLog::new();
    init_global_ash_string(&mut g, &mut log);
    assert_eq!(g.as_deref(), Some("ASH"));
    assert_eq!(log, ["new_fixed_string(ASH)"]);
}

#[test]
fn forwarding_bodies() {
    let mut log = SeamLog::new();
    forward_part_action04(&mut log);
    forward_action14c(77, &mut log);
    assert_eq!(log, ["part_action04", "action14c(77,0)"]);
    let mut v = 0;
    let mut log = SeamLog::new();
    refresh_value_from_query(&mut v, -3, &mut log);
    assert_eq!(v, -3);
    assert_eq!(log, ["query_value(this)", "set_value(-3)"]);
}

#[test]
fn context_conditionals() {
    let mut log = SeamLog::new();
    prepare_context_then_maybe_apply(9, false, &mut log);
    assert_eq!(log, ["call_004b3db0(ctx)"]);
    let mut log = SeamLog::new();
    prepare_context_then_maybe_apply(9, true, &mut log);
    assert_eq!(log, ["call_004b3db0(ctx)", "ctx_apply(9,0)"]);
    let mut v = 5;
    let mut log = SeamLog::new();
    load_context_then_maybe_clear(&mut v, false, &mut log);
    assert_eq!(v, 5);
    load_context_then_maybe_clear(&mut v, true, &mut log);
    assert_eq!(v, 0);
}

#[test]
fn flag_and_pair_forwards() {
    let mut flag = 1u8;
    let mut log = SeamLog::new();
    clear_flag_and_forward(&mut flag, true, 12, &mut log);
    assert_eq!(flag, 0);
    assert_eq!(log, ["extras_query(0,1)", "component_forward(obj,12)"]);
    let mut log = SeamLog::new();
    forward_pair_both(1, 2, &mut log);
    assert_eq!(log, ["pair_global(1,2)", "pair_component(1,2)"]);
    let mut v = 3;
    let mut log = SeamLog::new();
    clear_value84_then_reset(&mut v, &mut log);
    assert_eq!(v, 0);
    let mut v = 3;
    clear_field88_then_reset(&mut v, &mut log);
    assert_eq!(v, 0);
    let (mut a, mut b) = (1, 2);
    let mut log = SeamLog::new();
    reset_then_clear_pair(&mut a, &mut b, &mut log);
    assert_eq!((a, b), (0, 0));
    assert_eq!(log, ["call_004b3410"]);
    let mut v = 0;
    let mut log = SeamLog::new();
    set_value20_and_mark_changed(&mut v, 8, &mut log);
    assert_eq!(v, 8);
    assert_eq!(log, ["set_changed(0x80000000)"]);
}

#[test]
fn counted_sum_wraps_u16() {
    let mut log = SeamLog::new();
    assert_eq!(counted_sum(0xffff, 2, &mut log), 1);
    assert_eq!(log, ["count_global", "count_component"]);
}

#[test]
fn constructors_with_ids() {
    let mut id = 0;
    let mut log = SeamLog::new();
    construct_type4f(&mut id, &mut log);
    assert_eq!(id, 0x4f);
    assert_eq!(log, ["member18_init"]);
    let mut b = 0u8;
    let mut log = SeamLog::new();
    construct_byte2e(&mut b, &mut log);
    assert_eq!(b, 0x2e);
    let mut id = 0;
    let mut log = SeamLog::new();
    construct_type34(&mut id, &mut log);
    assert_eq!(id, 0x34);
    assert_eq!(log, ["init_defaults"]);
    let mut id = 0;
    let mut log = SeamLog::new();
    construct_type2d(&mut id, &mut log);
    assert_eq!(id, 0x2d);
    assert_eq!(log, ["base_ctor", "call_00454240(1)"]);
    let mut id = 0;
    construct_type2c(&mut id, &mut SeamLog::new());
    assert_eq!(id, 0x2c);
    let (mut ft, mut a, mut b) = (0, 9, 9);
    let mut log = SeamLog::new();
    construct_type17(&mut ft, &mut a, &mut b, &mut log);
    assert_eq!((ft, a, b), (0x17, 0, 0));
    assert_eq!(log, ["call_004b3410"]);
    let mut bc = 0;
    let mut log = SeamLog::new();
    construct_settings_record(&mut bc, &mut log);
    assert_eq!(bc, 1);
    assert_eq!(log, ["settings_init", "member_a4_reset"]);
}

#[test]
fn signed_query_fallback() {
    assert_eq!(query_signed_or_fallback(Some(5), 99), 5);
    assert_eq!(query_signed_or_fallback(Some(-2), 99), 99);
    assert_eq!(query_signed_or_fallback(None, 99), 99);
    assert_eq!(query_signed_or_fallback(Some(0), 99), 0);
}

#[test]
fn save_with_data_tag_cases() {
    let mut log = SeamLog::new();
    save_with_data_tag(None, &mut log);
    assert_eq!(log.len(), 3);
    let mut log = SeamLog::new();
    save_with_data_tag(Some(0x1234), &mut log);
    assert_eq!(log[2], "save_tag(0x41544144,4660)");
    assert_eq!(log.len(), 4);
}

#[test]
fn predicate_and_create() {
    assert!(!item_predicate(false, true));
    assert!(item_predicate(true, true));
    assert!(!item_predicate(true, false));
    let mut log = SeamLog::new();
    assert_eq!(get_or_create_object(Some(7), 9, 1, 2, &mut log), 7);
    assert!(log.is_empty());
    let mut log = SeamLog::new();
    assert_eq!(get_or_create_object(None, 9, 1, 2, &mut log), 9);
    assert_eq!(log, ["create_object(1,2)"]);
}

#[test]
fn register_named_entries_filter() {
    let entries = [(Some("a"), 1u32), (None, 2), (Some(""), 3), (Some("b"), 4)];
    let mut log = SeamLog::new();
    register_named_entries(&entries, 5, 6, &mut log);
    assert_eq!(log, ["register(a,1,5,6,1,1,0,0)", "register(b,4,5,6,1,1,0,0)"]);
}

#[test]
fn convert_record_order() {
    let mut log = SeamLog::new();
    let out = convert_record(10, 20, 30, &mut log);
    assert_eq!(out, ConvertedRecord { field00: 10, field04: 20, field08: 30 });
    assert_eq!(log, ["sub40_query", "self_query_006f6ff0"]);
}
