use crate::m01::*;
use crate::m02::*;
use crate::m03::*;
use crate::m04::*;
use crate::m05::*;
use crate::m06::*;

#[test]
fn pack_and_extract() {
    assert_eq!(pack_index(1, 2, 3, 4), (((1 + 32) << 4) + 2) * 256 + 3);
    assert_eq!(flags_field_12_3(0x7000), 7);
    assert_eq!(flags_field_8_4(0xf00), 15);
    assert_eq!(field_12_3_of_u16(0x5000), 5);
    assert_eq!(bit_11(0x800), 1);
    assert_eq!(bit_17(0), 0);
    assert_eq!(bit_12(0x1000), 1);
    assert_eq!(bit_15(0x8000), 1);
}

#[test]
fn ranges() {
    assert!(type_in_letter_range(0x8e));
    assert!(type_in_letter_range(0x98));
    assert!(!type_in_letter_range(0x99));
    assert!(!type_in_letter_range(0x8d));
    assert!(type_is_special_creature(0xaa));
    assert!(type_is_special_creature(0xb6));
    assert!(!type_is_special_creature(0xb2));
    assert!(type_in_weapon_range(0x5e));
    assert!(!type_in_weapon_range(0x61));
    assert!(byte_in_sound_range(0x11));
    assert!(!byte_in_sound_range(0xff));
    assert!(!byte_in_sound_range(0x1ff));
}

#[test]
fn typed_payload() {
    let p = TypedPayload { data: Some(9), data_type: 2 };
    assert_eq!(p.payload_if_type2(), Some(9));
    assert_eq!(p.payload_if_type0(), None);
    assert_eq!(p.payload_if_type1(), None);
}

#[test]
fn scaled_quantity_clamps() {
    assert_eq!(scaled_quantity(10, 0, 5), 10);
    assert_eq!(scaled_quantity(10, 0x80, 0), 10);
    assert_eq!(scaled_quantity(10, 0x80, 3), 30);
}

#[test]
fn refresh_twelve() {
    let mut t = Vec::new();
    refresh_twelve_slots(&mut t);
    assert_eq!(t.len(), 12);
    assert_eq!(t[0], "refresh-slot:0");
    assert_eq!(t[11], "refresh-slot:11");
}

#[test]
fn bounded_random_paths() {
    assert_eq!(bounded_random(0, 5, 3), 0);
    assert_eq!(bounded_random(0xff, 0x0f, 3), 0xff);
    assert_eq!(bounded_random(5, 5, 3), 4);
    assert_eq!(bounded_random(2, 10, 3), 4);
}

#[test]
fn marker_path() {
    assert_eq!(derive_marker_path(Some("a\\b\\IdleAnims\\x"), "IdleAnims"), "a\\b\\IdleAnims");
    assert_eq!(derive_marker_path(Some("a\\b\\c"), "IdleAnims"), "a\\b\\IdleAnims");
    assert_eq!(derive_marker_path(Some(""), "IdleAnims"), "");
    assert_eq!(derive_marker_path(None, "IdleAnims"), "");
}

#[test]
fn aggregate_flags() {
    let mut entries = vec![
        FlagRecord { id: 1, flags: 2 },
        FlagRecord { id: 2, flags: 4 },
        FlagRecord { id: 1, flags: 1 },
    ];
    let agg = store_flags_aggregate(&mut entries, 1, 8);
    assert_eq!(agg, 8 | 4);
    assert_eq!(entries[0].flags, 8);
    assert_eq!(entries[2].flags, 8);
}

#[test]
fn mini_record_asymmetry() {
    let a = MiniRecord { byte_04: 1, byte_05: 2, field_08: 3, byte_0c: 4 };
    let b = MiniRecord { byte_04: 1, byte_05: 2, field_08: 99, byte_0c: 4 };
    let cast = MiniRecord { byte_04: 0, byte_05: 0, field_08: 3, byte_0c: 4 };
    assert_eq!(mini_record_differs(&a, &b, Some(&cast)), 0);
    assert_eq!(mini_record_differs(&a, &b, None), 1);
}

#[test]
fn sweep_clears() {
    let mut arr = SweepArray {
        data: vec![
            Some(SweepObject { flags: 8, predicate_result: false }),
            Some(SweepObject { flags: 0, predicate_result: true }),
            None,
        ],
        size: 3,
        effective: 2,
    };
    let mut ready = false;
    let mut t = Vec::new();
    sweep_array(&mut arr, &mut ready, &mut t);
    assert!(ready);
    assert!(arr.data[0].is_none());
    assert!(arr.data[1].is_none());
    assert_eq!(arr.effective, 0);
    assert!(t.iter().any(|e| e == "slot34-call:1"));
}

