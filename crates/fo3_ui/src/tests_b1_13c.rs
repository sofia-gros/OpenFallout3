use crate::g1_ui::*;
use crate::g2_fade::*;
use crate::g5_card::*;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn kind_gate() {
    let s = KindState { enabled: true, kind: 2, field_c4: 77 };
    assert!(kind_is_2_or_3_0061b960(Some(&s)));
    assert_eq!(field_c4_00619ef0(Some(&s)), 77);
    let s3 = KindState { kind: 3, ..KindState { enabled: true, kind: 0, field_c4: 0 } };
    assert!(kind_is_2_or_3_0061b960(Some(&s3)));
    let sd = KindState { enabled: false, kind: 2, field_c4: 77 };
    assert!(!kind_is_2_or_3_0061b960(Some(&sd)));
    assert_eq!(field_c4_00619ef0(Some(&sd)), 0);
    assert!(!kind_is_2_or_3_0061b960(None));
}

#[test]
fn cursor_write() {
    let mut s = CursorState { x: 0.0, y: 0.0, enabled: 0, value: 0 };
    set_cursor_0061aa80(&mut s, 1, 2.5, -3.5, 9);
    assert_eq!((s.x, s.y, s.enabled, s.value), (2.5, -3.5, 1, 9));
}

#[test]
fn sleep_wait_close() {
    let m = MenuManager { active: true, pending: 0 };
    let mut ev = Vec::new();
    close_sleep_wait_0061b900(Some(&m), &mut |id| { assert_eq!(id, 0x3f4); Some(true) }, &mut ev);
    assert_eq!(ev, vec!["lookup", "delete", "cleanup"]);
    let m2 = MenuManager { active: true, pending: 1 };
    let mut ev2 = Vec::new();
    close_sleep_wait_0061b900(Some(&m2), &mut |_| Some(true), &mut ev2);
    assert!(ev2.is_empty());
    let mut ev3 = Vec::new();
    close_sleep_wait_0061b900(Some(&m), &mut |_| None, &mut ev3);
    assert_eq!(ev3, vec!["lookup", "cleanup"]);
}

#[test]
fn mask_rules() {
    let mgr = MaskManager { enabled: true, mode: 0 };
    let table = [7u8; 60];
    let mut lk = |_: u32| -> Option<Option<TileFlags>> { None };
    let mut rc = |_: u32, _: u32| -> u8 { 0 };
    assert_eq!(mask_allowed_0061ac60(Some(&mgr), 1005, 0, &mut lk, &table, &mut rc), 7);
    let mut lk2 = |_: u32| Some(Some(TileFlags { flags: 1 }));
    assert_eq!(mask_allowed_0061ac60(Some(&mgr), 1005, 2, &mut lk2, &table, &mut rc), 0);
    let mut lk3 = |_: u32| Some(Some(TileFlags { flags: 1 }));
    assert_eq!(mask_allowed_0061ac60(Some(&mgr), 1005, 1, &mut lk3, &table, &mut rc), 7);
    assert_eq!(mask_allowed_0061ac60(Some(&mgr), 2000, 0, &mut lk, &table, &mut rc), 0);
    let dis = MaskManager { enabled: false, mode: 0 };
    assert_eq!(mask_allowed_0061ac60(Some(&dis), 1005, 0, &mut lk, &table, &mut rc), 0);
    // aggregate: mode 3, second recursive call true -> 1, exactly 2 calls in order
    let mgr3 = MaskManager { enabled: true, mode: 3 };
    let calls = Rc::new(RefCell::new(Vec::new()));
    let cc = calls.clone();
    let mut rc2 = move |id: u32, _: u32| -> u8 { cc.borrow_mut().push(id); if id == 1002 { 1 } else { 0 } };
    assert_eq!(mask_allowed_0061ac60(Some(&mgr3), 1, 5, &mut lk, &table, &mut rc2), 1);
    assert_eq!(*calls.borrow(), vec![1003, 1002]);
}

