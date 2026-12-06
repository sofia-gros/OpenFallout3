//! m10 のテスト。期待値は実装前に原典トレースだけから書いた。
use crate::reatk_b1_420000::m10::*;

#[test]
fn run_with_current_trace() {
    let mut ev: Vec<(&str, u32)> = Vec::new();
    let o = CurrentOwner { f18: 1, f28: 10, f34: 20, f40: 30, f44: 40 };
    let ok = run_with_current(&o, &mut |kind, v| ev.push((kind, v)), &mut || true, &mut |_| 777);
    assert!(ok);
    assert_eq!(
        ev,
        vec![("ctx", 1), ("set_current", 10), ("set_current_arg", 20), ("bind", 777), ("forward", 40), ("set_current", 0)]
    );
    // ensure が偽なら何もしない
    let mut ev2: Vec<(&str, u32)> = Vec::new();
    let ok2 = run_with_current(&o, &mut |kind, v| ev2.push((kind, v)), &mut || false, &mut |_| panic!("no value"));
    assert!(!ok2);
    assert_eq!(ev2, vec![("ctx", 1)]);
    // f34 が 0 なら current 設定はしない
    let mut ev3: Vec<(&str, u32)> = Vec::new();
    let o3 = CurrentOwner { f34: 0, ..o };
    let ok3 = run_with_current(&o3, &mut |kind, v| ev3.push((kind, v)), &mut || true, &mut |_| panic!("no value"));
    assert!(ok3);
    assert_eq!(ev3, vec![("ctx", 1)]);
}

#[test]
fn run_binds_when_no_flag_trace() {
    let mut ev: Vec<(&str, u32)> = Vec::new();
    let o = BindOwner { tag: 9, f34: 0, pa: 1, pb: 2, pref: 10, pref_value: 555 };
    run_binds_when_no_flag(&o, &mut |kind, v| ev.push((kind, v)));
    assert_eq!(ev, vec![("scope", 9), ("bind", 555), ("forward", 2)]);
    let o2 = BindOwner { f34: 1, ..o };
    let mut ev2: Vec<(&str, u32)> = Vec::new();
    run_binds_when_no_flag(&o2, &mut |kind, v| ev2.push((kind, v)));
    assert_eq!(ev2, vec![("scope", 9)]);
}

#[test]
fn get_or_create_task_traces() {
    // 見つかった + a4 あり: 複写タスクを作って init→v28
    let mut tasks: Vec<CreatedTask> = Vec::new();
    let mut ev: Vec<(&str, u32)> = Vec::new();
    let out = get_or_create_task(100, 3, 4, 5, 6, true, false, &mut tasks, &mut |_| 9, &mut |kind, v| ev.push((kind, v)));
    assert_eq!(out, 1);
    assert_eq!(ev, vec![("inc", 9), ("new_found", 3), ("init", 4), ("v28", 1)]);
    // 見つかった + a4 なし: out は 0
    let mut ev2: Vec<(&str, u32)> = Vec::new();
    let out2 = get_or_create_task(100, 3, 0, 5, 6, false, false, &mut tasks, &mut |_| 9, &mut |kind, v| ev2.push((kind, v)));
    assert_eq!(out2, 0);
    assert!(ev2.is_empty());
    // 見つからない: 新規作成し init→フラグ→v20
    let mut ev3: Vec<(&str, u32)> = Vec::new();
    let out3 = get_or_create_task(100, 3, 4, 5, 6, true, true, &mut tasks, &mut |_| 0, &mut |kind, v| ev3.push((kind, v)));
    assert_ne!(out3, 0);
    assert_eq!(tasks[(out3 - 1) as usize].flags3c, 0x20);
    assert_eq!(ev3, vec![("new_key", 3), ("init", 4), ("v20", out3)]);
    // a8 が偽ならフラグは消える
    let mut ev4: Vec<(&str, u32)> = Vec::new();
    let out4 = get_or_create_task(100, 3, 4, 5, 6, true, false, &mut tasks, &mut |_| 0, &mut |kind, v| ev4.push((kind, v)));
    assert_eq!(tasks[(out4 - 1) as usize].flags3c, 0);
}

#[test]
fn get_or_create_entry_traces() {
    let mut entries: Vec<CreatedTask> = Vec::new();
    let mut ev: Vec<(&str, u32)> = Vec::new();
    // 見つかった + a3 あり
    let out = get_or_create_entry("nm", 2, 3, 4, true, true, false, &mut entries, &mut |_| 8, &mut |kind, v| ev.push((kind, v)));
    assert_eq!(out, 1);
    assert_eq!(ev, vec![("inc", 8), ("new_found", 2), ("init", 3), ("init28", 1)]);
    // 見つからない: フラグ→init→init20 の順
    let mut ev2: Vec<(&str, u32)> = Vec::new();
    let out2 = get_or_create_entry("nm", 2, 3, 4, true, false, true, &mut entries, &mut |_| 0, &mut |kind, v| ev2.push((kind, v)));
    assert_eq!(entries[(out2 - 1) as usize].flags3c, 0x20);
    assert_eq!(ev2, vec![("new_name", 2), ("init", 3), ("init20", out2)]);
    // 見つかった + a3 なし: out は 0（Clear）
    let mut ev3: Vec<(&str, u32)> = Vec::new();
    let out3 = get_or_create_entry("nm", 2, 0, 4, true, false, false, &mut entries, &mut |_| 8, &mut |kind, v| ev3.push((kind, v)));
    assert_eq!(out3, 0);
    assert!(ev3.is_empty());
}

