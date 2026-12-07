use crate::vv101_a0000::m6::*;

#[test]
fn t_destroy_variants() {
    let mut log = vec![];
    destroy_via_cleanup(&mut log);
    destroy_via_base_release(&mut log);
    destroy_terminal(&mut log);
    destroy_tree_object(&mut log);
    destroy_weapon(&mut log);
    assert_eq!(log, ["cleanup", "base_release", "base_release", "call_004a9b30", "release_tree", "call_004bd400"]);
    let mut log = vec![];
    destroy_point_list(true, &mut log);
    assert_eq!(log, ["call_004a3080", "delete_result"]);
    let mut log = vec![];
    destroy_point_list(false, &mut log);
    assert_eq!(log, ["call_004a3080"]);
    let mut log = vec![];
    destroy_with_child(false, &mut log);
    assert!(log.is_empty());
    destroy_with_child(true, &mut log);
    assert_eq!(log, ["child_unlink(this)"]);
}

#[test]
fn t_entry_manager_steps_by_two() {
    let mut flag_out = false;
    let mut counter = 0u32;
    let mut a: [Option<u32>; 16] = Default::default();
    let mut b: [Option<u32>; 16] = Default::default();
    a[0] = Some(10);
    a[1] = Some(11); // odd index: untouched by the step-2 walk
    a[2] = Some(12);
    b[14] = Some(99);
    let mut log = vec![];
    construct_entry_manager(true, &mut flag_out, &mut counter, &mut a, &mut b, &mut log);
    assert!(flag_out);
    assert_eq!(counter, 1);
    assert_eq!(a[0], None);
    assert_eq!(a[1], Some(11));
    assert_eq!(a[2], None);
    assert_eq!(b[14], None);
    assert_eq!(log.len(), 3);
    // second call: counter nonzero, no walk, still increments
    let mut log2 = vec![];
    construct_entry_manager(true, &mut flag_out, &mut counter, &mut a, &mut b, &mut log2);
    assert_eq!(counter, 2);
    assert!(log2.is_empty());
    // flag false: no increment
    construct_entry_manager(false, &mut flag_out, &mut counter, &mut a, &mut b, &mut log2);
    assert_eq!(counter, 2);
    assert!(!flag_out);
}

#[test]
fn t_explosion_ctor_double_reset() {
    let mut settings = ExplosionSettings { force: 9.0, sound_level: 7, ..Default::default() };
    let mut ft = 0u8;
    let mut f70 = 5u32;
    let mut ct = 9u32;
    let mut log = vec![];
    construct_explosion(&mut settings, &mut ft, &mut f70, &mut ct, &mut log);
    assert_eq!(ft, 0x51);
    assert_eq!(f70, 0);
    assert_eq!(ct, 2);
    assert_eq!(settings.force, 0.0);
    assert_eq!(settings.sound_level, 1);
    assert_eq!(log, ["settings_reset", "settings_reset"]);
}

#[test]
fn t_small_ctors() {
    let mut log = vec![];
    let mut ft = 0u8;
    construct_projectile(&mut ft, &mut log);
    assert_eq!(ft, 0x33);
    assert_eq!(log, ["call_004a6330"]);
    let mut sub28 = 9u8;
    let (mut f6c, mut f70, mut f74) = (1u32, 2u32, 3u8);
    let mut log = vec![];
    construct_menu_item(&mut sub28, &mut f6c, &mut f70, &mut f74, &mut log);
    assert_eq!((sub28, f6c, f70, f74), (0, 0, 0, 0));
    assert_eq!(log.len(), 2);
    let mut t = 0u8;
    construct_flora(&mut t, &mut log);
    assert_eq!(t, 0x26);
    let mut t = 0u8;
    construct_lev_spell(&mut t, &mut log);
    assert_eq!(t, 0x4c);
    let mut t = 0u8;
    construct_misc(&mut t, &mut log);
    assert_eq!(t, 0x1f);
    let mut t = 0u8;
    construct_weapon(&mut t, &mut log);
    assert_eq!(t, 0x28);
    let mut ft = 0u8;
    let mut ptrs = [1u32; 4];
    construct_activator(&mut ft, &mut ptrs, &mut log);
    assert_eq!(ft, 0x15);
    assert_eq!(ptrs, [0; 4]);
}

