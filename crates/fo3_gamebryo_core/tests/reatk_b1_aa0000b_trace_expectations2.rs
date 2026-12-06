//! トレース先行の期待値テスト（波B1-6b 後半 m04-m06）。
use fo3_gamebryo_core::reatk_b1_aa0000b::m04::*;
use fo3_gamebryo_core::reatk_b1_aa0000b::m08::*;
use fo3_gamebryo_core::reatk_b1_aa0000b::m05::*;
use fo3_gamebryo_core::reatk_b1_aa0000b::m06::*;
use fo3_gamebryo_core::reatk_b1_aa0000b::Log;

// ---- m04 ----
#[test]
fn t_aa2a00_submit() {
    // 0x00aa2a00: 状態1→バケット→優先度→保持して除去→成功時のみ計数と起床
    let mut s = Submitter { total: 0 };
    let mut log = Log::new();
    let ok = s.submit(5, &mut log, &mut |_k| 2, &mut || 1, &mut |_k| true);
    assert!(ok);
    assert_eq!(log, vec!["set_state1", "addref", "release", "inc_bucket", "wake"]);
    assert_eq!(s.total, 1);
    let mut log = Log::new();
    assert!(!s.submit(5, &mut log, &mut |_k| 2, &mut || 1, &mut |_k| false));
    assert_eq!(log, vec!["set_state1", "addref", "release"]);
}
#[test]
fn t_aa8f50_toggle_wrap() {
    // 0x00aa8f50: 閉じていなければ先頭へ種別5を差し込み、閉じていれば末尾を1つ落とす
    let mut a = WrapArr { types: vec![1, 6], capacity: 10 };
    let mut log = Log::new();
    a.toggle(&mut log, &mut |c| { *c += 10; });
    assert_eq!(a.types, vec![5, 1, 6]);
    // 種別5と6が対で閉じているので、次は末尾を1つ落とす
    let mut log = Log::new();
    a.toggle(&mut log, &mut |c| { *c += 10; });
    assert_eq!(a.types, vec![5, 1]);
}
#[test]
fn t_aaa260_apply_stream() {
    let mut log = Log::new();
    apply_stream(9, &mut log);
    assert_eq!(log, vec!["base", "apply"]);
}
#[test]
fn t_aaf730_deep_equal() {
    // 0x00aaf730: 基底→数値2つと件数→リスト有無→要素を順に比較、最初の不一致で偽
    let a = DeepEq { i34: 1, i38: 2, lists: vec![Some(vec![10, 20]), None] };
    let b = DeepEq { i34: 1, i38: 2, lists: vec![Some(vec![10, 20]), None] };
    let c = DeepEq { i34: 1, i38: 2, lists: vec![Some(vec![10, 99]), None] };
    assert!(a.eq(&b, &mut || true, &mut |x, y| x == y));
    assert!(!a.eq(&c, &mut || true, &mut |x, y| x == y));
    assert!(!a.eq(&b, &mut || false, &mut |x, y| x == y));
}
#[test]
fn t_aafeb0_delete_groups() {
    let mut g = Groups { groups: vec![Some(1), None, Some(3)], esize: 7 };
    let mut log = Log::new();
    g.clear(&mut log);
    assert_eq!(log, vec!["delete_elem", "delete_elem"]);
    assert!(g.groups.is_empty() && g.esize == 0);
}
#[test]
fn t_aad360_check_or_report() {
    // 0x00aad360: 検査役が居て合格なら何もしない。不合格/不在なら既定文で報告
    let mut log = Log::new();
    let mut chk = |_t: u32| true;
    assert_eq!(check_or_report(Some(&mut chk), 5, None, 77, 3, &mut log), None);
    let mut log = Log::new();
    assert_eq!(check_or_report(None, 5, None, 77, 3, &mut log), Some((3, 77)));
    assert_eq!(log, vec!["report"]);
    let mut log = Log::new();
    let mut chk = |_t: u32| false;
    assert_eq!(check_or_report(Some(&mut chk), 5, Some(9), 77, 3, &mut log), Some((3, 9)));
}
#[test]
fn t_aa5320_broadcast_value() {
    // 0x00aa5320: 配列の有効要素へ順に通知し、最後に大域側へも通知（配列が無くても）
    let mut log = Log::new();
    let mut global_calls = 0;
    broadcast_value(&[Some(1), None, Some(3)], 42, &mut log, &mut |v| { assert_eq!(v, 42); global_calls += 1; });
    assert_eq!(log, vec!["slot_call", "slot_call", "global_call"]);
    assert_eq!(global_calls, 1);
}
#[test]
fn t_aba440_viewer_entries() {
    let mut log = Log::new();
    let lines = viewer_entries_lines(&[7, 8], "lbl", &mut log);
    assert_eq!(log, vec!["base"]);
    assert_eq!(lines, vec!["lbl", "ObjectName 7", "ObjectName 8"]);
}
#[test]
fn t_aae3a0_mark_all() {
    let mut log = Log::new();
    assert_eq!(mark_all(&[Some(1), None, Some(2)], &mut log), 2);
    assert_eq!(log, vec!["mark", "mark"]);
}
#[test]
fn t_ab7400_rebuild() {
    let mut a = RebuildArr { values: vec![5, 6, 7] };
    let mut log = Log::new();
    a.rebuild(&mut log);
    assert_eq!(log, vec!["zero", "zero", "zero", "rebuild"]);
    assert!(a.values.is_empty());
}
#[test]
fn t_ab7a30_clone_flags() {
    let src = FlagClone { flags: 0x1234 };
    let mut log = Log::new();
    let (id, c) = src.clone_it(9, &mut log);
    assert_eq!(id, 9);
    assert_eq!(c.flags, 0x1234);
    assert_eq!(log, vec!["create", "init"]);
}
#[test]
fn t_aab060_factory_copy_b() {
    let mut log = Log::new();
    assert_eq!(factory_copy_create_b(41, 1, &mut log), 41);
    assert_eq!(log, vec!["create", "copy_init"]);
}
#[test]
fn t_aaaef0_factory_copy_c() {
    let mut log = Log::new();
    assert_eq!(factory_copy_create_c(42, 1, &mut log), 42);
    assert_eq!(log, vec!["create", "copy_init"]);
}
#[test]
fn t_aad4e0_apply_target() {
    // 0x00aad4e0: 対象か相手が無ければ即帰り。上書きがあれば差し替えて最後に戻す
    let mut s = ApplySelf { target_field: None, member: None };
    let mut log = Log::new();
    s.apply(Some(5), true, None, Some(8), None, &mut log);
    assert_eq!(log, vec!["adjust", "apply_value", "other_call"]);
    assert_eq!(s.target_field, Some(5));
    let mut s = ApplySelf { target_field: None, member: Some(3) };
    let mut log = Log::new();
    s.apply(Some(5), true, Some(9), None, None, &mut log);
    // 上書き中は member=9 があるので apply_value は呼ばれない。復元で 3 に戻る
    assert_eq!(log, vec!["adjust", "other_call"]);
    assert_eq!(s.member, Some(3));
    let mut s = ApplySelf::default();
    let mut log = Log::new();
    s.apply(None, true, None, None, None, &mut log);
    assert!(log.is_empty());
}
#[test]
fn t_aae1f0_create_from_field() {
    let mut log = Log::new();
    assert_eq!(create_from_field(51, -3, &mut log), (51, -3));
    assert_eq!(log, vec!["create_field"]);
}
#[test]
fn t_aa5240_finish() {
    // 0x00aa5240: どちらも無し/状態4未満/未完了なら何もしない。完了時は単独→一覧の順に通知
    let mut t = FinishTask { state: 4, listener: Some(1), listeners: Some(vec![2, 3]), progress: Some((2, 2)) };
    let mut log = Log::new();
    t.finish(&mut log);
    assert_eq!(log, vec!["incref", "notify", "notify", "notify", "delete_list", "decref"]);
    assert!(t.listener.is_none() && t.listeners.is_none());
    let mut t = FinishTask { state: 3, listener: Some(1), listeners: None, progress: None };
    let mut log = Log::new();
    t.finish(&mut log);
    assert!(log.is_empty());
    let mut t = FinishTask { state: 5, listener: Some(1), listeners: None, progress: Some((1, 2)) };
    let mut log = Log::new();
    t.finish(&mut log);
    assert!(log.is_empty());
}
#[test]
fn t_aaf610_select() {
    // 0x00aaf610: 範囲内の別番号の時だけ、全配列の要素へ選択フラグを付け直す
    let mut s = Selector { cur: 0, num: 3, arrs: vec![Some(vec![Some(10)]), Some(vec![Some(20), None])] };
    let mut sets = vec![];
    let mut log = Log::new();
    assert!(s.select(1, &mut log, &mut sets));
    assert_eq!(sets, vec![(10, false), (20, true)]);
    assert_eq!(s.cur, 1);
    let mut log = Log::new();
    assert!(!s.select(1, &mut log, &mut sets));
    assert!(!s.select(5, &mut log, &mut sets));
    let mut sets = vec![];
    assert!(s.select(-1, &mut log, &mut sets));
    assert_eq!(sets, vec![(10, false), (20, false)]);
}
#[test]
fn t_aaa360_copy_clone() {
    let src = CloneSrcS { sp: 7, b0: 3 };
    let mut dst = CloneDst::default();
    let mut log = Log::new();
    src.copy_into(&mut dst, 2, &mut log, &mut |sp, _a| sp + 100);
    assert_eq!(log, vec!["base_copy", "clone_call"]);
    assert_eq!((dst.sp, dst.b0), (107, 3));
}
#[test]
fn t_aada50_clone_scalar() {
    let src = ScalarClone { head: [1, 2, 3], f: 4.5 };
    let mut log = Log::new();
    let (id, c) = src.clone_it(61, &mut log);
    assert_eq!(id, 61);
    assert_eq!(log, vec!["create", "base_copy", "set_value"]);
    assert_eq!(c.head, [1, 2, 3]);
    assert_eq!(c.f, 4.5);
}
#[test]
fn t_ab88d0_remap() {
    // 0x00ab88d0: 末尾から対応表を引き、引ければ置換、引けなければ除去。最後に圧縮判定
    let mut arr = RemapArr { items: vec![Some(10), Some(20), Some(30)] };
    let mut log = Log::new();
    remap_clone_array(&mut arr, 1, &mut log, &mut |id| if id == 1 { Some(999) } else if id == 10 { Some(100) } else if id == 30 { Some(300) } else { None });
    assert_eq!(arr.items, vec![Some(100), Some(300)]);
    assert_eq!(log, vec!["base", "set_at", "remove_at", "set_at", "compact"]);
}

