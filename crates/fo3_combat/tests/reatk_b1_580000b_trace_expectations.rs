//! Trace expectations written from the canon bodies before the draft.
use fo3_combat::reatk_b1_580000b::m01::*;
use fo3_combat::reatk_b1_580000b::m02::*;
use fo3_combat::reatk_b1_580000b::m03::*;
use fo3_combat::reatk_b1_580000b::m04::*;
use fo3_combat::reatk_b1_580000b::m05::*;

// ---------- m01 ----------
#[test] fn t_actor_value_scaled() {
    let w = WeaponScale { kind: 1, flags: 2, divisor_field: 2.0, scale_field: 0.5 };
    // value=actor(14)=10; mult=(3+1)*0.25=1; result=1*10/2=5; scale>=0 -> *0.5=2.5
    assert_eq!(actor_value_scaled(Some(&|_| 10.0), Some(&w), 3, 0.25), 2.5);
    // no weapon: kind=-1, divisor=1, mult=1 -> 10
    assert_eq!(actor_value_scaled(Some(&|_| 10.0), None, 3, 0.25), 10.0);
    // no actor: value 0
    assert_eq!(actor_value_scaled(None, Some(&w), 3, 0.25), 0.0);
    // divisor_field 0 -> divisor reset to 1; kind 0 -> mult 1; scale -1 <0 -> no scale
    let w2 = WeaponScale { kind: 0, flags: 2, divisor_field: 0.0, scale_field: -1.0 };
    assert_eq!(actor_value_scaled(Some(&|_| 7.0), Some(&w2), 0, 9.0), 7.0);
    // flags without bit2: divisor stays 1 even though divisor_field set
    let w3 = WeaponScale { kind: 2, flags: 0, divisor_field: 4.0, scale_field: 3.0 };
    assert_eq!(actor_value_scaled(Some(&|_| 8.0), Some(&w3), 1, 0.5), 8.0 * 3.0);
}

#[test] fn t_chance_outcome() {
    let s = ChanceSettings { limit_base: 100, second_base: 10 };
    let (mut f, mut sec) = (true, true);
    // flat: limit=50+5=55, limit2=20+10=30; roll 40 -> first
    chance_outcome(40, 50, 20, 5, true, None, &s, &mut f, &mut sec);
    assert_eq!((f, sec), (true, false));
    // roll 90 -> neither
    chance_outcome(90, 50, 20, 5, true, None, &s, &mut f, &mut sec);
    assert_eq!((f, sec), (false, false));
    // scaled: limit=(100+0)*(30*0.01)=30 (float 0.3*100=30.000...), limit2=0+10=10; roll 25 -> first
    chance_outcome(25, 30, 0, 0, false, None, &s, &mut f, &mut sec);
    assert_eq!((f, sec), (true, false));
    // mode 1 forces second; mode 3 clears both; mode applies only when one hit
    chance_outcome(40, 50, 20, 5, true, Some(1), &s, &mut f, &mut sec);
    assert_eq!((f, sec), (false, true));
    chance_outcome(40, 50, 20, 5, true, Some(3), &s, &mut f, &mut sec);
    assert_eq!((f, sec), (false, false));
    chance_outcome(90, 50, 20, 5, true, Some(2), &s, &mut f, &mut sec);
    assert_eq!((f, sec), (false, false));
}

#[test] fn t_item_use_rate() {
    // stats seam: index->key echoes key_id low bits; entry values by `which`.
    let stats = RateStats {
        lookup: &|key_id, _| (key_id & 0xffff) as u16,
        index_key: &|idx| idx as u32,
        entry: &|idx, which| if idx == 0x20 || idx == 0x8e { Some(if which == 1 { 2.0 } else { 4.0 }) } else { None },
    };
    let make_key = |_a: i32, t: i32, k: u32, _b: i32| ((t as u32) << 16) | k;
    let table = [0i32; 16];
    let item = RateItem { skill: 0, item_type: 5, base: 10.0, flags: 0, count: 2, scale: 1.0, default_rate: 9.0, key_field: 0xff };
    // average: skill_key=0x8e matches -> use = 10*2=20. key 0xff->0x20 matches -> rate=1/4=0.25.
    // average combine: melee? type5 is gun -> count=2; per_use=10; sum=10+4=14; rate=1/14.
    // result = 10 * (1/14) * 1 = 0.7142857
    let r = item_use_rate(&item, Some(&stats), true, &table, &make_key);
    assert!((r - 10.0 / 14.0).abs() < 1e-6, "{r}");
    // not average: rate=0.25 -> 10*0.25=2.5
    let r = item_use_rate(&item, Some(&stats), false, &table, &make_key);
    assert_eq!(r, 2.5);
    // flags&2 set: else branch -> rate=default 9 -> 90 (not average)
    let item2 = RateItem { flags: 2, ..item };
    assert_eq!(item_use_rate(&item2, Some(&stats), false, &table, &make_key), 90.0);
    // no stats: the else branch still applies -> rate = default_rate 9 -> 90
    assert_eq!(item_use_rate(&item, None, false, &table, &make_key), 90.0);
}

#[test] fn t_actor_value_by_index() {
    let seams = IndexValueSeams {
        setting: Some((100.0, 7)),
        combine: &|base, a, b| base + a + b,
        value_a: &|id| id as f32,
        value_b1: &|id| (id * 10) as f32,
        value_b6: &|id| (id * 100) as f32,
        adjust: &|id, v| v + id as f32,
        tail: None,
        bonus_setting: 5.0,
    };
    // index 0x20 in range; id=7 != -1; flag=false: 100 + a(7)=7 + a(0xb)=11 = 118
    assert_eq!(actor_value_by_index(0x20, false, &seams), 118.0);
    // flag=true: adjust(7, b1(7)+b6(7)=70+700=770)=777; adjust(11, 110+1100=1210)=1221; 100+777+1221=2098
    assert_eq!(actor_value_by_index(0x20, true, &seams), 2098.0);
    // index out of range -> 0
    assert_eq!(actor_value_by_index(0x10, false, &seams), 0.0);
    assert_eq!(actor_value_by_index(0x2e, false, &seams), 0.0);
    // id == -1: no combine
    let s2 = IndexValueSeams { setting: Some((42.0, -1)), ..seams };
    assert_eq!(actor_value_by_index(0x21, false, &s2), 42.0);
    // tail chain complete -> += bonus
    let s3 = IndexValueSeams { tail: Some(TailInfo { first_ok: true, second_ok: true, has_object: true, check_ok: true }), ..seams };
    assert_eq!(actor_value_by_index(0x20, false, &s3), 123.0);
    // tail chain broken -> no bonus
    let s4 = IndexValueSeams { tail: Some(TailInfo { first_ok: true, second_ok: false, has_object: true, check_ok: true }), ..seams };
    assert_eq!(actor_value_by_index(0x20, false, &s4), 118.0);
}

