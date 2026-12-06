//! トレース先行の期待値テスト（波B1-6b m05-m06分）。
use fo3_gamebryo_core::reatk_b1_aa0000b::m05::*;
use fo3_gamebryo_core::reatk_b1_aa0000b::m06::*;
use fo3_gamebryo_core::reatk_b1_aa0000b::Log;

// ---- m05 ----
#[test]
fn t_aabd00_get_data() {
    // 0x00aabd00: 型の系譜に対象タグがあればデータ、無ければ/対象が無ければ無し
    assert_eq!(get_data(Some((vec![1, 2, 3], 42)), 2), Some(42));
    assert_eq!(get_data(Some((vec![1, 2, 3], 42)), 9), None);
    assert_eq!(get_data(None, 2), None);
}
#[test]
fn t_ab41f0_retain() {
    let mut log = Log::new();
    retain_in_set(Some(5), &mut log);
    assert_eq!(log, vec!["retain", "intern"]);
    let mut log = Log::new();
    retain_in_set(None, &mut log);
    assert!(log.is_empty());
}
#[test]
fn t_aa3c20_splice_b() {
    // 0x00aa3c20: 0x00aa3d10 と同型だが成功時に補助スロット呼び出しが1つ増える
    let mut s = SpliceB { left_next: 0, prev_next_cell: 0, outs: [Some(1), None, None] };
    let mut log = Log::new();
    assert!(s.attempt(0x100, 0x200, &mut || true, &mut |target, _e, cmp| if target == 0 { 0x200 } else { cmp }, &mut log));
    assert_eq!(log, vec!["retire", "slot3c"]);
    assert_eq!(s.outs, [None, None, None]);
}
#[test]
fn t_aa4b30_load_wait() {
    // 0x00aa4b30: 状態7なら即帰り。全て空なら状態6で完了。それ以外は待ちループ後に完了
    let mut l = Loader { state: 7, waiting: 0 };
    let mut flag = true;
    let mut log = Log::new();
    let mut progress = vec![];
    l.load_wait(3, &mut flag, &mut log, &mut || 3, None, &mut |_t| 0, &mut || true, &mut progress);
    assert!(log.is_empty() && l.state == 7);
    let mut l = Loader { state: 1, waiting: 0 };
    let mut log = Log::new();
    let mut progress = vec![];
    l.load_wait(3, &mut flag, &mut log, &mut || 0, None, &mut |_t| 0, &mut || true, &mut progress);
    assert_eq!(l.state, 6);
    assert!(flag);
    assert_eq!(log, vec!["flag_false", "flag_true"]);
    // 待ちループ: 合計2→0へ減る間に進捗0→100、最後に100
    let mut l = Loader { state: 1, waiting: 0 };
    let mut log = Log::new();
    let mut progress = vec![];
    let mut sums = vec![2, 0].into_iter();
    let mut polls = vec![false, true].into_iter();
    // 早期完了判定は queued/extra/waiting のみ（合計は含まない）ので、初回の queued だけ1を返す
    let mut queues = vec![1u32].into_iter();
    l.load_wait(3, &mut flag, &mut log, &mut move || queues.next().unwrap_or(0), None, &mut move |_t| sums.next().unwrap_or(0), &mut move || polls.next().unwrap_or(true), &mut progress);
    assert_eq!(progress, vec![0.0, 100.0, 100.0]);
    assert_eq!(l.state, 6);
}
#[test]
fn t_aa44f0_map_clear() {
    // 0x00aa44f0: 管理者が無ければ即帰り。全バケットの鎖を順に解放。keepPoolでなければ再生成
    let mut m = MapClear { manager_threads: None, buckets: vec![vec![(1, 2, 3)]], updates: 5 };
    let mut log = Log::new();
    m.clear(false, &mut log);
    assert_eq!(log, vec!["ctx_enter", "ctx_exit"]);
    assert_eq!(m.buckets.len(), 1);
    let mut m = MapClear { manager_threads: Some(4), buckets: vec![vec![(1, 2, 3), (4, 5, 6)], vec![]], updates: 5 };
    let mut log = Log::new();
    m.clear(false, &mut log);
    assert_eq!(log, vec!["ctx_enter", "delete_manager", "clear_bucket", "release_data", "release_key", "delete_node", "release_data", "release_key", "delete_node", "clear_bucket", "create_manager", "ctx_exit"]);
    assert_eq!(m.updates, 0);
    assert_eq!(m.manager_threads, Some(4));
    assert!(m.buckets.is_empty());
}
#[test]
fn t_aab4a0_basis_rows() {
    // 0x00aab4a0: 行形式の基底行列。+Z入力では3行目が(0,0,1)、全行が単位・直交
    let rows = basis_matrix_rows([0.0, 0.0, 2.0]);
    assert_eq!(rows[2], [0.0, 0.0, 1.0]);
    for r in &rows {
        let n: f32 = r.iter().map(|a| a * a).sum::<f32>().sqrt();
        assert!((n - 1.0).abs() < 1e-6);
    }
    let d: f32 = rows[0].iter().zip(rows[1].iter()).map(|(a, b)| a * b).sum();
    assert!(d.abs() < 1e-6);
}
#[test]
fn t_ab5a70_close_key() {
    let mut k = KeyState { key: Some(9) };
    assert!(k.close(&mut |_k| 0));
    assert_eq!(k.key, None);
    let mut k = KeyState { key: None };
    assert!(k.close(&mut |_k| 1));
    let mut k = KeyState { key: Some(9) };
    assert!(!k.close(&mut |_k| 5));
    assert_eq!(k.key, None);
}
#[test]
fn t_ab7870_accumulate_a() {
    // 0x00ab7870: 準備→条件成立時のみ累積値を渡して元の値へ戻す。件数>0なら検査seamは呼ばれない
    let mut a = Accum { count: 1, accum: 10.0 };
    let mut v = 5.0f32;
    let mut seen = vec![];
    let mut log = Log::new();
    a.accumulate_a(&mut v, 2, &mut || panic!("must not be called"), &mut |x, _b| seen.push(x), &mut log);
    assert_eq!(v, 5.0);
    assert_eq!(a.accum, 15.0);
    assert_eq!(seen, vec![15.0]);
    let mut a = Accum { count: 0, accum: 10.0 };
    let mut v = 5.0f32;
    let mut log = Log::new();
    a.accumulate_a(&mut v, 2, &mut || false, &mut |_x, _b| panic!("must not apply"), &mut log);
    assert_eq!(a.accum, 10.0);
}
#[test]
fn t_ab78d0_accumulate_b() {
    let mut a = Accum { count: 0, accum: 1.0 };
    let mut v = 2.0f32;
    let mut seen = vec![];
    let mut log = Log::new();
    a.accumulate_b(&mut v, 0, &mut || true, &mut |x, _b| seen.push(x), &mut log);
    assert_eq!(seen, vec![3.0]);
    assert_eq!(v, 2.0);
}
#[test]
fn t_aa7c50_copy_frustum() {
    // 0x00aa7c50: 相手があれば視錐台と三つ組を写し、その後5フィールドを0にする（相手無しでも0化）
    let mut s = FrustumOwner { triple: [0; 3], f24: 1, f28: 2, f00: 3, f2c: 4, fa0: 5 };
    let other = FrustumOther { triple: [7, 8, 9] };
    let mut log = Log::new();
    s.copy_from(Some(&other), &mut log);
    assert_eq!(s.triple, [7, 8, 9]);
    assert_eq!((s.f24, s.f28, s.f00, s.f2c, s.fa0), (0, 0, 0, 0, 0));
    let mut s = FrustumOwner { triple: [1; 3], f24: 1, f28: 2, f00: 3, f2c: 4, fa0: 5 };
    let mut log = Log::new();
    s.copy_from(None, &mut log);
    assert_eq!(s.triple, [1; 3]);
    assert_eq!(s.f24, 0);
}
#[test]
fn t_ab70d0_any_flagged() {
    assert!(any_flagged(&[Some(0), Some(3)]));
    assert!(!any_flagged(&[Some(0), Some(-1), None]));
    assert!(!any_flagged(&[]));
}
#[test]
fn t_ab76f0_prune() {
    // 0x00ab76f0: 参照1かフラグ付きを除去しつつ巡回し、受理数を上限で丸める
    let mut p = Pruner {
        nodes: vec![
            PruneNode { id: 1, refs: 1, flags: 0 },
            PruneNode { id: 2, refs: 2, flags: 0 },
            PruneNode { id: 3, refs: 2, flags: 0 },
        ],
        cursor: None, accepted: 0, limit: 10,
    };
    let mut log = Log::new();
    p.prune(&mut log);
    assert_eq!(log, vec!["erase"]);
    assert_eq!(p.nodes.len(), 2);
    assert_eq!(p.accepted, 2);
}

