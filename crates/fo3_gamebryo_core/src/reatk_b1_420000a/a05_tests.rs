//! a05 テスト期待値（本体実装前にトレースだけから記述）。
use super::*;
use std::cell::RefCell;

#[test]
fn cell_by_pos_type_gate() {
    // 型 2,3,4 は 0、5,6 はセル、その他は 0。
    assert_eq!(cell_by_pos(None, 0.0, 0.0, &mut |_, _| Some((44, 2))), 0);
    assert_eq!(cell_by_pos(None, 0.0, 0.0, &mut |_, _| Some((44, 5))), 44);
    assert_eq!(cell_by_pos(None, 0.0, 0.0, &mut |_, _| Some((44, 1))), 0);
    assert_eq!(cell_by_pos(None, 0.0, 0.0, &mut |_, _| None), 0);
    assert_eq!(cell_by_pos(Some(9), 0.0, 0.0, &mut |_, _| None), 9);
}

#[test]
fn consume_entries_moves_next() {
    // node0(name a, next 1), node1(name b, next None) を消費する。
    let mut arena = vec![
        EntryNode { name: Some("a".to_string()), next: Some(1) },
        EntryNode { name: Some("b".to_string()), next: None },
    ];
    let log = RefCell::new(Vec::new());
    consume_entries(&mut arena, 0, None, &mut |p| log.borrow_mut().push(format!("call:{p}")), &mut |e| log.borrow_mut().push(format!("ev:{e}")));
    assert_eq!(*log.borrow(), vec!["call:a", "ev:free-name", "ev:destroy-next", "ev:free-next", "call:b", "ev:free-name"]);
    assert_eq!(arena[0].name, None);
}

#[test]
fn lod_levels() {
    let mut cache = LodCache { cell: 999, value: 0 };
    // 中央セル: dx=dy=0 → dist=10 → lod は switch 外 (20→1)。
    let v = lod_level(&mut cache, 1, false, (0, 0), None, (0, 0), 10);
    assert_eq!(v, 1);
    // キャッシュヒット。
    assert_eq!(lod_level(&mut cache, 1, false, (0, 0), None, (0, 0), 10), 1);
    // 遠方: dx=3 → dist=40 → lod=40 → 3。
    let v2 = lod_level(&mut cache, 2, false, (3, 0), None, (0, 0), 10);
    assert_eq!(v2, 3);
}

#[test]
fn purge_elems_counts() {
    let mut elems = vec![10u32, 20, 30];
    let log = RefCell::new(Vec::new());
    let n = purge_elems(&mut elems, 3, false, 0, &mut |e| e != 20, &mut |e| log.borrow_mut().push(e));
    assert_eq!(n, 1);
    assert_eq!(elems, vec![10, 0, 30]);
    // フラグ+対象一致は保護される。
    let mut elems2 = vec![10u32];
    let n2 = purge_elems(&mut elems2, 1, true, 10, &mut |_| false, &mut |_| {});
    assert_eq!(n2, 0);
    assert_eq!(elems2, vec![10]);
}

#[test]
fn get_entry_bounds() {
    assert_eq!(get_entry(&[5, 6], 2, 1), 6);
    assert_eq!(get_entry(&[5, 6], 2, 2), 0);
    assert_eq!(get_entry(&[5, 6], 1, 1), 0);
}

#[test]
fn verify_cells_search() {
    // ワールドなしは false。
    assert!(!verify_cells(false, 0, 0, 2, &[9], 1, &mut |_, _| None, &mut |_, _| 9));
    // スロットのセルが配列にあれば true。
    assert!(verify_cells(true, 0, 0, 1, &[9], 1, &mut |_, _| Some(Some(9)), &mut |_, _| 9));
    // スロットが空でワールドからも得られなければ false。
    assert!(!verify_cells(true, 0, 0, 1, &[9], 1, &mut |_, _| Some(None), &mut |_, _| 0));
}

#[test]
fn refresh_items_calls_twice_lookup() {
    let log = RefCell::new(Vec::new());
    refresh_items(1, &mut |_, _| Some(50), &mut |_| Some((60, Some(70))), &mut |_| Some(1), &mut |i| log.borrow_mut().push(i));
    assert_eq!(*log.borrow(), vec![60]);
}

#[test]
fn queued_load_flow() {
    let log = RefCell::new(Vec::new());
    queued_load(7, 50, 2, &mut |_| 0, &mut |m, o| {
        log.borrow_mut().push(format!("create{m}:{o}"));
        60
    }, &mut |o, r| log.borrow_mut().push(format!("load{o}:{r}")), &mut |r, b| log.borrow_mut().push(format!("proc{r}:{b}")), &mut |m, b| log.borrow_mut().push(format!("gcreate{m}:{b}")), &mut |m, b, o| log.borrow_mut().push(format!("queue{m}:{b}:{o}")), &mut || log.borrow_mut().push("fin".to_string()));
    assert_eq!(*log.borrow(), vec!["create50:7", "load7:60", "proc60:2", "gcreate50:2", "queue50:2:7", "fin"]);
}
