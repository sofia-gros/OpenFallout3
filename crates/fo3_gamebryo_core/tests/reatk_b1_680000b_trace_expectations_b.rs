//! トレース期待値 B（m04–m07）。
use fo3_gamebryo_core::reatk_b1_680000b::m04::*;
use fo3_gamebryo_core::reatk_b1_680000b::m05::*;
use fo3_gamebryo_core::reatk_b1_680000b::m06::*;
use fo3_gamebryo_core::reatk_b1_680000b::m07::*;
use fo3_gamebryo_core::reatk_b1_680000b::Log;

#[test]
fn node_value_scales_by_100() {
    let mut log: Log = Vec::new();
    let v = node_value_689260(true, 25.0, 1500, &mut log);
    assert_eq!(v, Some((13, 0.25, 1.5)));
    assert_eq!(node_value_689260(false, 25.0, 0, &mut Vec::new()), None);
}

#[test]
fn map_clamp_defaults_and_radius() {
    // ノード無し → 中心 (800,475) 半径 325
    let g = MapGeom { center: None, frame: None, scale_x: 100.0, scale_y: 100.0 };
    let (x, y) = map_clamp_689380(&g, &mut |_| (0.0, 0.0), 800, 475);
    assert_eq!((x, y), (800.0, 475.0));
    let (x2, y2) = map_clamp_689380(&g, &mut |_| (0.0, 0.0), 800 + 650, 475);
    assert!((x2 - 1125.0).abs() < 0.01 && (y2 - 475.0).abs() < 0.01);
}

#[test]
fn t_map_inside_689650() {
    let g = MapGeom { center: None, frame: None, scale_x: 100.0, scale_y: 100.0 };
    // cursor (0,0): offset = ((50+0)-800, (100-(50+0))-475) = (-750,-425) → 外
    assert!(!map_inside_689650(&g, &mut |_| (0.0, 0.0), false, false, 0.0, 0.0));
    assert!(map_inside_689650(&g, &mut |_| (0.0, 0.0), true, false, 0.0, 0.0));
}

#[test]
fn render_flush_689910_order() {
    let mut log: Log = Vec::new();
    render_flush_689910(true, true, 1, 1, &mut log);
    assert_eq!(log[0], "vf188");
    assert_eq!(log[log.len() - 1], "aad3d0");
    let mut log2: Log = Vec::new();
    render_flush_689910(false, true, 1, 1, &mut log2);
    assert!(log2.is_empty());
}

#[test]
fn t_teardown_689c10() {
    let mut log: Log = Vec::new();
    let cleared = teardown_689c10(&mut log);
    assert_eq!(cleared, (false, false, false));
    assert_eq!(log.len(), 7);
}

#[test]
fn t_selection_compare_689d00() {
    // 選択なし → 0
    let r = selection_compare_689d00(false, true, (0.5, 0.5), 100.0, 100.0, 10.0, &[], &[], &mut |p| p);
    assert_eq!(r, 0);
    // 第1リストで最近接 5.0 相当、第2リストはもっと近い → 1
    let first = vec![(true, Some((0.5f32, 0.5f32)))];
    let second = vec![(false, Some((0.01f32, 0.995f32)))];
    let r2 = selection_compare_689d00(true, true, (0.5, 0.5), 100.0, 100.0, 10.0, &first, &second, &mut |p| p);
    assert_eq!(r2, 1);
    // 第2リストが遠い → -1
    let second_far = vec![(false, Some((0.9f32, 0.1f32)))];
    let r3 = selection_compare_689d00(true, true, (0.5, 0.5), 100.0, 100.0, 0.001, &first, &second_far, &mut |p| p);
    assert_eq!(r3, -1);
}

#[test]
fn t_anim_controller_68a0f0() {
    let mut time = 1.0f32;
    let mut log: Log = Vec::new();
    anim_controller_68a0f0(true, 2, true, &mut time, 0.5, Some(0), &mut log);
    assert_eq!(time, 1.5);
    assert_eq!(log, ["seq_update", "ctrl_update", "node_update"]);
    let mut log2: Log = Vec::new();
    let mut t2 = 0.0f32;
    anim_controller_68a0f0(false, 2, true, &mut t2, 0.5, None, &mut log2);
    assert_eq!(log2, ["node_update"]);
}

#[test]
fn t_set_anim_68a2b0() {
    let mut log: Log = Vec::new();
    let (anim, timer) = set_anim_68a2b0(1, true, true, &mut log);
    assert_eq!((anim, timer), (1, 0.0));
    assert_eq!(log, ["deactivate_all", "activate_seq", "set_active", "reset_seq", "geom_update"]);
}