#[test]
fn get_or_create_obj_traces() {
    let mut objs: Vec<CreatedTask> = Vec::new();
    let mut ev: Vec<(&str, u32)> = Vec::new();
    // 見つからない: フラグ→init→vf30(a2) の順
    let out = get_or_create_obj(100, 22, 3, 4, 5, true, false, true, &mut objs, &mut |_| 0, &mut |kind, v| ev.push((kind, v)));
    assert_eq!(objs[(out - 1) as usize].flags3c, 0x20);
    assert_eq!(ev, vec![("new_name", 3), ("init", 4), ("vf30", 22)]);
    // 見つかった + a4 あり
    let mut ev2: Vec<(&str, u32)> = Vec::new();
    let out2 = get_or_create_obj(100, 22, 3, 4, 5, true, true, false, &mut objs, &mut |_| 7, &mut |kind, v| ev2.push((kind, v)));
    assert_eq!(out2, 2);
    assert_eq!(ev2, vec![("inc", 7), ("new_found", 3), ("init", 4), ("v28", 2)]);
}

#[test]
fn create_task_simple_trace() {
    let mut ev: Vec<(&str, u32)> = Vec::new();
    let out = create_task_simple(1, 2, 4, 5, 6, &mut |kind, v| ev.push((kind, v)), &mut |_, _, _, _| 42);
    assert_eq!(out, 42);
    assert_eq!(ev, vec![("init", 5), ("v20", 42)]);
}

#[test]
fn find_or_create_bool_trace() {
    let mut tasks: Vec<CreatedTask> = Vec::new();
    let mut ev: Vec<(&str, u32)> = Vec::new();
    // 見つかった + a3 あり → true
    assert!(find_or_create_bool(1, 2, 3, &mut tasks, &mut |_| 9, &mut |kind, v| ev.push((kind, v))));
    assert_eq!(ev, vec![("new_found", 2), ("init", 3), ("v28", 1)]);
    // 見つかった + a3 なし → false
    let mut ev2: Vec<(&str, u32)> = Vec::new();
    assert!(!find_or_create_bool(1, 2, 0, &mut tasks, &mut |_| 9, &mut |kind, v| ev2.push((kind, v))));
    assert!(ev2.is_empty());
    // 見つからない → 作って true
    let mut ev3: Vec<(&str, u32)> = Vec::new();
    assert!(find_or_create_bool(1, 2, 3, &mut tasks, &mut |_| 0, &mut |kind, v| ev3.push((kind, v))));
    assert_eq!(ev3, vec![("new_key", 2), ("init", 3), ("v20", 2)]);
}

#[test]
fn create_queued_head_trace() {
    let mut ev: Vec<(&str, u32)> = Vec::new();
    let out = create_queued_head(10, 20, 30, &mut |kind, v| ev.push((kind, v)), &mut |_, _| 5);
    assert_eq!(out, 5);
    assert_eq!(ev, vec![("setup", 30), ("queue", 5)]);
}

#[test]
fn add_task_to_table_trace() {
    let mut ev: Vec<(&str, u32)> = Vec::new();
    let r = add_task_to_table(1, 2, 3, 4, &mut |kind, v| ev.push((kind, v)), &mut |_, _, _, _| 7, &mut |_, _| true);
    assert_eq!(r, 0);
    assert_eq!(ev, vec![("v8", 7)]);
    let mut ev2: Vec<(&str, u32)> = Vec::new();
    let r2 = add_task_to_table(1, 2, 3, 4, &mut |kind, v| ev2.push((kind, v)), &mut |_, _, _, _| 7, &mut |_, _| false);
    assert_eq!(r2, 0);
    assert!(ev2.is_empty());
}

#[test]
fn find_and_dispatch_trace() {
    let mut ev: Vec<(&str, u32)> = Vec::new();
    find_and_dispatch(5, &mut |kind, v| ev.push((kind, v)), &mut |_| Some(9));
    assert_eq!(ev, vec![("dispatch", 9)]);
    let mut ev2: Vec<(&str, u32)> = Vec::new();
    find_and_dispatch(5, &mut |kind, v| ev2.push((kind, v)), &mut |_| None);
    assert!(ev2.is_empty());
}
