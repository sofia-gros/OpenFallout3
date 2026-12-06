//! テスト期待値: 実装を書く前に、各原典本体の計算トレースだけから導出した。
use fo3_gamebryo_core::reatk_b1_6a0000d::m01::*;
use fo3_gamebryo_core::reatk_b1_6a0000d::m02::*;
use fo3_gamebryo_core::reatk_b1_6a0000d::m03::*;
use fo3_gamebryo_core::reatk_b1_6a0000d::m04::*;
use fo3_gamebryo_core::reatk_b1_6a0000d::m05::*;
use fo3_gamebryo_core::reatk_b1_6a0000d::m06::*;
use fo3_gamebryo_core::reatk_b1_6a0000d::m07::*;
use fo3_gamebryo_core::reatk_b1_6a0000d::m08::*;

// 0x006a3c40: debug時のみタグ照合ログ。タグ一致(0x424c4f4b)ではログなし。
#[test]
fn t_load_bound_effect() {
    let mut ev = Vec::new();
    let rec = Some(RecInfo { form_id: 7, name: "n".into(), byte9: 3, int5: 9 });
    let mut present = [false; 21];
    present[0] = true; present[1] = true; present[2] = true;
    let mut counts = [0i32; 20]; counts[0] = 5; counts[1] = 0;
    let out = load_bound_effect(true, 0x1111, rec.clone(), 100, 10, present, counts, 0x41, true, 130, rec, &mut |s: &str| ev.push(s.to_string()));
    assert!(ev.iter().any(|e| e == "log:0x2da"));
    assert!(out.primary);
    assert!(out.entries[0] && !out.entries[1]); // count 0 の entry は削除される
    assert!(out.flag_a4); // version>=0x41 で読み直されるが入力 true
    assert!(ev.iter().any(|e| e == "log:0x302:over:20"));
    // debug でない場合はタグ照合なし、timestamp ログなし
    let mut ev2 = Vec::new();
    let out2 = load_bound_effect(false, 0, None, 0, 0, [false; 21], [0; 20], 0, false, 0, None, &mut |s: &str| ev2.push(s.to_string()));
    assert!(!out2.primary && ev2.iter().all(|e| !e.starts_with("log:")));
}

// 0x006b07c0: ac==1 のときだけ追加書込。version>=0x71 でリストを先頭へ積む。
#[test]
fn t_load_owner_state() {
    let mut ev = Vec::new();
    let inp = OwnerLoadInput { a: 1, b: 2, ac: 1, version: 0x71, count: 2, pairs: vec![(10, 1), (20, 2)] };
    let out = load_owner_state(inp, &mut |s: &str| ev.push(s.to_string()));
    assert_eq!(out.saved, 2);
    assert_eq!(out.head, vec![(20, 2), (10, 1)]); // 後から読んだものが先頭
    assert_eq!(ev[0], "base");
    let inp2 = OwnerLoadInput { a: 0, b: 0, ac: 0, version: 0x10, count: 0, pairs: vec![] };
    let out2 = load_owner_state(inp2, &mut |_| {});
    assert_eq!(out2.saved, 0);
    assert!(out2.head.is_empty());
}

// 0x006a7c60: character が無い/ブロック/利用不可なら false、通過時のみ適用結果。
#[test]
fn t_apply_if_eligible() {
    assert!(!apply_if_eligible(None, 1.0, |_, _| true));
    let c = CharacterView { blocked: true, unavailable: false, id: 3 };
    assert!(!apply_if_eligible(Some(c), 1.0, |_, _| true));
    let c2 = CharacterView { blocked: false, unavailable: false, id: 3 };
    assert!(apply_if_eligible(Some(c2), 2.5, |id, v| id == 3 && v == 2.5));
    assert!(!apply_if_eligible(Some(c2), 2.5, |_, _| false));
}

