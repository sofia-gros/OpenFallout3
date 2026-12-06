//! トレース期待値その2（m03〜m04）。
use fo3_gamebryo_core::reatk_b1_680000a::m01::Record;
use fo3_gamebryo_core::reatk_b1_680000a::m03::*;
use fo3_gamebryo_core::reatk_b1_680000a::m04::*;
use std::cell::RefCell;

#[test]
fn hud_sequence_chain_and_fades() {
    let log = RefCell::new(Vec::new());
    let nodes = [
        HudNode { has_next: true, key: Some(5) },
        HudNode { has_next: false, key: None },
    ];
    hud_sequence(true, true, &nodes, 0.25, &mut |e| log.borrow_mut().push(e.to_string()));
    let l = log.borrow();
    assert!(l.contains(&"sound".to_string()));
    assert!(l.contains(&"key(5)".to_string()));
    assert!(l.contains(&"hud_fa9=0.25".to_string()));
    assert!(l.contains(&"fade_a(0)".to_string()));
    assert!(l.contains(&"fade_b(1)".to_string()));
    // tile 無しでは即 return
    let log2 = RefCell::new(Vec::new());
    hud_sequence(false, true, &nodes, 0.25, &mut |e| log2.borrow_mut().push(e.to_string()));
    assert!(log2.borrow().is_empty());
}

#[test]
fn form_command_success_and_failure() {
    let log = RefCell::new(Vec::new());
    let mut st = FormCmdState::default();
    form_id_command(Some(9), 0x47, true, true, true, &mut st, &mut |e| log.borrow_mut().push(e.to_string()));
    assert!(st.flag_a && st.flag_b);
    assert_eq!(st.mgr_flags & 8, 8);
    assert!(log.borrow().contains(&"menu(25,1003,512)".to_string()));
    let mut st2 = FormCmdState::default();
    let log2 = RefCell::new(Vec::new());
    form_id_command(Some(9), 0x10, true, true, true, &mut st2, &mut |e| log2.borrow_mut().push(e.to_string()));
    assert_eq!(*log2.borrow(), vec!["error".to_string(), "refresh".to_string()]);
}

#[test]
fn add_effect_record_cast() {
    let mut recs: Vec<Record> = Vec::new();
    let eff = EffectRec { value: 3.9, item_index: 4, type_flags: 2 };
    add_effect_record(&mut recs, Some(&eff), &mut |_| None);
    assert_eq!((recs[0].key, recs[0].count), (4, 3)); // (int)3.9 = 3
    add_effect_record(&mut recs, Some(&eff), &mut |_| Some(0));
    assert_eq!(recs[0].count, 6);
    add_effect_record(&mut recs, None, &mut |_| None);
    assert_eq!(recs.len(), 1);
}

