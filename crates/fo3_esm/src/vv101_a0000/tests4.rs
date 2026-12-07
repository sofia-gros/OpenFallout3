use crate::vv101_a0000::m4::*;

#[test]
fn swap_blocks() {
    let mut f = [0x01020304u32; 16];
    swap_block_ab1b0(&mut f);
    assert!(f.iter().all(|&v| v == 0x04030201));
    let mut g = [0x01020304u32; 23];
    g[0] = 0x01020304;
    g[9] = 0x01020304; // offset 0x24 not in list
    g[16] = 0x01020304; // offset 0x40 not in list
    swap_block_ab2e0(&mut g);
    assert_eq!(g[0], 0x01020304);
    assert_eq!(g[9], 0x01020304);
    assert_eq!(g[16], 0x01020304);
    assert_eq!(g[1], 0x04030201);
    assert_eq!(g[22], 0x04030201);
    assert_eq!(g[20], 0x04030201);
}

#[test]
fn vtable_constructors() {
    let rec = construct_vtable_record([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]);
    assert_eq!(rec.field04, 0x60);
    assert_eq!(rec.field178, 0);
    assert_eq!(rec.seats[12], 13);
    let mut seats = [0; 7];
    let mut log = SeamLog::new();
    construct_guard_record(&mut seats, [7; 7], &mut log);
    assert_eq!(seats, [7; 7]);
    assert_eq!(log, ["guard_construct", "inner_base_call"]);
    let r = construct_global_init([10, 11, 12, 13, 14, 15]);
    assert_eq!(r.type_id, 0x24);
    assert_eq!(r.first, 0x1e);
    assert_eq!(r.third, 0x5a);
    assert_eq!(r.value60, 15);
}

#[test]
fn global_settings_normalize() {
    let mut g = GlobalSettings { flag_9c: 1, flag_38: 0, flag_68: 1, value_90: 7, value_b8: 9, scale_fc: 0.0, scale_a8: 2.0, ..Default::default() };
    assert!(normalize_global_settings(&mut g));
    assert_eq!(g.mode_ec, 1 | 4);
    assert_eq!(g.value_90, 1);
    assert_eq!(g.value_b8, 2);
    assert_eq!(g.scale_fc, 1.0);
    assert_eq!(g.scale_a8, 2.0);
    let mut g = GlobalSettings::default();
    normalize_global_settings(&mut g);
    assert_eq!(g.mode_ec, 4);
}

#[test]
fn sound_level_switch() {
    assert_eq!(sound_level_value(0, [10, 20, 30]), 10);
    assert_eq!(sound_level_value(1, [10, 20, 30]), 20);
    assert_eq!(sound_level_value(2, [10, 20, 30]), 30);
    assert_eq!(sound_level_value(3, [10, 20, 30]), 0);
}

#[test]
fn region_sound_save() {
    let entries = [[1u32, 2, 3], [4, 5, 6]];
    let mut log = SeamLog::new();
    let out = save_region_sounds(Some(9), &entries, false, &mut log);
    assert_eq!(out, entries);
    assert_eq!(log[1], "save_tag(0x4f4d4452,9)");
    // Big-endian: first swap touches sound+flags only, the post-write
    // swap touches all three, so chance ends swapped, sound/flags restored.
    let mut log = SeamLog::new();
    let out = save_region_sounds(None, &entries, true, &mut log);
    assert_eq!(out[0][0], 1);
    assert_eq!(out[0][1], 2);
    assert_eq!(out[0][2], 3u32.swap_bytes());
    let mut log = SeamLog::new();
    save_region_sounds(None, &[], true, &mut log);
    assert_eq!(log.len(), 1);
}

#[test]
fn point_pair_copy() {
    let mut dst = [0.0; 2];
    let mut log = SeamLog::new();
    assert_eq!(copy_point_pair([3.0, 4.0], Some(&mut dst), false, &mut log), Some([3.0, 4.0]));
    assert_eq!(copy_point_pair([3.0, 4.0], None, true, &mut log), Some([3.0, 4.0]));
    assert_eq!(copy_point_pair([3.0, 4.0], None, false, &mut log), None);
}

#[test]
fn list_record_differs_cases() {
    assert!(list_record_differs(None));
    assert!(!list_record_differs(Some((false, false, false, &[1, 2], &[1, 2], false))));
    assert!(list_record_differs(Some((false, false, false, &[1, 2], &[1, 3], false))));
    assert!(list_record_differs(Some((false, false, false, &[1], &[1, 2], false))));
    assert!(list_record_differs(Some((false, false, false, &[1], &[1], true))));
}

#[test]
fn debris_save() {
    let nodes = [Some((5u8, "a.nif", 2u8)), None, Some((1, "", 0)), Some((3, "bb", 4))];
    let mut log = SeamLog::new();
    save_debris_list(&nodes, &mut log);
    assert_eq!(log.len(), 1 + 7 + 7 + 1);
    assert!(log.contains(&"buf[0]=5".to_string()));
    assert!(log.contains(&"buf[4]=4".to_string()));
}