// 0x006b0a00: kindA は f2c のみ、kindB は f48,f18,f40 を各倍率で。
#[test]
fn t_scale_argument_tree() {
    let mut arg = ArgNode::Leaf(vec![
        Elem { kind_a: true, kind_b: false, f2c: 2.0, f48: 3.0, f18: 4.0, f40: 5.0 },
        Elem { kind_a: false, kind_b: true, f2c: 2.0, f48: 3.0, f18: 4.0, f40: 5.0 },
        Elem { kind_a: false, kind_b: false, f2c: 2.0, f48: 3.0, f18: 4.0, f40: 5.0 },
    ]);
    // x = 10*2=20, y = 7*5=35, z = 7*3=21
    scale_argument_tree(&mut arg, true, 10.0, 7.0, (2.0, 5.0, 3.0));
    if let ArgNode::Leaf(e) = &arg {
        assert_eq!(e[0].f2c, 40.0); assert_eq!(e[0].f48, 3.0);
        assert_eq!(e[1].f48, 60.0); assert_eq!(e[1].f18, 84.0); assert_eq!(e[1].f40, 175.0);
        assert_eq!(e[2].f2c, 2.0);
    } else { panic!() }
    // group で flag が false なら子は辿らない
    let mut g = ArgNode::Group { flag: false, children: vec![ArgNode::Leaf(vec![Elem { kind_a: true, kind_b: false, f2c: 1.0, f48: 0.0, f18: 0.0, f40: 0.0 }])] };
    scale_argument_tree(&mut g, false, 10.0, 7.0, (2.0, 5.0, 3.0));
    if let ArgNode::Group { children, .. } = &g {
        if let ArgNode::Leaf(e) = &children[0] { assert_eq!(e[0].f2c, 1.0); }
    }
}

// 0x006b3470: holder が無くても release と set_value(0) は常に行われる。
#[test]
fn t_menu_refresh() {
    let mut ev = Vec::new();
    let out = menu_refresh(MenuInput { value: 3.0, flag: 9, holder: false, info: false, has_ref: false, stats_scale: None, queued: false }, &mut |s: &str| ev.push(s.to_string()));
    assert_eq!(out.value, 0.0); assert_eq!(out.flag, 9);
    assert!(ev.iter().any(|e| e == "release"));
    let mut ev2 = Vec::new();
    menu_refresh(MenuInput { value: 0.0, flag: 0, holder: true, info: true, has_ref: true, stats_scale: None, queued: true }, &mut |s: &str| ev2.push(s.to_string()));
    assert!(ev2.iter().any(|e| e == "submit:-1")); // stats 無しでは scale=-1
}

// 0x006aa2b0: radius = scale * 倍率。対象が大域プレイヤーと異なる場合のみ加算。
#[test]
fn t_construct_projectile() {
    let out = construct_projectile(ProjCtorInput { scale74: 4.0, mult: 0.5, init: false, node: true, ctrl: true, model: false, handle_playing: false, mover: true, obj_id: Some(9), global_id: 1, add: 2.0, timer: 10.0, rot_w: 1.0 }, &mut |_| {});
    assert_eq!(out.radius, 2.0); assert_eq!(out.factor, 1.0); assert_eq!(out.timer, 12.0);
    let out2 = construct_projectile(ProjCtorInput { scale74: 4.0, mult: 0.5, init: true, node: false, ctrl: false, model: false, handle_playing: false, mover: false, obj_id: Some(1), global_id: 1, add: 2.0, timer: 10.0, rot_w: 1.0 }, &mut |_| {});
    assert_eq!(out2.timer, 10.0);
}

// 0x006b9c40
#[test]
fn t_can_target() {
    assert!(!can_target(false, true, 0));
    assert!(!can_target(true, false, 0));
    assert!(!can_target(true, true, 4));
    assert!(!can_target(true, true, 6));
    assert!(can_target(true, true, 5));
}

// 0x006b1700: duration/magnitude は下限でクランプ、speed は倍率積。
#[test]
fn t_construct_fog() {
    let out = construct_fog(FogCtorInput { dur_raw: 1.0, dur_min: 2.0, mag_raw: 9.0, mag_min: 3.0, speed_base: 4.0, speed_mult: 0.5, reference: false, sound: false, handle_playing: false, controller: true, caster_ref: Some(2), global_id: 1, add: 1.5, timer: 0.0, rot_w: 1.0 }, &mut |_| {});
    assert_eq!(out.duration, 2.0); assert_eq!(out.magnitude, 9.0); assert_eq!(out.speed, 2.0); assert_eq!(out.timer, 1.5);
    assert_eq!(out.scale, 1.0);
}

