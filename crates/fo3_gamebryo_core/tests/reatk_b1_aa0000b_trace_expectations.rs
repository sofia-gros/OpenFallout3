//! トレース先行の期待値テスト（波B1-6b 前半 m01-m03）。
//! 期待値は各本体の計算トレースだけから書いた（実装より先に作成）。
use fo3_gamebryo_core::reatk_b1_aa0000b::m01::*;
use fo3_gamebryo_core::reatk_b1_aa0000b::m02::*;
use fo3_gamebryo_core::reatk_b1_aa0000b::m03::*;
use fo3_gamebryo_core::reatk_b1_aa0000b::Log;

// ---- m01 ----
#[test]
fn t_ab6c60_clone_fields() {
    // 0x00ab6c60: 生成→基底コピー→6つの整数と1つの小数を順にコピー→返却
    let src = CloneFields { ints: [1, 2, 3, 4, 5, 6], f: 2.5 };
    let mut log = Log::new();
    let c = src.clone_object(&mut log);
    assert_eq!(log, vec!["base_copy"]);
    assert_eq!(c.ints, [1, 2, 3, 4, 5, 6]);
    assert_eq!(c.f, 2.5);
}
#[test]
fn t_ab6d60_load_pair() {
    // 0x00ab6d60: 基底→first→second→読み取り結果を相手側へ加算
    let mut s = LoadPair { target_extra: 10, unk24: 0 };
    let mut log = Log::new();
    s.run(7, &mut log, &mut |dest| { *dest = 5; 3 });
    assert_eq!(log, vec!["base", "first", "second"]);
    assert_eq!(s.unk24, 5);
    assert_eq!(s.target_extra, 13);
}
#[test]
fn t_aa9020_nav_copy() {
    // 0x00aa9020: 種別7/8は2要素消費し相手コードを自側空き番号へ差し替え、条件成立でフラグ0
    let mut entries = vec![0; 101];
    entries[100] = 55;
    let mut flags = vec![0; 101];
    flags[100] = 9;
    let src = NavData { codes: vec![7, 100, 3], entries, entry_flag: flags, count_field: 3, next_free: 0 };
    let mut log = Log::new();
    let dst = copy_nav(&src, &mut |_e| true, 0xf, &mut log);
    assert_eq!(dst.codes, vec![7, 0, 3]);
    assert_eq!(dst.entries[100], 55);
    assert_eq!(dst.entry_flag[100], 0);
    assert_eq!(dst.count_field, 3);
    assert_eq!(dst.next_free, 1);
    assert_eq!(log, vec!["set_size", "init_from", "finalize"]);
}
#[test]
fn t_aa9020_nav_copy_mask_blocks_flag_clear() {
    let mut entries = vec![0; 101];
    entries[100] = 55;
    let mut flags = vec![0; 101];
    flags[100] = 9;
    let src = NavData { codes: vec![7, 100, 3], entries, entry_flag: flags, count_field: 3, next_free: 0 };
    let mut log = Log::new();
    let dst = copy_nav(&src, &mut |_e| true, 0x7, &mut log);
    assert_eq!(dst.entry_flag[100], 9);
}
#[test]
fn t_aa5870_add_parent() {
    // 0x00aa5870: リストが無ければ作ってから挿入。2回目は作らない
    let mut p = Parents { list: None };
    let mut log = Log::new();
    p.add_parent(42, &mut log);
    p.add_parent(43, &mut log);
    assert_eq!(log, vec!["create_list", "insert", "insert"]);
    assert_eq!(p.list, Some(vec![42, 43]));
}
#[test]
fn t_aa6cd0_controller() {
    // 0x00aa6cd0: 有効時のみ生成・接続→問い合わせ→解放→結果返却
    let mut s = ControllerStart { enabled: true, controller: None, next_id: 9 };
    let mut log = Log::new();
    let r = s.run(&mut log, &mut || true);
    assert!(r);
    assert_eq!(log, vec!["create_controller", "attach", "release_controller"]);
    assert_eq!(s.controller, None);
    let mut s2 = ControllerStart { enabled: false, controller: None, next_id: 9 };
    let mut log2 = Log::new();
    assert!(!s2.run(&mut log2, &mut || false));
    assert!(log2.is_empty());
}
#[test]
fn t_aab6b0_basis() {
    // 0x00aab6b0: +Z入力では最小成分はz以外… x,yが0でz=1: abs=(0,0,1) 最小はx側→c=(0,-1,0)
    let cols = basis_matrix_columns([0.0, 0.0, 2.0]);
    // v=(0,0,1)。列2=v。列0/列1は直交単位ベクトルで互いに直交すること
    assert_eq!(cols[2], [0.0, 0.0, 1.0]);
    let dot01: f32 = cols[0].iter().zip(cols[1].iter()).map(|(a, b)| a * b).sum();
    let dot02: f32 = cols[0].iter().zip(cols[2].iter()).map(|(a, b)| a * b).sum();
    assert!(dot01.abs() < 1e-6 && dot02.abs() < 1e-6);
    let n0: f32 = cols[0].iter().map(|a| a * a).sum::<f32>().sqrt();
    assert!((n0 - 1.0).abs() < 1e-6);
}
#[test]
fn t_ab6b30_color_eq() {
    // 0x00ab6b30: 基底が偽なら即偽。真なら3成分→次の3成分→小数の順に絞る
    let a = ColorEq { a: [1.0, 2.0, 3.0], b: [4.0, 5.0, 6.0], f: 7.0 };
    let same = ColorEq { a: [1.0, 2.0, 3.0], b: [4.0, 5.0, 6.0], f: 7.0 };
    let diff = ColorEq { a: [1.0, 2.0, 3.0], b: [4.0, 5.0, 6.0], f: 8.0 };
    assert!(a.matches(&same, &mut || true));
    assert!(!a.matches(&diff, &mut || true));
    assert!(!a.matches(&same, &mut || false));
}
#[test]
fn t_aa41f0_sweep() {
    // 0x00aa41f0: 変化がある間は走査を繰り返し、変化が無い走査で終わる
    let mut passes = vec![vec![true, false], vec![false]].into_iter();
    let mut log = Log::new();
    let touches = sweep_passes(&mut move || passes.next().unwrap_or_default(), &mut log);
    assert_eq!(touches, 1);
    assert_eq!(log, vec!["touch"]);
}
#[test]
fn t_ab9d10_pair_up() {
    // 0x00ab9d10: 件数0で即帰り。半分に割った回数だけ組を作り、両方ある時だけ呼ぶ
    let mut log = Log::new();
    pair_up(&mut log, 0, &mut || (Some(1), Some(2)));
    assert_eq!(log, vec!["base"]);
    let mut log = Log::new();
    pair_up(&mut log, 5, &mut || (Some(1), Some(2)));
    assert_eq!(log, vec!["base", "resize", "pair", "pair"]);
    let mut log = Log::new();
    pair_up(&mut log, 4, &mut || (Some(1), None));
    assert_eq!(log, vec!["base", "resize"]);
}
#[test]
fn t_aa2650_drain() {
    // 0x00aa2650: 参照が0でない/減らして0でない場合は偽。aは0の時だけ解放、bは常時解放
    let mut s = PoolDrain { refs: 2, count: 0, elems: vec![[0, 0]] };
    let mut log = Log::new();
    assert!(!s.drain(&mut log, &mut |_c| {}));
    assert_eq!(s.refs, 1);
    let mut s = PoolDrain { refs: 1, count: 1, elems: vec![[0, 3], [2, 0]] };
    let mut log = Log::new();
    // count(1) != n(2) の間は sleep seam が count を 2 にする
    assert!(s.drain(&mut log, &mut |c| { *c = 2; }));
    assert_eq!(log, vec!["sleep", "release_a", "release_b", "release_b"]);
    assert_eq!(s.elems, vec![[1, 4], [2, 1]]);
    assert_eq!(s.count, 0);
}
#[test]
fn t_aa9f10_shutdown() {
    // 0x00aa9f10: 停止→b待ち→内側削除→外側解放の順
    let mut s = StopOwner { inner: Some(StopInner { stopped: false, a_count: 0, b_count: 5 }), outer_freed: false };
    let mut log = Log::new();
    let taken = s.shutdown(&mut log);
    assert_eq!(log, vec!["stop", "signal_a", "wait_b", "delete_inner", "free_outer"]);
    let inner = taken.unwrap();
    assert!(inner.stopped && inner.a_count == 1 && inner.b_count == 4);
    assert!(s.outer_freed);
}
#[test]
fn t_aae090_kind_or() {
    // 0x00aae090: 各鎖は末端の種別が1の時だけ真。欠けは0。結果はOR
    assert_eq!(kind_or(Some(Some(Some(1))), None), 1);
    assert_eq!(kind_or(Some(Some(Some(2))), Some(Some(Some(1)))), 1);
    assert_eq!(kind_or(Some(None), Some(Some(None))), 0);
    assert_eq!(kind_or(None, None), 0);
}