#[test]
fn t_light_and_book_ctors() {
    let mut data = LightData { duration: 5, ..Default::default() };
    let (mut fade, mut sound, mut ty) = (0.0f32, 7u32, 0u8);
    let diffuse = construct_light(&mut data, &mut fade, &mut sound, &mut ty);
    assert_eq!(diffuse, [0.0; 3]);
    assert_eq!(sound, 0);
    assert_eq!(ty, 0x1e);
    assert_eq!(fade, 1.0);
    assert_eq!(data.fov, 90.0);
    assert_eq!(data.duration, 0);
    let mut ft = 0u8;
    let mut d = (9u8, 9i8);
    let mut ct = 9u32;
    construct_book(&mut ft, &mut d, &mut ct);
    assert_eq!(ft, 0x19);
    assert_eq!(d, (0, -1));
    assert_eq!(ct, 0);
}

#[test]
fn t_bounds_ctor() {
    let mut fields = [1u32; 3];
    let mut vptr = 0u32;
    let (mut min, mut max) = ([9.0f32; 2], [8.0f32; 2]);
    construct_bounds(&mut fields, &mut vptr, 42, &mut min, &mut max);
    assert_eq!(fields, [0; 3]);
    assert_eq!(vptr, 42);
    assert_eq!(min, [0.0; 2]);
    assert_eq!(max, [0.0; 2]);
}

#[test]
fn t_copy_form_c0() {
    let mut dst = 0u32;
    let mut log = vec![];
    copy_form_c0(&mut dst, None, &mut log);
    assert_eq!(dst, 0);
    assert!(log.is_empty());
    copy_form_c0(&mut dst, Some(77), &mut log);
    assert_eq!(dst, 77);
    assert_eq!(log, ["copy_base(other)"]);
}

#[test]
fn t_armor_init_gate() {
    let mut log = vec![];
    init_armor_full(true, true, "X", &mut log);
    assert!(log.is_empty());
    init_armor_full(false, true, "Steel", &mut log);
    assert_eq!(log.len(), 9);
    assert!(log[0].contains("Steel"));
    let mut log = vec![];
    init_armor_full(false, false, "Steel", &mut log);
    assert_eq!(log.len(), 8);
    assert_eq!(log[0], "part3c_init(this)");
}

#[test]
fn t_saves_m6() {
    let mut log = vec![];
    save_record_a3f70(Some(3), None, &mut log);
    assert_eq!(log.len(), 10);
    assert!(log.contains(&"save_tag(0x4d414e52,3)".to_string()));
    let mut log = vec![];
    save_record_a7920(Some(1), Some(2), &mut log);
    assert_eq!(log.len(), 8);
    let mut half = 0x1234u16;
    let mut log = vec![];
    save_record_b4da0(true, &mut half, &mut log);
    assert_eq!(half, 0x1234); // swapped twice
    assert_eq!(log.len(), 13);
    let mut log = vec![];
    save_record_b5e20(&mut log);
    assert_eq!(log.len(), 12);
    assert_eq!(log[10], "write_raw(this+0xc0,2)");
}

#[test]
fn t_assign_string() {
    let mut dst = SeamString { data: vec![], len: 0, cap: 10 };
    let mut log = vec![];
    let src = b"abc\0";
    assert!(assign_string(&mut dst, src, 3, &mut log));
    assert_eq!(dst.len, 3);
    assert_eq!(dst.data, src.to_vec());
    // empty source frees and reports false
    let mut log = vec![];
    assert!(!assign_string(&mut dst, b"\0", 0, &mut log));
    assert_eq!(dst.len, 0);
    // grow path
    let mut dst = SeamString { data: vec![], len: 0, cap: 1 };
    let mut log = vec![];
    assert!(assign_string(&mut dst, b"hello\0", 5, &mut log));
    assert_eq!(dst.cap, 5);
    assert!(log[0].starts_with("heap_alloc(6)"));
    // 0xffff length -> strlen
    let mut dst = SeamString { data: vec![], len: 0, cap: 10 };
    let mut log = vec![];
    assert!(assign_string(&mut dst, b"xy\0zz", 0xffff, &mut log));
    assert_eq!(dst.len, 2);
}