// 0x006a7160: cast 検査が真か state!=4 のときだけ true。
#[test]
fn t_check_object_target() {
    let tv = TargetView { blocked: false, second: false, id: 8, state: 4 };
    assert!(!check_object_target(true, Some(tv), 1.0, false, |_, _| true));
    assert!(check_object_target(true, Some(tv), 1.0, true, |_, _| true));
    let tv2 = TargetView { state: 5, ..tv };
    assert!(check_object_target(true, Some(tv2), 1.0, false, |_, _| true));
    assert!(!check_object_target(false, None, 1.0, true, |_, _| true));
}

// 0x006a80c0 / 0x006a8060: 条件成立時のみ特殊経路。
#[test]
fn t_dispatch_actor_event() {
    assert_eq!(dispatch_actor_event(true, 2, true, &mut |_| {}), DispatchOutcome::Special);
    assert_eq!(dispatch_actor_event(true, 1, true, &mut |_| {}), DispatchOutcome::Fallback);
    assert_eq!(dispatch_actor_event(false, 3, true, &mut |_| {}), DispatchOutcome::Fallback);
    assert_eq!(actor_special_or_fallback(true, 2, true, 0.25, &mut |_| {}), DispatchOutcome::Special);
}

// 0x006ace30: 大域値が閾値未満なら減算量 0。entry は全件処理される。
#[test]
fn t_destroy_bolt() {
    let mut ev = Vec::new();
    destroy_bolt_projectile(BoltDtorInput { target_differs: true, global_val: 1.0, threshold: 2.0, timer: 10.0, entries: 2, sound_playing: true }, &mut |s: &str| ev.push(s.to_string()));
    assert_eq!(ev.iter().filter(|e| *e == "entry").count(), 2);
    let mut ev2 = Vec::new();
    let t = destroy_bolt_projectile(BoltDtorInput { target_differs: true, global_val: 5.0, threshold: 2.0, timer: 10.0, entries: 0, sound_playing: false }, &mut |s: &str| ev2.push(s.to_string()));
    assert_eq!(t, 5.0);
}

// 0x006b3560: 時刻が巻き戻ったら delta=0、ただし 0<now<0.3 なら now。
#[test]
fn t_projectile_tick() {
    let mut st = TickState { last: 5.0, acc: 0.0 };
    projectile_tick(&mut st, 3.0, 0.0, &mut |_| {});
    assert_eq!(st.acc, 0.0); assert_eq!(st.last, 3.0);
    let mut st2 = TickState { last: 5.0, acc: 0.0 };
    projectile_tick(&mut st2, 0.2, 0.0, &mut |_| {});
    assert!((st2.acc - 0.2).abs() < 1e-6);
    let mut st3 = TickState { last: 1.0, acc: 0.0 };
    projectile_tick(&mut st3, 2.0, 1.0, &mut |_| {}); // pause>0 で加算なし
    assert_eq!(st3.acc, 0.0); assert_eq!(st3.last, 2.0);
}

// 0x006b1fa0: 色はバイト分解して /255。specular は (500,0,0)。
#[test]
fn t_attach_light() {
    let out = attach_light(Some(LightDef { color: 0x00102030, fade: 0.5 }), true, &mut |_| {});
    let l = out.unwrap();
    assert!((l.diffuse.0 - 0x30 as f32 / 255.0).abs() < 1e-6);
    assert!((l.diffuse.1 - 0x20 as f32 / 255.0).abs() < 1e-6);
    assert!((l.diffuse.2 - 0x10 as f32 / 255.0).abs() < 1e-6);
    assert_eq!(l.specular, (500.0, 0.0, 0.0));
    assert!(attach_light(None, true, &mut |_| {}).is_none());
}

// 0x006a6650: timer が閾値以下のときは何もしない。
#[test]
fn t_cripple_check() {
    let a = CrippleActor { value_zero: true, handler_blocked: false, flag215: true, player_blocked: false };
    assert_eq!(cripple_check(1.0, 2.0, Some(a), &mut |_| {}), 1.0);
    assert_eq!(cripple_check(3.0, 2.0, Some(a), &mut |_| {}), 0.0);
    let b = CrippleActor { value_zero: false, ..a };
    assert_eq!(cripple_check(3.0, 2.0, Some(b), &mut |_| {}), 0.0);
}

