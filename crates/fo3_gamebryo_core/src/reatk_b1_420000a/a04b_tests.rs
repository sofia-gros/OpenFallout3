//! a04 テスト期待値（本体実装前にトレースだけから記述）。
use super::*;
use std::cell::RefCell;

#[test]
fn load_files_branches() {
    let log = RefCell::new(Vec::new());
    let files: Vec<Option<&str>> = vec![Some("a.txt"), None, Some("b.txt")];
    load_files(
        &files,
        Some(&[10, 20, 30]),
        1,
        2,
        Some("dir/"),
        &mut |f, v| log.borrow_mut().push(format!("cb60:{f}:{v}")),
        &mut |f| log.borrow_mut().push(format!("cac0:{f}")),
    );
    assert_eq!(*log.borrow(), vec!["cb60:dir/a.txt:10", "cb60:dir/b.txt:30"]);
    log.borrow_mut().clear();
    load_files(&files, None, 1, 2, None, &mut |f, v| log.borrow_mut().push(format!("cb60:{f}:{v}")), &mut |f| log.borrow_mut().push(format!("cac0:{f}")));
    assert_eq!(*log.borrow(), vec!["cac0:a.txt", "cac0:b.txt"]);
}

#[test]
fn name_transform_and_lookup() {
    let log = RefCell::new(Vec::new());
    name_transform(
        "Ab",
        9,
        &mut |c| (c as u8 + 1) as char,
        &mut || 40,
        &mut |_, buf, arg| {
            log.borrow_mut().push(format!("{buf}:{arg}"));
            60
        },
        &mut |ctx, r| log.borrow_mut().push(format!("fin{ctx}:{r}")),
    );
    assert_eq!(*log.borrow(), vec!["Bc:9", "fin40:60"]);
}

#[test]
fn land_height_type_switch() {
    let mut out = 0.0f32;
    assert!(land_height([0.0, 0.0, 0.0], &mut out, 3.5, &mut |_, _| Some(2), &mut |_, _| true));
    assert_eq!(out, 3.5);
    assert!(!land_height([0.0, 0.0, 0.0], &mut out, 3.5, &mut |_, _| Some(1), &mut |_, _| true));
    assert!(land_height([0.0, 0.0, 0.0], &mut out, 3.5, &mut |_, _| Some(6), &mut |_, _| true));
}

#[test]
fn sort_two_lists_bubble() {
    let cmp = &mut |a: &str, b: &str| a.cmp(b) as i32 * 1;
    let mut l1 = vec![Some("b".to_string()), Some("a".to_string())];
    let mut l2 = vec![Some("d".to_string()), Some("c".to_string()), None];
    sort_two_lists(&mut l2, &mut l1, &mut |a, b| if a < b { -1 } else if a > b { 1 } else { 0 });
    let _ = cmp;
    assert_eq!(l1[0].as_deref(), Some("a"));
    assert_eq!(l2[0].as_deref(), Some("c"));
    assert_eq!(l2[2], None);
}

#[test]
fn tls_bool_call_releases_arg() {
    let log = RefCell::new(Vec::new());
    let r = tls_bool_call(
        &mut || 0,
        &mut || 30,
        &mut |_, a, _| a == 1,
        1,
        77,
        &mut |p| {
            log.borrow_mut().push(p);
            false
        },
        &mut |p| log.borrow_mut().push(p + 1000),
    );
    assert!(r);
    assert_eq!(*log.borrow(), vec![77]);
}

#[test]
fn outdoor_refresh_marks_type6() {
    let log = RefCell::new(Vec::new());
    outdoor_refresh(2, &mut |x, y| if x == 1 && y == 0 { 50 } else { 0 }, &mut |_| 6, &mut |c| log.borrow_mut().push(c), &mut || log.borrow_mut().push(999));
    assert_eq!(*log.borrow(), vec![50, 999]);
}

#[test]
fn cell_action_cached_or_scan() {
    let log = RefCell::new(Vec::new());
    let r = cell_action(Some(1), Some(60), 2, &mut |_, _| 70, &mut |c, _| {
        log.borrow_mut().push(c);
        true
    });
    assert_eq!(r, 1);
    assert_eq!(*log.borrow(), vec![60]);
    log.borrow_mut().clear();
    let r2 = cell_action(Some(1), None, 2, &mut |_, _| 70, &mut |c, _| {
        log.borrow_mut().push(c);
        c == 70
    });
    assert_eq!(r2, 1);
    assert_eq!(log.borrow().len(), 4);
    assert_eq!(cell_action(None, None, 2, &mut |_, _| 70, &mut |_, _| true), 0);
}

#[test]
fn cached_land_data_bug_trace() {
    // キャッシュ判定は blockX の二重比較（blockY は比較されない）トレース。
    let mut cache = LandCache { data: 0, block_x: 999, block_y: 999 };
    let log = RefCell::new(Vec::new());
    let d = cached_land_data([0.0, 0.0, 0.0], &mut cache, &mut |_, _| Some(1), &mut |_| {
        log.borrow_mut().push("land");
        88
    });
    assert_eq!(d, 88);
    assert_eq!(cache.data, 88);
    // 同じ blockX で blockY が違ってもキャッシュが返る（原典の比較式どおり）。
    let d2 = cached_land_data([0.0, 500.0, 0.0], &mut cache, &mut |_, _| Some(1), &mut |_| 99);
    assert_eq!(d2, 88);
}
