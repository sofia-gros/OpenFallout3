use crate::vv101_a0000::m9::*;

#[test]
fn t_global_ref_cleanup() {
    let mut log = vec![];
    global_ref_cleanup(false, None, false, false, &mut log);
    assert!(log.is_empty());
    let mut log = vec![];
    global_ref_cleanup(true, Some(true), true, true, &mut log);
    assert_eq!(log, ["call_004b8970", "cell_interior_call", "play_effect_sound(0x121)", "sound_set_flag(false)", "global_update"]);
    let mut log = vec![];
    global_ref_cleanup(true, Some(false), false, false, &mut log);
    assert_eq!(log, ["call_004b8970", "cell_exterior_call"]);
}

#[test]
fn t_purge_registry() {
    let mut log = vec![];
    let times = purge_registry(&[true, false, true], 100.0, true, &mut log);
    assert_eq!(times, [99.0, 0.0, 99.0]);
    assert!(log.contains(&"removed_add_head(1)".to_string()));
    assert!(log.contains(&"registry_remove(1)".to_string()));
    assert!(log.contains(&"registry_clear_group".to_string()));
    let idx_act = log.iter().position(|l| l == "item_activate(0)").unwrap();
    let idx_rem = log.iter().position(|l| l == "registry_remove(1)").unwrap();
    assert!(idx_act < idx_rem);
}

#[test]
fn t_queue_teleport_task() {
    let mut flag = false;
    let mut log = vec![];
    queue_teleport_task(false, true, Some(true), &mut flag, &mut log);
    assert!(log.is_empty());
    queue_teleport_task(true, false, Some(true), &mut flag, &mut log);
    assert!(log.is_empty());
    queue_teleport_task(true, true, Some(true), &mut flag, &mut log);
    assert!(flag);
    assert!(log.contains(&"task_cell=cell".to_string()));
    assert!(log.contains(&"global_interior=true".to_string()));
    let mut log = vec![];
    queue_teleport_task(true, true, None, &mut flag, &mut log);
    assert!(!flag);
    assert!(log.contains(&"task_world=world".to_string()));
}

#[test]
fn t_hack_response() {
    let mut log = vec![];
    hack_response(false, true, 0, &mut log);
    hack_response(true, false, 0, &mut log);
    assert!(log.is_empty());
    hack_response(true, true, 1, &mut log);
    assert_eq!(log, ["call_0061d5a0(3,ref,0,0,1)", "call_0044e120(ref,actor)"]);
    let mut log = vec![];
    hack_response(true, true, 3, &mut log);
    assert_eq!(log[0], "call_0061d5a0(2,ref,0,0,1)");
    let mut log = vec![];
    hack_response(true, true, 4, &mut log);
    assert_eq!(log.len(), 3);
    assert_eq!(log[2], "call_0044e120(ref,actor)");
    let mut log = vec![];
    hack_response(true, true, 9, &mut log);
    assert_eq!(log, ["call_0044e120(ref,actor)"]);
}

fn term_seams() -> TerminalActivateSeams {
    TerminalActivateSeams {
        busy: false,
        target_kind: 0,
        is_player: false,
        difficulty: 0,
        second_check: false,
        has_owner: false,
        not_blocked: true,
        flags99: 0,
        owner_is_faction: false,
        faction_test: false,
        owner_rank: 0,
    }
}

#[test]
fn t_terminal_activate() {
    let mut log = vec![];
    let mut s = term_seams();
    s.busy = true;
    assert!(!terminal_activate(&s, &mut log));
    let mut s = term_seams();
    s.target_kind = 1;
    assert!(terminal_activate(&s, &mut log));
    assert_eq!(log, ["activation_run(target,user)"]);
    let mut log = vec![];
    let mut s = term_seams();
    s.is_player = true;
    s.difficulty = 4;
    assert!(terminal_activate(&s, &mut log));
    assert_eq!(log.len(), 3);
    let mut log = vec![];
    let mut s = term_seams();
    s.is_player = true;
    s.second_check = true;
    assert!(!terminal_activate(&s, &mut log));
    // crime: non-faction owner with rank 3 -> report
    let mut log = vec![];
    let mut s = term_seams();
    s.has_owner = true;
    s.owner_rank = 3;
    assert!(terminal_activate(&s, &mut log));
    assert!(log.contains(&"player_report_crime".to_string()));
    // rank 2 -> no crime
    let mut log = vec![];
    let mut s = term_seams();
    s.has_owner = true;
    s.owner_rank = 2;
    assert!(terminal_activate(&s, &mut log));
    assert!(!log.contains(&"player_report_crime".to_string()));
    // faction passing test -> no crime; failing -> crime
    let mut log = vec![];
    let mut s = term_seams();
    s.has_owner = true;
    s.owner_is_faction = true;
    s.faction_test = true;
    assert!(terminal_activate(&s, &mut log));
    assert!(!log.contains(&"player_report_crime".to_string()));
    let mut log = vec![];
    let mut s = term_seams();
    s.has_owner = true;
    s.owner_is_faction = true;
    s.faction_test = false;
    assert!(terminal_activate(&s, &mut log));
    assert!(log.contains(&"player_report_crime".to_string()));
    // flags bit 1 set suppresses the crime evaluation
    let mut log = vec![];
    let mut s = term_seams();
    s.has_owner = true;
    s.owner_rank = 3;
    s.flags99 = 2;
    assert!(terminal_activate(&s, &mut log));
    assert!(!log.contains(&"player_report_crime".to_string()));
}