#[test]
fn target_flag_update_order() {
    let log = RefCell::new(Vec::new());
    let mut st = A6State { target_flags: 0, has_target: true, field08: 7 };
    target_flag_update(&mut st, &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(st.target_flags, 1);
    assert_eq!(*log.borrow(), vec!["target_update".to_string(), "mgr_v58(7)".to_string(), "refresh".to_string()]);
}

#[test]
fn menu_tick_paths() {
    let base = TickIn { closing: false, bit19: false, dialog_present: false, dialog_ready: false, bit4: false, tile_active: false, fade_present: false, fade_value: 0.0, tile_value: 0.0, fade_const: 2.0, bit10: false, other_present: false, other_state: 0 };
    let log = RefCell::new(Vec::new());
    let mut st = TickState { flags: 0x10 | 0x400, global_flag: true };
    assert!(!menu_tick(&mut st, &TickIn { closing: true, ..base }, &mut |e| log.borrow_mut().push(e.to_string())));
    // tile_value == fade_const で refresh と flag クリア
    let mut st2 = TickState { flags: 0x10, global_flag: true };
    assert!(menu_tick(&mut st2, &TickIn { bit4: true, tile_value: 2.0, ..base }, &mut |e| log.borrow_mut().push(e.to_string())));
    assert_eq!(st2.flags & 0x10, 0);
    assert!(!st2.global_flag);
    // tile_value==0 かつ < const で fade_to
    let log3 = RefCell::new(Vec::new());
    let mut st3 = TickState { flags: 0, global_flag: true };
    menu_tick(&mut st3, &TickIn { bit4: true, tile_value: 0.0, ..base }, &mut |e| log3.borrow_mut().push(e.to_string()));
    assert!(log3.borrow().contains(&"fade_to".to_string()));
}

#[test]
fn copy_four_values() {
    assert_eq!(copy_four(&[1, 2, 3, 4]), [1, 2, 3, 4]);
}

#[test]
fn bip_position_and_scale() {
    let log = RefCell::new(Vec::new());
    let mut st = BipState::default();
    bip_position(true, [10.0, 20.0, 30.0, 2.0], 1.0, 3.0, -4.0, &mut st, &mut |e| log.borrow_mut().push(e));
    assert_eq!(st.pos, [-10.0, 17.0, 29.0]);
    assert_eq!(st.scale, 8.0); // |2 * -4|
    let mut st2 = BipState::default();
    bip_position(false, [10.0; 4], 1.0, 3.0, 1.0, &mut st2, &mut |e| log.borrow_mut().push(e));
    assert_eq!(st2, BipState::default());
}

#[test]
fn light_fixture_b_changes() {
    let log = RefCell::new(Vec::new());
    let mut light = LightB { unk_a8: 1, ambient: [1.0; 3], diffuse: [1.0; 3], atten: [1.0; 3], dimmer: 0.0, position: [0.0; 3] };
    let mut st = FixtureState::default();
    light_fixture_b(true, Some(&mut light), &mut st, &mut |e| log.borrow_mut().push(e));
    assert_eq!(light.unk_a8, 8);
    assert_eq!(light.position, [10.0, 0.0, 0.0]);
    assert_eq!(st.color, [0.5, 0.5, 0.5]);
    assert_eq!((st.intensity, st.light_scale), (1.0, 1.0));
}

#[test]
fn detach_owned_paths() {
    let log = RefCell::new(Vec::new());
    let mut st = OwnState { owned: Some(3), control_object: Some(9) };
    detach_owned(&mut st, &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["detach(3)".to_string(), "pool_release(3)".to_string()]);
    assert!(st.owned.is_none());
    let mut st2 = OwnState { owned: None, control_object: None };
    detach_owned(&mut st2, &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(log.borrow().len(), 2);
}

#[test]
fn accum_render_selected_restore() {
    let log = RefCell::new(Vec::new());
    let st = AccumState { count: 2, selected: 1, mode: 5, entries: vec![10, 20] };
    accum_render(&st, &mut |e| log.borrow_mut().push(e.to_string()));
    let l = log.borrow();
    assert!(l.contains(&"mark(20,1)".to_string()));
    assert_eq!(l.last().unwrap(), "mark(20,0)");
    let log2 = RefCell::new(Vec::new());
    accum_render(&AccumState { count: 0, selected: 0, mode: 0, entries: vec![] }, &mut |e| log2.borrow_mut().push(e.to_string()));
    assert!(log2.borrow().is_empty());
}

#[test]
fn activate_tile_effects() {
    let log = RefCell::new(Vec::new());
    let mut tile_active = false;
    let mut flags = 0b1u32;
    let mut active = false;
    activate_tile(true, &mut tile_active, Some(&mut flags), &mut active, &mut |e| log.borrow_mut().push(e));
    assert!(tile_active && active);
    assert_eq!(flags, 0);
}

#[test]
fn light_fixture_c_rect() {
    let log = RefCell::new(Vec::new());
    let mut light = LightC { diffuse: [1.0; 3], ambient: [1.0; 3], atten: [1.0; 3], dimmer: 0.0, specular: [0.0; 3] };
    let mut st = FixtureC::default();
    light_fixture_c(Some(&mut light), [7.0, 8.0, 9.0], 3.0, &mut st, &mut |e| log.borrow_mut().push(e));
    assert_eq!(st.position, [7.0, 8.0, 9.0]);
    assert_eq!(light.specular, [3.0, 0.0, 0.0]);
    assert_eq!((st.scale_x, st.scale_y), (1.0, 1.0));
}

#[test]
fn phase_update_wrap_and_expire() {
    let floor = |v: f32| v.floor();
    let mut s = Phase::default();
    s.unk64 = 0.0; s.unk68 = 10.0; s.unk6c = 0.5;
    phase_update(&mut s, 3.0, 100, 7.0, &floor);
    assert_eq!(s.unk70, 0.5); // 3*0.5=1.5 -> 1.5-floor=0.5
    let mut s2 = Phase::default();
    s2.unk68 = 1.0;
    phase_update(&mut s2, 5.0, 42, 7.0, &floor);
    assert!(!s2.unk60 && s2.unk74);
    assert_eq!((s2.unk7c, s2.unk78, s2.unk84), (7.0, 42.0, 0.05));
}

#[test]
fn camera_reset_effects() {
    let log = RefCell::new(Vec::new());
    let mut st = CamReset { node: 3, field1c_flags: Some(0b1), e8: 9 };
    let mut cam = CamState { unkb8: 1.0, unk30: 0x4000 | 2, unkb4: 1.0 };
    camera_reset(&mut st, Some(&mut cam), &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(st.field1c_flags, Some(0));
    assert_eq!(st.e8, 0);
    assert_eq!(cam.unk30, 2);
    assert!(log.borrow().contains(&"range(100000,100000)".to_string()));
}

#[test]
fn set_target_sound_cleanup() {
    let log = RefCell::new(Vec::new());
    let mut st = TargetState {
        unk240: 5, unk2b4: false, unk2b5: false, unk129: false, limb_flag: false, limb: 0,
        target: None, node: Some(1), limb_active: vec![false; 4], limb_other: vec![false; 4],
        sounds_a: vec![None, Some(2), None, None], sounds_b: vec![None, Some(3), None, None],
    };
    set_target(&mut st, Some(7), Some(1), 1, true, [0.0, 0.0], &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(st.target, Some(7));
    assert_eq!(st.limb, 1);
    assert!(!st.limb_active[1]); // 設定後に false へ戻す正典順序
    assert_eq!(st.sounds_a[1], None);
    assert_eq!(st.sounds_b[1], None);
    assert!(log.borrow().contains(&"occluded".to_string()));
}

#[test]
fn pair_hidden_toggle() {
    let (mut a, mut b) = (0u32, 0u32);
    set_pair_hidden(Some(&mut a), Some(&mut b), true);
    assert_eq!((a, b), (1, 1));
    set_pair_hidden(Some(&mut a), Some(&mut b), false);
    assert_eq!((a, b), (0, 0));
    let mut c = 0u32;
    set_pair_hidden(Some(&mut c), None, true);
    assert_eq!(c, 0); // 片方欠けでは何もしない
}

#[test]
fn item_detail_range() {
    let log = RefCell::new(Vec::new());
    item_detail("Name", "Desc", 2.0, 10.0, 4.0, &mut |e| log.borrow_mut().push(e.to_string()));
    // range = ceil((10-4)/2)=3 -> items = 4
    assert!(log.borrow().contains(&"items=4".to_string()));
    let log2 = RefCell::new(Vec::new());
    item_detail("N", "D", 2.0, 1.0, 4.0, &mut |e| log2.borrow_mut().push(e.to_string()));
    assert!(log2.borrow().contains(&"items=1".to_string())); // 負は 0 に丸め
}

#[test]
fn ref_assign_counts() {
    let log = RefCell::new(Vec::new());
    let mut cur = Some(1u32);
    ref_assign(&mut cur, Some(2), &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["dec(1)".to_string(), "inc(2)".to_string()]);
    ref_assign(&mut cur, Some(2), &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(log.borrow().len(), 2); // 同値では何もしない
}

#[test]
fn menu_highlight_modes() {
    let log = RefCell::new(Vec::new());
    let inp = HighlightIn { flag13: false, flag3: false, flag0: true, item_y: 10.0, item_h: 5.0, tile40_x: 100.0, tile48_a: 30.0, tile48_b: 7.0, scroll_b: 3.0, text_offset: 2.0 };
    let r = menu_highlight(&inp, &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(r, (0x200, 2, 82, 20, 0x55, 1)); // text=2: y=10+2*5, width 0x55, fifth 1
    let inp2 = HighlightIn { flag13: true, ..inp };
    let r2 = menu_highlight(&inp2, &mut |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(r2, (0x800, 0, 82, 15, 0x55, 0));
}