// 0x006adab0: 対象が無い場合 unk08 は変わらない。長さ 0xFFFF は文字列長を使う。
#[test]
fn t_inner_cleanup() {
    let out = inner_cleanup(CleanupInput { big: true, big_flag: true, x_count: 2, has_part: true, target: Some(EntInfo { len_raw: 0x1_FFFF, text: "abc".into() }) }, &mut |_| {});
    assert!(out.flag); assert_eq!(out.unk08, Some(7)); assert!(out.part_cleared);
    let out2 = inner_cleanup(CleanupInput { big: false, big_flag: false, x_count: 0, has_part: false, target: None }, &mut |_| {});
    assert_eq!(out2.unk08, None);
}

// 0x006b0d90: ratio=(total-start)/total。silent では発火しない。
#[test]
fn t_mover_trigger() {
    let mut ev = Vec::new();
    let out = mover_trigger(MoverInput { flags: 1, holder: true, part: true, total: 10.0, start: 4.0, silent: false, clip: true, pos: (1.0, 2.0, 3.0), arg: 0 }, &mut |s: &str| ev.push(s.to_string()));
    assert_eq!(out.new_flags, Some(0x4001));
    assert!((out.ratio - 0.6).abs() < 1e-6);
    assert!(ev.iter().any(|e| e == "track"));
    let mut ev2 = Vec::new();
    mover_trigger(MoverInput { flags: 0, holder: false, part: false, total: 10.0, start: 4.0, silent: true, clip: true, pos: (0.0, 0.0, 0.0), arg: 0 }, &mut |s: &str| ev2.push(s.to_string()));
    assert!(ev2.iter().all(|e| e != "track" && e != "sound"));
}

// 0x006b5dd0: 特定 formID のシェーダでのみ音声イベント。
#[test]
fn t_destroy_shader_effect() {
    let mut ev = Vec::new();
    destroy_shader_effect(ShaderDtorInput { has_id: true, root: true, reference: RefKind::Other, ref_node: true, sp_node: true, node_array: vec![1, 2], procs: vec![true, false], shader: true, form_id: 0x852fe, particle: "p.dds".into(), fill_len: 0, addons: vec![Some("a".into())] }, &mut |s: &str| ev.push(s.to_string()));
    assert!(ev.iter().any(|e| e == "audio"));
    assert!(ev.iter().any(|e| e == "release:Textures\\p.dds"));
    let mut ev2 = Vec::new();
    destroy_shader_effect(ShaderDtorInput { has_id: true, root: false, reference: RefKind::None, ref_node: false, sp_node: false, node_array: vec![], procs: vec![], shader: true, form_id: 1, particle: "p".into(), fill_len: 0, addons: vec![] }, &mut |s: &str| ev2.push(s.to_string()));
    assert!(ev2.iter().all(|e| *e != "audio"));
}

// 0x006a8fd0: child があればメソッド呼び出しは常に行われる。
#[test]
fn t_set_child_value() {
    let (v, called) = set_child_value(Some(ChildView { inner: Some(InnerView { sub: Some(0) }) }), 42, &mut |_| {});
    assert_eq!(v, Some(42)); assert!(called);
    let (v2, c2) = set_child_value(None, 1, &mut |_| {});
    assert_eq!(v2, None); assert!(!c2);
}

// 0x006ac2e0: ガード条件で早期 return。owner 側ノードが無ければ entry は作られない。
#[test]
fn t_create_bolt_entry() {
    let params = BoltParams::default();
    let inp = BoltInput { arg: Some(BoltArg { key: 1 }), self_key: 2, self_ref: 10, owner_ref: 10, emitter: true, vec: (1.0, 1.0, 1.0), self_node: Some(5), owner_node: Some(6), owner_spine: Some(7) };
    assert!(create_bolt_entry(inp, &params, &mut |_| {}).is_none());
    let inp2 = BoltInput { arg: None, ..inp };
    let e = create_bolt_entry(inp2, &params, &mut |_| {}).unwrap();
    assert!((e.pos.0 - 6.999040126800537).abs() < 1e-4);
    assert_eq!(e.target, 7);
}

// 0x006b5ae0: 対象がプレイヤーでノードの flags&1 が立っていなければ is_player。
#[test]
fn t_construct_shader_hit() {
    let out = construct_shader_hit(HitCtorInput { shader: Some(3), target_is_player: true, player_node: true, player_flags: 0, owner_list: vec![(true, Some(11)), (false, Some(12))] }, &mut |_| {});
    assert!(out.is_player); assert_eq!(out.shader, Some(3));
    let out2 = construct_shader_hit(HitCtorInput { shader: None, target_is_player: false, player_node: false, player_flags: 0, owner_list: vec![] }, &mut |_| {});
    assert!(!out2.is_player);
}

