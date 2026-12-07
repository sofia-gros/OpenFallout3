//! 計算系関数のトレース期待値テスト（正典本文から独立に導出）。

use fo3_ui::wv_b14::m01::*;
use fo3_ui::wv_b14::m03::*;
use fo3_ui::wv_b14::m09::*;
use fo3_ui::wv_b14::m13::*;
use fo3_ui::wv_b14::m14::*;
use fo3_ui::wv_b14::m15::*;
use fo3_ui::wv_b14::m16::*;

#[test]
fn indexed_setters_respect_bounds() {
    let mut v18 = [0i32; 18];
    set_indexed_value_18(&mut v18, 17, 42);
    set_indexed_value_18(&mut v18, 18, 99);
    assert_eq!(v18[17], 42);
    assert_eq!(v18.iter().filter(|&&x| x == 99).count(), 0);
    let mut v5 = [0i32; 5];
    set_indexed_value_5(&mut v5, 4, 7);
    set_indexed_value_5(&mut v5, 5, 8);
    assert_eq!(v5, [0, 0, 0, 0, 7]);
}

#[test]
fn repair_ratio_clamps() {
    assert_eq!(repair_ratio(50.0, 2.0), 1.0);
    assert_eq!(repair_ratio(150.0, 0.5), 0.5);
    assert_eq!(repair_ratio(25.0, 4.0), 1.0);
}

#[test]
fn actor_value_sum_range() {
    let values = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    assert_eq!(actor_value_sum(&values), 5 + 6 + 7 + 8 + 9 + 10 + 11);
}

#[test]
fn local_map_bounds_interior() {
    // 変換後座標 (4096, 8192): e = ((4096-2048)>>12) - 4 = 0 - 4 = -4
    // d = ((8192-2048)>>12) - 4 = 1 - 4 = -3, grid = 9
    let (lower, upper) = local_map_bounds((0.0, 0.0), true, (4096.0, 8192.0), 9);
    // a = (e*4096+2048, (d+8)*4096+2048) = (-14336, 22528); lower = (a.x, a.y+4096)
    assert_eq!(lower, (-14336.0, 26624.0));
    // c = ((e+8)*4096+2048, d*4096) = (18432, -12288); upper = (c.x+4096, c.y)
    assert_eq!(upper, (22528.0, -12288.0));
}

#[test]
fn local_map_bounds_exterior() {
    // 座標 (8192, 4096): e = (8192>>12) - 4 = -2, d = (4096>>12) - 4 = -3
    let (lower, upper) = local_map_bounds((8192.0, 4096.0), false, (0.0, 0.0), 9);
    // a = (-8192, 5*4096=20480); lower = (a.x, a.y+4096)
    assert_eq!(lower, (-8192.0, 24576.0));
    // b = (6*4096=24576, -12288); upper = (b.x+4096, b.y)
    assert_eq!(upper, (28672.0, -12288.0));
}

#[test]
fn message_entry_hotkeys() {
    let entry = build_message_entry("msg", "icon", Some("title"), 3, 9, &["&Yes", "N&o", " "]);
    assert_eq!(entry.hotkeys, "Yo");
    // "&Yes"→"Yes", "N&o"→"No", " " は追加されず区切りのみ。
    assert_eq!(entry.buttons_text, "Yes;No;;");
    assert_eq!(entry.title.as_deref(), Some("title"));
    assert_eq!(entry.first_result, 3);
    let no_title = build_message_entry("m", "i", Some(""), 0, 0, &[]);
    assert_eq!(no_title.title, None);
    assert_eq!(no_title.buttons_text, "");
}

#[test]
fn message_menu_key_paths() {
    // key=1 は末尾ボタンを選ぶ。警告 0x17 のときは無効。
    assert_eq!(message_menu_key(0, 3, 0, 4, "", 1, true), Some((6, 3)));
    assert_eq!(message_menu_key(0, 3, 0x17, 4, "", 1, true), None);
    // key=0x20 は先頭。
    assert_eq!(message_menu_key(0, 3, 0, 4, "", 0x20, true), Some((-1, 0)));
    // ホットキーは大文字小文字を区別しない。
    assert_eq!(message_menu_key(0, 3, 0, 4, "ab", 'B' as i32, true), Some((6, 1)));
    assert_eq!(message_menu_key(0, 3, 0, 4, "ab", 'x' as i32, true), None);
    // 範囲外のエントリ。
    assert_eq!(message_menu_key(3, 3, 0, 4, "", 1, true), None);
}