// ---- m06 ----
#[test]
fn t_aa5a60_transition() {
    // 0x00aa5a60: 現在と一致すれば消す。待ち行列にあれば除く。両方空なら子を投入
    let mut t = TransTask { current: Some(7), pending: None, children: Some(vec![Some(1), None, Some(2)]), state: 0 };
    let mut log = Log::new();
    t.transition(1, Some(7), &mut log);
    assert_eq!(log, vec!["incref", "clear_current", "queue_child", "queue_child", "decref"]);
    let mut t = TransTask { current: Some(1), pending: Some(vec![7, 8]), children: None, state: 0 };
    let mut log = Log::new();
    t.transition(3, Some(7), &mut log);
    assert_eq!(log, vec!["incref", "remove_pending", "cas_state", "decref"]);
    assert_eq!(t.state, 3);
    assert_eq!(t.pending, Some(vec![8]));
    // 現在が残っている場合は子投入分岐に入らず、状態1なら自分を投入する
    let mut t = TransTask { current: Some(1), pending: None, children: None, state: 0 };
    let mut log = Log::new();
    t.transition(1, Some(99), &mut log);
    assert_eq!(log, vec!["incref", "queue_self", "decref"]);
}
#[test]
fn t_aa3850_iterate_find() {
    // 0x00aa3850: 探索結果で右/左を選び、フラグ無し要素の値を返す。出力3つは最後に消す
    let right = Some(FindNode { flags: 0, key: (1, 2), value: 42 });
    let mut seq = vec![true].into_iter();
    let mut log = Log::new();
    let (found, value, outs) = iterate_find(None, right, (1, 2), &mut move || seq.next().unwrap_or(false), &mut log);
    assert!(found);
    assert_eq!(value, Some(42));
    assert_eq!(outs, [true, true, true]);
    let left = Some(FindNode { flags: 0, key: (1, 2), value: 43 });
    let mut log = Log::new();
    let (found, value, _o) = iterate_find(left, None, (1, 2), &mut || false, &mut log);
    assert!(found);
    assert_eq!(value, Some(43));
    let mut log = Log::new();
    let (found, _v, _o) = iterate_find(None, None, (1, 2), &mut || true, &mut log);
    assert!(!found);
}
#[test]
fn t_ab7180_collect() {
    // 0x00ab7180: 判定が真の要素だけを集め、偽なら子を再帰する
    let tree = TreeNode { id: 1, is_leaf_flag: false, children: Some(vec![
        Some(TreeNode { id: 2, is_leaf_flag: true, children: None }),
        None,
        Some(TreeNode { id: 3, is_leaf_flag: false, children: Some(vec![Some(TreeNode { id: 4, is_leaf_flag: true, children: None })]) }),
    ]) };
    let mut arr = CollectArr { items: vec![], capacity: 10, grow: 5 };
    let mut log = Log::new();
    collect_tree(Some(&tree), &mut arr, &mut log);
    assert_eq!(arr.items, vec![2, 4]);
    let mut arr = CollectArr { items: vec![], capacity: 0, grow: 5 };
    let mut log = Log::new();
    collect_tree(Some(&TreeNode { id: 9, is_leaf_flag: true, children: None }), &mut arr, &mut log);
    assert_eq!(log, vec!["grow", "set_item"]);
    assert_eq!(arr.capacity, 5);
}
#[test]
fn t_aa8350_resize() {
    // 0x00aa8350: 0は解放分岐、容量超は確保/移動、縮小は末尾破棄＋条件で縮小移動
    let mut a = ResizeArr { size: 4, capacity: 4, has_buffer: true };
    let mut log = Log::new();
    a.resize(0, true, &mut log);
    assert_eq!(log, vec!["free_buffer"]);
    assert_eq!((a.size, a.capacity, a.has_buffer), (0, 0, false));
    let mut a = ResizeArr { size: 0, capacity: 0, has_buffer: false };
    let mut log = Log::new();
    a.resize(3, false, &mut log);
    assert_eq!(log, vec!["allocate", "construct_new"]);
    assert_eq!((a.size, a.capacity), (3, 3));
    let mut a = ResizeArr { size: 8, capacity: 16, has_buffer: true };
    let mut log = Log::new();
    a.resize(2, true, &mut log);
    assert_eq!(log, vec!["destruct_tail", "move_shrink"]);
    assert_eq!((a.size, a.capacity), (2, 2));
    let mut a = ResizeArr { size: 8, capacity: 16, has_buffer: true };
    let mut log = Log::new();
    a.resize(6, true, &mut log);
    assert_eq!(log, vec!["destruct_tail"]);
    assert_eq!(a.capacity, 16);
}
#[test]
fn t_ab7f60_emission() {
    // 0x00ab7f60: 対象無しは大域既定。親ありは差分を乱数で補間。種別1は回転のみ
    let mut pos = [0.0; 3];
    let mut dir = [1.0, 0.0, 0.0];
    let mut log = Log::new();
    emission_pos(None, 0, [9.0, 9.0, 9.0], &mut || 0.5, &mut log, &mut pos, &mut dir, &mut |d| d, &mut |p, _s| { p[0] *= 2.0; });
    assert_eq!(pos, [9.0, 9.0, 9.0]);
    let obj = EmissionObj { parent_pos: Some([0.0, 0.0, 0.0]), pos: [2.0, 4.0, 6.0], target_scale: None };
    let mut pos = [0.0; 3];
    let mut log = Log::new();
    emission_pos(Some(&obj), 0, [9.0; 3], &mut || 0.5, &mut log, &mut pos, &mut dir, &mut |d| d, &mut |p, _s| { p[0] *= 2.0; });
    assert_eq!(pos, [1.0, 2.0, 3.0]);
    let obj = EmissionObj { parent_pos: Some([0.0; 3]), pos: [2.0, 4.0, 6.0], target_scale: None };
    let mut pos = [0.0; 3];
    let mut dir = [1.0, 0.0, 0.0];
    let mut log = Log::new();
    emission_pos(Some(&obj), 1, [9.0; 3], &mut || 0.5, &mut log, &mut pos, &mut dir, &mut |d| [d[1], d[0], d[2]], &mut |p, _s| { p[0] *= 2.0; });
    assert_eq!(pos, [2.0, 4.0, 6.0]);
    assert_eq!(dir, [0.0, 1.0, 0.0]);
}
#[test]
fn t_abcb40_viewer_param() {
    // 0x00abcb40: 基底→ラベル追加（満杯なら拡張）→対象があれば委譲
    let mut p = ParamArr { size: 5, capacity: 5, grow_by: 3 };
    let mut lines = vec![];
    let mut log = Log::new();
    viewer_param(&mut p, "lbl", Some(1), &mut log, &mut lines);
    assert_eq!(log, vec!["base", "grow", "set_value", "target_call"]);
    assert_eq!(p.capacity, 8);
    assert_eq!(lines, vec!["lbl"]);
}
#[test]
fn t_ab6f30_register() {
    let mut log = Log::new();
    assert!(!register_streamables(&[Some(1)], &mut || false, &mut log));
    assert!(log.is_empty());
    assert!(register_streamables(&[Some(1), None, Some(2)], &mut || true, &mut log));
    assert_eq!(log, vec!["register_child", "register_child"]);
}
#[test]
fn t_aa42d0_run_priority() {
    // 0x00aa42d0: max<=argで即帰り。取得した仕事はキーの上位バイトが上限超で中断
    let mut log = Log::new();
    run_priority(4, 4, Some(1), &mut log, &mut |job, task| { job.flags = 2; job.task = task; task.is_some() });
    assert!(log.is_empty());
    let mut log = Log::new();
    run_priority(10, 1, Some(1), &mut log, &mut |job, task| { job.flags = 2; job.task = task; task.is_some() });
    assert_eq!(log, vec!["lock", "job_start", "run_task", "unlock"]);
    // start = 1*4+4 = 8 なので (8>>16)=0 <= max。取得seamが大きなキーを返せば中断する
    let mut log = Log::new();
    run_priority(3, 1, Some(1), &mut log, &mut |job, task| { job.flags = 2; job.start = 5 << 16; job.task = task; task.is_some() });
    assert_eq!(log, vec!["lock", "job_start", "unlock"]);
}