#[test]
fn decal_68a510() {
    let mut log: Log = Vec::new();
    let p = place_decal_68a510(10.0, 20.0, true, 2.0, 3.0, Some((1.0, 2.0, 3.0)), (9.0, 9.0, 9.0), 0, &mut log);
    assert_eq!(p.pos, (1.0, 2.0, 13.0));
    assert_eq!(p.tex_good, true);
    assert_eq!(p.scale, (0.5, 0.5));
    assert_eq!(p.angle, 0.0);
    let p2 = place_decal_68a510(10.0, 20.0, false, 2.0, 3.0, None, (9.0, 9.0, 9.0), 1_000_000, &mut Vec::new());
    assert_eq!(p2.pos, (9.0, 9.0, 9.0));
    assert!((p2.angle - 0.0014629181).abs() < 1e-6);
}

#[test]
fn text_edit_68cc10() {
    let mut log: Log = Vec::new();
    assert!(open_text_edit_68cc10(true, true, true, true, 6006.0, 3.0, 12.9, &mut log));
    assert!(log.contains(&"set_depth"));
    let mut log2: Log = Vec::new();
    assert!(!open_text_edit_68cc10(false, true, false, false, 0.0, 0.0, 0.0, &mut log2));
}

#[test]
fn message_open_68d080_found_index() {
    let mut inp = MsgIn::default();
    inp.root_present = true;
    inp.menu_id_ok = true;
    inp.flag = true;
    inp.list_present = true;
    inp.target_index = Some(2);
    inp.item_count = 4;
    let mut log: Log = Vec::new();
    let out = open_message_68d080(&inp, &mut log);
    assert!(out.ret);
    assert_eq!((out.unk48, out.unk4c), (2, 4));
    assert!(log.contains(&"counter_text"));
}

#[test]
fn message_open_68d080_no_target() {
    let mut inp = MsgIn::default();
    inp.root_present = true;
    inp.menu_id_ok = true;
    inp.item_count = 2;
    let out = open_message_68d080(&inp, &mut Vec::new());
    assert!(!out.ret);
    assert_eq!(out.unk4c, 0);
}

#[test]
fn t_cmp_distance_68d860() {
    let d = |a: (f32, f32, f32), b: (f32, f32, f32)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2) + (a.2 - b.2).powi(2)).sqrt();
    assert_eq!(cmp_distance_68d860((0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (2.0, 0.0, 0.0), &d), -1);
    assert_eq!(cmp_distance_68d860((0.0, 0.0, 0.0), (2.0, 0.0, 0.0), (1.0, 0.0, 0.0), &d), 1);
    assert_eq!(cmp_distance_68d860((0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 0.0, 0.0), &d), 0);
}

#[test]
fn t_find_node_68e650() {
    let nodes = vec![
        NodeE { has_next: true, data: Some(10) },
        NodeE { has_next: true, data: Some(20) },
        NodeE { has_next: false, data: None },
    ];
    assert_eq!(find_node_68e650(true, true, &nodes, 100, &mut |v| v * 5), Some(1));
    assert_eq!(find_node_68e650(false, true, &nodes, 100, &mut |v| v * 5), None);
    assert_eq!(find_node_68e650(true, true, &nodes, 7, &mut |v| v * 5), None);
}

#[test]
fn t_add_entry_694bf0() {
    let mut inp = AddEntry2In::default();
    inp.parent_present = true;
    inp.template_name = Some("tpl");
    inp.list_count_after = 1;
    inp.visible = 2.0;
    let mut log: Log = Vec::new();
    let out = add_entry_694bf0(&mut inp, &mut log);
    assert!(out.placed);
    assert_eq!(out.fac_value, Some(0));
    assert!(log.contains(&"visible_link"));
    let mut inp2 = AddEntry2In::default();
    assert!(!add_entry_694bf0(&mut inp2, &mut Vec::new()).placed);
}

#[test]
fn sound_offset_697360() {
    let mut a118 = [0.0f32; 4];
    let mut a124 = [0.0f32; 4];
    let mut log: Log = Vec::new();
    apply_sound_offset_697360(0, 1.5, 2.5, true, &mut a118, &mut a124, &mut log);
    assert_eq!(log, ["sound_temp"]);
    assert_eq!(a118[0], 1.5);
    assert_eq!(a124[0], 2.5);
    apply_sound_offset_697360(2, 1.0, 3.0, true, &mut a118, &mut a124, &mut Vec::new());
    assert_eq!(a118[2], 1.0);
}