#[test] fn t_wander_step() {
    let s = WanderSettings { s5870: 70.0, s587c: 71.0, s5888: 72.0, s5894: 73.0, s58a0: 74.0, s58ac: 75.0, s58b8: 76.0, s58c4: 77.0, s58d0: 78.0, s58dc: 79.0, s58e8: 80.0, s58f4: 81.0, s5918: 82.0, s5924: 83.0, s5930: 84.0, s593c: 85.0, s5948: 86.0, s5954: 87.0 };
    let mut w = Wander { timer: 1.0, vx: 0.0, vy: 0.0 };
    let (mut x, mut y) = (0.0f32, 0.0f32);
    // dt positive remainder: timer=1-0.5=0.5 > 0 -> no switch; old vx/vy (0) added
    wander_step(&mut w, 0, &mut x, &mut y, 0.5, &s, &mut |_| false, &mut |a, _b| a);
    assert_eq!((w.timer, x, y), (0.5, 0.0, 0.0));
    // timer expires: timer=0.5-1=-0.5 <= 0; state 0, chance true -> timer=rand(2,3)=2, vx=vy=0
    wander_step(&mut w, 0, &mut x, &mut y, 1.0, &s, &mut |_| true, &mut |a, _b| a);
    assert_eq!(w.timer, 2.0);
    // state 2, chance false: timer=rand(0.5,1.5)=0.5; vy=rand(71,70)=71; vx=rand(73,72)=73
    let mut order: Vec<f32> = Vec::new();
    wander_step(&mut w, 2, &mut x, &mut y, 5.0, &s, &mut |_| false, &mut |a, b| { order.push(a); order.push(b); a });
    assert_eq!(order, vec![0.5, 1.5, 71.0, 70.0, 73.0, 72.0]);
    assert_eq!((x, y), (73.0, 71.0));
    // state 1: timer=rand(0.5,1.5); vy=0; chance(0.5) true -> vx=0
    let mut probs: Vec<f32> = Vec::new();
    wander_step(&mut w, 1, &mut x, &mut y, 9.0, &s, &mut |p| { probs.push(p); true }, &mut |a, _b| a);
    assert_eq!(probs, vec![0.5]);
    assert_eq!((w.vx, w.vy), (0.0, 0.0));
    // unknown state: no branch, velocities persist and are still added
    w.vx = 3.0; w.vy = 4.0;
    wander_step(&mut w, 7, &mut x, &mut y, 9.0, &s, &mut |_| panic!("no chance call"), &mut |_, _| panic!("no rand call"));
    assert_eq!((x, y), (76.0, 75.0));
}

// ---------- m02 ----------
fn bf(ty: u32, valid: bool, q: &[f32]) -> BlendFrame {
    BlendFrame { ty, valid, quantities: q.to_vec() }
}

#[test] fn t_blend_frames() {
    // weight 0.5, both in range: interpolated set; dest count drives loop
    let mut dest = bf(1, true, &[0.0, 0.0]);
    let mut log = Vec::new();
    let r = blend_frames(&mut dest, Some(bf(1, true, &[10.0, 20.0])), Some(bf(1, true, &[30.0, 40.0])), false, false, false, 0.5, &mut log);
    assert!(r);
    assert_eq!(dest.quantities, vec![20.0, 30.0]);
    assert!(log.is_empty());
    // invalid left -> false, nothing set
    let mut dest = bf(1, true, &[0.0]);
    let r = blend_frames(&mut dest, Some(bf(1, false, &[10.0])), Some(bf(1, true, &[30.0])), false, false, false, 0.5, &mut Vec::new());
    assert!(!r);
    assert_eq!(dest.quantities, vec![0.0]);
    // type mismatch -> false
    let r = blend_frames(&mut dest, Some(bf(2, true, &[10.0])), Some(bf(1, true, &[30.0])), false, false, false, 0.5, &mut Vec::new());
    assert!(!r);
    // same source -> false
    let r = blend_frames(&mut dest, Some(bf(1, true, &[10.0])), Some(bf(1, true, &[30.0])), true, false, false, 0.5, &mut Vec::new());
    assert!(!r);
    // weight clamped to 1: right values copied; left-is-self logs a copy and uses dest snapshot
    let mut dest = bf(1, true, &[5.0]);
    let mut log = Vec::new();
    let r = blend_frames(&mut dest, Some(bf(1, true, &[5.0])), Some(bf(1, true, &[9.0])), false, true, false, 2.0, &mut log);
    assert!(r);
    assert_eq!(dest.quantities, vec![9.0]);
    assert_eq!(log, vec!["copy_left".to_string()]);
    // weight 0: left copied where in range; index beyond left range untouched, result stays false
    let mut dest = bf(1, true, &[7.0, 7.0]);
    let r = blend_frames(&mut dest, Some(bf(1, true, &[3.0])), Some(bf(1, true, &[9.0, 9.0])), false, false, false, 0.0, &mut Vec::new());
    assert!(r); // index 0 set 7->3 returns true
    assert_eq!(dest.quantities, vec![3.0, 7.0]);
    // interpolation is formed in double: left * (1.0 - blend) in double,
    // blend * right in float (all-float gives -107.84317016601562)
    let mut dest = bf(1, true, &[0.0]);
    let r = blend_frames(&mut dest, Some(bf(1, true, &[796.595947265625])), Some(bf(1, true, &[-838.3707275390625])), false, false, false, 0.5531850457191467, &mut Vec::new());
    assert!(r);
    assert_eq!(dest.quantities, vec![-107.84315490722656]);
    // set with identical value returns false (no change)
    let mut dest = bf(1, true, &[3.0]);
    let r = blend_frames(&mut dest, Some(bf(1, true, &[3.0])), Some(bf(1, true, &[9.0])), false, false, false, 0.0, &mut Vec::new());
    assert!(!r);
}

