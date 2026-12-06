//! トレース期待値 C（m08–m11）。
use fo3_gamebryo_core::reatk_b1_680000b::m08::*;
use fo3_gamebryo_core::reatk_b1_680000b::m09::*;
use fo3_gamebryo_core::reatk_b1_680000b::m10::*;
use fo3_gamebryo_core::reatk_b1_680000b::m11::*;
use fo3_gamebryo_core::reatk_b1_680000b::Log;

#[test]
fn rendered_menu_ctor_6999e0() {
    let s = RenderedMenu::new_rendered(7, 1000, 100, 50.0);
    assert_eq!(s.random_value, 7.0 + 100.0);
    assert_eq!(s.start_value, 50.0);
    assert_eq!(s.field18, 0);
    assert!(!s.flag94);
}

#[test]
fn pick_uv_69a010() {
    let mut flags = 0xFFFFu32;
    let c = UvConsts { x_scale: 2.0 };
    let (ok, out) = pick_screen_uv_69a010(&mut flags, true, Some((true, (0.5, 0.25))), false, UvAdj::default(), &c, 1000, &mut Vec::new());
    assert!(ok);
    assert_eq!(out, Some((1000.0, 250.0)));
    assert_eq!(flags & 1, 0);
    let (ok2, _) = pick_screen_uv_69a010(&mut 0, false, None, false, UvAdj::default(), &c, 1000, &mut Vec::new());
    assert!(!ok2);
}

#[test]
fn pick_uv_69a010_adjust() {
    let adj = UvAdj { mul_x: 2.0, add_x: 0.5, mul_y: 4.0, add_y: 0.25 };
    let c = UvConsts { x_scale: 1.0 };
    let (_, out) = pick_screen_uv_69a010(&mut 0, true, Some((true, (0.5, 0.25))), true, adj, &c, 100, &mut Vec::new());
    assert_eq!(out, Some((150.0, 125.0)));
}

#[test]
fn effect_69a230_branches() {
    let mut inp = EffectIn::default();
    inp.f40 = 1.0;
    inp.f44 = 2.0;
    inp.f48 = 3.0;
    inp.f4d = true;
    inp.f5c = 0.5;
    inp.f8c = 10.0;
    inp.f90 = 20.0;
    inp.props_fb0 = 7.0;
    inp.source_ref = 42;
    let out = effect_apply_69a230(&inp, &mut Vec::new());
    assert_eq!(out.g8924, 21.5);
    assert_eq!(out.g8928, 13.0);
    assert_eq!(out.g8930, 7.0);
    assert_eq!(out.m7598, 0);
    assert_eq!(out.m7574, inp.db38b8);
}

#[test]
fn menu_light_69acc0() {
    let mut log: Log = Vec::new();
    assert!(create_menu_light_69acc0(true, true, false, false, &mut log));
    assert!(!create_menu_light_69acc0(false, true, false, false, &mut Vec::new()));
    assert!(create_menu_light_69acc0(true, false, true, true, &mut Vec::new()));
    let mut log2: Log = Vec::new();
    assert!(!create_menu_light_69acc0(true, false, false, false, &mut log2));
    assert_eq!(log2, ["call_69a630", "log_error"]);
}

#[test]
fn t_owner_ready_69b200() {
    let mut log: Log = Vec::new();
    assert!(!owner_ready_69b200(false, true, &mut log));
    assert_eq!(log, ["call_6194f0"]);
    assert!(owner_ready_69b200(true, true, &mut Vec::new()));
    assert!(!owner_ready_69b200(true, false, &mut Vec::new()));
}

#[test]
fn effect_69b270_else_branch() {
    let mut inp = Effect270In::default();
    inp.f8c = 1.0;
    inp.f154 = 2.0;
    inp.f160 = 3.0;
    inp.c0 = 4;
    let out = effect_apply_69b270(&inp, &mut Vec::new());
    assert_eq!(out.m75a4, 0.0);
    assert_eq!(out.g8944, 0.0);
    assert_eq!(out.m75a8, -1.0);
    inp.f158 = 1;
    inp.g77844 = 5.0;
    inp.g77790 = 6.0;
    let out2 = effect_apply_69b270(&inp, &mut Vec::new());
    assert_eq!(out2.m75a4, 5.0);
    assert_eq!(out2.m75a8, 3.0);
}

#[test]
fn t_pick_menu_69b810() {
    let mut inp = PickMenuIn::default();
    inp.should_pick = true;
    inp.roots_ok = true;
    inp.hits = [false, true, false, false];
    inp.fallback = false;
    let mut log: Log = Vec::new();
    assert!(pick_menu_69b810(&inp, &mut log));
    assert_eq!(log, ["sound", "select_1"]);
    inp.should_pick = false;
    inp.fallback = true;
    assert!(pick_menu_69b810(&inp, &mut Vec::new()));
}

#[test]
fn racesex_dtor_69bb30() {
    let mut m = RaceSexMenu { groups: [[9; 4]; 2], objects: [9; 6] };
    destroy_69bb30(&mut m);
    assert_eq!(m.groups, [[0; 4]; 2]);
    assert_eq!(m.objects, [0; 6]);
}

#[test]
fn t_detach_69c470() {
    let mut log: Log = Vec::new();
    let out = detach_69c470(true, true, [true, false, true, false], &mut log);
    assert!(out.g_flag);
    assert!(out.completed);
    assert_eq!(out.culled, [Some(true), None, Some(true), None]);
    let out2 = detach_69c470(false, true, [false; 4], &mut Vec::new());
    assert!(out2.g_flag);
    assert!(!out2.completed);
}

