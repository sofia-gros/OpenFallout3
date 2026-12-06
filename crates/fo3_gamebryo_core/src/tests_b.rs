use crate::band_b::*;
use std::cell::RefCell;

type Log = RefCell<Vec<String>>;
fn push(log: &Log, s: String) {
    log.borrow_mut().push(s);
}

#[test]
fn resize_semantics() {
    let log = Log::new(vec![]);
    let mut alloc = |n: u32| push(&log, format!("alloc{n}"));
    let mut free = || push(&log, "free".into());
    let mut grow = |n: u32, k: u32| push(&log, format!("grow{n},{k}"));
    let mut a = DynArray::default();
    a.resize(3, &mut alloc, &mut free, &mut grow);
    assert_eq!((a.size, a.capacity, a.present), (3, 3, true));
    let mut b = DynArray { present: true, size: 10, capacity: 10 };
    b.resize(2, &mut alloc, &mut free, &mut grow);
    assert_eq!((b.size, b.capacity), (2, 2));
    let mut c = DynArray { present: true, size: 10, capacity: 10 };
    c.resize(5, &mut alloc, &mut free, &mut grow);
    assert_eq!((c.size, c.capacity), (5, 10));
    let mut d = DynArray { present: true, size: 4, capacity: 4 };
    d.resize(0, &mut alloc, &mut free, &mut grow);
    assert_eq!((d.size, d.capacity, d.present), (0, 0, false));
    assert_eq!(
        *log.borrow(),
        vec!["alloc3".to_string(), "grow2,2".to_string(), "free".to_string()]
    );
}

