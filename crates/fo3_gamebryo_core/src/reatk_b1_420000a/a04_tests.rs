//! a04 テスト期待値（本体実装前にトレースだけから記述）。
use super::*;
use std::cell::RefCell;

#[test]
fn exterior_cell_paths() {
    let log = RefCell::new(Vec::new());
    // ワールド指定なし+自身にも無ければ 0。
    assert_eq!(exterior_cell(None, None, 0, 0, true, false, &mut |_, _| 5, &mut |_, _, _| 6, &mut |a, b| log.borrow_mut().push((a, b))), 0);
    // 範囲外はログを出して 0。
    assert_eq!(exterior_cell(Some(9), None, 0x8000, 0, true, false, &mut |_, _| 5, &mut |_, _, _| 6, &mut |a, b| log.borrow_mut().push((a, b))), 0);
    assert_eq!(*log.borrow(), vec![(-0x8000, 0x7fff)]);
    // 既存セルがあればそれ。
    assert_eq!(exterior_cell(Some(9), None, 1, 2, true, false, &mut |_, _| 5, &mut |_, _, _| 6, &mut |_, _| {}), 5);
    // 無くて生成可なら生成、不可なら 0。
    assert_eq!(exterior_cell(Some(9), None, 1, 2, true, false, &mut |_, _| 0, &mut |_, _, _| 6, &mut |_, _| {}), 6);
    assert_eq!(exterior_cell(Some(9), None, 1, 2, false, false, &mut |_, _| 0, &mut |_, _, _| 6, &mut |_, _| {}), 0);
    assert_eq!(exterior_cell(Some(9), None, 1, 2, true, true, &mut |_, _| 0, &mut |_, _, _| 6, &mut |_, _| {}), 0);
}

#[test]
fn attach_all_sets_flag_and_calls_slot() {
    let mut slots = [0u32; 20];
    let log = RefCell::new(Vec::new());
    let mut flags = 0u8;
    attach_all(
        &mut slots,
        &mut flags,
        0x2_0000,
        &mut |i| i == 3,
        &mut |i| (100 + i) as u32,
        &mut |item, b, s| {
            log.borrow_mut().push(format!("create{item}:{b}:{s}"));
            item
        },
        &mut |item, b| log.borrow_mut().push(format!("notify{item}:{b}")),
        &mut || log.borrow_mut().push("slot".to_string()),
    );
    assert_eq!(slots[3], 103);
    assert_eq!(flags, 1);
    assert_eq!(*log.borrow(), vec!["create103:2:3", "notify103:2", "slot"]);
}

#[test]
fn queued_process_scope_and_count() {
    let log = RefCell::new(Vec::new());
    queued_process(
        true,
        7,
        50,
        0x1_0000,
        &mut |m| {
            log.borrow_mut().push(format!("count{m}"));
            4
        },
        &mut |_| true,
        &mut |o, m, b, n| log.borrow_mut().push(format!("go{o}:{m}:{b}:{n}")),
    );
    assert_eq!(*log.borrow(), vec!["count50", "go7:50:1:6"]);
}

#[test]
fn activate_cells_selected_first() {
    let log = RefCell::new(Vec::new());
    activate_cells(Some(7), 2, &mut |_, _| 8, &mut |c| log.borrow_mut().push(c));
    assert_eq!(*log.borrow(), vec![7]);
    log.borrow_mut().clear();
    activate_cells(None, 2, &mut |x, y| if x == y { 8 } else { 0 }, &mut |c| log.borrow_mut().push(c));
    assert_eq!(*log.borrow(), vec![8, 8]);
}

#[test]
fn shutdown_sequence() {
    let mut st = ShutdownState { player: 1, refr: 9, flag: 0 };
    let log = RefCell::new(Vec::new());
    shutdown(&mut st, &mut || log.borrow_mut().push("v2"), &mut |_| {
        log.borrow_mut().push("dec");
        true
    }, &mut || log.borrow_mut().push("v1"));
    assert_eq!(*log.borrow(), vec!["v2", "dec", "v1"]);
    assert_eq!(st.refr, 0);
    assert_eq!(st.flag, 1);
    let mut st2 = ShutdownState { player: 0, refr: 9, flag: 0 };
    shutdown(&mut st2, &mut || log.borrow_mut().push("v2"), &mut |_| true, &mut || {});
    assert_eq!(st2.flag, 0);
}

#[test]
fn process_owner_resolves_first() {
    let log = RefCell::new(Vec::new());
    let mut child_count = 10i32;
    process_owner(true, 5, Some(&mut child_count), &mut || log.borrow_mut().push("resolve"), &mut || log.borrow_mut().push("mgr"));
    assert_eq!(*log.borrow(), vec!["resolve", "mgr"]);
    assert_eq!(child_count, 11);
    log.borrow_mut().clear();
    process_owner(true, 6, None, &mut || log.borrow_mut().push("resolve"), &mut || log.borrow_mut().push("mgr"));
    assert_eq!(*log.borrow(), vec!["resolve"]);
}

#[test]
fn mask_check_rec() {
    assert!(mask_check(Some(0b1010), 0b0010));
    assert!(!mask_check(Some(0b1010), 0b0100));
    assert!(!mask_check(None, 0b0010));
}

#[test]
fn stream_iter_processes_flagged() {
    let log = RefCell::new(Vec::new());
    stream_iter(
        &mut || 1,
        &mut |i| if i == 1 { 500 } else { 0 },
        &mut |_| 0x80u32,
        &mut |r| log.borrow_mut().push(r),
        &mut |i| if i == 1 { 2 } else { 0 },
    );
    // i=1: 結果 500 の +0x34 が 0x80 → bit7 が立ち処理。次は i=2 で結果 0。
    assert_eq!(*log.borrow(), vec![500]);
}

