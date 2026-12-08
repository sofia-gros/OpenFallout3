//! トレースだけから書いた期待値（実装前に原典本体の計算トレースから導出）。
use fo3_script::reatk_6e_b1b::m01::*;
use fo3_script::reatk_6e_b1b::m06::*;
use fo3_script::reatk_6e_b1b::m07::*;
use fo3_script::reatk_6e_b1b::m08::*;
use fo3_script::reatk_6e_b1b::m09::*;
use fo3_script::reatk_6e_b1b::m10::*;

#[test]
fn typed_child_requires_type39_and_flag() {
    // 0x006f4bb0: child 無し→0 / type!=0x39→0 / flags&1==0→0 / 両立→child
    assert_eq!(typed_child_a(None), 0);
    assert_eq!(typed_child_a(Some((0x38, 1, 7))), 0);
    assert_eq!(typed_child_a(Some((0x39, 0, 7))), 0);
    assert_eq!(typed_child_a(Some((0x39, 1, 7))), 7);
}

#[test]
fn sample_point_cached_when_nonpositive() {
    // 0x006f8d10: time<=0 → cached、それ以外は sampler seam の結果
    assert_eq!(sample_point(0.0, [1.0, 2.0, 3.0], |_| [9.0, 9.0, 9.0]), [1.0, 2.0, 3.0]);
    assert_eq!(sample_point(-1.0, [1.0, 2.0, 3.0], |_| [9.0, 9.0, 9.0]), [1.0, 2.0, 3.0]);
    assert_eq!(sample_point(0.5, [1.0, 2.0, 3.0], |t| [t, t, t]), [0.5, 0.5, 0.5]);
}

#[test]
fn singleton_returns_existing_without_create() {
    // 0x006e1cd0: 既存があれば生成 seam は呼ばれない
    let mut calls = 0;
    let v = singleton_instance(Some(42), || { calls += 1; 99 });
    assert_eq!(v, 42);
    assert_eq!(calls, 0);
    let v2 = singleton_instance(None, || { calls += 1; 99 });
    assert_eq!(v2, 99);
    assert_eq!(calls, 1);
}

#[test]
fn sub_object_gate() {
    // 0x006e05a0: vf08 が None→0、flag 偽→0、両立→その値
    assert_eq!(sub_object_cast(None, true), 0);
    assert_eq!(sub_object_cast(Some(5), false), 0);
    assert_eq!(sub_object_cast(Some(5), true), 5);
}

#[test]
fn category_lookup_paths() {
    // 0x006f6cc0: method8b 真→0 / 自分が大域アクター→12 / level<=1 かつ info 有→表引き / info 無→1 / level>1→0
    assert_eq!(actor_category(true, true, 0, Some(2), &[10, 11, 12, 13]), 0);
    assert_eq!(actor_category(false, true, 0, None, &[10]), 12);
    assert_eq!(actor_category(false, false, 1, Some(2), &[10, 11, 12, 13]), 12);
    assert_eq!(actor_category(false, false, 1, None, &[10]), 1);
    assert_eq!(actor_category(false, false, 3, Some(0), &[10]), 0);
}

#[test]
fn permission_paths() {
    // 0x006f7820: 自分が大域→true / target の flags bit1→true / inverted&1 かつ permission→true
    assert_eq!(actor_permission(true, None, 0, false), true);
    assert_eq!(actor_permission(false, Some(2), 0, false), true);
    assert_eq!(actor_permission(false, Some(0), 1, true), true);
    assert_eq!(actor_permission(false, Some(0), 1, false), false);
    assert_eq!(actor_permission(false, None, 1, true), false);
}

#[test]
fn lookup_kind_table() {
    // 0x006f61c0: state 無し→0、data 無し→0、有れば kind で表引き
    assert_eq!(lookup_by_kind(None, &[5, 6]), 0);
    assert_eq!(lookup_by_kind(Some(None), &[5, 6]), 0);
    assert_eq!(lookup_by_kind(Some(Some(1)), &[5, 6]), 6);
}

#[test]
fn flag_change_paths() {
    // 0x006f90c0: av=16 減少→マスク0x20000000 を立てる、av=22 増加→0x40000000 を落とす、その他 av→無変化
    let mut flags = 0u32;
    av_flag_update(Some(&mut |m, s| { if s { flags |= m } else { flags &= !m } }), true, 16, 10.0, -3.0, 8.0);
    assert_eq!(flags, 0x2000_0000);
    av_flag_update(Some(&mut |m, s| { if s { flags |= m } else { flags &= !m } }), true, 22, 1.0, 2.0, 3.0);
    assert_eq!(flags, 0x2000_0000);
    av_flag_update(Some(&mut |m, s| { if s { flags |= m } else { flags &= !m } }), true, 5, 1.0, -1.0, 0.0);
    assert_eq!(flags, 0x2000_0000);
}

