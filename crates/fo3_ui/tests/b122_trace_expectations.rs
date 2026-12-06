// 期待値はトレースだけから先に書いたもの（実装に合わせていない）。
use fo3_ui::array_ops::*;
use fo3_ui::filter_list::*;
use fo3_ui::list_destroy::*;
use fo3_ui::navigation::*;
use fo3_ui::registration::*;
use fo3_ui::reindex::*;
use fo3_ui::scroll::*;
use fo3_ui::selection::*;
use fo3_ui::small_ops::*;
use fo3_ui::sort_array::*;
use fo3_ui::tile_state::*;

fn tile_with(pairs: &[(i32, f32)]) -> FloatTile {
    let mut t = FloatTile::default();
    for &(k, v) in pairs { t.set_float(k, v, true); }
    t
}

#[test]
fn shell_sort_orders_by_compare() {
    // gap は 1 から limit=last/9 を超えるまで 3 倍+1、次に 3 で割りながら挿入ソート。
    let mut v = vec![5, 1, 4, 2, 3, 9, 0, 7, 6, 8, 20, 11];
    shell_sort(&mut v, |a, b| a - b);
    assert_eq!(v, vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 20]);
    let mut empty: Vec<i32> = vec![];
    shell_sort(&mut empty, |a, b| a - b);
    assert!(empty.is_empty());
}

#[test]
fn enabled_check_requires_tile_and_trait() {
    let t = tile_with(&[]);
    let mut t2 = FloatTile::default();
    t2.set_bool(7, true);
    assert!(!tile_enabled(None, 7));
    assert!(!tile_enabled(Some(&t), 7));
    assert!(tile_enabled(Some(&t2), 7));
    assert!(list_enabled_a(Some(&t2), 7));
}

#[test]
fn selection_accept_paths() {
    let mut sel: Option<u32> = None;
    let mut refreshed = 0;
    // 候補なしは無条件に受理して refresh が 1 回呼ばれる。
    assert!(accept_selection(true, None, |_| false, |_| false, &mut sel, || refreshed += 1));
    assert_eq!(sel, None);
    assert_eq!(refreshed, 1);
    // 候補あり: 登録確認と trait の両方が真で受理。
    assert!(accept_selection(true, Some(9u32), |_| true, |_| true, &mut sel, || refreshed += 1));
    assert_eq!(sel, Some(9));
    // trait が偽なら不受理で refresh なし、選択は不変。
    assert!(!accept_selection(true, Some(3u32), |_| true, |_| false, &mut sel, || refreshed += 1));
    assert_eq!(sel, Some(9));
    assert_eq!(refreshed, 2);
    // 全体が無効なら不受理。
    assert!(!accept_selection(false, None, |_| true, |_| true, &mut sel, || refreshed += 1));
}

#[test]
fn registration_pushes_previous_current() {
    let mut reg = Registry::default();
    register_menu(&mut reg, 10);
    assert_eq!(reg.current, Some(10));
    assert!(reg.nodes.is_empty());
    register_menu(&mut reg, 20);
    assert_eq!(reg.current, Some(20));
    assert_eq!(reg.nodes, vec![(10, None)]);
    let base = MenuBase::new_registered(&mut reg, 30);
    assert_eq!(base.mode, 1);
    assert_eq!((base.x, base.y, base.z), (0.0, 0.0, 0.0));
    assert_eq!(reg.current, Some(30));
}

#[test]
fn reindex_assigns_sequential_indices_to_visible() {
    let items = vec![
        ReindexItem { suppressed: false, tile: 0 },
        ReindexItem { suppressed: true, tile: 1 },
        ReindexItem { suppressed: false, tile: 2 },
    ];
    let mut tiles = vec![FloatTile::default(), FloatTile::default(), FloatTile::default()];
    let mut refreshed = Vec::new();
    let mut tailed = false;
    let (total, count) = reindex_core(&items, &mut tiles, |i| refreshed.push(i), || tailed = true);
    assert_eq!(total, 0.0);
    assert_eq!(count, 2);
    assert_eq!(tiles[0].get_float(INDEX_TRAIT), 0.0);
    assert_eq!(tiles[2].get_float(INDEX_TRAIT), 1.0);
    assert_eq!(refreshed, vec![0, 2]);
    assert!(tailed);
}

