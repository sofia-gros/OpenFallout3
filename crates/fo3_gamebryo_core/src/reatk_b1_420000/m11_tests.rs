//! m11 のテスト。期待値は実装前に原典トレースだけから書いた。
use crate::reatk_b1_420000::m11::*;

#[test]
fn dispatch_two_sources_trace() {
    let mut ev: Vec<(&str, u32)> = Vec::new();
    dispatch_two_sources(
        77,
        &mut |kind, v| ev.push((kind, v)),
        &mut |_, out| {
            *out = 5;
            true
        },
        &mut |_, out| {
            *out = 0;
            false
        },
    );
    assert_eq!(ev, vec![("dispatch", 5), ("vf14", 77)]);
    // 両方ヒットすれば dispatch が 2 回、vf14 は第 1 のときだけ
    let mut ev2: Vec<(&str, u32)> = Vec::new();
    dispatch_two_sources(77, &mut |kind, v| ev2.push((kind, v)), &mut |_, out| {
        *out = 5;
        true
    }, &mut |_, out| {
        *out = 6;
        true
    });
    assert_eq!(ev2, vec![("dispatch", 5), ("vf14", 77), ("dispatch", 6)]);
}

#[test]
fn find_in_table_trace() {
    assert!(find_in_table(3, &mut |_| true));
    assert!(!find_in_table(3, &mut |_| false));
}

#[test]
fn status_report_trace() {
    // いずれか非ゼロなら書式化してフラグを立てる
    let mut flag = false;
    let mut ev: Vec<(&str, i32)> = Vec::new();
    status_report(&mut flag, false, &mut |kind, v| ev.push((kind, v)), &mut |which| match which {
        "post" => 1,
        _ => 0,
    });
    assert!(flag);
    assert_eq!(ev, vec![("format", 1)]);
    // 全て 0 でフラグが立っていれば下ろして通知する
    let mut ev2: Vec<(&str, i32)> = Vec::new();
    status_report(&mut flag, false, &mut |kind, v| ev2.push((kind, v)), &mut |_| 0);
    assert!(!flag);
    assert_eq!(ev2, vec![("notify_window", 0)]);
    // 抑止フラグがあれば何もしない
    let mut ev3: Vec<(&str, i32)> = Vec::new();
    status_report(&mut flag, true, &mut |kind, v| ev3.push((kind, v)), &mut |_| panic!("no count"));
    assert!(ev3.is_empty());
}

#[test]
fn create_and_start_trace() {
    let mut ev: Vec<(&str, u32)> = Vec::new();
    create_and_start("nm", 42, &mut |kind, v| ev.push((kind, v)), &mut |_, _| 3);
    assert_eq!(ev, vec![("v20", 3)]);
}

#[test]
fn queue_facegen_trace() {
    // 読み込み済み + 親あり: 値を渡す版を作り init→v28
    let mut ev: Vec<(&str, u32)> = Vec::new();
    queue_facegen("f", 5, 9, 2, &mut |kind, v| ev.push((kind, v)), &mut |_| 100, &mut |_, _| 7, &mut |_, _, _| panic!("no new2"));
    assert_eq!(ev, vec![("new_loaded", 100), ("init", 9), ("v28", 7)]);
    // 読み込み済み + 親なし: 何もしない
    let mut ev2: Vec<(&str, u32)> = Vec::new();
    queue_facegen("f", 5, 0, 2, &mut |kind, v| ev2.push((kind, v)), &mut |_| 100, &mut |_, _| panic!("no new"), &mut |_, _, _| panic!("no new2"));
    assert!(ev2.is_empty());
    // 未読み込み: 名前版を作り init→v20（親なしでも init は呼ばれる）
    let mut ev3: Vec<(&str, u32)> = Vec::new();
    queue_facegen("f", 5, 0, 2, &mut |kind, v| ev3.push((kind, v)), &mut |_| 0, &mut |_, _| panic!("no new"), &mut |_, _, _| 8);
    assert_eq!(ev3, vec![("new_named", 2), ("init", 0), ("v20", 8)]);
}

#[test]
fn register_handle_trace() {
    assert!(register_handle(1, 2, &mut |_, _| true));
    assert!(!register_handle(1, 2, &mut |_, _| false));
}

#[test]
fn lookup_shared_trace() {
    assert_eq!(lookup_shared(5, &mut |_| Some(9)), 9);
    assert_eq!(lookup_shared(5, &mut |_| None), 0);
}

#[test]
fn walk_tree_trace() {
    // ノード 1（子: 2,3）、ノード 2（子なし）、3 はノードでない
    let nodes = vec![
        TreeNode { form_index: 10, children: vec![2, 3] },
        TreeNode { form_index: 20, children: vec![] },
    ];
    let mut ev: Vec<(&str, i32)> = Vec::new();
    walk_tree(
        Some(1),
        &nodes,
        &mut |kind, v| ev.push((kind, v)),
        &mut |_| true,
        &mut |fi| if fi == 10 { Some(TreeEntry { flags: 0, sub_key: 100 }) } else { None },
        &mut |_| None,
        &mut |_, _, _, _, _, _| true,
        &mut |child| if child == 2 { Some(2) } else { None },
    );
    // ノード1: checker に無いので load を呼び、再確認でも無いので call は無し。
    // ノード2: entry が無いので何もしない。
    assert_eq!(ev, vec![("load", 100)]);
    // checker に最初からあれば原典は何もしない（load も call も無い）
    let mut ev2: Vec<(&str, i32)> = Vec::new();
    walk_tree(
        Some(1),
        &nodes,
        &mut |kind, v| ev2.push((kind, v)),
        &mut |_| true,
        &mut |fi| if fi == 10 { Some(TreeEntry { flags: 0, sub_key: 100 }) } else { None },
        &mut |_| Some(55),
        &mut |_, _, _, _, _, _| panic!("no load"),
        &mut |child| if child == 2 { Some(2) } else { None },
    );
    assert!(ev2.is_empty());
    // フラグ 1 があれば内側を飛ばす
    let mut ev3: Vec<(&str, i32)> = Vec::new();
    walk_tree(
        Some(1),
        &nodes,
        &mut |kind, v| ev3.push((kind, v)),
        &mut |_| true,
        &mut |_| Some(TreeEntry { flags: 1, sub_key: 100 }),
        &mut |_| panic!("no check"),
        &mut |_, _, _, _, _, _| panic!("no load"),
        &mut |child| if child == 2 { Some(2) } else { None },
    );
    assert!(ev3.is_empty());
}