// 0x006a5730: target があれば check 結果に関係なく除去判定に入る分岐を含む。
#[test]
fn t_effect_tick_check() {
    let mut ev = Vec::new();
    effect_tick_check(0.1, Some(EffectLink { target_present: true, check: false, other: false }), &mut |s: &str| ev.push(s.to_string()));
    assert!(ev.iter().any(|e| e == "remove"));
    let mut ev2 = Vec::new();
    effect_tick_check(0.1, Some(EffectLink { target_present: false, check: false, other: false }), &mut |s: &str| ev2.push(s.to_string()));
    assert!(ev2.iter().all(|e| *e != "remove"));
}

// 0x006b0b80: root が無ければ早期 return。scale は fabs。
#[test]
fn t_refresh_reference_node() {
    assert!(refresh_reference_node(RefNodeInput { root: false, unk_b0: -2.0, rot: (1.0, 2.0, 3.0), name_found: false, holder: false, seq_found: false, clock: 5.0 }, &mut |_| {}).is_none());
    let out = refresh_reference_node(RefNodeInput { root: true, unk_b0: -2.0, rot: (1.0, 2.0, 3.0), name_found: true, holder: true, seq_found: true, clock: 5.1 }, &mut |_| {}).unwrap();
    assert_eq!(out.scale, 2.0);
    assert!((out.upd_time - 5.0).abs() < 1e-5);
}

// 0x006ae960: flags の bit29 が無ければ何もしない。範囲外・ブロックは除外。
#[test]
fn t_area_effect() {
    let base = AreaInput { flags: 0, magnitude_raw: 2.0, radius_mult: 3.0, radius_scale: 1.0, extent_mult: 0.5, counter: 0, world_flags: 0, hits: vec![Some(1), None], targets: vec![], player: None, self_id: None };
    let out = area_effect_apply(base, |_| 7.0, &mut |_| {});
    assert_eq!(out.applied, Vec::<u32>::new());
    let inp = AreaInput { flags: 1 << 29, targets: vec![
        AreaTarget { id: 5, eligible: true, active: true, distance: 1.0, blocked: false, flagged: false, filter_ok: true },
        AreaTarget { id: 6, eligible: true, active: true, distance: 99.0, blocked: false, flagged: false, filter_ok: true },
    ], ..AreaInput { flags: 0, magnitude_raw: 2.0, radius_mult: 3.0, radius_scale: 1.0, extent_mult: 0.5, counter: 0, world_flags: 0, hits: vec![], targets: vec![], player: None, self_id: None } };
    let out2 = area_effect_apply(inp, |_| 7.0, &mut |_| {});
    assert_eq!(out2.radius, 6.0);
    assert_eq!(out2.applied, vec![5]);
    assert_eq!(out2.bounds_id, (1 << 16) | 0x29);
}

// 0x006a6f30
#[test]
fn t_apply_other() {
    let mut ev = Vec::new();
    let f = apply_other_to_actor(Some(OtherActor { target_present: false, check_blocked: false }), Some(9), &mut |s: &str| ev.push(s.to_string()));
    assert_eq!(f, 1);
    assert!(ev.iter().any(|e| e == "apply_full"));
    assert_eq!(apply_other_to_actor(None, Some(9), &mut |_| {}), 0);
}

// 0x006a7620: value が 0 なら適用しない。
#[test]
fn t_refresh_effect_value() {
    let mut ev = Vec::new();
    refresh_effect_value(Some(EffectActor { value_id: 0, amount: 1.0, debug: false }), &mut |s: &str| ev.push(s.to_string()));
    assert!(ev.iter().all(|e| *e != "apply"));
    refresh_effect_value(Some(EffectActor { value_id: 4, amount: 1.0, debug: true }), &mut |s: &str| ev.push(s.to_string()));
    assert!(ev.iter().any(|e| *e == "apply"));
}

// 0x006becf0: 準備未完了なら false。type3 は clear 経路で state が type になる。
#[test]
fn t_music_play() {
    let mut st = MusicState::default();
    assert!(!music_play(&mut st, 3, None, false, &MusicSeams::default(), &mut |_| {}));
    st.ready = true; st.manager_ok = true;
    assert!(!music_play(&mut st, 3, None, false, &MusicSeams::default(), &mut |_| {}));
    assert_eq!(st.state, 3);
}