#[test]
fn sequence_validation() {
    let expected = vec![Some(7), Some(8)];
    let groups = vec![MatchGroup {
        kind: 1,
        actions: vec![
            Some(MatchAction { id: 7, accepts: true }),
            Some(MatchAction { id: 8, accepts: true }),
        ],
    }];
    assert!(validate_sequence(Some(&expected), &groups, &[0]));
    let bad = vec![Some(9), Some(8)];
    assert!(!validate_sequence(Some(&bad), &groups, &[0]));
    assert!(validate_sequence(None, &groups, &[0]));
}

#[test]
fn value_holder_replacement() {
    let values = |id: u32| -> [f32; 2] {
        if id == 1 { [3.0, 4.0] } else { [5.0, 6.0] }
    };
    let mut h = ValueHolder { current_id: Some(1), alternate_id: None, cached: 3.0, flag_events: vec![] };
    let mut t = Vec::new();
    replace_current_value(&mut h, Some(2), false, &values, 0, &mut t);
    assert_eq!(h.current_id, Some(2));
    assert_eq!(h.alternate_id, Some(1));
    assert_eq!(h.cached, 5.0);
    assert_eq!(h.flag_events, vec!["set:0x2000000".to_string()]);
}

#[test]
fn anim_dir_loader() {
    let mut t = Vec::new();
    assert_eq!(load_anim_directory(false, false, Some("x"), Some(42), false, &mut t), Some(42));
    let mut t2 = Vec::new();
    let r = load_anim_directory(false, false, Some("a\\b"), None, true, &mut t2);
    assert_eq!(r, Some(1));
    assert!(t2.iter().any(|e| e == "register:a\\IdleAnims"));
    let mut t3 = Vec::new();
    assert_eq!(load_anim_directory(true, false, Some("a"), None, false, &mut t3), None);
}

#[test]
fn drain() {
    let mut nodes = vec![
        DrainNode { data: Some(10), next: Some(1) },
        DrainNode { data: Some(11), next: None },
    ];
    let mut t = Vec::new();
    drain_list(&mut nodes, 0, &mut t);
    assert!(nodes[0].data.is_none());
    assert!(nodes[0].next.is_none());
    assert_eq!(t.len(), 6);
}

#[test]
fn group_action() {
    let mut table = [0u32; 256];
    table[10] = 7;
    assert!(group_is_action(&table, 74));
    assert!(group_is_action(&table, 10));
    assert!(!group_is_action(&table, 255));
    assert!(!group_is_action(&table, 11));
}

#[test]
fn priority_and_gate() {
    assert_eq!(map_priority_flag(0x200), 0x2000000);
    assert_eq!(map_priority_flag(0x210), 0x10);
    assert_eq!(map_priority_flag(0), 0);
    let counts = [0u32, 3];
    let mut t = Vec::new();
    assert!(parameter_gate(1, 5, 1, 3, &counts, &[true, true, true], Some(5), &mut t));
    let mut t2 = Vec::new();
    assert!(!parameter_gate(1, 5, 1, 3, &counts, &[true, true, true], Some(6), &mut t2));
    assert_eq!(t2.len(), 2);
}

#[test]
fn comparators() {
    assert_eq!(compare_items(1, 0, 0, 2, 0, 0), -1);
    assert_eq!(compare_items(1, 5, 0, 1, 3, 0), -1);
    assert_eq!(compare_items(1, 5, 7, 1, 5, 9), -1);
    assert_eq!(compare_items(1, 5, 7, 1, 5, 7), 0);
    assert_eq!(compare_entries(1, 2, 3, 2), -1);
    assert_eq!(compare_entries(5, 2, 3, 2), 1);
    assert_eq!(compare_entries(3, 2, 3, 2), 0);
}

#[test]
fn sweep_items_restart() {
    let mut done = false;
    let mut items = vec![
        SweepItem { kind: 0x28, flags: 0x20, compare_fails: true },
        SweepItem { kind: 0x28, flags: 0x20, compare_fails: false },
        SweepItem { kind: 1, flags: 0, compare_fails: false },
    ];
    let mut t = Vec::new();
    sweep_matching_items(&mut done, true, &mut items, &mut t);
    assert!(done);
    assert_eq!(items.len(), 2);
}

#[test]
fn float_pair_swap() {
    let mut t = Vec::new();
    let out = save_float_pair(3, 1.0, 2.0, true, &mut t);
    assert_eq!(out[..4], 1.0f32.to_bits().swap_bytes().to_le_bytes());
    assert_eq!(out[4..], 2.0f32.to_bits().swap_bytes().to_le_bytes());
}

#[test]
fn data_differs_tail() {
    let a = DataSet { records_equal: vec![true], names: vec!["x".into()], lead_byte: 1 };
    let b = DataSet { records_equal: vec![true], names: vec!["x".into()], lead_byte: 2 };
    assert!(data_differs(&a, &b));
    let c = DataSet { records_equal: vec![true], names: vec!["x".into()], lead_byte: 1 };
    assert!(!data_differs(&a, &c));
}