#[test] fn t_set_expression_quantity() {
    let mut a = ExprAnim { target: None, current: QuantFrame::new(15) };
    let mut log = Vec::new();
    // out of range expression: nothing happens
    set_expression_quantity(&mut a, 16, 0.5, &|_, _| true, &mut log);
    assert!(log.is_empty() && a.target.is_none());
    // quantity > 1 rejected
    set_expression_quantity(&mut a, 3, 1.5, &|_, _| true, &mut log);
    assert!(log.is_empty());
    // first valid call creates target, sets quantity, current matches -> no refresh
    set_expression_quantity(&mut a, 3, 0.5, &|_, _| true, &mut log);
    assert_eq!(log, vec!["create_target(1,15)".to_string(), "init_target".to_string()]);
    assert_eq!(a.target.as_ref().unwrap().quantities[3], 0.5);
    // expression -1: existing target marked, early return (no set)
    let mut log = Vec::new();
    set_expression_quantity(&mut a, -1, 0.7, &|_, _| true, &mut log);
    assert_eq!(log, vec!["mark_target(true)".to_string()]);
    // mismatch -> refresh event
    let mut log = Vec::new();
    set_expression_quantity(&mut a, 4, 0.25, &|_, _| false, &mut log);
    assert_eq!(log, vec!["mark_target(true)".to_string(), "refresh".to_string()]);
    // quantity 0 with existing target: mark only
    let mut log = Vec::new();
    set_expression_quantity(&mut a, 4, 0.0, &|_, _| true, &mut log);
    assert_eq!(log, vec!["mark_target(true)".to_string()]);
}

#[test] fn t_push_single_keyframe() {
    let mut log = Vec::new();
    let k = push_single_keyframe(false, Some(&[0.75]), 2.0, &mut log);
    assert_eq!(log, vec!["create_keyframe(3,1)".to_string(), "set_time(2)".to_string(), "attach".to_string()]);
    assert_eq!(k.unwrap().quantities, vec![0.75]);
    // dead -> created then dropped, no further events
    let mut log = Vec::new();
    let k = push_single_keyframe(true, Some(&[0.75]), 2.0, &mut log);
    assert_eq!(log, vec!["create_keyframe(3,1)".to_string()]);
    assert!(k.is_none());
    // negative time -> dropped
    let mut log = Vec::new();
    assert!(push_single_keyframe(false, Some(&[0.5]), -1.0, &mut log).is_none());
    // null quantities -> dropped
    let mut log = Vec::new();
    assert!(push_single_keyframe(false, None, 1.0, &mut log).is_none());
}

#[test] fn t_face_reset() {
    // all channels, time > 0, not death
    let mut log = Vec::new();
    face_reset(1.5, true, true, true, true, false, &mut |_, _, _| {}, &mut log);
    assert_eq!(log, vec![
        "begin(true,true,true,true)", "expr_set_time(0)", "expr_apply(-1,1)",
        "mod_set_time(0)", "mod_fade(2,1.5,1)",
        "phon_set_time(0)", "phon_fade(0,1.5,1)",
        "cust_set_time(0)", "cust_fade(3,1.5,1)",
    ].iter().map(|s| s.to_string()).collect::<Vec<_>>());
    // time <= 0 with death on modifier: resets + two modifier sets
    let mut log = Vec::new();
    face_reset(0.0, false, false, true, false, true, &mut |_, _, _| {}, &mut log);
    assert_eq!(log, vec![
        "begin(false,false,true,false)", "mod_set_time(0)", "mod_reset(1)", "mod_set(0,1)", "mod_set(1,1)",
    ].iter().map(|s| s.to_string()).collect::<Vec<_>>());
    // death with time > 0: fill seam receives (17, 1); pmods[0..2] forced to 1 before modifiers call
    let mut log = Vec::new();
    let mut seen: Vec<f32> = Vec::new();
    face_reset(2.0, false, false, true, false, true, &mut |arr, n, tag| {
        assert_eq!((n, tag), (17, 1));
        for v in arr.iter_mut() { *v = 0.25; }
    }, &mut log);
    assert_eq!(log.len(), 3);
    assert_eq!(log[2], "mod_apply([1,1,0.25,0.25,0.25,0.25,0.25,0.25,0.25,0.25,0.25,0.25,0.25,0.25,0.25,0.25,0.25],2)");
    let _ = &mut seen;
}

#[test] fn t_anim_data_reset() {
    let mut log = Vec::new();
    anim_data_reset(0.0, true, false, true, false, &mut log);
    assert_eq!(log, vec![
        "begin_update(true,false,true,false)",
        "expr_set_time(0)", "expr_reset(true)",
        "mod_set_time(0)", "mod_reset(true)",
    ].iter().map(|s| s.to_string()).collect::<Vec<_>>());
    let mut log = Vec::new();
    anim_data_reset(3.0, false, true, false, true, &mut log);
    assert_eq!(log, vec![
        "begin_update(false,true,false,true)",
        "phon_set_time(0)", "phon_morph(PHONEME,3,true)",
        "cust_set_time(0)", "cust_morph(CUSTOM,3,true)",
    ].iter().map(|s| s.to_string()).collect::<Vec<_>>());
}

#[test] fn t_anim_update_locked() {
    let mut a = LockedAnim::new(4);
    let mut log = Vec::new();
    // t != 0: lock, first, second, release only
    anim_update_locked(&mut a, 1.0, true, false, true, false, false, &mut log);
    assert_eq!(log, vec!["lock_acquire(0)", "first(1,true,false,true,false,false)", "second(1,true,false,true,false)", "lock_release"]
        .iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert_eq!(a.lock_count, 0);
    // t == 0: zero+mark per selected channel; death sets modifier quantities 0,1
    let mut log = Vec::new();
    anim_update_locked(&mut a, 0.0, true, true, true, false, true, &mut log);
    assert_eq!(log, vec![
        "lock_acquire(0)", "first(0,true,true,true,false,true)", "second(0,true,true,true,false)",
        "expr_zero(0)", "expr_mark(true)", "mod_zero(0)", "mod_mark(true)", "phon_zero(0)", "phon_mark(true)",
        "lock_release",
    ].iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert_eq!(a.modifier.quantities[0], 1.0);
    assert_eq!(a.modifier.quantities[1], 1.0);
}

// ---------- m03 ----------
#[test] fn t_toggle_object_flag() {
    let mut o = ObjectFlags { flags: 0b10 };
    assert!(toggle_object_flag(Some(&mut o), false));
    assert_eq!(o.flags, 0b11);
    assert!(toggle_object_flag(Some(&mut o), true));
    assert_eq!(o.flags, 0b10);
    assert!(!toggle_object_flag(None, true));
}