// 0x006a7220: 範囲内なら remove でなくても true。範囲外+remove で除去イベント。
#[test]
fn t_actor_aura() {
    let a = AuraActor { is_player: false, process: true, pos: (0.0, 0.0, 0.0), status_blocked: false, process_state: false, flag_bit: false, ready: true };
    assert!(actor_aura_check(true, Some(a), (3.0, 0.0, 0.0), false, (10.0, 2.0), &mut |_| {}));
    let mut ev = Vec::new();
    assert!(!actor_aura_check(true, Some(a), (30.0, 0.0, 0.0), true, (10.0, 2.0), &mut |s: &str| ev.push(s.to_string())));
    assert!(ev.iter().any(|e| *e == "remove"));
}

// 0x006a4650 / 0x006b3260 / その他 ctor 群の基本分岐
#[test]
fn t_load_weapon_view() {
    let inp = WeaponLoadInput { b_a4: false, actor: None, main_item: None, version: 0x61, entries: vec![], block: false, block_check_zero: false, form48_cast: false };
    let out = load_weapon_view(inp, &mut |_| {});
    assert!(!out.b_a6 && !out.b_a7);
}

#[test]
fn t_load_self_state() {
    let out = load_self_state(SelfLoadInput { a_chain: Some(77), c: 5, m20: 1.5, m24: 3, retained: true, node: true, b_valid: false, proc_scale: None, read_out: 42 }, &mut |_| {});
    assert_eq!(out.m2c, 77); assert_eq!(out.read_out, 42); assert_eq!(out.m20, 1.5);
    let out2 = load_self_state(SelfLoadInput { a_chain: None, c: 5, m20: 0.0, m24: 0, retained: false, node: false, b_valid: false, proc_scale: None, read_out: 0 }, &mut |_| {});
    assert_eq!(out2.m2c, 5);
}

#[test]
fn t_construct_beam() {
    let out = construct_beam(BeamCtorInput { beam_const: 4, speed: 2.0, owner_is_player: true, player_data: true, player_flags: 0, pos_z: 10.0, z_add: 0.5, ctrl_node: true, sound_form: None, sound_playing: false, unkb8: false, shooter_is_player: false, timer_add: 1.0, timer: 0.0 }, &mut |_| {});
    assert_eq!(out.pos_z, 10.5); assert_eq!(out.timer, 1.0);
    let out2 = construct_beam(BeamCtorInput { beam_const: 4, speed: 2.0, owner_is_player: true, player_data: true, player_flags: 1, pos_z: 10.0, z_add: 0.5, ctrl_node: false, sound_form: Some(8), sound_playing: true, unkb8: true, shooter_is_player: true, timer_add: 1.0, timer: 0.0 }, &mut |_| {});
    assert_eq!(out2.pos_z, 10.0); assert_eq!(out2.timer, 0.0);
}

#[test]
fn t_construct_attach() {
    let mut ev = Vec::new();
    construct_attach(AttachCtorInput { target_id: 0, target_root: None, bone: None, loaded: 1, model_path: Some("p".into()), handle_playing: true, root_node: true, follow: 2 }, &mut |s: &str| ev.push(s.to_string()));
    assert!(ev.iter().any(|e| *e == "sound"));
    let mut ev2 = Vec::new();
    construct_attach(AttachCtorInput { target_id: 5, target_root: Some(3), bone: Some(4), loaded: 1, model_path: None, handle_playing: false, root_node: false, follow: 0 }, &mut |s: &str| ev2.push(s.to_string()));
    assert!(ev2.iter().all(|e| *e != "sound"));
}

#[test]
fn t_apply_to_target_and_health() {
    assert_eq!(apply_to_target(Some(TargetObj { inner: Some(9) }), Some(3), &mut |_| {}), 1);
    assert_eq!(apply_to_target(Some(TargetObj { inner: None }), Some(3), &mut |_| {}), 0);
    let mut ev = Vec::new();
    actor_health_feedback(Some(HealthActor { value: 50.0, key: 1 }), true, 2, (0.0, 100.0), &mut |s: &str| ev.push(s.to_string()));
    assert!(ev.iter().any(|e| e.starts_with("set:")));
    let mut ev2 = Vec::new();
    actor_health_feedback(Some(HealthActor { value: 50.0, key: 1 }), false, 0, (0.0, 100.0), &mut |s: &str| ev2.push(s.to_string()));
    assert!(ev2.iter().any(|e| *e == "fallback"));
    assert!(ev2.iter().all(|e| !e.starts_with("set:")));
}