#[test]
fn filter_chain() {
    let o = FilterOwner { world: Some(WorldObject { collidable: Some(Collidable { filter_info: 0x1234 }) }) };
    assert_eq!(collision_filter_0061f4f0(Some(&o)), 0x1234);
    let o2 = FilterOwner { world: None };
    assert_eq!(collision_filter_0061f4f0(Some(&o2)), 0);
    assert_eq!(collision_filter_0061f4f0(None), 0);
}

#[test]
fn toggle_all_order() {
    let mut st = ToggleState { enabled: true, list: vec![10, 20], obj_a: Some(FlagObject { flags: 0 }), obj_b: Some(FlagObject { flags: 0 }) };
    let log = Rc::new(RefCell::new(Vec::new()));
    let la = log.clone(); let lb = log.clone();
    toggle_all_0061c800(Some(&mut st), true, false, &mut move || la.borrow_mut().push("action".to_string()), &mut move |v, f, s, fl| lb.borrow_mut().push(format!("item{}:{}:{}:{}", v, f, s, fl)));
    let log = log.borrow().clone();
    assert_eq!(log, vec!["action", "item10:true:false:1", "item20:true:false:1"]);
    assert_eq!(st.obj_a.as_ref().unwrap().flags & 1, 1);
    let mut st2 = ToggleState { enabled: true, list: vec![], obj_a: Some(FlagObject { flags: 1 }), obj_b: None };
    toggle_all_0061c800(Some(&mut st2), false, false, &mut || panic!("no action"), &mut |_, _, _, _| {});
    assert_eq!(st2.obj_a.as_ref().unwrap().flags, 0);
}

#[test]
fn pick_dispatch() {
    let mk = || PickSeams {
        pick_a: Box::new(|_, _| 0), pick_b: Box::new(|_| true), pick_c: Box::new(|_| false),
        modal_open: Box::new(|| true), pick_d: Box::new(|_, _, _| 1), pick_e: Box::new(|_| 0),
        pick_f: Box::new(|_, _| true), side_effect: Box::new(|_| {}), pick_g: Box::new(|| false),
    };
    let mut g = PickGlobals { mode: 2, reference: Some(9), arg0: 0, arg1: 0, arg2: 0, arg3: 0, modal_count: 0 };
    let mut ev = Vec::new();
    dispatch_pick_0061ca70(&mut g, &mut mk(), &mut ev);
    assert_eq!(ev, vec!["lock", "unlock"]);
    assert_eq!((g.mode, g.reference), (0, None));
    // mode 4 blocked by modal_open
    let mut g4 = PickGlobals { mode: 4, reference: Some(1), arg0: 0, arg1: 0, arg2: 0, arg3: 0, modal_count: 0 };
    let mut ev4 = Vec::new();
    dispatch_pick_0061ca70(&mut g4, &mut mk(), &mut ev4);
    assert_eq!(g4.mode, 4);
    // mode 6 with side effect
    let side = Rc::new(RefCell::new(Vec::new()));
    let sc = side.clone();
    let mut seams = mk();
    seams.side_effect = Box::new(move |v| sc.borrow_mut().push(v));
    let mut g6 = PickGlobals { mode: 6, reference: Some(1), arg0: 0, arg1: 0, arg2: 0, arg3: 0, modal_count: 5 };
    let mut ev6 = Vec::new();
    dispatch_pick_0061ca70(&mut g6, &mut seams, &mut ev6);
    assert_eq!(g6.mode, 0);
    assert_eq!(*side.borrow(), vec![4]);
    // modal_count blocks mode 2
    let mut g2 = PickGlobals { mode: 2, reference: Some(1), arg0: 0, arg1: 0, arg2: 0, arg3: 0, modal_count: 2 };
    let mut ev2 = Vec::new();
    dispatch_pick_0061ca70(&mut g2, &mut mk(), &mut ev2);
    assert_eq!(g2.mode, 2);
}

