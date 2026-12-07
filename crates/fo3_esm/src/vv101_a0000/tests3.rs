use crate::vv101_a0000::m3::*;

#[test]
fn params_reversed() {
    let mut log = SeamLog::new();
    forward_params_reversed(&mut log, (1.0, 2.0, 3.0, 4), [10.0, 20.0, 30.0, 40.0, 50.0]);
    assert_eq!(log, ["call_004abfa0(1,2,3,4,50,40,30,20,10)"]);
}

#[test]
fn copy_block_cases() {
    let (mut block, mut f70) = ([0u8; 0x34], 0);
    let mut log = SeamLog::new();
    copy_block_and_field(&mut block, &mut f70, None, &mut log);
    assert_eq!(f70, 0);
    copy_block_and_field(&mut block, &mut f70, Some(([7u8; 0x34], 42)), &mut log);
    assert_eq!(block, [7u8; 0x34]);
    assert_eq!(f70, 42);
    assert_eq!(log, ["copy_base", "memcpy(0x74,0x34)"]);
    let mut dst = 0;
    let mut log = SeamLog::new();
    copy_field_before_base(&mut dst, false, 5, &mut log);
    assert_eq!(dst, 0);
    copy_field_before_base(&mut dst, true, 5, &mut log);
    assert_eq!(dst, 5);
    assert_eq!(log, ["copy_base"]);
}

#[test]
fn actor_apply_logic() {
    let mut log = SeamLog::new();
    assert!(actor_apply_or_delegate(true, true, true, false, true, false, (1, 2, 3, 4, 5), &mut log));
    assert!(!actor_apply_or_delegate(true, true, true, true, true, false, (1, 2, 3, 4, 5), &mut log));
    assert!(actor_apply_or_delegate(true, true, false, false, false, true, (1, 2, 3, 4, 5), &mut log));
    assert_eq!(log, ["call_004b2430(1,2,3,4,5)"]);
    assert!(!actor_apply_or_delegate(false, true, true, false, true, true, (1, 2, 3, 4, 5), &mut log));
}

#[test]
fn shader_init_order() {
    let mut log = SeamLog::new();
    assert!(init_shader(true, 3, &mut log));
    assert_eq!(log.len(), 7);
    assert_eq!(log[5], "call_00455710(0x4d414e4d,3)");
}

#[test]
fn stream_flag_bodies() {
    let mut log = SeamLog::new();
    forward_target_maybe_text(0, "txt", &mut log);
    assert_eq!(log, ["call_00454370(target)"]);
    let mut log = SeamLog::new();
    forward_target_maybe_text(4, "txt", &mut log);
    assert_eq!(log, ["call_00454370(target)", "target_text(txt,0)"]);
    let mut field = String::new();
    let mut log = SeamLog::new();
    load_stream_maybe_name(4, "buf", &mut field, &mut log);
    assert_eq!(field, "buf");
    let mut f20 = [0u8; 16];
    let mut log = SeamLog::new();
    load_stream_timed(0x8000_0002, 8, &mut f20, [9u8; 16], [1u8; 8], &mut log);
    assert_eq!(f20, [9u8; 16]);
    assert_eq!(log, ["call_00454390(reader)", "reader_read(tmp,1)", "reader_read(field20,0x10)"]);
    let mut f20 = [0u8; 16];
    let mut log = SeamLog::new();
    load_stream_timed(0x8000_0000, 7, &mut f20, [9u8; 16], [1u8; 8], &mut log);
    assert_eq!(f20, [0u8; 16]);
    assert_eq!(log[1], "reader_read(buf,8)");
}

#[test]
fn player_ref_gate() {
    let mut log = SeamLog::new();
    maybe_set_player_ref(true, 0x1c, false, Some(4), &mut log);
    maybe_set_player_ref(true, 0x1c, false, Some(2), &mut log);
    maybe_set_player_ref(true, 0x1c, true, Some(2), &mut log);
    maybe_set_player_ref(true, 0x1d, false, Some(2), &mut log);
    maybe_set_player_ref(false, 0x1c, false, Some(2), &mut log);
    assert_eq!(log, ["player_set_ref"]);
}

#[test]
fn settings_string_switch() {
    let c = [Some("zero"), Some("one"), Some("two")];
    assert_eq!(settings_string_for_kind(0, c), Some("zero"));
    assert_eq!(settings_string_for_kind(1, c), Some("one"));
    assert_eq!(settings_string_for_kind(2, c), Some("two"));
    assert_eq!(settings_string_for_kind(3, c), None);
}

#[test]
fn type23_ctor() {
    let mut id = 0;
    let mut log = SeamLog::new();
    construct_type23(&mut id, &mut log);
    assert_eq!(id, 0x23);
    assert_eq!(log.len(), 7);
    assert_eq!(log[3], "flags_set(0xa4d,true)");
}