#[test]
fn covered_move_read_order() {
    let log = Log::new(vec![]);
    let mut obj = StreamObject::default();
    let mut base = || push(&log, "base".into());
    let mut write = |name: &str, size: u32, off: u32| push(&log, format!("w:{name}:{size}@{off}"));
    let counts = RefCell::new(vec![2u32, 1]);
    let mut read_count = || counts.borrow_mut().remove(0);
    let mut alloc = |name: &str, n: u32| push(&log, format!("alloc:{name}:{n}"));
    let mut free = |name: &str| push(&log, format!("free:{name}"));
    let mut grow = |name: &str, n: u32, k: u32| push(&log, format!("grow:{name}:{n},{k}"));
    read_covered_move(&mut obj, &mut base, &mut write, &mut read_count, &mut alloc, &mut free, &mut grow);
    let expected: Vec<String> = [
        "base", "w:field_b0:4@0", "w:field_b4:4@0", "w:field_b8:4@0", "w:field_bc:4@0", "w:field_c0:4@0",
        "w:field_c4:4@0", "w:point_c8:12@0", "w:point_d4:12@0", "w:flag_e0:1@0", "alloc:indices:2",
        "w:index_elem:4@0", "w:index_elem:4@4", "alloc:points:1", "w:point_elem:12@0",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    assert_eq!(*log.borrow(), expected);
}

#[allow(clippy::too_many_arguments)]
fn run_load(
    log: &Log,
    version_value: u32,
    counts_in: &[u32],
) -> LoadOwner {
    let mut owner = LoadOwner::default();
    let counts = RefCell::new(counts_in.to_vec());
    let mut read_bytes = |_: &str, _: u32| ();
    let mut read_count = || counts.borrow_mut().remove(0);
    let mut read_word = |name: &str| {
        push(log, format!("word:{name}"));
        0u32
    };
    let mut read_flag = || {
        push(log, "flag".into());
        true
    };
    let mut version = || version_value;
    let mut r48 = |n: u32| push(log, format!("r48:{n}"));
    let mut e48 = |i: u32| push(log, format!("e48:{i}"));
    let mut r60 = |n: u32| push(log, format!("r60:{n}"));
    let mut e60 = |i: u32| push(log, format!("e60:{i}"));
    let mut tnew = || push(log, "temp_new".into());
    let mut talloc = |n: u32| push(log, format!("talloc:{n}"));
    let mut tfree = || push(log, "tfree".into());
    let mut tgrow = |n: u32, k: u32| push(log, format!("tgrow:{n},{k}"));
    let mut rnode = |i: u32| push(log, format!("node:{i}"));
    let mut palloc = |n: u32| push(log, format!("palloc:{n}"));
    let mut pfree = || push(log, "pfree".into());
    let mut pgrow = |n: u32, k: u32| push(log, format!("pgrow:{n},{k}"));
    let mut rptr = |i: u32| push(log, format!("ptr:{i}"));
    let mut tdrop = || push(log, "temp_drop".into());
    load_avoid_data(
        &mut owner, &mut read_bytes, &mut read_count, &mut read_word, &mut read_flag, &mut version, &mut r48,
        &mut e48, &mut r60, &mut e60, &mut tnew, &mut talloc, &mut tfree, &mut tgrow, &mut rnode, &mut palloc,
        &mut pfree, &mut pgrow, &mut rptr, &mut tdrop,
    );
    owner
}

#[test]
fn load_old_version_skips_pointers() {
    let log = Log::new(vec![]);
    run_load(&log, 0x11, &[1, 0, 3]);
    let l = log.borrow();
    assert!(l.contains(&"e48:0".to_string()));
    assert!(l.contains(&"node:2".to_string()));
    assert!(!l.iter().any(|s| s.starts_with("ptr:")));
    assert_eq!(l.last().unwrap(), "temp_drop");
}

#[test]
fn load_new_version_reads_pointers() {
    let log = Log::new(vec![]);
    run_load(&log, 0x12, &[0, 0, 0, 2]);
    let l = log.borrow();
    assert!(l.contains(&"ptr:0".to_string()) && l.contains(&"ptr:1".to_string()));
    assert_eq!(l.last().unwrap(), "temp_drop");
}

#[allow(clippy::too_many_arguments)]
fn run_menu(
    log: &Log,
    ui: Option<UiState>,
    enabled: bool,
    alternate: bool,
    handled: bool,
    current: bool,
) {
    let mut menu = |id: i32| {
        push(log, format!("menu{id}"));
        if id == 0x3ff {
            current
        } else {
            true
        }
    };
    let mut toggle = |id: i32, arg: i32| {
        push(log, format!("toggle{id},{arg}"));
        handled
    };
    let mut reset_view = |id: i32| push(log, format!("resetview{id}"));
    let mut reset = |id: i32, a: i32, b: i32| push(log, format!("reset{id},{a},{b}"));
    let mut after_first = || push(log, "after_first".into());
    let mut after_third = || push(log, "after_third".into());
    let mut create_current = || {
        push(log, "create_current".into());
        true
    };
    let mut root_set = |id: i32, v: f32, b: bool| push(log, format!("root{id},{v},{b}"));
    let mut activate = |id: i32| push(log, format!("activate{id}"));
    let mut refresh = || push(log, "refresh".into());
    let mut wake = || push(log, "wake".into());
    let mut mode = |v: i32| push(log, format!("mode{v}"));
    let mut close = |v: i32| push(log, format!("close{v}"));
    menu_toggle(
        ui, enabled, alternate, 2.5, current, &mut menu, &mut toggle, &mut reset_view, &mut reset,
        &mut after_first, &mut after_third, &mut create_current, &mut root_set, &mut activate, &mut refresh,
        &mut wake, &mut mode, &mut close,
    );
}

#[test]
fn menu_open_sequence() {
    let log = Log::new(vec![]);
    run_menu(&log, Some(UiState { active: true, overlay: true }), true, false, false, true);
    let expected: Vec<String> = [
        "menu1003", "menu1002", "menu1035", "menu1023", "toggle1023,0", "resetview1003", "after_first",
        "resetview1035", "after_third", "resetview1002", "root6001,2.5,true", "activate1023", "refresh",
        "wake", "mode3", "close0",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    assert_eq!(*log.borrow(), expected);
}

#[test]
fn menu_close_sequence() {
    let log = Log::new(vec![]);
    run_menu(&log, Some(UiState { active: true, overlay: false }), false, true, true, true);
    let expected: Vec<String> = [
        "menu1003", "menu1002", "menu1035", "menu1023", "toggle1023,11", "resetview1023", "reset1023,0,0",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    assert_eq!(*log.borrow(), expected);
}

#[test]
fn menu_inactive_noop() {
    let log = Log::new(vec![]);
    run_menu(&log, Some(UiState { active: false, overlay: false }), true, false, false, true);
    run_menu(&log, None, true, false, false, true);
    assert!(log.borrow().is_empty());
}