#[test]
fn t_use_skill_book() {
    let mut log = vec![];
    assert!(!use_skill_book(false, false, false, 40, 40, 100, 1.0, &mut log));
    assert!(!use_skill_book(true, true, false, 40, 40, 100, 1.0, &mut log));
    assert_eq!(log, ["show_message(combat_msg,2.0)"]);
    let mut log = vec![];
    assert!(use_skill_book(true, false, false, 40, 40, 100, 1.0, &mut log));
    assert!(log.contains(&"mod_actor_value(40,1)".to_string()) || log.iter().any(|l| l.starts_with("mod_actor_value(40")));
    // raw 255 -> no effect
    let mut log = vec![];
    assert!(!use_skill_book(true, false, false, 255, 0, 100, 1.0, &mut log));
    // index out of range
    assert!(!use_skill_book(true, false, false, 40, 100, 100, 1.0, &mut log));
    // actor value at cap
    assert!(!use_skill_book(true, false, false, 40, 40, 200, 1.0, &mut log));
}

#[test]
fn t_apply_scaled_amount() {
    let mut g = ScaleGlobals::default();
    let mut obj = ScaledObject::default();
    apply_scaled_amount(false, 5, &g, &mut obj);
    assert_eq!(obj, ScaledObject::default());
    g.mode_ec = 1 | 2 | 4;
    g.base_48 = 3.0;
    g.scale_fc = 2.0;
    g.mode_90 = 0;
    g.base_c8 = 7.0;
    g.scale_a8 = 1.0;
    g.mode_b8 = 0;
    g.base_80 = 11.0;
    let mut obj = ScaledObject::default();
    apply_scaled_amount(true, 5, &g, &mut obj);
    assert_eq!(obj.field_f0, 3.0);
    assert_eq!(obj.field_f4, 7.0);
    assert_eq!(obj.field_f8, 11.0);
    assert_eq!(obj.field_a8, 3 + 1 + 1);
    // mode_90 = 2 -> base / v^2, v = 5*2 = 10 -> 7/100
    g.mode_90 = 2;
    let mut obj = ScaledObject::default();
    apply_scaled_amount(true, 5, &g, &mut obj);
    assert!((obj.field_f4 - 0.07).abs() < 1e-6);
    // mode_b8 default branch -> base / w^2, w = 5 -> 11/25
    g.mode_b8 = 9;
    let mut obj = ScaledObject::default();
    apply_scaled_amount(true, 5, &g, &mut obj);
    assert!((obj.field_f8 - 11.0 / 25.0).abs() < 1e-6);
    // zero amount with division mode -> 0.01 fallback
    g.mode_90 = 1;
    let mut obj = ScaledObject::default();
    apply_scaled_amount(true, 0, &g, &mut obj);
    assert_eq!(obj.field_f4, 0.01);
}

#[test]
fn t_shader_walks() {
    let leaf = |t: i32, k: i32| ShaderNode { is_leaf: true, property: Some((t, k)), children: vec![] };
    let root = ShaderNode { is_leaf: false, property: None, children: vec![leaf(7, 42), leaf(6, 42), leaf(11, 43)] };
    let mut log = vec![];
    clear_matching_shaders(&root, 42, &mut log);
    assert_eq!(log, ["shader_clear(0)"]);
    let node = ApplyNode { is_leaf: true, record: Some(8), second_ptr_matches: None, children: vec![] };
    let mut log = vec![];
    apply_to_matching(&node, 5, 0, &mut log);
    assert_eq!(log, ["record_apply(5)"]);
    let mut log = vec![];
    apply_to_matching(&node, 5, 0x20, &mut log);
    assert!(log.is_empty()); // bit 5 set, no second match
    let node2 = ApplyNode { is_leaf: true, record: Some(8), second_ptr_matches: Some(true), children: vec![] };
    apply_to_matching(&node2, 5, 0x20, &mut log);
    assert_eq!(log, ["record_apply(5)"]);
    let node3 = ApplyNode { is_leaf: true, record: Some(3), second_ptr_matches: None, children: vec![] };
    let mut log = vec![];
    apply_to_matching(&node3, 5, 0, &mut log);
    assert!(log.is_empty());
}