#[test]
fn visibility_toggle() {
    let mut tile = VisTile::new(112.0);
    tile.children = vec![VisTile::new(110.0), VisTile::new(111.0)];
    toggle_visibility_0061c5b0(Some(&mut tile), true, false, true);
    // visible && !alternate -> tile set 0
    assert_eq!(tile.sets[0], (0x1779, 0.0));
    // queued child: show -> set 1, no enqueue because visible
    assert_eq!(tile.children[0].sets, vec![(0x1779, 1.0)]);
    assert!(!tile.children[0].enqueued);
    // second child: show -> set 0; cull = show || ... = true
    assert_eq!(tile.children[1].sets, vec![(0x1779, 0.0)]);
    assert!(tile.children[1].culled);
    toggle_visibility_0061c5b0(None, true, false, true);
}

#[test]
fn fade_update() {
    let mk = |active, progress| FadeSlot { active, duration: 1.0, effect: Some(FadeEffect { has_owner: true }), progress, model: Some(FadeModel { opacity: 0.0 }), removed: 0 };
    let mut slots = [mk(true, 0.5), mk(false, 0.0), mk(false, 0.3)];
    let mut counter = 2u8;
    let mut ev = Vec::new();
    update_fades_00618090(&mut slots, 2.0, 4.0, &mut counter, &mut ev);
    assert_eq!(slots[0].progress, 1.0);
    assert_eq!(slots[0].model.as_ref().unwrap().opacity, 1.0);
    assert_eq!(slots[1].removed, 1);
    assert!(slots[1].effect.is_none());
    assert_eq!(counter, 1);
    assert_eq!(slots[2].progress, 0.3);
    assert_eq!(slots[2].model.as_ref().unwrap().opacity, 0.3);
}

#[test]
fn fade_create() {
    let mut w = FadeWorld { entries: vec![FadeEntry { has_node: false, active: false, name: "N".into(), root_a: false, duration: 0.0, alpha: 0.0, has_property: false }], global_counter: 0, events: Vec::new(), last_vertices: Vec::new(), last_uv: Vec::new(), last_indices: Vec::new(), last_opacity: 0.0 };
    create_fade_006181f0(&mut w, 0, 2.0, false, 3.0, 5.0, 2.0);
    assert_eq!(w.last_vertices[0], Vec3 { x: -6.0, y: 0.0, z: 10.0 });
    assert_eq!(w.last_indices, vec![0, 1, 2, 2, 1, 3]);
    assert_eq!(w.last_opacity, 0.0);
    assert!(w.entries[0].active);
    // existing + active -> early return
    let before = w.events.len();
    create_fade_006181f0(&mut w, 0, 2.0, false, 3.0, 5.0, 2.0);
    assert_eq!(w.events.len(), before + 2);
    // instant
    let mut w2 = FadeWorld { entries: vec![FadeEntry { has_node: false, active: false, name: "N".into(), root_a: true, duration: 0.0, alpha: 0.0, has_property: false }], global_counter: 0, events: Vec::new(), last_vertices: Vec::new(), last_uv: Vec::new(), last_indices: Vec::new(), last_opacity: 0.0 };
    create_fade_006181f0(&mut w2, 0, 5.0, true, 1.0, 1.0, 1.0);
    assert_eq!(w2.last_opacity, 1.0);
    assert_eq!(w2.global_counter, 3);
    assert!(!w2.entries[0].active);
}

#[test]
fn finalize_once() {
    let mut o = FinalizeOwner { done: false, node: Some(FinalizeNode { prop: PropState { flags: 0, scratch38: 9, f0: 1.0, f4: 1.0, f8: 1.0 }, tail: TailState { byte38: 5, byte39: 0, flag_calls: Vec::new() } }), events: Vec::new() };
    finalize_00613d20(&mut o);
    let n = o.node.as_ref().unwrap();
    assert_eq!(n.prop.flags, 2);
    assert_eq!(n.prop.scratch38, 0);
    assert_eq!(n.prop.f8, 1.0);
    assert_eq!(n.tail.byte39, 1);
    assert!(o.done);
    let evlen = o.events.len();
    finalize_00613d20(&mut o);
    assert_eq!(o.events.len(), evlen);
}