#[test]
fn bit3_gates() {
    let mut log = SeamLog::new();
    init_components_if_bit3_clear(8, &mut log);
    assert!(log.is_empty());
    init_components_if_bit3_clear(0, &mut log);
    assert_eq!(log.len(), 4);
    let mut log = SeamLog::new();
    init_component54_if_bit3_clear(8, &mut log);
    assert!(log.is_empty());
    init_component54_if_bit3_clear(16, &mut log);
    assert_eq!(log.len(), 2);
}

#[test]
fn resolve_bodies() {
    let mut debris = 7;
    let mut log = SeamLog::new();
    resolve_debris(true, &mut debris, 9, &mut log);
    assert!(log.is_empty());
    resolve_debris(false, &mut debris, 9, &mut log);
    assert_eq!(debris, 9);
    let mut debris = 0;
    let mut log = SeamLog::new();
    resolve_debris(false, &mut debris, 9, &mut log);
    assert_eq!(log, ["call_00454240(true)"]);
    let mut water = 0;
    let mut log = SeamLog::new();
    resolve_water(false, &mut water, 0, 33, &mut log);
    assert_eq!(water, 33);
    let mut water = 5;
    resolve_water(false, &mut water, 6, 33, &mut SeamLog::new());
    assert_eq!(water, 6);
    let mut water = 5;
    resolve_water(true, &mut water, 6, 33, &mut SeamLog::new());
    assert_eq!(water, 5);
}

#[test]
fn table_access() {
    let d = [1.0, 2.0, 3.0];
    assert_eq!(table_point(0, 2.0, d, Some([4.0, 5.0, 6.0])), d);
    assert_eq!(table_point(1, 2.0, d, Some([4.0, 5.0, 6.0])), [4.0, 5.0, 6.0]);
    assert_eq!(table_point(0x28, 3.0, d, Some([4.0, 5.0, 6.0])), [4.0, 5.0, 12.0]);
    assert_eq!(table_point(0x29, 3.0, d, Some([4.0, 5.0, 6.0])), d);
    let mut scratch = 9.0;
    assert_eq!(table_scalar(1, Some(Some(2.5)), &mut scratch), 2.5);
    assert_eq!(table_scalar(1, Some(None), &mut scratch), 0.0);
    assert_eq!(scratch, 0.0);
    assert_eq!(table_scalar(0, Some(Some(2.5)), &mut scratch), 0.0);
}

#[test]
fn editor_init_gates() {
    let mut log = SeamLog::new();
    init_armor(true, true, "A", &mut log);
    assert!(log.is_empty());
    init_armor(false, true, "A", &mut log);
    assert_eq!(log[0], "warn(MASTERFILE: Armor 'A' needs to have biped slots selected in the editor.)");
    assert_eq!(log.len(), 4);
    let mut log = SeamLog::new();
    init_clothing(false, false, "C", &mut log);
    assert_eq!(log.len(), 5);
    let mut log = SeamLog::new();
    init_four_parts(false, &mut log);
    assert_eq!(log.len(), 5);
}

#[test]
fn save_form_data_swap() {
    let mut swapped = false;
    let mut log = SeamLog::new();
    assert!(save_form_data(true, &mut swapped, true, &mut log));
    assert!(!swapped);
    assert_eq!(log.len(), 5);
}

#[test]
fn create_entry_gates() {
    let mut log = SeamLog::new();
    assert_eq!(create_data_entry(0, Some("x"), 1, 7, &mut log), None);
    assert_eq!(create_data_entry(1, None, 1, 7, &mut log), None);
    assert_eq!(create_data_entry(1, Some(""), 1, 7, &mut log), None);
    assert_eq!(create_data_entry(1, Some("x"), 1, 7, &mut log), Some(7));
    assert_eq!(log.len(), 5);
}

#[test]
fn differs_chains() {
    assert!(block_record_differs(None));
    assert!(!block_record_differs(Some((false, false, false))));
    assert!(block_record_differs(Some((false, false, true))));
    assert!(form_record_differs(None));
    assert!(!form_record_differs(Some((false, false, false, false))));
    assert!(form_record_differs(Some((false, false, true, false))));
    assert!(owner_record_differs(None));
    assert!(owner_record_differs(Some((false, true, false, false))));
    assert!(!owner_record_differs(Some((false, false, false, false))));
}

#[test]
fn forward_updates() {
    let mut log = SeamLog::new();
    forward_path_updates(3, true, Some(2), 1, 2, 9, &mut log);
    assert_eq!(log, ["register(this,1,2,9,1,0,0)", "holder_notify(1,2)", "register(texture,1,2,9,1,0,0)"]);
    let mut log = SeamLog::new();
    forward_name_updates(3, 4, 2, true, false, 1, 2, 9, &mut log);
    assert_eq!(log, ["register(name,1,2,0,1,0,0)", "register(text,1,2,9,1,0,0)", "holder_notify(1,2)"]);
}