#[test]
fn t_reanimate() {
    let mut ev = Vec::new();
    reanimate_state(ReanimateInput { root: true, ctrl: true, state: 20, spine_rec: Some(6) }, &mut |s: &str| ev.push(s.to_string()));
    assert!(ev.iter().any(|e| *e == "ctrl:true,true"));
    assert!(ev.iter().any(|e| *e == "rec_set"));
    let mut ev2 = Vec::new();
    reanimate_state(ReanimateInput { root: true, ctrl: true, state: 50, spine_rec: None }, &mut |s: &str| ev2.push(s.to_string()));
    assert!(ev2.iter().any(|e| *e == "ctrl:false,false"));
}

#[test]
fn t_ensure_sphere() {
    assert!(!ensure_collision_sphere(Some(SphereRoot { has_named: true, is_node: true, scale: 2.0 }), 4.0, 0.5, &mut |_| {}));
    let mut ev = Vec::new();
    assert!(ensure_collision_sphere(Some(SphereRoot { has_named: false, is_node: true, scale: 2.0 }), 4.0, 0.5, &mut |s: &str| ev.push(s.to_string())));
    assert!(ev.iter().any(|e| *e == "sphere:1")); // radius = 4*0.5/2 = 1
}

#[test]
fn t_emitter_update() {
    let mut st = EmitterState { ok_base: true, has_actor: true, actor_root: true, elapsed: 0.0, done_flag: false, special: false, mult_proc: None, proc_b4: 2.0, actor_b414: 3.0, health: 2.0, weights: vec![], counts: 0, fade_count: 0, fade: 0.0, fade2: 0.0, tail_present: false, tail48: 0.0, tail38: 0.0 };
    assert!(emitter_update(&mut st, 0.5, &mut |_| {}, &mut || 0));
    assert_eq!(st.elapsed, 0.5);
    let mut st2 = EmitterState { ok_base: false, ..EmitterState { ok_base: true, has_actor: true, actor_root: true, elapsed: 0.0, done_flag: false, special: false, mult_proc: None, proc_b4: 0.0, actor_b414: 0.0, health: 0.0, weights: vec![], counts: 0, fade_count: 0, fade: 0.0, fade2: 0.0, tail_present: false, tail48: 0.0, tail38: 0.0 } };
    assert!(!emitter_update(&mut st2, 0.5, &mut |_| {}, &mut || 0));
}

#[test]
fn t_base_action() {
    // query 失敗経路: unk08=7 で false
    let (r, s) = base_action(BaseActionInput { obj: true, info_flags: None, actor: false, actor_check: false, audio: false }, 0, |_, _| false, &mut |_| {});
    assert!(!r); assert_eq!(s, 7);
    // 成功経路: unk08=3 で true
    let (r2, s2) = base_action(BaseActionInput { obj: true, info_flags: Some(0), actor: false, actor_check: false, audio: true }, 0, |v, o| { *v = 1.0; *o = 2; true }, &mut |_| {});
    assert!(r2); assert_eq!(s2, 3);
    let (r3, _) = base_action(BaseActionInput { obj: false, info_flags: None, actor: false, actor_check: false, audio: false }, 0, |_, _| true, &mut |_| {});
    assert!(!r3);
}

#[test]
fn t_projectile_move() {
    let mut st = MoveState { unk84: 0.0, mode: 0, start_clock: 0.0, links: vec![] };
    let inp = MoveInput { dt: 0.0, bit5: false, ent_pos: (0.0, 0.0, 0.0), branch_a: false, height_val: 0.0, dest_z: 0.0, speed80: 1.0, data_pos: None, proceed: true, total_limit: 10.0, global_timer: 1, global_flag: false, target_pos: None, data_pos2: None, tracking: (0.0, 0.0, false, 0, 0), scale: 1.0, dest_node: false, clock: 0.0, sound_playing: false };
    projectile_move(&mut st, inp, &mut |_| {});
    assert_eq!(st.unk84, 0.0); // dt==0 で早期 return
}