#[test]
fn state_not_three() {
    // 0x006faf20: いずれかの述語が真→false、それ以外は state!=3
    assert_eq!(state_check(false, false, false, 3), false);
    assert_eq!(state_check(false, false, false, 2), true);
    assert_eq!(state_check(true, false, false, 2), false);
}

#[test]
fn counter_toggle() {
    // 0x006f9c20: 自分以外で param 真かつ未設定→+1、param 偽かつ設定済→-1、unk181 は param で上書き
    let (c, f) = counter_flag_update(false, 0, 1, 10);
    assert_eq!((c, f), (11, 1));
    let (c, f) = counter_flag_update(false, 1, 0, 10);
    assert_eq!((c, f), (9, 0));
    let (c, f) = counter_flag_update(true, 0, 1, 10);
    assert_eq!((c, f), (10, 0));
    // VV-143: the stored value is the raw byte, not a boolean.
    let (c, f) = counter_flag_update(false, 0, 0x41, 10);
    assert_eq!((c, f), (11, 0x41));
    let (c, f) = counter_flag_update(false, 0x41, 0, 10);
    assert_eq!((c, f), (9, 0));
}

// ---- VV-143 additions ----
use fo3_script::reatk_6e_b1b::m07::Ev as Ev7;
use fo3_script::reatk_6e_b1b::m09::Ev as Ev9;
use fo3_script::reatk_6e_b1b::m10::Ev as Ev10;

#[test]
fn vv_poll_connection_is_not_sticky() {
    let mut st = LiveState::default();
    st.unk30 = -1;
    let (mut dflag, mut scounter) = (false, 7);
    let mut ev: Vec<Ev10> = vec![];
    poll_notifications(true, &[(0x2000001, 0x1510f0)], true, true, false, false, false, &mut dflag, &mut scounter, &mut st, &mut ev);
    assert!(st.online);
    poll_notifications(true, &[(0x2000001, 0x999)], true, true, false, false, false, &mut dflag, &mut scounter, &mut st, &mut ev);
    assert!(!st.online);
    // Case 14 sets the difficulty flag; case 10 sign-out zeroes the counter.
    poll_notifications(true, &[(14, 0)], true, true, false, false, false, &mut dflag, &mut scounter, &mut st, &mut ev);
    assert!(dflag);
    poll_notifications(true, &[(10, 0)], true, false, false, false, false, &mut dflag, &mut scounter, &mut st, &mut ev);
    assert_eq!(scounter, 0);
}

#[test]
fn vv_full_name_null_text_with_length_is_empty() {
    let name = full_name(true, Some(Some(Some((3, Some(None))))), &mut |s: &str| s.len());
    assert_eq!(name, Some(String::new()));
    let none = full_name(true, Some(Some(Some((0, Some(Some("abc".to_string())))))), &mut |s: &str| s.len());
    assert_eq!(none, None);
}

#[test]
fn vv_nested_value_short_circuit() {
    use std::cell::Cell;
    let stage = Cell::new(0);
    // Part check false -> the gate opens on the first term alone: the self
    // check is NOT called, but the self value is fetched and returned.
    let r = nested_value(true, true, &mut || false, &mut || { stage.set(1); true }, &mut || { stage.set(2); 5 }, &mut || 9);
    assert_eq!(r, 5);
    assert_eq!(stage.get(), 2);
    // Part check true and self check false -> gate closed: part value.
    let r2 = nested_value(true, true, &mut || true, &mut || false, &mut || { stage.set(3); 5 }, &mut || 9);
    assert_eq!(r2, 9);
    assert_eq!(stage.get(), 2);
    // Part check true, self check true, self value zero -> part value.
    let r3 = nested_value(true, true, &mut || true, &mut || true, &mut || 0, &mut || 9);
    assert_eq!(r3, 9);
    // No part -> 0.
    let r4 = nested_value(false, true, &mut || false, &mut || true, &mut || 5, &mut || 9);
    assert_eq!(r4, 0);
}

#[test]
fn vv_controller_uses_own_y() {
    let mut ctrl = (true, 1.5f32, 2.5f32, true, 9.0f32);
    let mut result = (0.0f32, 0.0f32);
    let mut ev: Vec<Ev10> = vec![];
    controller_update(&mut ctrl, Some(&mut result), &mut ev);
    assert_eq!(result, (1.5, 2.5));
}

#[test]
fn vv_actor_refresh_full_has_three_calls() {
    let mut ev: Vec<Ev7> = vec![];
    actor_refresh(42, true, Some(7), &mut ev);
    assert_eq!(ev, vec![Ev7::ModelTouch, Ev7::VirtCall(42), Ev7::WholeStep(42), Ev7::ProcessRefresh(7)]);
}

