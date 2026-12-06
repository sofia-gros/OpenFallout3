//! トレースだけから書いた期待値（実装前に原典本体の計算トレースから導出）。
use fo3_gamebryo_core::reatk_b1_6e0000b::m01::*;
use fo3_gamebryo_core::reatk_b1_6e0000b::m06::*;
use fo3_gamebryo_core::reatk_b1_6e0000b::m07::*;
use fo3_gamebryo_core::reatk_b1_6e0000b::m08::*;
use fo3_gamebryo_core::reatk_b1_6e0000b::m09::*;
use fo3_gamebryo_core::reatk_b1_6e0000b::m10::*;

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
    let (c, f) = counter_flag_update(false, false, true, 10);
    assert_eq!((c, f), (11, true));
    let (c, f) = counter_flag_update(false, true, false, 10);
    assert_eq!((c, f), (9, false));
    let (c, f) = counter_flag_update(true, false, true, 10);
    assert_eq!((c, f), (10, false));
}