// ---- m02 ----
#[test]
fn t_aa9930_range() {
    // 0x00aa9930: 末尾の数字列を取り出し、区切りで最小/最大、無ければ両方同じ
    let atoi = &mut |s: &str| s.parse::<i32>().unwrap_or(0);
    assert_eq!(parse_range("abc10-20", "-", atoi), (10, 20));
    let atoi = &mut |s: &str| s.parse::<i32>().unwrap_or(0);
    assert_eq!(parse_range("abc7", "-", atoi), (7, 7));
    let atoi = &mut |s: &str| s.parse::<i32>().unwrap_or(0);
    assert_eq!(parse_range("abc-20", "-", atoi), (0, 20));
    let atoi = &mut |s: &str| s.parse::<i32>().unwrap_or(0);
    assert_eq!(parse_range("abc30-10", "-", atoi), (10, 30));
}
#[test]
fn t_aaa710_factory() {
    let mut log = Log::new();
    assert_eq!(factory_create_a(11, 3, &mut log), 11);
    assert_eq!(log, vec!["create", "init"]);
}
#[test]
fn t_aae9e0_indexed_insert() {
    // 0x00aae9e0: 型一致かつ番号有効時のみ。既に埋まっていれば何もしない。範囲外は+10単位で拡張
    let mut t = IndexTable { slots: vec![-1, 5], applied: vec![] };
    let mut log = Log::new();
    t.insert(Some((true, 1)), 8, &mut log, &mut |_a| 99);
    assert!(log.is_empty() && t.applied.is_empty());
    t.insert(Some((true, 0)), 8, &mut log, &mut |_a| 99);
    assert_eq!(t.slots[0], 99);
    assert_eq!(t.applied, vec![8]);
    let mut log = Log::new();
    t.insert(Some((true, 12)), 9, &mut log, &mut |_a| 77);
    // cap=2, index=12 -> 2 + 10*((12-2+1)/10+1) = 2+10*2=22
    assert_eq!(t.slots.len(), 22);
    assert_eq!(t.slots[12], 77);
    assert_eq!(log, vec!["grow", "apply"]);
    let mut log = Log::new();
    t.insert(Some((false, 3)), 9, &mut log, &mut |_a| 1);
    t.insert(Some((true, u32::MAX)), 9, &mut log, &mut |_a| 1);
    t.insert(None, 9, &mut log, &mut |_a| 1);
    assert!(log.is_empty());
}
#[test]
fn t_ab5940_write_setting() {
    // 0x00ab5940: 名前が無ければ偽。キーが無ければ開いて閉じる。種別1は先頭文字を's'へ
    let mut coll = RegColl { key_present: false };
    let setting = Setting { name: Some("xbc".to_string()), value: 4 };
    let mut log = Log::new();
    let mut written: Vec<(String, i32, u32, u32)> = vec![];
    let r = write_setting(&mut coll, &setting, &mut log, &mut || 8, &mut |_n| 1, &mut |n, v, ty, sz| { written.push((n.to_string(), v, ty, sz)); true });
    assert!(r);
    assert_eq!(log, vec!["open", "close"]);
    assert_eq!(written, vec![("sbc".to_string(), 4, 1, 8)]);
    assert!(!coll.key_present);
    let mut coll = RegColl { key_present: true };
    let setting = Setting { name: None, value: 4 };
    let mut log = Log::new();
    assert!(!write_setting(&mut coll, &setting, &mut log, &mut || 8, &mut |_n| 1, &mut |_n, _v, _t, _s| true));
    assert!(log.is_empty());
}
#[test]
fn t_aa15d0_clone_pos() {
    let src = ClonePos { pos: [1.0, 2.0, 3.0], other: [4.0, 5.0, 6.0] };
    let mut log = Log::new();
    let (id, c) = src.clone_it(3, &mut log);
    assert_eq!(id, 3);
    assert_eq!(log, vec!["create", "base_copy", "set_pos"]);
    assert_eq!(c.pos, [1.0, 2.0, 3.0]);
    assert_eq!(c.other, [4.0, 5.0, 6.0]);
}
#[test]
fn t_aaa2c0_plain_create() {
    let mut log = Log::new();
    assert_eq!(plain_create_a(5, &mut log), 5);
    assert_eq!(log, vec!["create"]);
}
#[test]
fn t_ab5ce0_create_from_name() {
    // 0x00ab5ce0: 名前取得→変換→解析→生成(1,...)の順
    let mut log = Log::new();
    let id = create_from_name(21, &mut || "name".to_string(), &mut log);
    assert_eq!(id, 21);
    assert_eq!(log, vec!["convert", "parse", "create"]);
}
#[test]
fn t_ab8dc0_update_children() {
    // 0x00ab8dc0: 子配列を末尾から先頭へ逆順に処理
    let node = UpdNode { children: vec![10, 20, 30] };
    let mut log = Log::new();
    let mut order = vec![];
    update_children(Some(&node), &mut log, &mut order);
    assert_eq!(log, vec!["clear_sub", "update_node"]);
    assert_eq!(order, vec![30, 20, 10]);
    let mut log = Log::new();
    let mut order = vec![];
    update_children(None, &mut log, &mut order);
    assert_eq!(log, vec!["clear_sub"]);
    assert!(order.is_empty());
}
#[test]
fn t_abb340_clear_map() {
    // 0x00abb340: 各要素で参照減算→0なら削除、鍵を消し空きリストへ。最後に件数と両端を消す
    let mut nodes = vec![
        MapNodeS { value_refs: Some(1), has_key: true },
        MapNodeS { value_refs: Some(3), has_key: true },
        MapNodeS { value_refs: None, has_key: true },
    ];
    let mut log = Log::new();
    clear_map(&mut nodes, &mut log);
    assert_eq!(log, vec!["dec_ref", "delete_value", "lock", "free_node", "release", "dec_ref", "lock", "free_node", "release", "lock", "free_node", "release"]);
    assert!(nodes.iter().all(|n| n.value_refs.is_none() && !n.has_key));
}
#[test]
fn t_aaaf70_plain_create_b() {
    let mut log = Log::new();
    assert_eq!(plain_create_b(6, &mut log), 6);
    assert_eq!(log, vec!["create"]);
}
#[test]
fn t_aa9a10_copy_fields() {
    // 0x00aa9a10: 基底コピー→first→second→モード設定の順
    let src = CopySrc { first: 1, second: 2, mode: 3 };
    let mut dst = CopyDst::default();
    let mut log = Log::new();
    src.copy_into(&mut dst, &mut log);
    assert_eq!(log, vec!["base_copy", "set_mode"]);
    assert_eq!((dst.first, dst.second), (1, 2));
}
#[test]
fn t_aa9c80_viewer_range() {
    let mut log = Log::new();
    let lines = viewer_range_lines(true, 5, 1, 9, &mut log);
    assert_eq!(log, vec!["base"]);
    assert_eq!(lines, vec!["Min 1", "Max 9", "Current 5", "Enabled true"]);
}
#[test]
fn t_aaa290_touch_compare() {
    let mut log = Log::new();
    assert!(touch_and_compare(4, 4, 99, &mut log));
    assert!(!touch_and_compare(4, 5, 99, &mut log));
    assert_eq!(log, vec!["touch", "touch"]);
}
#[test]
fn t_aabe60_create_with_value() {
    let mut log = Log::new();
    assert_eq!(create_with_value(7, 123, &mut log), 7);
    assert_eq!(log, vec!["create_value"]);
}
#[test]
fn t_aa25b0_pool_first() {
    // 0x00aa25b0: 大域フラグを消し、参照を増やして1の時だけ全ワーカーを起こして待たせる
    let mut p = PoolLock { count_pending: 0, count_refs: 0, workers: vec![[0, 5], [2, 5]] };
    let mut flag = true;
    let mut log = Log::new();
    assert!(p.lock_first(&mut flag, &mut log, &mut || {}));
    assert!(!flag);
    assert_eq!(log, vec!["wake_unlock", "lock_worker", "lock_worker"]);
    assert_eq!(p.workers, vec![[1, 4], [2, 4]]);
    assert_eq!(p.count_pending, 2);
    let mut log = Log::new();
    assert!(!p.lock_first(&mut flag, &mut log, &mut || {}));
    assert!(log.is_empty());
}
#[test]
fn t_aa9840_init_node() {
    let mut log = Log::new();
    let n = init_node(77, &mut log);
    assert_eq!(log, vec!["base"]);
    assert_eq!((n.flag_ae, n.flag_ad, n.table, n.flag_af, n.flag_ac), (0, 0, 77, 0xff, 1));
}
#[test]
fn t_ab9fa0_broadcast() {
    let mut log = Log::new();
    assert!(!broadcast_apply(false, &[1, 2], &mut log));
    assert!(log.is_empty());
    assert!(broadcast_apply(true, &[1, 2, 3], &mut log));
    assert_eq!(log, vec!["apply_item", "apply_item", "apply_item"]);
}