#[test] fn t_set_geometry_flag() {
    let mut prop = 0u8;
    let mut g = GeometryFlag { flags: 0, property: Some(&mut prop) };
    // arg 0xff: set bit, return before property write
    assert!(set_geometry_flag(Some(&mut g), 0xff));
    assert_eq!(g.flags, 1);
    assert_eq!(**g.property.as_ref().unwrap(), 0);
    // other arg: clear bit, write property byte
    assert!(set_geometry_flag(Some(&mut g), 0x42));
    assert_eq!(g.flags, 0);
    assert_eq!(**g.property.as_ref().unwrap(), 0x42);
    assert!(!set_geometry_flag(None, 0xff));
    // no property: still true, no write
    let mut g2 = GeometryFlag { flags: 1, property: None };
    assert!(set_geometry_flag(Some(&mut g2), 0x07));
    assert_eq!(g2.flags, 0);
}

#[test] fn t_clear_lists() {
    let mut owner = ListOwner {
        list88: KillList::new(vec![Some(1), Some(2)]),
        listbc: KillList::new(vec![Some(3)]),
        listf0: KillList::new(vec![None, Some(4)]),
    };
    let mut log = Vec::new();
    // a -> action; c -> list88; b -> listbc; d -> listf0 (head None stops it)
    clear_lists(&mut owner, true, true, true, true, &mut log);
    assert_eq!(log, vec!["action", "kill(1)", "pop88", "kill(2)", "pop88", "kill(3)", "popbc"]
        .iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert_eq!(owner.list88.count, 0);
    assert_eq!(owner.listf0.count, 2); // untouched: head data was null
    // flags off: nothing
    let mut log = Vec::new();
    clear_lists(&mut owner, false, false, false, false, &mut log);
    assert!(log.is_empty());
}

#[test] fn t_anim_data_defaults() {
    let d = anim_data_defaults("AnimData", [1.0, 2.0, 3.0]);
    assert_eq!(d.name, "AnimData");
    assert_eq!(d.keyframes, [(1, 15), (1, 15), (2, 17), (0, 16), (3, 1), (1, 15), (2, 17), (2, 17), (0, 16), (0, 16), (3, 1), (3, 1)]);
    assert_eq!(d.default_offset, [1.0, 2.0, 3.0]);
    assert!(d.unk14c); // only true bools besides unk189
    assert!(d.unk189);
    assert!(!d.unk188 && !d.unk18b && !d.unk18c && !d.unk18d && !d.unk18e && !d.unk18f && !d.unk190 && !d.unk191);
    assert_eq!((d.unkc, d.unk148, d.unk174, d.unk1a0, d.unk1a4), (0, 0, 0, 0, 0));
    assert_eq!([d.unk130, d.unk134, d.unk138, d.unk13c, d.unk140, d.unk144, d.unk150, d.unk154, d.unk158, d.unk15c, d.unk160, d.unk164, d.unk168, d.unk16c, d.unk170, d.unk178, d.unk17c, d.unk194],
        [0.0; 18]);
}

#[test] fn t_tree_resources() {
    let mut log = Vec::new();
    let r = tree_resources(0xab, 0x01020304, &mut log);
    assert_eq!(log, vec![
        "create_material", "set_color(1,1,1)", "create_alpha", "create_flags(3)",
        "call_a(4)", "call_b(1)", "call_c(1)", "set_global_float", "create_map(2,37,12)",
    ].iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert_eq!(r.feature, 0xab);
    assert_eq!(r.material_revision, 1);
    assert_eq!(r.alpha_flags, 0x12ec);
    assert_eq!(r.alpha_threshold, 0x54);
    assert_eq!(r.flags_value, 3);
    assert_eq!(r.global_float, 0x01020304u32 as f32);
    assert!(!r.has_owner && r.unk18 && r.unk19 && !r.unk1a && r.timer == 0.0);
    assert_eq!(r.map_params, (2, 0x25, 0xc));
}

#[test] fn t_attach_program() {
    let mut st = AttachState { current: None };
    let mut log = Vec::new();
    // null arg: nothing
    attach_program(&mut st, None, true, &mut log);
    assert!(log.is_empty());
    // no program object: nothing
    attach_program(&mut st, Some(7), false, &mut log);
    assert!(log.is_empty());
    // attach first
    attach_program(&mut st, Some(7), true, &mut log);
    assert_eq!(log, vec!["attach(7,1)", "assign(7)"].iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert_eq!(st.current, Some(7));
    // replace: old released first
    let mut log = Vec::new();
    attach_program(&mut st, Some(9), true, &mut log);
    assert_eq!(log, vec!["release_old(7)", "attach(9,1)", "assign(9)"].iter().map(|s| s.to_string()).collect::<Vec<_>>());
}

#[test] fn t_render_with_context() {
    let mut log = Vec::new();
    render_with_context(Some(11), Some(22), &mut log);
    assert_eq!(log, vec!["draw"].iter().map(|s| s.to_string()).collect::<Vec<_>>());
    let mut log = Vec::new();
    render_with_context(None, None, &mut log);
    assert_eq!(log, vec!["activate(default,0)", "draw", "deactivate"].iter().map(|s| s.to_string()).collect::<Vec<_>>());
    let mut log = Vec::new();
    render_with_context(Some(5), None, &mut log);
    assert_eq!(log, vec!["activate(5,0)", "draw", "deactivate"].iter().map(|s| s.to_string()).collect::<Vec<_>>());
}