#[test]
fn reference_dispatch() {
    let mut log = SeamLog::new();
    dispatch_reference(0x40000, false, Some(1), &mut log);
    assert!(log.is_empty());
    dispatch_reference(0x00000, true, Some(8), &mut log);
    assert_eq!(log, ["register_node(8,true,true)"]);
    let mut log = SeamLog::new();
    dispatch_reference(0x40000, true, Some(8), &mut log);
    assert_eq!(log, ["call_004b2830(ref)"]);
    let mut log = SeamLog::new();
    dispatch_reference(0x00000, true, None, &mut log);
    assert_eq!(log, ["call_004b2830(ref)"]);
}

#[test]
fn save_variants() {
    let mut data = 0x0102030405060708u64;
    let mut log = SeamLog::new();
    save_record_with_name(true, &mut data, "nm", &mut log);
    assert_eq!(data, 0x0102030405060708); // swapped twice
    assert!(log.iter().any(|l| l == "save_tag_text(0x4d414e4f,nm,3)"));
    let mut log = SeamLog::new();
    save_with_linked_tags([Some(1), None, Some(3), None], &mut log);
    assert_eq!(log.len(), 5 + 2 + 1);
    let mut log = SeamLog::new();
    save_door([Some(1), None, Some(3)], 7, &[10, 11], &mut log);
    assert!(log.contains(&"save_tag(0x4d414e54,10)".to_string()));
    let mut log = SeamLog::new();
    save_wide_record(&mut log);
    assert_eq!(log.len(), 10);
    let mut log = SeamLog::new();
    save_record_offset_part(&mut log);
    assert_eq!(log.len(), 7);
    let mut swapped = [false; 3];
    let mut log = SeamLog::new();
    save_three_blocks(true, &mut swapped, &mut log);
    assert_eq!(swapped, [false; 3]);
    assert_eq!(log.len(), 11);
    let mut half = 0x0102u16;
    let mut log = SeamLog::new();
    assert!(save_armor_variant(true, &mut half, true, &mut log));
    assert_eq!(half, 0x0102);
}

#[test]
fn resolve_bodies() {
    let mut sound = 5;
    let mut log = SeamLog::new();
    resolve_sound(true, &mut sound, 9, &mut log);
    assert!(log.is_empty());
    resolve_sound(false, &mut sound, 0, &mut log);
    assert_eq!(sound, 0);
    assert_eq!(log.len(), 7);
    let (mut f84, mut voice) = (9, 7);
    let mut log = SeamLog::new();
    resolve_voice_type(false, &mut f84, &mut voice, 8, &mut log);
    assert_eq!(f84, 0);
    assert_eq!(voice, 8);
    let mut owner = 12;
    let mut log = SeamLog::new();
    resolve_owner(false, &mut owner, None, &mut log);
    assert_eq!(owner, 0);
    assert!(log[2].starts_with("warn(Unable to find owner form (0000000C)"));
    let mut owner = 12;
    resolve_owner(false, &mut owner, Some(20), &mut SeamLog::new());
    assert_eq!(owner, 20);
}

#[test]
fn convert_from_source_cases() {
    let mut log = SeamLog::new();
    let out = convert_from_source(3, None, Some([1, 2, 3]), [7, 8, 9], None, &mut log);
    assert_eq!(out.field00, 3);
    assert_eq!(out.field04, 0);
    assert_eq!(out.record, Some([1, 2, 3]));
    assert_eq!((out.field0c, out.field10, out.field14), (7, 8, 9));
    assert!(log.contains(&"alloc_record".to_string()));
    let mut log = SeamLog::new();
    let out = convert_from_source(3, Some(4), None, [0, 0, 0], Some([9, 9, 9]), &mut log);
    assert_eq!(out.record, None);
    assert!(log.contains(&"delete_record".to_string()));
}

#[test]
fn door_copy_and_dispatch() {
    let mut items = vec![99];
    let mut tail = [0; 4];
    let mut log = SeamLog::new();
    copy_door(&mut items, &[Some(1), None, Some(2)], &mut tail, [5, 6, 7, 8], true, &mut log);
    assert_eq!(items, [1, 2]);
    assert_eq!(tail, [5, 6, 7, 8]);
    assert_eq!(log.last().unwrap(), "copy_base");
    let mut stored = 0;
    let mut log = SeamLog::new();
    assert_eq!(indirect_dispatch(5, 0, 9, &mut stored, &mut log), 0);
    assert_eq!(stored, 0); // returned before the store
    assert_eq!(indirect_dispatch(5, 3, 9, &mut stored, &mut log), 9);
    assert_eq!(stored, 5);
    assert_eq!(indirect_dispatch(0, 0, 9, &mut stored, &mut log), 9);
    assert_eq!(log.last().unwrap(), "vcall4c(0x800000)");
}