#[test]
fn t_weapon_origin() {
    let s = WeaponPointSeams { ref_pos: [1.0, 2.0, 3.0], is_actor: true, is_player: false, has_process: true, weapon_type: 10, actor_height: 100.0, node_world: None };
    let mut log = vec![];
    assert_eq!(weapon_origin(&s, &mut log), [1.0, 2.0, 103.0]);
    assert_eq!(log, ["actor_weapon_bone", "process_weapon_node(bone)"]);
    let s = WeaponPointSeams { node_world: Some([9.0, 9.0, 9.0]), ..s };
    let mut log = vec![];
    assert_eq!(weapon_origin(&s, &mut log), [9.0, 9.0, 9.0]);
    let s = WeaponPointSeams { ref_pos: [0.0; 3], is_actor: false, is_player: false, has_process: false, weapon_type: 0, actor_height: 0.0, node_world: None };
    let mut log = vec![];
    weapon_origin(&s, &mut log);
    assert_eq!(log, ["call_004bd280(root)"]);
    let s = WeaponPointSeams { has_process: true, ..s };
    let mut log = vec![];
    weapon_origin(&s, &mut log);
    assert_eq!(log, ["ref_magic_node"]);
}

#[test]
fn t_activation_gate() {
    let mut log = vec![];
    let s = ActivationSeams { has_form: false, target_is_actor: false, is_player_target: false, source_forced: false, source_z: 0.0, actor_height_sum: 0.0, permitted: true, activate_result: true };
    assert!(!activation_gate(&s, &mut log));
    let s = ActivationSeams { has_form: true, ..s };
    assert!(activation_gate(&s, &mut log));
    assert_eq!(log, ["form_activate(source,target,allow,a,b)"]);
    // actor target, not permitted -> false, teardown logged before return
    let mut log = vec![];
    let s = ActivationSeams { has_form: true, target_is_actor: true, is_player_target: false, source_forced: false, source_z: 50.0, actor_height_sum: 100.0, permitted: false, activate_result: true };
    assert!(!activation_gate(&s, &mut log));
    assert!(log.contains(&"set_activation_mode(0)".to_string()));
    assert!(log.contains(&"set_activation_mode(-1)".to_string()));
    // forced source -> mode 1
    let mut log = vec![];
    let s = ActivationSeams { source_forced: true, permitted: true, is_player_target: true, ..s };
    assert!(activation_gate(&s, &mut log));
    assert!(log.contains(&"set_activation_mode(1)".to_string()));
    assert!(log.contains(&"player_aim(1,1)=0.0".to_string()));
}

#[test]
fn t_pick_leveled() {
    let entry = |level: i32, form: u32, count: u16| Some(LevEntry { level, form, count, id_matches: true, sub_pick: None });
    let mut out = (0u32, 0u16);
    let mut log = vec![];
    // chance-none roll hits -> early return
    pick_leveled(50, &[10], 10, &[entry(1, 100, 1)], false, &[], &mut out, &mut log);
    assert_eq!(out, (0, 0));
    // single candidate at best level
    let mut out = (0u32, 0u16);
    pick_leveled(0, &[0], 10, &[entry(1, 100, 3)], false, &[], &mut out, &mut log);
    assert_eq!(out, (100, 3));
    // entry above level stops the walk
    let mut out = (0u32, 0u16);
    pick_leveled(0, &[0], 5, &[entry(9, 100, 1)], false, &[], &mut out, &mut log);
    assert_eq!(out, (0, 0));
    // null entry stops the walk
    let mut out = (0u32, 0u16);
    pick_leveled(0, &[0], 10, &[None, entry(1, 100, 1)], false, &[], &mut out, &mut log);
    assert_eq!(out, (0, 0));
    // two same-level candidates: pick roll 1 selects the second
    let mut out = (0u32, 0u16);
    pick_leveled(0, &[1], 10, &[entry(5, 100, 1), entry(5, 200, 2)], false, &[], &mut out, &mut log);
    assert_eq!(out, (200, 2));
    // recurse into sub-list scales the count
    let mut e = entry(5, 100, 3).unwrap();
    e.sub_pick = Some((300, 2));
    let mut out = (0u32, 0u16);
    pick_leveled(0, &[0], 10, &[Some(e)], true, &[], &mut out, &mut log);
    assert_eq!(out, (300, 6));
}