#[test] fn t_lazy_init_string() {
    let mut st = LazyString::default();
    let mut tls = TlsTag { tag: 59 };
    let mut log = Vec::new();
    assert!(lazy_init_string(&mut st, Some("hello"), &mut tls, &mut log));
    assert_eq!(log, vec!["tls_set(57)", "create_string", "set_text(hello,0)", "tls_restore(59)"]
        .iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert_eq!(tls.tag, 59);
    assert_eq!(st.text.as_deref(), Some("hello"));
    // already set: no work, still true
    let mut log = Vec::new();
    assert!(lazy_init_string(&mut st, Some("other"), &mut tls, &mut log));
    assert!(log.is_empty());
    assert_eq!(st.text.as_deref(), Some("hello"));
    // null text on empty state: no work
    let mut st2 = LazyString::default();
    let mut log = Vec::new();
    assert!(lazy_init_string(&mut st2, None, &mut tls, &mut log));
    assert!(log.is_empty() && st2.text.is_none());
}

#[test] fn t_hair_morph_init() {
    // matching name (case-insensitive): points copied per vertex
    let f = MorphFile { first_name: "hairmorph".to_string(), vertices: vec![[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]] };
    assert_eq!(hair_morph_init(Some(&f)), Some(vec![[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]));
    // wrong name / no input / empty morph list -> no differential
    let f2 = MorphFile { first_name: "Other".to_string(), vertices: vec![[1.0, 2.0, 3.0]] };
    assert_eq!(hair_morph_init(Some(&f2)), None);
    assert_eq!(hair_morph_init(None), None);
    let f3 = MorphFile { first_name: "HairMorph".to_string(), vertices: vec![] };
    assert_eq!(hair_morph_init(Some(&f3)), Some(vec![]));
}

// ---------- m04 ----------
#[test] fn t_apply_weights() {
    let mut st = WeightState { handle: 77, argument: 5, initialized: false };
    let mut log = Vec::new();
    let weights = [0.0, 0.5, 1.0, 1.5, -0.25];
    apply_weights(&mut st, &mut |i| *weights.get(i as usize).unwrap_or(&0.0), &mut log);
    // provider fetched 16 times; init once before the first valid apply
    assert_eq!(log.iter().filter(|e| *e == "provider").count(), 16);
    assert_eq!(log.iter().filter(|e| *e == "init(77)").count(), 1);
    let applies: Vec<&String> = log.iter().filter(|e| e.starts_with("apply")).collect();
    assert_eq!(applies, vec!["apply(0,1,77,5,0.5)", "apply(0,2,77,5,1)"]);
    assert!(st.initialized);
    // init position: before first apply
    let init_pos = log.iter().position(|e| e == "init(77)").unwrap();
    let apply_pos = log.iter().position(|e| e.starts_with("apply")).unwrap();
    assert!(init_pos < apply_pos);
    // already initialized: no second init
    let mut log = Vec::new();
    apply_weights(&mut st, &mut |_| 0.5, &mut log);
    assert_eq!(log.iter().filter(|e| e.starts_with("init")).count(), 0);
    assert_eq!(log.iter().filter(|e| e.starts_with("apply")).count(), 16);
}

#[test] fn t_build_geometry_copy() {
    let holder = GeomHolder { has_geom: true, has_model: true, field14: 3, field18: 4 };
    let mut log = Vec::new();
    let out = build_geometry_copy(Some(&holder), Some(SkinInfo { has_partition: true }), true, &mut log);
    assert!(out.has_node && out.model_replaced && out.partition_set);
    assert_eq!(out.extras, vec!["extra1(3,4)".to_string(), "extra2".to_string()]);
    assert_eq!(log, vec!["out_clear", "clone_node", "copy_model", "replace_model", "copy_partition", "set_partition", "attach_extra1", "attach_extra2"]
        .iter().map(|s| s.to_string()).collect::<Vec<_>>());
    // no holder: clear only, false
    let mut log = Vec::new();
    let out = build_geometry_copy(None, None, true, &mut log);
    assert!(!out.has_node && log == vec!["out_clear".to_string()]);
    // no model: false after clear
    let h2 = GeomHolder { has_geom: true, has_model: false, field14: 0, field18: 0 };
    let mut log = Vec::new();
    assert!(!build_geometry_copy(Some(&h2), None, true, &mut log).has_node);
    // no skin: no partition events; extra1 not created -> not attached, extra2 still attached
    let mut log = Vec::new();
    let out = build_geometry_copy(Some(&holder), None, false, &mut log);
    assert!(!out.partition_set);
    assert_eq!(out.extras, vec!["extra2".to_string()]);
}

fn lookup_input() -> LookupInput {
    LookupInput {
        enabled: true,
        input: Some(InputInfo { name: Some("nm".to_string()), length_field: 2, text_len: 2 }),
        actor: None,
        map_found: None,
        cache_exists: true,
        cache_entry: None,
        create_result: None,
    }
}