#[test]
fn mode_cycle_wraps() {
    let mut mode = 3;
    // 3→0 で述語成立（mode!=3 かつデバイス真）。
    cycle_mode(&mut mode, &|_| true, false);
    assert_eq!(mode, 0);
    let mut stuck = 0;
    // どのモードでも述語が立たなければ4回試して戻る。
    cycle_mode(&mut stuck, &|_| false, false);
    assert_eq!(stuck, 0);
    // カーソル不可用時は mode==3 のみ真。
    let mut m2 = 2;
    cycle_mode(&mut m2, &|_| false, true);
    assert_eq!(m2, 3);
}

#[test]
fn apply_repair_merge_paths() {
    let mut log: Vec<(String, i32)> = Vec::new();
    let mut ev = |s: &str, v: i32| log.push((s.to_string(), v));
    // skill=50, lerp 0→100, divisor 100: ratio = 50/100 = 0.5; health = 200*0.5 = 100。
    let health = apply_repair_merge(50, 0.0, 100.0, 100.0, 200.0, 3, &[true, false], &mut ev);
    assert_eq!(health, 100.0);
    // 一致しないノードが1つ → マージ成立。count>1 なのでソース除去はなし、コピーは削除。
    assert!(log.iter().any(|(s, _)| s == "node_increment"));
    assert!(log.iter().any(|(s, _)| s == "copy_delete"));
    assert!(!log.iter().any(|(s, _)| s == "remove_source"));

    let mut log2: Vec<(String, i32)> = Vec::new();
    let mut ev2 = |s: &str, v: i32| log2.push((s.to_string(), v));
    // 全ノード一致・count=1: ソースに体力を書き、コピーは削除。
    let _ = apply_repair_merge(0, 10.0, 20.0, 100.0, 50.0, 1, &[true], &mut ev2);
    assert!(log2.iter().any(|(s, _)| s == "source_set_health"));
    assert!(log2.iter().any(|(s, _)| s == "copy_delete"));
}

#[test]
fn binding_label_modes() {
    let table = [true; 256];
    // key=255 は空ラベル。
    {
        let mut log: Vec<(String, i32)> = Vec::new();
        let mut ev = |s: &str, v: i32| log.push((s.to_string(), v));
        assert_eq!(binding_label(true, 0, 255, &table, &table, &table, 10, &mut ev), Some((0, 0)));
    }
    // mode 3 のボタン 16 はラベル番号0、種別は2に上がる。
    let mut log: Vec<(String, i32)> = Vec::new();
    {
        let mut ev = |s: &str, v: i32| log.push((s.to_string(), v));
        assert_eq!(binding_label(true, 3, 16, &table, &table, &table, 10, &mut ev), Some((5, 0)));
    }
    assert!(log.iter().any(|(s, v)| s == "set_kind" && *v == 2));
    let mut ev = |s: &str, v: i32| log.push((s.to_string(), v));
    // mode 3 の未対応キーは数値書式。
    assert_eq!(binding_label(true, 3, 99, &table, &table, &table, 10, &mut ev), Some((6, 99)));
    // mode 2 でデバイス数未満はマウス書式（key+1）。
    assert_eq!(binding_label(true, 2, 3, &table, &table, &table, 10, &mut ev), Some((3, 4)));
    // メニューが無ければ何もしない。
    assert_eq!(binding_label(false, 0, 1, &table, &table, &table, 10, &mut ev), None);
}

#[test]
fn map_find_semantics() {
    let entries = [Some((5, 50)), None, Some((7, 70))];
    assert_eq!(map_find(&entries, 5), Some(50));
    // 空要素に当たった時点で打ち切り。
    assert_eq!(map_find(&entries, 7), None);
    assert_eq!(map_find(&entries, 9), None);
}

#[test]
fn sort_list_rebuilds() {
    let sorted = sort_list_in_place(&[3, 0, 1, 2], &|a, b| a - b);
    // 非ゼロ要素は3個 → 先頭3要素 [3,0,1] を整列。
    assert_eq!(sorted, vec![0, 1, 3]);
}

#[test]
fn remove_node_head_and_middle() {
    let mut nodes = vec![
        ListNodeData { tile: 10, extra: 0, filtered: false },
        ListNodeData { tile: 20, extra: 5, filtered: true },
        ListNodeData { tile: 30, extra: 0, filtered: false },
    ];
    let mut current = 20;
    let mut filtered = 3.0f64;
    let mut log: Vec<(String, i32)> = Vec::new();
    let mut ev = |s: &str, v: i32| log.push((s.to_string(), v));
    // 中央（現在表示中）を除去 → 次のタイルが現在になる。
    assert!(remove_list_node(&mut nodes, Some(1), Some(0), &mut current, true, &mut filtered, 1.0, 0x3, &mut ev));
    assert_eq!(current, 30);
    assert_eq!(filtered, 2.0);
    assert_eq!(nodes.len(), 2);
    // 先頭を除去。
    assert!(remove_list_node(&mut nodes, Some(0), None, &mut current, false, &mut filtered, 1.0, 0, &mut ev));
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].tile, 30);
    // 対象なしは false。
    assert!(!remove_list_node(&mut nodes, None, None, &mut current, false, &mut filtered, 1.0, 0, &mut ev));
}

