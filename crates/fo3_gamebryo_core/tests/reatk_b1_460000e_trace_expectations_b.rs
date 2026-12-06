use fo3_gamebryo_core::reatk_b1_460000e::m02::*;
use fo3_gamebryo_core::reatk_b1_460000e::m06::*;
use fo3_gamebryo_core::reatk_b1_460000e::m08::*;
use fo3_gamebryo_core::reatk_b1_460000e::m10::*;
use fo3_gamebryo_core::reatk_b1_460000e::m11::*;

#[test]
fn anim_no_group_and_bad_type() {
    let mut s = AnimLoader::default();
    let mut log = Vec::new();
    assert!(!load_sequence(&mut s, false, &mut log));
    s.has_group = true;
    s.group_type = 0xff;
    s.model_has_name = true;
    assert!(!load_sequence(&mut s, false, &mut log));
    assert_eq!(log, vec!["log_bad_group"]);
}

#[test]
fn anim_queue_path() {
    let mut s = AnimLoader::default();
    s.has_group = true;
    s.group_type = 5;
    let mut log = Vec::new();
    assert!(load_sequence(&mut s, true, &mut log));
    assert!(log.contains(&"enqueue_model"));
}

#[test]
fn anim_group_range_reject() {
    let mut s = AnimLoader::default();
    s.has_group = true;
    s.group_type = 5;
    s.original_field24 = 2;
    let mut log = Vec::new();
    assert!(!load_sequence(&mut s, false, &mut log));
    assert_eq!(log.last().copied(), Some("delete_base"));
}

#[test]
fn skin_no_property_returns_empty() {
    let input = SkinInput::default();
    assert!(adjust_skin_complexion(&input, false).is_empty());
    let mut i2 = SkinInput::default();
    i2.has_property = true;
    i2.biped_none = true;
    assert_eq!(adjust_skin_complexion(&i2, false), vec!["find_property", "get_biped_object"]);
}

#[test]
fn skin_found_sets_textures_in_order() {
    let mut i = SkinInput::default();
    i.has_property = true;
    i.has_npc = true;
    i.found = true;
    i.cast_ok = true;
    i.filename_nonempty = true;
    i.normal_loaded = true;
    let log = adjust_skin_complexion(&i, true);
    let pos = |n: &str| log.iter().position(|&x| x == n).unwrap();
    assert!(pos("set_texture_0_base") < pos("set_normal_0"));
    assert!(pos("set_normal_0") < pos("set_texture_1_race"));
    assert_eq!(log.last().copied(), Some("set_flag_10_true"));
}

#[test]
fn transfer_removes_non_node() {
    let mut c = TransferChild::default();
    c.present = true;
    c.is_node = false;
    let (result, removed, _) = transfer_children(&[c], false, false, false, "upperpat", "onpat", "offpat", false);
    assert_eq!(removed, vec![0]);
    assert_eq!(result, None);
}

#[test]
fn work_gates() {
    let mut g = WorkGlobals::default();
    let mut a = WorkArg::default();
    let mut log = Vec::new();
    assert!(!decal_work(&mut g, &mut a, "pattern", &mut log)); // scale 0
    g.scale_value = 1.0;
    g.max = 10;
    assert!(!decal_work(&mut g, &mut a, "pattern", &mut log)); // no original
    a.has_original = true;
    assert!(decal_work(&mut g, &mut a, "pattern", &mut log)); // no object -> true
}

#[test]
fn load_no_model_returns() {
    let mut s = LoadState::default();
    let mut log = Vec::new();
    load_anim_state(&mut s, &mut log);
    assert!(log.is_empty());
    s.has_model = true;
    s.pending = vec![1, 2];
    load_anim_state(&mut s, &mut log);
    assert_eq!(log.iter().filter(|&&x| x == "load_pending_sequence").count(), 2);
}

#[test]
fn weapon_guards() {
    let i = WeaponInput::default();
    let (log, _, _) = attach_weapon(&i);
    assert!(log.is_empty());
    let mut i2 = WeaponInput::default();
    i2.has_weapon = true;
    i2.form_type = 0x28;
    i2.scene_created = false;
    let (log2, _, _) = attach_weapon(&i2);
    assert_eq!(log2, vec!["attach_form", "create_scene_plain"]);
}