#[test] fn t_lookup_or_create_result() {
    // disabled: guard events only
    let mut inp = lookup_input();
    inp.enabled = false;
    let mut log = Vec::new();
    let out = lookup_or_create_result(&inp, &mut log);
    assert_eq!(out.result, None);
    assert_eq!(log, vec!["tls_set(30)", "tls_restore"].iter().map(|s| s.to_string()).collect::<Vec<_>>());
    // zero name length (0xffff -> strlen): text_len 0 -> rejected
    let mut inp = lookup_input();
    inp.input = Some(InputInfo { name: Some("nm".to_string()), length_field: 0xffff, text_len: 0 });
    let mut log = Vec::new();
    assert_eq!(lookup_or_create_result(&inp, &mut log).result, None);
    // actor with mismatched input -> rejected
    let mut inp = lookup_input();
    inp.actor = Some(ActorInfo { input_matches: false, key: 9, weight: 1.0 });
    let mut log = Vec::new();
    assert_eq!(lookup_or_create_result(&inp, &mut log).result, None);
    // map hit: removed and returned, no cache access
    let mut inp = lookup_input();
    inp.map_found = Some(55);
    let mut log = Vec::new();
    let out = lookup_or_create_result(&inp, &mut log);
    assert_eq!(out.result, Some(55));
    assert!(!out.target_marked);
    assert_eq!(log, vec!["tls_set(30)", "map_lookup", "map_remove", "tls_restore"].iter().map(|s| s.to_string()).collect::<Vec<_>>());
    // cache miss entry -> None; key defaults to 1 without actor; cache created when missing
    let mut inp = lookup_input();
    inp.cache_exists = false;
    let mut log = Vec::new();
    assert_eq!(lookup_or_create_result(&inp, &mut log).result, None);
    assert_eq!(log, vec!["tls_set(30)", "map_lookup", "ensure_cache", "cache_get(1)", "tls_restore"].iter().map(|s| s.to_string()).collect::<Vec<_>>());
    // ref_count > 2: clone path; clone ok; create succeeds -> name set, target marked
    let mut inp = lookup_input();
    inp.actor = Some(ActorInfo { input_matches: true, key: 9, weight: 2.5 });
    inp.cache_entry = Some(CacheEntry { ref_count: 5, init_ok: false, clone_ok: true });
    inp.create_result = Some(42);
    let mut log = Vec::new();
    let out = lookup_or_create_result(&inp, &mut log);
    assert_eq!(out.result, Some(42));
    assert!(out.target_marked);
    assert_eq!(log, vec!["tls_set(30)", "map_lookup", "cache_get(9)", "create_clone", "clone_init", "create_result(2.5)", "set_name(nm)", "mark_target", "tls_restore"]
        .iter().map(|s| s.to_string()).collect::<Vec<_>>());
    // clone init fails: clone deleted, None
    let mut inp = lookup_input();
    inp.cache_entry = Some(CacheEntry { ref_count: 3, init_ok: true, clone_ok: false });
    let mut log = Vec::new();
    assert_eq!(lookup_or_create_result(&inp, &mut log).result, None);
    assert!(log.iter().any(|e| e == "delete_clone"));
    // ref_count <= 2: entry init path; init fails -> None, not marked
    let mut inp = lookup_input();
    inp.cache_entry = Some(CacheEntry { ref_count: 2, init_ok: false, clone_ok: true });
    let mut log = Vec::new();
    let out = lookup_or_create_result(&inp, &mut log);
    assert_eq!(out.result, None);
    assert!(!out.target_marked);
    // init ok but create returns null: result None, target still marked; weight defaults to 1
    let mut inp = lookup_input();
    inp.cache_entry = Some(CacheEntry { ref_count: 1, init_ok: true, clone_ok: true });
    let mut log = Vec::new();
    let out = lookup_or_create_result(&inp, &mut log);
    assert_eq!(out.result, None);
    assert!(out.target_marked);
    assert!(log.iter().any(|e| e == "create_result(1)"));
}

fn chain_state() -> ChainState {
    ChainState { flag_18e: false, flag_18f: false, flag_190: false, flag_18b: 0, unk0c: 6, ba8_count: 0, ba8_hold: None, stage_source_flag: 0 }
}
fn chain_settings() -> ChainSettings {
    ChainSettings { enabled: false, gb0: 10.0, gbc: 20.0, gc8: 100.0, gd4: 150.0, g864: 1000.0 }
}

#[test] fn t_tick_chain_preamble() {
    // disabled preamble, dt <= 0: guard only; flag_190 adopts flag_18f
    let mut st = chain_state();
    st.flag_18f = true;
    let mut log = Vec::new();
    let mut seams = ChainSeams { unit_random: &mut || 0.0, first_test: &mut |_, _| false, ready: &mut |_| false, chain_test: &mut |_, _| false };
    let r = tick_chain(&mut st, 0.0, &chain_settings(), &mut seams, &mut log);
    assert_eq!(log, vec!["guard_enter", "guard_release"].iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert!(st.flag_190);
    assert_eq!(r, 0);
    // enabled preamble: three emits in body order with rand-scaled first value
    let mut st = chain_state();
    let mut s = chain_settings();
    s.enabled = true;
    let mut log = Vec::new();
    let mut seams = ChainSeams { unit_random: &mut || 0.5, first_test: &mut |_, _| false, ready: &mut |_| false, chain_test: &mut |_, _| false };
    tick_chain(&mut st, 0.0, &s, &mut seams, &mut log);
    assert_eq!(log, vec!["guard_enter", "emit(0,0,125)", "emit(1,1,10)", "emit(0,0,20)", "guard_release"]
        .iter().map(|s| s.to_string()).collect::<Vec<_>>());
    // gate fails when gd4 < gc8
    let mut st = chain_state();
    let mut s = chain_settings();
    s.enabled = true;
    s.gd4 = 50.0;
    let mut log = Vec::new();
    let mut seams = ChainSeams { unit_random: &mut || 0.5, first_test: &mut |_, _| false, ready: &mut |_| false, chain_test: &mut |_, _| false };
    tick_chain(&mut st, 0.0, &s, &mut seams, &mut log);
    assert_eq!(log, vec!["guard_enter", "guard_release"].iter().map(|s| s.to_string()).collect::<Vec<_>>());
}

#[test] fn t_tick_chain_stages() {
    // forced-ready path (!flag_190 && flag_18f): ready seam never consulted
    let mut st = chain_state();
    st.flag_18f = true;
    let mut log = Vec::new();
    let mut seams = ChainSeams {
        unit_random: &mut || 0.0,
        first_test: &mut |_, _| true,
        ready: &mut |_| panic!("ready must not be called"),
        chain_test: &mut |_, _| false,
    };
    let r = tick_chain(&mut st, 1.0, &chain_settings(), &mut seams, &mut log);
    assert_eq!(r, 1);
    assert_eq!(log, vec![
        "guard_enter", "attach0_from_a", "blend0_from_b",
        "attach1_from_b", "attach2_from_b", "attach3_from_b", "guard_release",
    ].iter().map(|s| s.to_string()).collect::<Vec<_>>());
    // stage-0 bail path: ready(0)=false and first_test=false -> refresh_all, no attach0
    let mut st = chain_state();
    st.flag_190 = true;
    let mut log = Vec::new();
    let mut seams = ChainSeams {
        unit_random: &mut || 0.0,
        first_test: &mut |_, _| false,
        ready: &mut |i| i != 0,
        chain_test: &mut |_, _| true,
    };
    let r = tick_chain(&mut st, 1.0, &chain_settings(), &mut seams, &mut log);
    assert_eq!(r, 1); // later stages succeed
    assert!(log.iter().any(|e| e == "refresh_all"));
    assert!(!log.iter().any(|e| e.starts_with("attach0") || e.starts_with("blend0")));
    assert!(log.iter().any(|e| e == "attach1_from_a"));
    assert!(log.iter().any(|e| e == "blend1_from_b"));
    // all stages fail: result byte cleared
    let mut st = chain_state();
    st.flag_18b = 1;
    let mut log = Vec::new();
    let mut seams = ChainSeams {
        unit_random: &mut || 0.0,
        first_test: &mut |_, _| false,
        ready: &mut |_| false,
        chain_test: &mut |_, _| false,
    };
    let r = tick_chain(&mut st, 1.0, &chain_settings(), &mut seams, &mut log);
    assert_eq!(r, 0);
}

