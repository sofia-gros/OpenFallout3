use fo3_gamebryo_core::reatk_b1_e0000d::m08::*;

fn s43() -> AnimState {
    AnimState { base_type: 43, model_path: "Creatures\\Dog\\Dog.nif".into(), load_list_result: Some(5), ..Default::default() }
}

#[test]
fn f76d0_other_type_none() {
    let mut s = AnimState { base_type: 1, ..Default::default() };
    let mut log = Vec::new();
    assert_eq!(select_animation(&mut s, 77, &mut log), None);
}

#[test]
fn f76d0_type43_not_special1_direct() {
    let mut s = s43();
    let mut log = Vec::new();
    let r = select_animation(&mut s, 77, &mut log);
    assert_eq!(r, Some(5));
    assert_eq!(log, vec!["load_list:Creatures\\Dog\\Dog.nif:1:1:77"]);
}

#[test]
fn f76d0_type43_special1_paths() {
    let mut s = s43();
    s.special1 = true;
    s.weapon_name = Some("Laser".into());
    s.anim_list_result = Some(8);
    let mut log = Vec::new();
    let r = select_animation(&mut s, 77, &mut log);
    assert_eq!(r, Some(8));
    assert_eq!(log, vec![
        "load_anim:Data\\Meshes\\Creatures\\Dog\\MTIdle.KF:Creatures\\Dog\\Dog.nif:0",
        "load_anim:Data\\Meshes\\Creatures\\Dog\\LaserHolster.KF:cb:8",
        "load_anim:Data\\Meshes\\Creatures\\Dog\\PALaserHolster.KF:cb:8",
        "load_anim:Data\\Meshes\\Creatures\\Dog\\Death.KF:Creatures\\Dog\\Dog.nif:8",
    ]);
}

#[test]
fn f76d0_type43_process_weapon_ctx() {
    let mut s = s43();
    s.process_present = true;
    s.level28 = 1;
    s.process_item_present = true;
    s.weapon_ctx = 4242;
    let mut log = Vec::new();
    select_animation(&mut s, 77, &mut log);
    assert_eq!(log, vec!["load_list:Creatures\\Dog\\Dog.nif:1:1:4242"]);
}

#[test]
fn f76d0_type42_npc_male() {
    let mut s = AnimState {
        base_type: 42,
        base_form_id: 8,
        npc_model_path: "Characters\\_Male\\Body.nif".into(),
        load_list_result: Some(6),
        ..Default::default()
    };
    let mut log = Vec::new();
    let r = select_animation(&mut s, 3, &mut log);
    assert_eq!(r, Some(6));
    assert_eq!(log, vec![
        "load_list:Characters\\_Male\\Body.nif:1:1:3",
        "register:Characters\\_Male\\Locomotion\\Male\\IdleAnims",
    ]);
}

#[test]
fn f76d0_type42_child() {
    let mut s = AnimState {
        base_type: 42,
        base_form_id: 8,
        npc_model_path: "Characters\\Kid\\Body.nif".into(),
        is_child: true,
        ..Default::default()
    };
    let mut log = Vec::new();
    select_animation(&mut s, 3, &mut log);
    assert!(log.contains(&"register:Characters\\Kid\\Locomotion\\Child\\IdleAnims".to_string()));
}

#[test]
fn f76d0_type42_player_special() {
    let mut s = AnimState { base_type: 42, base_form_id: 7, special1: true, anim_list_result: Some(2), ..Default::default() };
    let mut log = Vec::new();
    // form_id == 7 -> NOT the special branch (condition is != 7)
    let r = select_animation(&mut s, 3, &mut log);
    assert_eq!(r, s.load_list_result);
    let mut s2 = AnimState { base_type: 42, base_form_id: 9, special1: true, anim_list_result: Some(2), weapon_name: None, ..Default::default() };
    let mut log2 = Vec::new();
    let r2 = select_animation(&mut s2, 3, &mut log2);
    assert_eq!(r2, Some(2));
    assert_eq!(log2[0], "load_anim:Data\\Meshes\\Characters\\_Male\\Locomotion\\MTIdle.kf:Characters\\_Male\\Locomotion\\MTIdle.kf:0");
}