#[test]
fn holder_69d4a0() {
    let mut log: Log = Vec::new();
    assert_eq!(holder_copy_69d4a0(true, (1, 2, 3), &mut log), Some((1, 2, 3)));
    assert_eq!(log, ["owner_update", "tail_call"]);
    assert_eq!(holder_copy_69d4a0(false, (1, 2, 3), &mut Vec::new()), None);
}

#[test]
fn t_owner_pick_69d820() {
    let mut log: Log = Vec::new();
    assert!(!owner_pick_69d820(true, true, true, true, &mut log));
    assert_eq!(log, ["call_69d720"]);
    assert!(owner_pick_69d820(true, true, false, true, &mut Vec::new()));
    assert!(!owner_pick_69d820(false, true, false, false, &mut Vec::new()));
}

#[test]
fn state_start_tick_69e0f0_e150() {
    let (active, start, value) = state_start_69e0f0(1234);
    assert!(active);
    assert_eq!((start, value), (1234.0, 0.0));
    let mut a = true;
    let mut r = 0.0f32;
    state_tick_69e150(&mut a, &mut r, 0.0, 10.0, 2.0, 5.0);
    assert!(a);
    assert_eq!(r, 1.0);
    state_tick_69e150(&mut a, &mut r, 0.0, 10.0, 2.0, 11.0);
    assert!(!a);
}

#[test]
fn float_pair_wave_progress() {
    let (a, b) = float_pair_69e1a0(1.0, 2.0, 3.0, 4.0, &mut |v| v + 1.0);
    assert_eq!((a, b), (18.0, 24.0));
    assert_eq!(wave_69e1f0(0.0, 5.0), 0.5);
    let mut st = ProgressState { active: true, start: 0.0, next: 0.0 };
    let v = progress_69e230(&mut st, 30.0, 10.0, 1.0, 100, 250);
    assert_eq!(v, 3.0);
    assert!(!st.active);
    assert_eq!(st.next, 80.0);
}

#[test]
fn byte_flag_ratio_push() {
    let mut b5 = 0u8;
    byte_flag_69e370(0, &mut b5);
    assert_eq!(b5, 0);
    byte_flag_69e370(3, &mut b5);
    assert_eq!(b5, 1);
    let mut out = 0.0f32;
    assert!(ratio_69e390(&[true], &[6], &[4], 0, &mut out));
    assert_eq!(out, 1.5);
    assert!(!ratio_69e390(&[false], &[6], &[4], 0, &mut out));
    assert_eq!(out, -1.0);
    assert!(ratio_69e390(&[true], &[6], &[0], 0, &mut out));
    assert_eq!(out, 0.0);
    let mut buf = [0i32; 4];
    let mut cnt = 0usize;
    push_value_69e410(&mut buf, &mut cnt, 77);
    assert_eq!((buf[0], cnt), (77, 1));
}

#[test]
fn t_screen_fx_69eab0() {
    let mut inp = FxIn::default();
    inp.quad = (1.5, 2.5, 3.5, 4.5);
    inp.unk284 = true;
    inp.unk28c = 9.0;
    inp.d779e4 = 1.0;
    inp.d77a90 = 2.0;
    inp.d77a0c = 3.0;
    inp.d77a18 = 4.0;
    inp.unk2ac = 0.5;
    inp.unk2b0 = 0.25;
    inp.unk2c0 = 8.0;
    inp.d77a70 = 6.0;
    inp.flag = 1;
    let out = screen_fx_69eab0(&inp, &mut Vec::new());
    assert_eq!(out.m7580, 1.5f32.to_bits());
    assert_eq!(out.g8928, 3.5);
    assert_eq!(out.g8924, 4.25);
    assert_eq!(out.m7574, 9.0);
    assert!(out.m756c);
    assert_eq!(out.g8930, 1.0);
}

#[test]
fn hide_parts_69f160_guards() {
    let mut inp = HideIn::default();
    inp.available = false;
    let out = hide_body_parts_69f160(&inp, &mut Vec::new());
    assert_eq!(out.named_clears, 0);
    inp.available = true;
    inp.mode = 14;
    assert_eq!(hide_body_parts_69f160(&inp, &mut Vec::new()).named_clears, 0);
}

#[test]
fn hide_parts_69f160_counts() {
    let mut inp = HideIn::default();
    inp.available = true;
    inp.body_present = true;
    inp.nodes = [true, false, true, false, false, false, false, false, false, false, false, false];
    inp.children = vec![
        ChildB::Plain,
        ChildB::Special(vec![true, false]),
    ];
    inp.parts = vec![true, false, true];
    let out = hide_body_parts_69f160(&inp, &mut Vec::new());
    assert_eq!(out.named_clears, 2);
    assert_eq!(out.child_clears, 1);
    assert_eq!(out.material_calls, 60);
    assert_eq!(out.part_clears, 2);
}

#[test]
fn t_render_control_69fb30() {
    let mut inp = RenderCtlIn::default();
    inp.actor_present = true;
    inp.byte129 = true;
    inp.mode = 1;
    inp.node_present = true;
    inp.node_culled = false;
    inp.part_for_mode = true;
    inp.selected_parts = vec![true, false];
    let mut log: Log = Vec::new();
    render_control_69fb30(&inp, &mut log);
    assert_eq!(log[0], "call_69ecb0");
    assert_eq!(log[log.len() - 1], "call_69f160");
    assert!(log.contains(&"restore_node"));
    let mut inp2 = RenderCtlIn::default();
    let mut log2: Log = Vec::new();
    render_control_69fb30(&inp2, &mut log2);
    assert!(log2.is_empty());
}