#[test]
fn attach_render() {
    let mut o = AttachOwner { flag16: 0, a: Some(1), b: Some(2), sub_calls: Vec::new() };
    let mut h = Holder { events: Vec::new(), inner_from: None, tail38: 9, tail39: 0, tail_flag_calls: Vec::new() };
    let node = RenderNode { flags24: 0, flags20: 1, scratch38: 7, field58: 42, render_result: None };
    let mut ev = Vec::new();
    attach_and_render_00611470(&mut o, &mut h, node, &mut |v| v + 100, &mut |_| 5, &mut ev);
    assert!(ev.contains(&"new_obj:12ec:80".to_string()));
    assert_eq!(h.inner_from, Some(142));
    assert_eq!(o.flag16, 1);
    assert_eq!(o.sub_calls, vec![0]);
    // guard: flag set and a == b -> return
    let mut o2 = AttachOwner { flag16: 1, a: Some(1), b: Some(1), sub_calls: Vec::new() };
    let mut ev2 = Vec::new();
    attach_and_render_00611470(&mut o2, &mut h, RenderNode { flags24: 0, flags20: 0, scratch38: 0, field58: 0, render_result: None }, &mut |v| v, &mut |_| 0, &mut ev2);
    assert!(ev2.is_empty());
}

fn card_fixture(kind: u8) -> (CardEntry, Card) {
    let e = CardEntry { kind, armor_rating: 50, health1: 50.0, health0: 25.0, max_hp: 100, damage: 10.0, has_ammo: false, ammo_short: String::new(), ammo_full: String::new(), clip_rounds: 6, total_ammo: 20, equipped_same_extra: false, clip_count: None, effect_kind: 0, effect_flags: 0, effect_text: String::new(), has_effect_list: false, weight: 0.0, value: 0.0 };
    let c = Card { tiles: (0..7).map(|_| CardTile { text_sets: Vec::new(), float_sets: Vec::new() }).collect(), trait_fb0: 40.0, ratio_threshold: 1.0, language: "ENGLISH".into(), max_hp_calls: 0 };
    (e, c)
}
fn fill_seams() -> FillSeams {
    FillSeams { armor_scale: Box::new(|ar, cond| ar as f32 * cond), armor_round: Box::new(|v| v.round()), damage_round: Box::new(|d, _| d.round()), clamp_unit: Box::new(|v, m| v.min(m)) }
}

#[test]
fn card_default() {
    let (mut e, mut c) = card_fixture(0x10);
    let mut ev = Vec::new();
    fill_card_0061bd10(Some(&mut e), Some(&mut c), &mut fill_seams(), &mut ev);
    // flags 0xc: items 2,3 visible
    let vis: Vec<f32> = (0..7).map(|i| c.tiles[i].float_sets.iter().find(|(k, _)| *k == 0xfa3).unwrap().1).collect();
    assert_eq!(vis, vec![0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0]);
    let y = c.tiles[6].float_sets.iter().find(|(k, _)| *k == 0xfa2).unwrap().1;
    assert_eq!(y, 20.0);
}

#[test]
fn card_armor() {
    let (mut e, mut c) = card_fixture(0x18);
    let mut ev = Vec::new();
    fill_card_0061bd10(Some(&mut e), Some(&mut c), &mut fill_seams(), &mut ev);
    // ar = 50/100 = 0.5 -> as u16 = 0 -> dr 0 via seam composition on truncated value
    assert_eq!(c.tiles[0].text_sets[0].1, "0");
    assert_eq!(c.max_hp_calls, 2); // nonzero max_hp: canon evaluates the seam twice
    let y = c.tiles[6].float_sets.iter().find(|(k, _)| *k == 0xfa2).unwrap().1;
    assert_eq!(y, 40.0); // flags 0x1d & 0x30 != 0 -> doubled
}

#[test]
fn card_weapon_ammo() {
    let (mut e, mut c) = card_fixture(0x28);
    e.has_ammo = true;
    e.ammo_short = "9mm".into();
    let mut ev = Vec::new();
    fill_card_0061bd10(Some(&mut e), Some(&mut c), &mut fill_seams(), &mut ev);
    // in_clip = min(6, 20) = 6; total = 14
    assert_eq!(c.tiles[5].text_sets[0].1, "9mm 6 14");
}