#[test]
fn m06_checks() {
    use crate::m06::*;
    assert!(type_in_large_set(0x2a));
    assert!(!type_in_large_set(0x2c));
    assert_eq!(set_clear_high_flag(0, true), 0x80000);
    assert_eq!(set_clear_high_flag(0x80000, false), 0);
    assert!(query_valid(true, &[Some(QueryItem { record_type: 0x46, check_result: true })]));
    assert!(!query_valid(true, &[Some(QueryItem { record_type: 0x46, check_result: false })]));
    assert_eq!(acceptance_test(0, 0, false, false), true);
    assert_eq!(acceptance_test(2, 1 << 21, false, true), false);
    assert_eq!(flag_bit5_if_type43(43, 0x20), 1);
    assert_eq!(flag_bit5_if_type43(42, 0x20), 0);
    assert!(model_extension_matches("a/b.nif", ".nif"));
    assert!(!model_extension_matches("a/b.kf", ".nif"));
    let mut t = Vec::new();
    let mut slots: [Option<u32>; 15] = [None; 15];
    slots[3] = Some(9);
    delete_all_slots(&mut slots, &mut t);
    assert!(slots.iter().all(|s| s.is_none()));
    assert_eq!(t.len(), 1);
}

#[test]
fn m07_m09_checks() {
    use crate::m07::*;
    use crate::m09::*;
    assert!(flag_bit23_if_type2b(0x2b, 1 << 23));
    assert!(!flag_bit23_if_type2b(0x2a, 1 << 23));
    assert_eq!(composite_size(2, 10, 5), 19);
    assert_eq!(evaluate_conditions(&[(0x46, 1.0), (0x46, 0.0)]), false);
    assert_eq!(evaluate_conditions(&[(0x10, 0.0)]), true);
    assert_eq!(npc_health(0, 100, true, 5, 10.0, 2.0, 3.0), (15.0f32 * 2.0 + 100.0) as i32);
    assert_eq!(npc_health(5, 0, true, 5, 10.0, 2.0, 3.0), 0);
    let mut state = ResizeState { has_data: true, size: 10, capacity: 16 };
    let mut t = Vec::new();
    resize_array(&mut state, 4, true, &mut t);
    assert_eq!(state.size, 4);
    assert_eq!(state.capacity, 4);
    let mut order = Vec::new();
    let mut slots: [Option<bool>; 22] = [None; 22];
    for i in 0..22 { slots[i] = Some(true); }
    init_worn_objects(true, true, &slots, &mut order);
    let visited: Vec<i32> = order.iter().filter_map(|e| e.strip_prefix("fetch-slot:")).map(|s| s.parse().unwrap()).collect();
    assert_eq!(visited, vec![0, 1, 2, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 3, 5]);
    let mut t2 = Vec::new();
    let rec = read_slsd_record(Some(0x44534c53), true, [1u8; 0x18], &mut t2);
    assert!(rec.is_some());
    assert_eq!(read_slsd_record(Some(0x44534c53), false, [1u8; 0x18], &mut Vec::new()).unwrap()[0], 1);
    assert!(read_slsd_record(Some(1), false, [0u8; 0x18], &mut Vec::new()).is_none());
}

#[test]
fn m10_m14_checks() {
    use crate::m10::*;
    use crate::m12::*;
    use crate::m13::*;
    use crate::m14::*;
    let mut t = Vec::new();
    let mut bank = [0u32; 7];
    rearm_slots(&mut bank, &mut t);
    assert_eq!(bank, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0, 0, 0]);
    let mut arr = ItemArrayState { has_data: false, size: 0, capacity: 0 };
    let mut t2 = Vec::new();
    resize_item_array(&mut arr, 10, false, &mut t2);
    assert_eq!((arr.size, arr.capacity), (10, 10));
    resize_item_array(&mut arr, 3, true, &mut t2);
    assert_eq!((arr.size, arr.capacity), (3, 10));
    assert_eq!(serialised_size(Some("abcd"), None, ""), ((4 + 0x1d) as u16 as u32) + 1);
    assert_eq!(form_value(Some(30), false, false, 0.0), 100.0);
    assert_eq!(form_value(Some(41), true, false, 0.0), 1.0);
    assert_eq!(form_value(None, true, true, 5.0), 0.0);
    assert_eq!(membership_predicate(true, 0, 0), 1);
    assert_eq!(membership_predicate(true, 0, 2), 0);
    assert_eq!(membership_predicate(false, 0, 0), 0);
    let mut list = vec![9];
    let mut byte = 0u8;
    let mut t3 = Vec::new();
    copy_race_list(Some((7, vec![1, 2, 3])), &mut byte, &mut list, &mut t3);
    assert_eq!(list, vec![3, 2, 1]);
    assert_eq!(byte, 7);
    let mut words = vec![0x1ci16, 5, 3, 9];
    let mut offset = 0u32;
    let mut t4 = Vec::new();
    let read = read_script_token(&words, &mut offset, false, Some((true, false)), None, &mut t4);
    assert!(read.is_some());
    assert_eq!(offset, 8);
}