#[test]
fn approach_697930() {
    let mut values = [0.0, 10.0, 5.0, 4.0, 2.0, 9.0, 2.0, 3.0, 1.0];
    let mut last = 0.0f32;
    let mut log: Log = Vec::new();
    approach_values_697930(&mut values, &mut last, 1.0, [true, false, true], &mut log);
    assert_eq!(values[0], 2.0);
    assert_eq!(values[1], 7.0);
    assert_eq!(values[2], 6.0);
    assert_eq!(last, 1.0);
    assert_eq!(log, ["rotate0", "rotate2"]);
}

#[test]
fn t_pick_697b20() {
    let mut stored = -1i32;
    let mut inp = PickIn::default();
    inp.target_present = true;
    inp.nodes_present = [true, true, true];
    inp.gate = true;
    inp.hit = Some((true, (0.5, 0.25)));
    inp.factor = 2.0;
    inp.scale = 4.0;
    let out = pick_697b20(&inp, &mut stored, &mut Vec::new());
    assert!(out.hit);
    assert_eq!(out.out_a, Some(1.0));
    assert_eq!(out.out_b, Some(1.0));
    let mut inp2 = PickIn::default();
    assert!(!pick_697b20(&inp2, &mut stored, &mut Vec::new()).hit);
}

#[test]
fn pick_697b20_modeb_index() {
    let mut stored = 1i32;
    let mut inp = PickIn::default();
    inp.target_present = true;
    inp.nodes_present = [true; 3];
    inp.gate = true;
    inp.mode_b = true;
    inp.node_hits = [false, true, false];
    let out = pick_697b20(&inp, &mut stored, &mut Vec::new());
    assert_eq!(out.out_index, Some(2));
    assert_eq!(stored, -1);
}

#[test]
fn visibility_6983c0() {
    let mut flags = 0u32;
    let mut stored = (false, false);
    set_visibility_6983c0(true, false, true, true, true, &mut flags, &mut stored);
    assert_eq!(flags, 1);
    assert_eq!(stored, (false, false));
    // root 無し → store のみ
    let mut stored2 = (false, false);
    set_visibility_6983c0(false, true, true, false, false, &mut 0, &mut stored2);
    assert_eq!(stored2, (false, true));
    // root あり object 無し → store されない
    let mut stored3 = (false, false);
    set_visibility_6983c0(true, true, true, true, false, &mut 0, &mut stored3);
    assert_eq!(stored3, (false, false));
}

#[test]
fn modifier_6984d0() {
    let mut count = 0u32;
    let mut state = 0.0f32;
    let t = modifier_apply_6984d0(150.0, 50.0, 200.0, 1.0, true, &mut count, &mut state, &mut Vec::new());
    assert_eq!(t, Some(0.5));
    assert_eq!(count, 1);
    assert_eq!(state, 0.5);
    // unk168==0 → 反転
    let t2 = modifier_apply_6984d0(150.0, 50.0, 200.0, 0.0, false, &mut count, &mut state, &mut Vec::new());
    assert_eq!(t2, Some(0.5));
    assert_eq!(count, 1);
}

#[test]
fn pipboy_manager_ctor_6985a0() {
    let s = PipboyManager::new_manager();
    assert_eq!(s.state, -1);
    assert!(s.enabled);
    assert_eq!(s.values, [[0.0; 3]; 3]);
    assert!(!s.unk144 && !s.unk150 && !s.unk160 && !s.unk161 && !s.unk162);
}

#[test]
fn pipboy_light_698fe0_finish() {
    let mut st = LightState { active: true, start: 0.0, unk168: 1.0, ..Default::default() };
    let mut inp = LightIn::default();
    inp.root_present = true;
    inp.effect_present = true;
    inp.divisor = 100.0;
    inp.time = 100.0;
    inp.effect2_controllers = 1;
    inp.mgr_present = true;
    inp.ctrl2_present = true;
    let mut log: Log = Vec::new();
    pipboy_light_698fe0(&mut st, &inp, &mut log);
    assert!(!st.active);
    assert_eq!(st.ctrl_count, 1);
    assert_eq!(st.ctrl_value, 1.0);
}

#[test]
fn pipboy_screen_699230_guards() {
    let mut inp = ScreenIn::default();
    let mut st = ScreenState::default();
    pipboy_screen_699230(&mut st, &inp, &mut Vec::new());
    assert!(!st.unk4c);
    inp.g1077610 = true;
    inp.player_present = true;
    inp.player_check = true;
    inp.object_present = true;
    inp.scale = 2.0;
    let mut log: Log = Vec::new();
    pipboy_screen_699230(&mut st, &inp, &mut log);
    assert!(st.unk4c && st.unk94);
    assert_eq!(st.unk48, 2.0);
    assert!(!st.unk161 && !st.unk160);
}