#[test]
fn unlock_logic() {
    let mut found = 0;
    let mut log = SeamLog::new();
    assert!(!can_actor_unlock(None, None, false, false, false, false, &mut found, &mut log));
    assert!(can_actor_unlock(Some(true), None, false, false, false, false, &mut found, &mut log));
    assert!(can_actor_unlock(Some(true), Some((0, false)), false, false, false, false, &mut found, &mut log));
    assert!(can_actor_unlock(Some(true), Some((1, true)), false, true, false, false, &mut found, &mut log));
    assert!(!can_actor_unlock(Some(true), Some((1, true)), false, false, false, false, &mut found, &mut log));
    assert!(can_actor_unlock(Some(true), Some((1, false)), false, false, true, true, &mut found, &mut log));
    assert!(can_actor_unlock(Some(true), Some((1, false)), true, false, false, false, &mut found, &mut log));
}

#[test]
fn buffer_and_target() {
    let (mut data, mut cap, mut count) = (12u32, 3u16, 4u32);
    let mut log = SeamLog::new();
    destroy_buffer_record(&mut data, &mut cap, &mut count, &mut log);
    assert_eq!((data, cap, count), (0, 0, 0));
    assert_eq!(log, ["sub18c_fn1", "sub1a4_fn1", "sub1bc_fn1", "heap_free(12)"]);
    let mut fields = [1, 2, 3, 4];
    let mut log = SeamLog::new();
    load_target_clear_if_flagged(&mut fields, 0x8000_0000, &mut log);
    assert_eq!(fields, [0; 4]);
    load_target_clear_if_flagged(&mut fields, 0, &mut SeamLog::new());
    assert_eq!(fields, [0; 4]);
}

#[test]
fn drain_list() {
    let mut count = 2;
    let mut bounds = [0.0; 4];
    let mut log = SeamLog::new();
    drain_owned_list(&mut count, &[10, 0], true, &mut bounds, &mut log);
    assert_eq!(count, 0);
    assert_eq!(bounds, [f32::MAX, f32::MAX, -f32::MAX, -f32::MAX]);
    assert_eq!(log, ["remove_head", "heap_free(10)", "remove_head"]);
}

#[test]
fn swap_header32_fields() {
    let mut f = [0u32; 14];
    f[0] = 0x01020304;
    f[13] = 0x05060708;
    f[4] = 0x090a0b0c; // offset 0x10 is NOT in the canon list
    swap_header32(&mut f);
    assert_eq!(f[0], 0x04030201);
    assert_eq!(f[13], 0x08070605);
    assert_eq!(f[4], 0x090a0b0c);
}

#[test]
fn float_list_add_cases() {
    let (mut item, mut head) = (0.0f32, Vec::new());
    float_list_add(&mut item, &mut head, 0.0);
    assert_eq!(item, 0.0);
    float_list_add(&mut item, &mut head, 5.0);
    assert_eq!(item, 5.0);
    assert!(head.is_empty());
    float_list_add(&mut item, &mut head, 7.0);
    assert_eq!(item, 7.0);
    assert_eq!(head, [5.0]);
}

#[test]
fn counter_bump() {
    let mut log = SeamLog::new();
    assert_eq!(bump_counter(false, 3, true, &mut log), None);
    assert_eq!(bump_counter(true, 3, true, &mut log), Some(4));
    assert_eq!(bump_counter(true, 3, false, &mut log), Some(0));
    assert_eq!(bump_counter(true, 255, true, &mut log), Some(0));
}

#[test]
fn timed_expiry() {
    let mut log = SeamLog::new();
    assert!(timed_form_expired(true, 5, 0, 10, 100, 50, &mut log));
    assert!(timed_form_expired(false, 0, 0, 10, 100, 50, &mut log));
    assert!(!timed_form_expired(false, 5, 1, 10, 100, 50, &mut log));
    assert!(!timed_form_expired(false, 5, 0, 0, 100, 50, &mut log));
    assert!(!timed_form_expired(false, 5, 0, 60, 100, 50, &mut log));
    assert!(timed_form_expired(false, 5, 0, 10, 100, 50, &mut log));
}

#[test]
fn node_list_destroy() {
    let nodes = [(10u32, 1usize), (20, usize::MAX)];
    let mut fields = [1, 2, 3];
    let mut log = SeamLog::new();
    destroy_node_list(&nodes, &mut fields, &mut log);
    assert_eq!(fields, [0, 0, 0]);
    assert_eq!(log, ["node_slot4_destroy(10,1)", "node_slot4_destroy(20,1)"]);
}

#[test]
fn array_record_ctor() {
    let (mut fields, mut count) = ([0; 4], 0);
    let (mut d12, mut d4) = (Vec::new(), Vec::new());
    construct_array_record(&mut fields, &mut count, 2, &[[1u8; 12], [2u8; 12], [3u8; 12]], &[[4u8; 4], [5u8; 4]], &mut d12, &mut d4, [1, 2, 3, 4]);
    assert_eq!(fields, [1, 2, 3, 4]);
    assert_eq!(count, 2);
    assert_eq!(d12.len(), 2);
    assert_eq!(d4.len(), 2);
}