#[test]
fn array_clear_zeroes_fields_and_deallocates() {
    let mut entries = vec![
        ArrayEntry { ptr: Some(111), field04: 5, field06: 6 },
        ArrayEntry { ptr: None, field04: 7, field06: 8 },
    ];
    let mut freed = Vec::new();
    clear_array_entries(&mut entries, |p| freed.push(p));
    assert_eq!(freed, vec![111]);
    assert!(entries.iter().all(|e| e.ptr.is_none() && e.field04 == 0 && e.field06 == 0));
}

#[test]
fn array_remove_non_shrink_shifts() {
    let mut arr = FlexArray { entries: (0..4).map(|i| ArrayEntry { ptr: Some(i), field04: 0, field06: 0 }).collect(), capacity: 4 };
    let mut freed = Vec::new();
    remove_at(&mut arr, 1, false, |p| freed.push(p));
    assert_eq!(arr.entries.len(), 3);
    assert_eq!(arr.entries.iter().map(|e| e.ptr).collect::<Vec<_>>(), vec![Some(0), Some(2), Some(3)]);
    assert_eq!(freed, vec![1]);
    assert_eq!(arr.capacity, 4);
}

#[test]
fn array_remove_shrink_halves_small_capacity() {
    // flag=false かつ size <= cap/4 で縮小。newcap = cap>>1（cap<=0x800）。
    let mut arr = FlexArray { entries: (0..2).map(|i| ArrayEntry { ptr: Some(i), field04: 0, field06: 0 }).collect(), capacity: 16 };
    remove_at(&mut arr, 0, false, |_| {});
    assert_eq!(arr.capacity, 8);
    assert_eq!(arr.entries.len(), 1);
    assert_eq!(arr.entries[0].ptr, Some(1));
}

#[test]
fn scroll_count_branches() {
    // remaining が elapsed の内側: progress = 件数*(elapsed-remaining)/elapsed、n=round+1、n>2 なら n。
    let mut primary = tile_with(&[(0xfb0, 2.0)]);
    let mut secondary = FloatTile::default();
    let c = scroll_step_count(Some(&mut primary), Some(&mut secondary), 4.0, 100, 200, || 5, |p| p as i32);
    assert_eq!(c, Some(3));
    assert_eq!(primary.get_float(100), (4.0 - 2.0) / 2.0);
    assert_eq!(secondary.get_float(200), 3.0);
    // 内側で n<=2 なら count=2 で刻み幅は (elapsed-remaining)/1。
    let mut primary = tile_with(&[(0xfb0, 2.0)]);
    let mut secondary = FloatTile::default();
    let c = scroll_step_count(Some(&mut primary), Some(&mut secondary), 4.0, 100, 200, || 1, |p| p as i32);
    assert_eq!(c, Some(2));
    assert_eq!(primary.get_float(100), 4.0 - 2.0);
    assert_eq!(secondary.get_float(200), 2.0);
    // 条件外は count=1 のまま: 主タイルへは書かず、副タイルへは 1 を書く。
    let mut primary = tile_with(&[(0xfb0, 9.0)]);
    let mut secondary = FloatTile::default();
    let c = scroll_step_count(Some(&mut primary), Some(&mut secondary), 4.0, 100, 200, || 0, |p| p as i32);
    assert_eq!(c, Some(1));
    assert_eq!(primary.get_float(100), 0.0);
    assert_eq!(secondary.get_float(200), 1.0);
    // primary なしは何もしない。
    assert_eq!(scroll_step_count(None, None, 4.0, 100, 200, || 0, |p| p as i32), None);
}

#[test]
fn navigation_delta_cases() {
    assert_eq!(navigation_delta(2, None, |v| v.round() as i32), 1);
    assert_eq!(navigation_delta(1, None, |v| v.round() as i32), -1);
    assert_eq!(navigation_delta(15, None, |v| v.round() as i32), 0);
    assert_eq!(navigation_delta(16, Some((10.0, 4.0)), |v| v.round() as i32), 3);
    assert_eq!(navigation_delta(15, Some((10.0, 4.0)), |v| v.round() as i32), -3);
    assert_eq!(navigation_delta(99, None, |v| v.round() as i32), 0);
}