// ---------- m05 ----------
fn child(name: &str, has_skin: bool, mesh_key: u16) -> Option<ChildGeom> {
    Some(ChildGeom { name: name.to_string(), has_skin, mesh_key })
}
fn load_input() -> LoadInput {
    LoadInput {
        has_input: true,
        path: None,
        stream_path: None,
        mode: -1,
        skip: false,
        loaded: None,
        mode_names: vec!["rootA".to_string(), "rootB".to_string()],
        geometry: None,
    }
}

#[test] fn t_load_model_early() {
    // state already present: true, no events
    let mut st = ModelOwner::default();
    st.state = Some(ModelState::default());
    let mut log = Vec::new();
    assert!(load_model(&mut st, &load_input(), &mut log));
    assert!(log.is_empty());
    // no input: true, no state created
    let mut st = ModelOwner::default();
    let mut inp = load_input();
    inp.has_input = false;
    let mut log = Vec::new();
    assert!(load_model(&mut st, &inp, &mut log));
    assert!(st.state.is_none());
}

#[test] fn t_load_model_path() {
    // load failure: error event with full path, false, state stays created
    let mut st = ModelOwner::default();
    let mut inp = load_input();
    inp.path = Some("1234567file.nif".to_string());
    inp.loaded = None;
    let mut log = Vec::new();
    assert!(!load_model(&mut st, &inp, &mut log));
    assert_eq!(log, vec!["tls_set(56)", "create_state", "init_state", "load(file.nif)", "load_error(1234567file.nif)", "tls_restore"]
        .iter().map(|s| s.to_string()).collect::<Vec<_>>());
    // mode 1: pick first child whose name != table[1]; skin link; detach+update
    let mut st = ModelOwner::default();
    let mut inp = load_input();
    inp.path = Some("1234567file.nif".to_string());
    inp.mode = 1;
    inp.loaded = Some(LoadedNode { children: vec![child("rootB", false, 10), child("other", true, 20)] });
    let mut log = Vec::new();
    assert!(load_model(&mut st, &inp, &mut log));
    assert_eq!(log, vec![
        "tls_set(56)", "create_state", "init_state", "load(file.nif)", "clone(257)", "assign_clone",
        "pick_child(1)", "flag5", "setup_a", "setup_b", "skin_link", "set_flags(2)", "detach_loaded", "update_loaded", "finalize_mesh(0)", "tls_restore",
    ].iter().map(|s| s.to_string()).collect::<Vec<_>>());
    let state = st.state.unwrap();
    assert_eq!(state.main_mesh_key, Some(20));
    // mode 0 with a single child: case 0 falls through to the default
    // case, so the child is picked unconditionally (even when its name
    // equals the mode-0 table entry)
    let mut st = ModelOwner::default();
    let mut inp = load_input();
    inp.path = Some("1234567f".to_string());
    inp.mode = 0;
    inp.loaded = Some(LoadedNode { children: vec![child("rootA", false, 3)] });
    let mut log = Vec::new();
    assert!(load_model(&mut st, &inp, &mut log));
    assert_eq!(st.state.as_ref().unwrap().main_mesh_key, Some(3));
    assert!(log.contains(&"pick_child(0)".to_string()));
    // default mode picks the first child; skip=true suppresses flag5
    let mut st = ModelOwner::default();
    let mut inp = load_input();
    inp.path = Some("1234567f".to_string());
    inp.mode = 7;
    inp.skip = true;
    inp.loaded = Some(LoadedNode { children: vec![child("zzz", false, 3)] });
    let mut log = Vec::new();
    assert!(load_model(&mut st, &inp, &mut log));
    assert!(!log.iter().any(|e| e == "flag5"));
    assert_eq!(st.state.unwrap().main_mesh_key, Some(3));
}

#[test] fn t_load_model_stream() {
    // mode -1 with matching geometry: secondary morph data + extra points
    let mut st = ModelOwner::default();
    let mut inp = load_input();
    inp.path = Some("1234567f".to_string());
    inp.mode = -1;
    inp.loaded = Some(LoadedNode { children: vec![child("zzz", false, 4)] });
    inp.stream_path = Some("stream".to_string());
    inp.geometry = Some(GeomData { load_ok: true, key: 4, total: 6, points: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [3.0, 0.0, 0.0], [4.0, 0.0, 0.0], [5.0, 0.0, 0.0], [6.0, 0.0, 0.0], [7.0, 0.0, 0.0], [8.0, 0.0, 0.0], [9.0, 0.0, 0.0]] });
    let mut log = Vec::new();
    assert!(load_model(&mut st, &inp, &mut log));
    let state = st.state.unwrap();
    assert_eq!(state.secondary_kind, Some("morph"));
    assert_eq!(state.extra_count, 2); // total 6 - mesh key count 4
    assert_eq!(state.extra_points, vec![[4.0, 0.0, 0.0], [5.0, 0.0, 0.0]]); // points[geometry_key + i], key = 4
    assert!(log.iter().any(|e| e == "finalize_mesh(0)"));
    // mode != -1: hair differential secondary, no extras
    let mut st = ModelOwner::default();
    let mut inp = load_input();
    inp.path = Some("1234567f".to_string());
    inp.mode = 0;
    inp.loaded = Some(LoadedNode { children: vec![child("a", false, 4), child("b", false, 4)] });
    inp.stream_path = Some("stream".to_string());
    inp.geometry = Some(GeomData { load_ok: true, key: 4, total: 9, points: vec![] });
    let mut log = Vec::new();
    assert!(load_model(&mut st, &inp, &mut log));
    let state = st.state.unwrap();
    assert_eq!(state.secondary_kind, Some("hair"));
    assert_eq!(state.extra_count, 0);
    // geometry key mismatch: no secondary, geometry still released
    let mut st = ModelOwner::default();
    let mut inp = load_input();
    inp.path = Some("1234567f".to_string());
    inp.mode = -1;
    inp.loaded = Some(LoadedNode { children: vec![child("zzz", false, 4)] });
    inp.stream_path = Some("stream".to_string());
    inp.geometry = Some(GeomData { load_ok: true, key: 99, total: 9, points: vec![] });
    let mut log = Vec::new();
    assert!(load_model(&mut st, &inp, &mut log));
    assert_eq!(st.state.unwrap().secondary_kind, None);
    assert!(log.iter().any(|e| e == "release_geometry"));
}

