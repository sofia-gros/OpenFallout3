//! B055 群のテスト。期待値は台帳トレース由来の独立リテラル。

use crate::b055_shadow_light::*;
use crate::b055_shadow_list::*;
use crate::b055_staging_a::*;
use crate::b055_staging_b::*;
use crate::b055_staging_c::*;

#[test]
fn pop_front_back_order() {
    let mut l: RefList<i32> = RefList::default();
    l.push_back(10);
    l.push_back(20);
    l.push_back(30);
    assert_eq!(l.pop_front(), Some(10));
    assert_eq!(l.pop_back(), Some(30));
    assert_eq!(l.count, 1);
    assert_eq!(l.pop_front(), Some(20));
    assert_eq!(l.count, 0);
}

#[test]
fn remove_at_middle_and_element() {
    let mut l: RefList<i32> = RefList::default();
    for v in [1, 2, 3] { l.push_back(v); }
    let pos = l.find_pos(&2);
    let mut p = pos;
    assert_eq!(l.remove_at(&mut p), Some(2));
    assert_eq!(l.count, 2);
    assert_eq!(l.remove_element(&99), Some(99));
    assert_eq!(l.remove_element(&3), Some(3));
}

#[test]
fn activate_pending_moves_last() {
    let mut m: MultiBoundLists<i32> = MultiBoundLists::default();
    m.pending.push_back(1);
    m.pending.push_back(2);
    assert_eq!(m.activate_pending(), Some(2));
    assert_eq!(m.active, vec![2]);
    let mut empty: MultiBoundLists<i32> = MultiBoundLists::default();
    assert_eq!(empty.activate_pending(), None);
}

#[test]
fn scalar_deleting_and_arg_store() {
    let log = std::cell::RefCell::new(Vec::new());
    let r = scalar_deleting_destructor(7, 1, 0x250, |_| log.borrow_mut().push("destroy"), |_, s| {
        assert_eq!(s, 0x250);
        log.borrow_mut().push("free");
    });
    assert_eq!(r, 7);
    assert_eq!(log.borrow().as_slice(), ["destroy", "free"]);
    let mut store = ArgStore::default();
    store.set_first(-5);
    store.set_second(9);
    assert_eq!((store.first, store.second), (-5, 9));
}

#[test]
fn attenuation_cases() {
    let light = LightSample { position: [0.0; 3], color: [0.2, 0.5, 0.3], dimmer: 2.0, radius: 10.0 };
    let mut stored = 0.0;
    assert_eq!(compute_light_attenuation(&mut stored, Some(&light), true, 0, false, [0.0; 3]), 0.0);
    assert_eq!(compute_light_attenuation(&mut stored, Some(&light), false, 1, false, [0.0; 3]), 0.0);
    // 距離なし: max(0.4,1.0,0.6)*1 = 1.0
    assert_eq!(compute_light_attenuation(&mut stored, Some(&light), false, 0, false, [3.0, 4.0, 0.0]), 1.0);
    // 距離あり: length=5, d=0.5, 係数=0.75, *1.0 = 0.75
    let v = compute_light_attenuation(&mut stored, Some(&light), false, 0, true, [3.0, 4.0, 0.0]);
    assert!((v - 0.75).abs() < 1e-6);
}

#[test]
fn shader_range_and_face_bit() {
    assert!(!is_shader_prop_in_range(0));
    assert!(is_shader_prop_in_range(1));
    assert!(is_shader_prop_in_range(11));
    assert!(!is_shader_prop_in_range(12));
    assert_eq!([face_bit(0), face_bit(1), face_bit(2), face_bit(3), face_bit(4), face_bit(5)], [1, 2, 4, 8, 16, 32]);
}

#[test]
fn shadow_defaults_and_translation() {
    let d = shadow_scene_light_defaults(100.0);
    assert_eq!(d.param2, 1.0);
    assert_eq!(d.shadow_light_data, 1.0);
    assert!(!d.flag1);
    assert_eq!(d.spotlight_parameter, 100.0);
    let t = shadow_matrix_translation([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], [2.0, 3.0, 4.0]);
    assert_eq!(t, [-4.0, -3.0, -2.0]);
}