#[test]
fn remove_by_value_paths() {
    let mut nodes = vec![
        ListNodeData { tile: 10, extra: 0, filtered: false },
        ListNodeData { tile: 20, extra: 0, filtered: false },
    ];
    let values = [100, 200];
    let mut current = 0;
    let mut filtered = 0.0f64;
    let mut log: Vec<(String, i32)> = Vec::new();
    let mut ev = |s: &str, v: i32| log.push((s.to_string(), v));
    assert!(remove_by_value(&mut nodes, &values, 200, &mut current, false, &mut filtered, 1.0, 0, &mut ev));
    assert_eq!(nodes.len(), 1);
    assert!(!remove_by_value(&mut nodes, &values, 0, &mut current, false, &mut filtered, 1.0, 0, &mut ev));
    assert!(!remove_by_value(&mut nodes, &values, 999, &mut current, false, &mut filtered, 1.0, 0, &mut ev));
}

#[test]
fn color_channels() {
    let mut log: Vec<(String, u32)> = Vec::new();
    let mut ev = |s: &str, v: u32| log.push((s.to_string(), v));
    apply_color_channels(&[0x1d, 0x1e, 0x1f, 0x20], 0x11223344, &mut ev);
    assert_eq!(log, vec![
        ("set_channel".to_string(), 0x44),
        ("set_channel".to_string(), 0x33),
        ("set_channel".to_string(), 0x22),
    ]);
}

#[test]
fn facegen_retry_attempts() {
    let mut attempts = 0;
    facegen_retry(0x21, &mut |_, _, _| {
        attempts += 1;
        false
    });
    assert_eq!(attempts, 1);
    let mut attempts2 = 0;
    facegen_retry(0x22, &mut |_, _, _| {
        attempts2 += 1;
        true
    });
    assert_eq!(attempts2, 4);
    let mut attempts3 = 0;
    facegen_retry(0x23, &mut |_, _, _| {
        attempts3 += 1;
        true
    });
    assert_eq!(attempts3, 0);
}

#[test]
fn slider_sync_values() {
    let mut state = (0, 0);
    let mut log: Vec<(String, f32)> = Vec::new();
    let mut ev = |s: &str, v: f32| log.push((s.to_string(), v));
    let mut round = |v: f32, _step: f32| v.round();
    // 通常経路: n=9, (0.5-0)/(1-0)*9 = 4.5 → 丸め 5。first は (1-0)/1*9 = 9。
    slider_sync(false, false, 0, 10, 0.0, 1.0, 0.5, &mut round, &mut state, &mut ev);
    assert_eq!(state, (5, 9));
    // 書込経路: t = 1/(4-1) = 1/3, v = 0 + 30*(1/3) = 10。
    slider_sync(true, true, 1, 4, 0.0, 30.0, 0.0, &mut round, &mut state, &mut ev);
    assert!(log.iter().any(|(s, v)| s == "set_value" && (*v - 10.0).abs() < 0.001));
}

#[test]
fn holotape_volume_and_format() {
    let mut loading = true;
    let sounds = [(true, Some(1000)), (true, Some(2000)), (false, None)];
    let mut current = None;
    let mut volume = 0.0f32;
    let mut start = 0u32;
    let mut advance = 0u32;
    let mut log: Vec<(String, String)> = Vec::new();
    let mut ev = |s: &str, v: String| log.push((s.to_string(), v));
    holotape_update(&mut loading, &sounds, &mut current, &mut volume, &mut start, &mut advance, 0.5, 100, "END", &mut ev);
    assert!(!loading);
    // (2-1)*500 + 3000 = 3500。
    assert_eq!(volume, 3500.0);
    assert_eq!(current, Some(0));
    // 再生中の表示: offset = min(1100-100, 3500) = 1000、残り 2500 → 00:02:5。
    let mut log2: Vec<(String, String)> = Vec::new();
    let mut ev2 = |s: &str, v: String| log2.push((s.to_string(), v));
    holotape_update(&mut loading, &sounds, &mut current, &mut volume, &mut start, &mut advance, 0.5, 1100, "END", &mut ev2);
    assert!(log2.iter().any(|(s, v)| s == "info_text" && v == "00:02:5 END"));
}