fn tex_record(w: u32, h: u32, stride: u32, coeff: f32, ch: [Vec<i8>; 3]) -> TexRecord {
    TexRecord { width: w, height: h, stride, coefficient: coeff, channels: ch }
}

#[test] fn t_build_texture_failures() {
    let mut b = TexBuild {
        has_resource: false, has_data: true, filename_nonempty: true, load_succeeds: false,
        records: [vec![], vec![]],
    };
    let mut log = Vec::new();
    let out = build_texture(&mut b, None, None, 0, 256.0, 0.0, 3, &mut log);
    assert!(!out.ok && out.pixels.is_none());
    assert_eq!(log, vec!["default_texture"].iter().map(|s| s.to_string()).collect::<Vec<_>>());
    // data load path: not loaded, filename empty -> unlock + false
    let mut b = TexBuild {
        has_resource: true, has_data: false, filename_nonempty: false, load_succeeds: false,
        records: [vec![], vec![]],
    };
    let mut log = Vec::new();
    let ctx = TexContext { matrices: [vec![vec![1.0]], vec![vec![1.0]]] };
    let out = build_texture(&mut b, Some(&ctx), None, 0, 256.0, 0.0, 3, &mut log);
    assert!(!out.ok);
    assert_eq!(log, vec!["default_texture", "lock", "unlock"].iter().map(|s| s.to_string()).collect::<Vec<_>>());
    // empty records -> false
    let mut b = TexBuild {
        has_resource: true, has_data: true, filename_nonempty: true, load_succeeds: false,
        records: [vec![], vec![]],
    };
    let mut log = Vec::new();
    assert!(!build_texture(&mut b, Some(&ctx), None, 0, 256.0, 0.0, 3, &mut log).ok);
    // matrix rows below record count -> fail
    let rec = tex_record(1, 1, 0, 1.0, [vec![1], vec![2], vec![3]]);
    let mut b = TexBuild {
        has_resource: true, has_data: true, filename_nonempty: true, load_succeeds: false,
        records: [vec![rec.clone()], vec![rec]],
    };
    let ctx2 = TexContext { matrices: [vec![vec![1.0]], vec![]] };
    let mut log = Vec::new();
    assert!(!build_texture(&mut b, Some(&ctx2), None, 0, 256.0, 0.0, 3, &mut log).ok);
}

#[test] fn t_build_texture_pixels() {
    // 1x1, weight = (1.0*256) as int = 256; factor = (1.0*256)=256 * 256 = 65536
    // accum = src * 65536 per channel; value = accum * (1/65536) = src
    let rec = tex_record(1, 1, 0, 1.0, [vec![10], vec![20], vec![30]]);
    let mut b = TexBuild {
        has_resource: true, has_data: true, filename_nonempty: true, load_succeeds: false,
        records: [vec![rec], vec![]],
    };
    let ctx = TexContext { matrices: [vec![vec![1.0]], vec![vec![0.0]]] };
    let mut log = Vec::new();
    let out = build_texture(&mut b, Some(&ctx), None, 0, 256.0, 0.0, 3, &mut log);
    assert!(out.ok);
    assert_eq!(out.pixels, Some(vec![[10.0, 20.0, 30.0, 0.0]]));
    assert_eq!(log, vec!["default_texture", "lock", "create_image(1,1)", "free_accum", "transform(0,255,0.5,3)", "unlock"]
        .iter().map(|s| s.to_string()).collect::<Vec<_>>());
    // zero weight: accumulation skipped, pixels stay zero, still succeeds
    let rec = tex_record(1, 1, 0, 1.0, [vec![10], vec![20], vec![30]]);
    let mut b = TexBuild {
        has_resource: true, has_data: true, filename_nonempty: true, load_succeeds: false,
        records: [vec![rec], vec![]],
    };
    let ctx = TexContext { matrices: [vec![vec![0.0]], vec![vec![0.0]]] };
    let mut log = Vec::new();
    let out = build_texture(&mut b, Some(&ctx), None, 0, 256.0, 0.0, 3, &mut log);
    assert!(out.ok);
    assert_eq!(out.pixels, Some(vec![[0.0, 0.0, 0.0, 0.0]]));
    // limit clamps the record count: two records, limit 1 -> only first accumulated (twice would double)
    let rec = tex_record(1, 1, 0, 1.0, [vec![10], vec![20], vec![30]]);
    let mut b = TexBuild {
        has_resource: true, has_data: true, filename_nonempty: true, load_succeeds: false,
        records: [vec![rec.clone(), rec], vec![]],
    };
    let ctx = TexContext { matrices: [vec![vec![1.0], vec![1.0]], vec![vec![0.0]]] };
    let mut log = Vec::new();
    let out = build_texture(&mut b, Some(&ctx), None, 1, 256.0, 0.0, 3, &mut log);
    assert_eq!(out.pixels, Some(vec![[10.0, 20.0, 30.0, 0.0]]));
    // mismatched record size -> assert events with canon line numbers
    let rec = tex_record(2, 1, 0, 1.0, [vec![1, 2], vec![3, 4], vec![5, 6]]);
    let first = tex_record(1, 1, 0, 1.0, [vec![0], vec![0], vec![0]]);
    let mut b = TexBuild {
        has_resource: true, has_data: true, filename_nonempty: true, load_succeeds: false,
        records: [vec![first, rec], vec![]],
    };
    let ctx = TexContext { matrices: [vec![vec![1.0], vec![1.0]], vec![vec![0.0]]] };
    let mut log = Vec::new();
    assert!(build_texture(&mut b, Some(&ctx), None, 0, 256.0, 0.0, 3, &mut log).ok);
    assert!(log.iter().any(|e| e == "assert(1063)"));
}