#[test]
fn staging_a_pure() {
    assert_eq!(scale_product_vector(2.0, [1.0, -2.0, 3.0, 4.0]), [2.0, -4.0, 6.0, 8.0]);
    assert_eq!(ValueHolder8::default().value, 8);
    assert_eq!(array_init(5), ArrayInit { initial: 5, grow: 1 });
    let rec = threaded_table_insert(3, 2, true);
    assert_eq!(rec.entry_offset, 32);
    assert_eq!(rec.mode_during, 8);
    assert_eq!(rec.restored_mode, 3);
    assert!(rec.collision_incremented);
    assert_eq!(factory_name_rejected(0x1400_0000, "NiControllerManager"), Some(FactoryReadError::OldAnimationData));
    assert_eq!(factory_name_rejected(0x1401_0001, "NiControllerManager"), None);
    assert_eq!(parse_object_index(0x1402_0005, 0x8003), (3, true));
    assert_eq!(parse_object_index(0x1402_0004, 0x8003), (0x8003, false));
    assert_eq!(owner_array_init(4, true).alloc_bytes, 16);
    let gates = geometry_version_gates(0x0a01_0072);
    assert!(gates.reads_extra_buffer && gates.reads_keep_flags && !gates.reads_vertex_pointer);
    let (mn, mx) = camera_bound_depth([0.0; 3], [0.0; 3], [0.0, 0.0, 1.0], 2.0, 1.0, 11.0, false);
    assert!(((mn - (-0.3)).abs() < 1e-6) && ((mx - 0.1).abs() < 1e-6));
    assert_eq!(camera_bound_depth([0.0; 3], [0.0; 3], [0.0, 0.0, 1.0], 2.0, 1.0, 11.0, true), (0.0, 0.0));
}

#[test]
fn pixel_conversion() {
    let src = [1u8, 2, 3, 4, 5, 6];
    let mut dst = [0u8; 6];
    convert_pixels_bgr(2, 1, &mut dst, &src, 0xFF00, 0xFF00_00);
    assert_eq!(dst, [3, 2, 1, 6, 5, 4]);
    let mut dst2 = [0u8; 6];
    convert_pixels_bgr(2, 1, &mut dst2, &src, 0xFF00, 0xFF);
    assert_eq!(dst2, src);
}

#[test]
fn registry_remove_swap() {
    let mut v = vec![10, 20, 30, 40];
    assert!(registry_remove(&mut v, &20));
    assert_eq!(v, vec![10, 40, 30]);
    assert!(!registry_remove(&mut v, &99));
}

#[test]
fn alloc_inits() {
    assert_eq!(alloc50_init(true).unwrap().size, 0x50);
    assert_eq!(alloc50_init(false), None);
    assert_eq!(alloc54_init(true).unwrap().size, 0x54);
}

#[test]
fn staging_c_defaults() {
    let d = bound_holder_defaults();
    assert_eq!(d.v04, f32::MAX);
    assert_eq!(d.word24, 0xffff);
    assert_eq!(d.marker20, 0xdead_dead);
    let r = range_holder_defaults();
    assert_eq!(r.word06, 1);
    assert_eq!(r.byte08, 3);
    assert_eq!(r.float0c, -1_000_000.0);
    assert_eq!(r.float10, 1_000_000.0);
    assert_eq!(CLONE_PATTERN_A.alloc_size, 0xb0);
    assert_eq!(CLONE_PATTERN_A.copy_len, 0x9c);
    assert_eq!(CLONE_PATTERN_B.copy_len, 0x130);
    assert_eq!(CLONE_PATTERN_C.alloc_size, 0x160);
    assert_eq!(POP_RECORD_SIZE, 0x80);
}

#[test]
fn name_table_and_copy_state() {
    assert_eq!(name_table_for_kind(13), NameTable::First);
    assert_eq!(name_table_for_kind(11), NameTable::Second);
    assert_eq!(name_table_for_kind(18), NameTable::Third);
    assert_eq!(boolean_name(0), "False");
    assert_eq!(boolean_name(-1), "True");
    let mut bytes = [0u8; 32];
    bytes[3..7].copy_from_slice(&42i32.to_le_bytes());
    bytes[7..11].copy_from_slice(&(-7i32).to_le_bytes());
    bytes[23..27].copy_from_slice(&99i32.to_le_bytes());
    let r = copy_state_from(&bytes, 5);
    assert_eq!(r.unaligned[0], 42);
    assert_eq!(r.unaligned[1], -7);
    assert_eq!(r.last_triple_third, 99);
}

#[test]
fn pop_part_cases() {
    let mut src = PopRecord { record_type: 0, count10: 3, ..Default::default() };
    let mut dst = PopRecord::default();
    assert_eq!(pop_part(&mut src, &mut dst, 77, |_| 0), 1);
    assert_eq!(src.count10, 2);
    assert_eq!(dst.count10, 1);
    assert_eq!(dst.field04, 77);
    let mut src1 = PopRecord { record_type: 1, word16: 0x100, ..Default::default() };
    let mut dst1 = PopRecord::default();
    assert_eq!(pop_part(&mut src1, &mut dst1, 0, |_| 0), 1);
    assert_eq!(src1.word16, 0x80);
    assert_eq!(dst1.word16, 0x80);
    let mut src3 = PopRecord { record_type: 3, ..Default::default() };
    let mut dst3 = PopRecord::default();
    assert_eq!(pop_part(&mut src3, &mut dst3, 0, |_| 0), 0);
}

#[test]
fn lazy_and_tag() {
    let mut created = false;
    assert_eq!(lazy_context_size(false, || created = true), 0xb0);
    assert!(created);
    let mut slot = 0usize;
    assign_tag_if_present(Some(&mut slot), 1234);
    assert_eq!(slot, 1234);
    assign_tag_if_present(None, 9);
}
