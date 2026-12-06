//! トレース先行の期待値テスト（波B1-6b m03・m07分）。
use fo3_gamebryo_core::reatk_b1_aa0000b::m03::*;
use fo3_gamebryo_core::reatk_b1_aa0000b::m07::*;
use fo3_gamebryo_core::reatk_b1_aa0000b::Log;

// ---- m03 ----
#[test]
fn t_aaf920_clone_sets() {
    // 0x00aaf920: 基底→対応表で自分の複製を引き、各集合の要素を対応表で置換（無ければ空）
    let sets: Vec<Option<Vec<Option<u32>>>> = vec![Some(vec![Some(10), None, Some(30)]), None];
    let mut out = vec![];
    let mut reset = vec![];
    let mut log = Log::new();
    clone_sets(1, &sets, 55, &mut log, &mut |id| if id == 1 { Some(2) } else if id == 10 { Some(100) } else { None }, &mut out, &mut reset);
    assert_eq!(out, vec![Some(vec![Some(100), None, None]), None]);
    assert_eq!(reset, vec![55]);
    assert_eq!(log, vec!["base", "reset_current"]);
}
#[test]
fn t_ab6dd0_viewer_sphere() {
    let mut log = Log::new();
    let lines = viewer_sphere_lines(2.5, "label", &mut log);
    assert_eq!(log, vec!["base"]);
    assert_eq!(lines, vec!["label", "PointA", "PointB", "Radius 2.5"]);
}
#[test]
fn t_aa6fe0_eq_flag() {
    let a = EqObj { p: 3, flag: 1 };
    let b = EqObj { p: 3, flag: 1 };
    let c = EqObj { p: 4, flag: 1 };
    assert_eq!(a.eq(&b, &mut || true), 1);
    assert_eq!(a.eq(&c, &mut || true), 0);
    assert_eq!(a.eq(&b, &mut || false), 0);
}
#[test]
fn t_ab54f0_rect() {
    let mut log = Log::new();
    let r = RectObj::new([1, 2, 3, 4, 5, 6, 7, 8, 9], [10, 20, 30, 40], &mut log);
    assert_eq!(log, vec!["base_ctor"]);
    assert_eq!(r.rect, [10, 20, 30, 40]);
    assert_eq!(r.base_args[8], 9);
}
#[test]
fn t_ab6840_viewer_color() {
    let mut log = Log::new();
    let lines = viewer_color_lines([0.5, 0.25, 1.0, 0.0, 0.1, 0.2], "lbl", &mut log);
    assert_eq!(log, vec!["base"]);
    assert_eq!(lines[0], "lbl");
    assert_eq!(lines[1], "Color 1 End Pct 50");
    assert_eq!(lines[4], "Color 3 Start Pct 0");
    assert_eq!(lines[7], "Color 1");
    assert_eq!(lines.len(), 10);
}
#[test]
fn t_aa3d10_splice() {
    // 0x00aa3d10: 探索失敗なら偽。CAS競合なら再試行。成功で退役処理か再探索
    let mut s = Splice { left_next: 0, prev_next_cell: 0, outs: [Some(1), Some(2), Some(3)] };
    let mut log = Log::new();
    let ok = s.attempt(0x100, 0x200, &mut || true, &mut |target, _ex, cmp| if target == 0 { 0x200 } else { cmp }, &mut log);
    assert!(ok);
    assert_eq!(s.outs, [None, None, None]);
    let mut s = Splice { left_next: 0, prev_next_cell: 0, outs: [Some(1), None, None] };
    let mut log = Log::new();
    assert!(!s.attempt(0x100, 0x200, &mut || false, &mut |_t, _e, c| c, &mut log));
}
#[test]
fn t_aabd50_matrix() {
    // 0x00aabd50: 非反転は転置×拡縮＋平行移動。反転は単位行列に大域位置を入れて反転seam
    let rot = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let mut log = Log::new();
    let m = build_matrix(Some((rot, [5.0, 6.0, 7.0], 2.0)), false, [9.0, 9.0, 9.0], &mut |x| x, &mut log);
    assert_eq!(m[0][0], 2.0);
    assert_eq!(m[3], [5.0, 6.0, 7.0, 1.0]);
    let mut log = Log::new();
    let m = build_matrix(None, true, [1.0, 2.0, 3.0], &mut |x| x, &mut log);
    assert_eq!(m[3], [1.0, 2.0, 3.0, 1.0]);
    assert_eq!(m[0][0], 1.0);
    assert_eq!(log, vec!["invert"]);
}
#[test]
fn t_aac680_convex() {
    // 0x00aac680: 符号-1の頂点を集め、符号0の頂点を取り除く（正方形は全て-1側）
    let mut pts = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let mut log = Log::new();
    let idx = convex_simplify(&mut pts, false, &mut log);
    assert_eq!(idx, vec![0, 1, 2, 3]);
    assert_eq!(pts.len(), 4);
    let mut log = Log::new();
    assert!(convex_simplify(&mut pts, true, &mut log).is_empty());
    assert!(log.is_empty());
}
#[test]
fn t_aa51a0_dispose() {
    let mut s = ScalarObj { member_a: Some(1), member_b: Some(2) };
    let mut log = Log::new();
    s.dispose(&mut log);
    assert_eq!(log, vec!["set_table", "delete_a", "delete_b"]);
}
#[test]
fn t_aabca0_flag_tree() {
    // 0x00aabca0: フラグ2と4を立て16を消し、子へ再帰
    let mut n = FlagNode { flags: 0x10, children: vec![FlagNode { flags: 0, children: vec![] }] };
    apply_flags(&mut n);
    assert_eq!(n.flags, 6);
    assert_eq!(n.children[0].flags, 6);
}
#[test]
fn t_aa5950_add_file() {
    // 0x00aa5950: 無ければ生成、既にあれば早期帰り、無ければ挿入して相手側へも追加
    let mut s = FileParents { list: None };
    let mut log = Log::new();
    assert!(s.add(10, &mut |_f| -1, &mut log));
    assert_eq!(log, vec!["create_list", "insert", "reciprocal"]);
    let mut log = Log::new();
    assert!(!s.add(10, &mut |_f| 0, &mut log));
    assert!(log.is_empty());
    let mut log = Log::new();
    assert!(s.add(20, &mut |_f| -1, &mut log));
    assert_eq!(s.list, Some(vec![10, 20]));
}
#[test]
fn t_aa6170_viewer_bsx() {
    let mut log = Log::new();
    let lines = viewer_bsx_lines([true, false, true, false, false, false, false, false, true], "lbl", &mut log);
    assert_eq!(log, vec!["base"]);
    assert_eq!(lines.len(), 10);
    assert_eq!(lines[1], "bAnimated true");
    assert_eq!(lines[2], "bHavok false");
    assert_eq!(lines[9], "bIKTarget true");
}
#[test]
fn t_aaff20_viewer_lod() {
    assert_eq!(viewer_lod_lines(2, 3, "cls"), vec!["cls", "m_iLOD 2", "m_uiNumLODs 3"]);
}
#[test]
fn t_ab2d70_build_node() {
    // 0x00ab2d70: 生成→子1→子2（回転設定）→子3（平行移動設定）→3子を順に付着
    let mut log = Log::new();
    let mut next = 100u32;
    let built = build_node(1.0, 2.0, 3.0, 4, 5, 6, 0.0, &mut log, &mut |_x, _y, _z, _a, _b, _c| { next += 1; next }, &mut |_a| (0.0, 1.0));
    assert_eq!(built.children, [101, 102, 103]);
    assert_eq!(built.second_rotation[1], [0.0, 1.0, 0.0]);
    assert_eq!(built.second_rotation[2], [0.0, 0.0, 1.0]);
    assert_eq!(built.third_translation, [0.0, 0.0, 3.0]);
    assert_eq!(log, vec!["make_node", "attach", "attach", "attach"]);
}
#[test]
fn t_aa6f80_init_value() {
    let mut log = Log::new();
    assert_eq!(init_value_node(42, &mut log), (0, 0, 42));
    assert_eq!(log, vec!["base"]);
}
#[test]
fn t_aa4df0_queue_clear() {
    // 0x00aa4df0: 管理者削除→全要素を順に解放・削除。keepEmptyでなければ要素と管理者を再生成
    let mut q = QueueS { entries: vec![1, 2], manager_threads: Some(4) };
    let mut log = Log::new();
    let done = q.clear(false, &mut log);
    assert_eq!(done, vec![1, 2]);
    assert_eq!(q.entries.len(), 1);
    assert_eq!(q.manager_threads, Some(4));
    assert_eq!(log, vec!["ctx_enter", "delete_manager", "release_data", "delete_entry", "release_data", "delete_entry", "create_entry", "create_manager", "ctx_exit"]);
    let mut q = QueueS { entries: vec![1], manager_threads: Some(2) };
    let mut log = Log::new();
    q.clear(true, &mut log);
    assert!(q.entries.is_empty() && q.manager_threads.is_none());
}
#[test]
fn t_aab1c0_factory_copy() {
    let mut log = Log::new();
    assert_eq!(factory_copy_create(31, 8, &mut log), 31);
    assert_eq!(log, vec!["create", "copy_init"]);
}
#[test]
fn t_aae560_factory_c() {
    let mut log = Log::new();
    assert_eq!(factory_create_c(32, 8, &mut log), 32);
    assert_eq!(log, vec!["create", "init"]);
}