#[test]
fn navigation_move_skips_disabled() {
    let tiles: Vec<NavTile> = (0..4).map(|i| NavTile { index_value: i as f32, enabled: i != 1 }).collect();
    let get_at = |cur: i32| tiles.iter().position(|t| t.index_value == cur as f32);
    // 選択 0 から +1: 候補 1 は無効なので次を探して 2。
    let r = navigation_move(true, 1, 4, Some(0), &tiles, get_at);
    assert_eq!(r, Some(2));
    // 選択と同じ結果なら None（0 を返す原典に対応）。
    let r = navigation_move(true, 1, 4, Some(3), &tiles, get_at);
    assert_eq!(r, None);
    // 無効なリストでは移動しない。
    assert_eq!(navigation_move(false, 1, 4, Some(0), &tiles, get_at), None);
}

#[test]
fn filter_reassigns_indices_and_counts() {
    let mut tiles = vec![FloatTile::default(), FloatTile::default(), FloatTile::default()];
    let mut items: Vec<FilterItem> = (0..3).map(|i| FilterItem { data: i, tile: i as usize, filtered: false }).collect();
    let mut container = FloatTile::default();
    let mut selected: Option<usize> = Some(1);
    let get_at = |_: i32| None;
    apply_filter(&mut items, &mut tiles, Some(&|d: i32| d == 1), &mut selected, &mut container, 555, get_at, || 3, || {});
    assert!(items[1].filtered);
    assert_eq!(tiles[1].get_float(INDEX_TRAIT), -1.0);
    assert_eq!(tiles[0].get_float(INDEX_TRAIT), 0.0);
    assert_eq!(tiles[2].get_float(INDEX_TRAIT), 1.0);
    assert_eq!(container.get_float(555), 1.0);
    // 選択されていた項目が除外されたので、元の位置の項目を取り直す試行が行われ、
    // get_at が None を返すため最後の項目も取れず None のまま。
    assert_eq!(selected, None);
}

#[test]
fn list_destroy_events_order() {
    let mut state = ListState { suppress_delete: false, owns_payload: true, value: 9.0, count: 5, selected: Some(3) };
    let nodes = vec![ListNode { obj: Some(1), aux: Some(2) }, ListNode { obj: None, aux: None }];
    let mut events = Vec::new();
    clear_list_a(nodes, Some(ListNode { obj: Some(7), aux: None }), &mut state, |e| events.push(e), || {});
    assert_eq!(events, vec![
        DestroyEvent::DeleteObj(1), DestroyEvent::DestroyAux(2), DestroyEvent::FreeAux(2),
        DestroyEvent::FreeItem(0), DestroyEvent::FreeNode(0),
        DestroyEvent::FreeItem(1), DestroyEvent::FreeNode(1),
        DestroyEvent::DeleteObj(7), DestroyEvent::FreeItem(usize::MAX),
    ]);
    assert_eq!(state.value, 0.0);
    assert_eq!(state.count, 0);
    assert_eq!(state.selected, None);
}

#[test]
fn small_ops_traces() {
    assert_eq!(table_lookup(&[10, 20, 30], 5, 1), Some(20));
    assert_eq!(table_lookup(&[10, 20, 30], 2, 5), None);
    assert_eq!(string_char_at(b"abc", 1), b'b');
    assert_eq!(string_sub(b"abcdef", 2, 3), b"cde".to_vec());
    assert_eq!(mode_flag(0, true, false, 0), 1);
    assert_eq!(mode_flag(2, false, false, 7), 7);
    assert_eq!(mode_flag(9, true, true, 1), 0);
    assert_eq!(timer_elapsed(100, 250, 999), 150);
    assert_eq!(timer_elapsed(100, 0, 999), 899);
    assert_eq!(timer_elapsed(0, 0, 999), 0);
    assert_eq!(table_search_29(&[0u32; 29], 0x3e9), 0);
    assert_eq!(count_or_one(None), 0);
    assert_eq!(count_or_one(Some(&tile_with(&[(0x100a, 0.5)]))), 1);
    assert_eq!(count_or_one(Some(&tile_with(&[(0x100a, 3.7)]))), 3);
    assert!(slots_all_present(&[true; 16]));
    assert!(!slots_all_present(&[true, false]));
    assert_eq!(node_value(None::<&u32>), None);
    assert_eq!(node_value(Some(&42u32)), Some(42));
    assert_eq!(dispatch_code(0xf, |_| 99), 0);
    assert_eq!(dispatch_code(0x10, |_| 99), 0);
    assert_eq!(dispatch_code(3, |a| a + 1), 4);
}