#[test]
fn t_eligibility() {
    let globals = [7u32; 12];
    assert!(!form_is_eligible(0x1c, 0, 7, &globals, "", false, false));
    assert!(form_is_eligible(0x1c, 7, 7, &globals, "", false, false));
    assert!(form_is_eligible(4, 1, 0, &globals, "", false, false));
    assert!(form_is_eligible(0x30, 1, 0, &globals, "", false, false));
    assert!(form_is_eligible(0x20, 7, 0, &globals, "", false, false));
    assert!(!form_is_eligible(0x20, 8, 0, &globals, "", false, false));
    assert!(form_is_eligible(0x20, 8, 0, &globals, "", false, true));
    assert!(!form_is_eligible(0x15, 1, 0, &globals, "EditorMarker.NIF", false, false));
    assert!(form_is_eligible(0x15, 1, 0, &globals, "Other.NIF", false, false));
    assert!(form_is_eligible(0x1e, 1, 0, &globals, "", false, false));
    assert!(!form_is_eligible(0x1e, 1, 0, &globals, "", true, false));
}

#[test]
fn t_find_first_of_type() {
    let leaf = |id: u32, chain: Vec<u32>| SearchNode { id, is_node: false, children: vec![], rtti_chain: chain };
    let root = SearchNode {
        id: 0,
        is_node: true,
        rtti_chain: vec![],
        children: vec![
            SearchNode { id: 1, is_node: true, rtti_chain: vec![], children: vec![leaf(11, vec![5, 6])] },
            leaf(12, vec![7]),
        ],
    };
    assert_eq!(find_first_of_type(&root, 6), Some(11));
    assert_eq!(find_first_of_type(&root, 7), Some(12));
    assert_eq!(find_first_of_type(&root, 99), None);
}

#[test]
fn t_state_rank() {
    let mut log = vec![];
    assert_eq!(state_rank(0, None, 0.0, 0.0, &mut log), 2);
    assert_eq!(state_rank(5, Some((2.0, 3.0)), 1.0, 2.0, &mut log), 0);
    assert_eq!(state_rank(5, Some((0.5, 3.0)), 1.0, 2.0, &mut log), 1);
    assert_eq!(state_rank(5, None, 1.0, 2.0, &mut log), 1);
    assert_eq!(state_rank(10, None, 0.0, 0.0, &mut log), 3);
    assert_eq!(state_rank(12, None, 0.0, 0.0, &mut log), 4);
    assert_eq!(state_rank(99, None, 0.0, 0.0, &mut log), 2);
    assert_eq!(log, ["warn_bad_state(99)"]);
}

#[test]
fn t_weapon_quad() {
    let (pos, nbt, uv, colors, idx) = build_weapon_quad([0.0, 0.0], false);
    assert_eq!(pos[0], [-700.0, 0.0, 0.0]);
    assert_eq!(pos[1], [-700.0, 1400.0, 0.0]);
    assert_eq!(pos[3], [700.0, 0.0, 0.0]);
    assert_eq!(nbt[0], [0.0, 1.0, 0.0]);
    assert_eq!(nbt[5], [0.0, 0.0, -1.0]);
    assert_eq!(nbt[9], [1.0, 0.0, 0.0]);
    assert_eq!(uv[0], [1.0, 1.0]);
    assert_eq!(colors[2], [1.0, 1.0, 1.0, 0.0]);
    assert_eq!(idx, [0, 2, 1, 0, 3, 2]);
    let (pos_z, _, _, _, _) = build_weapon_quad([10.0, 100.0], true);
    assert_eq!(pos_z[1], [-50.0, 0.0, 100.0]);
}

#[test]
fn t_copy_weapon() {
    let mut src = WeaponCopyState::default();
    src.fields = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    src.flag04 = 42;
    let mut dst = WeaponCopyState::default();
    let mut text = String::new();
    let mut log = vec![];
    copy_weapon(&mut dst, &src, "abc", &mut text, false, &mut log);
    assert!(log.is_empty());
    copy_weapon(&mut dst, &src, "abc", &mut text, true, &mut log);
    assert_eq!(dst.fields, src.fields);
    assert_eq!(dst.flag04, 42);
    assert_eq!(text, "abc");
    assert_eq!(log.len(), 6);
}