#[test]
fn vv_apply_package_full_sequence() {
    let mut ev: Vec<Ev9> = vec![];
    apply_package(false, true, Some(true), 31337, &mut ev);
    assert!(ev.contains(&Ev9::DescriptorBind(31337)));
    assert!(ev.contains(&Ev9::PackageType(0x2b)));
    assert!(ev.contains(&Ev9::Field30Call(31337)));
    let pos_desc = ev.iter().position(|e| matches!(e, Ev9::DescriptorNew)).unwrap();
    let pos_flag = ev.iter().position(|e| matches!(e, Ev9::FlagSet(0x200000))).unwrap();
    assert!(pos_desc < pos_flag);
}

#[test]
fn vv_apply_package_tail_four_calls_in_order() {
    // 0x006fa160 tail: child slot 10, child slot 449 (owner as argument),
    // owner slot 189, then the global final call — four calls in this
    // order (VV-145).
    let mut ev: Vec<Ev9> = vec![];
    apply_package(false, true, Some(true), 31337, &mut ev);
    let tail = &ev[ev.len() - 4..];
    assert_eq!(
        tail,
        [Ev9::ChildCall(10), Ev9::ChildCall(449), Ev9::ChildCall(189), Ev9::FinalCall]
    );
}

#[test]
fn vv_play_result_speed_constant() {
    let mut ev: Vec<Ev10> = vec![];
    play_result(true, &mut ev);
    assert_eq!(ev, vec![Ev10::ResultPlay(0.75)]);
}

#[test]
fn vv_install_package_steps() {
    let mut ev: Vec<Ev10> = vec![];
    install_package(0, None, 0, &mut ev);
    assert_eq!(ev.len(), 10);
    assert_eq!(ev[0], Ev10::Step(0x1a01));
    assert_eq!(ev[9], Ev10::Install(0x15));
}

#[test]
fn vv_play_sound_order_and_flags() {
    let mut ev: Vec<Ev10> = vec![];
    let response = Some((Some(SoundInfo { id: 5 }), Some(SoundData { id: 6, has_text: false, has_name: true })));
    let (handle, f77, f78) = play_sound_on_object(response, true, true, false, true, false, false, [1.0, 2.0, 3.0], 0.5, 1, &mut ev);
    let _ = handle;
    assert!(f77);
    assert!(!f78);
    let p5ee0 = ev.iter().position(|e| *e == Ev10::Notify(0x765ee0)).unwrap();
    let p9050 = ev.iter().position(|e| *e == Ev10::Notify(0x4e9050)).unwrap();
    let p65c0 = ev.iter().position(|e| *e == Ev10::Notify(0x6c65c0)).unwrap();
    let p106 = ev.iter().position(|e| *e == Ev10::Notify(0x106)).unwrap();
    assert!(p5ee0 < p9050 && p9050 < p65c0 && p65c0 < p106);
}

#[test]
fn vv_play_sound_none_still_calls_unconditional_pair() {
    // 0x006fdb80: the 0x765ee0 and topic 0x4e9050 calls run before the
    // response is tested, so they fire on the no-response path too, and
    // the owner flag78 field keeps its incoming value (VV-145).
    let mut ev: Vec<Ev10> = vec![];
    let (handle, f77, f78) = play_sound_on_object(None, true, false, false, true, false, false, [1.0, 2.0, 3.0], 0.5, 1, &mut ev);
    assert_eq!(handle, 0);
    assert!(f77);
    assert!(!f78);
    assert_eq!(ev, vec![Ev10::Notify(0x765ee0), Ev10::Notify(0x4e9050)]);
    let mut ev2: Vec<Ev10> = vec![];
    let (_, _, f78_true) = play_sound_on_object(None, false, true, false, true, false, false, [1.0, 2.0, 3.0], 0.5, 1, &mut ev2);
    assert!(f78_true);
    assert_eq!(ev2, vec![Ev10::Notify(0x765ee0), Ev10::Notify(0x4e9050)]);
}

#[test]
fn vv_play_sound_flag78_preserved_without_name_branch() {
    // 0x006fdb80: flag78 is written only in the name branch; a response
    // without a name leaves the incoming field value untouched (VV-145).
    let response = Some((Some(SoundInfo { id: 5 }), Some(SoundData { id: 6, has_text: false, has_name: false })));
    let mut ev: Vec<Ev10> = vec![];
    let (_, _, f78_off) = play_sound_on_object(response.clone(), true, false, false, false, false, false, [1.0, 2.0, 3.0], 0.5, 1, &mut ev);
    assert!(!f78_off);
    let mut ev2: Vec<Ev10> = vec![];
    let (_, _, f78_on) = play_sound_on_object(response, true, true, false, false, false, false, [1.0, 2.0, 3.0], 0.5, 1, &mut ev2);
    assert!(f78_on);
}
