//! m09 のテスト。期待値は実装前に原典トレースだけから書いた。
use crate::reatk_b1_420000::m09::*;

#[test]
fn maybe_destroy_trace() {
    // 合計が 0 でなければ即戻る
    let mut o = DestroyOwner { unk2c: 0 };
    let mut ev: Vec<(&str, i32)> = Vec::new();
    maybe_destroy(&mut o, ObjP { f04: 1, f08: 0 }, 5, None, &mut |kind, v| ev.push((kind, v)));
    assert!(ev.is_empty());
    // 大域ビットが立っていれば unk2c=1
    let mut o2 = DestroyOwner { unk2c: 0 };
    maybe_destroy(&mut o2, ObjP { f04: 0, f08: 0 }, 5, Some(1), &mut |kind, v| ev.push((kind, v)));
    assert_eq!(o2.unk2c, 1);
    assert!(ev.is_empty());
    // 通常: v14 → 破棄 → 解放
    let mut o3 = DestroyOwner { unk2c: 0 };
    let mut ev3: Vec<(&str, i32)> = Vec::new();
    maybe_destroy(&mut o3, ObjP { f04: 0, f08: 0 }, 5, Some(0), &mut |kind, v| ev3.push((kind, v)));
    assert_eq!(ev3, vec![("v14", 5), ("destroy", 0), ("dealloc", 0)]);
}

#[test]
fn filter_list_trace() {
    // ノード 1,2,3 の鎖。entries に 2 だけが残る → 1,3 は破棄され、2 が残る
    let mut nodes = vec![
        FilterNode { item: 10, next: 2 },
        FilterNode { item: 20, next: 3 },
        FilterNode { item: 30, next: 0 },
    ];
    let mut o = FilterOwner { head: 1, count: 3 };
    let mut ev: Vec<(&str, u32)> = Vec::new();
    filter_list(&mut o, &mut nodes, &[2, 0, 0, 0, 0, 0, 0, 0, 0], &mut |kind, v| ev.push((kind, v)));
    assert_eq!(o.head, 2);
    assert_eq!(o.count, 1);
    assert_eq!(ev, vec![("v24", 10), ("delete", 1), ("v24", 30), ("delete", 3)]);
    // 全部残る場合は逆順になる
    let mut nodes2 = vec![
        FilterNode { item: 10, next: 2 },
        FilterNode { item: 20, next: 3 },
        FilterNode { item: 30, next: 0 },
    ];
    let mut o2 = FilterOwner { head: 1, count: 3 };
    filter_list(&mut o2, &mut nodes2, &[1, 2, 3], &mut |_, _| panic!("no discard"));
    assert_eq!(o2.count, 3);
    assert_eq!(o2.head, 3);
    assert_eq!(nodes2[2].next, 2);
    assert_eq!(nodes2[1].next, 1);
    assert_eq!(nodes2[0].next, 0);
}

#[test]
fn write_value_trace() {
    let mut ev: Vec<i32> = Vec::new();
    write_value(41, &mut |a| a + 1, &mut |v| ev.push(v));
    assert_eq!(ev, vec![42]);
}

#[test]
fn reload_owner_trace() {
    let mut o = ReloadOwner { refr: 55 };
    let mut ev: Vec<(&str, i32)> = Vec::new();
    reload_owner(&mut o, 1, 2, 3, 4, &mut |kind, a, b, c, d| ev.push((kind, a + b + c + d)));
    // m_pRef は 0 にされた直後に old を読むため DecRefCount は起きない
    assert_eq!(o.refr, 0);
    assert_eq!(ev, vec![("guard", 0), ("load", 10)]);
}

#[test]
fn task_update_math_trace() {
    // keys の r が小さいので z 由来に切り替わる経路
    let mut o = TaskUpdate { f18: 1, f28: 2, f30: 3, f38: 4, f3c: 2 };
    let mut ev: Vec<(&str, f32)> = Vec::new();
    task_update(
        &mut o,
        TaskGlobals { shift_base: 1, factor1: 2.0, factor2: 3.0 },
        0.25,
        &mut |kind, v| ev.push((kind, v)),
        &mut |_| 9,
        &mut |_| Some(9),
        &mut |_| Some(0.0005),
        &mut |_| 100.0,
        &mut |_| false,
    );
    // inc（f3c&2）、r = 100*0.5 = 50、a = (1<<12)*0.5 - (50+2048) = 2048-2098 = -50
    // t = 2*50 = 100、t < a は偽なので v = a = -50、b = -50*3 = -150
    // has が偽なので register も呼ばれる
    assert_eq!(
        ev,
        vec![("scope", 0.0), ("inc", 0.0), ("apply1_b", -150.0), ("apply1_v", -50.0), ("apply2", 4.0), ("register", 0.0), ("v28", 0.0)]
    );
    // f3c&8 があると内側全体を飛ばす
    let mut o2 = TaskUpdate { f18: 1, f28: 2, f30: 3, f38: 4, f3c: 8 };
    let mut ev2: Vec<(&str, f32)> = Vec::new();
    task_update(&mut o2, TaskGlobals { shift_base: 1, factor1: 2.0, factor2: 3.0 }, 0.25, &mut |kind, v| ev2.push((kind, v)), &mut |_| panic!("no inner"), &mut |_| panic!("no ctrl"), &mut |_| panic!("no keys"), &mut |_| panic!("no z"), &mut |_| panic!("no has"));
    assert_eq!(ev2, vec![("scope", 0.0), ("v28", 0.0)]);
}

#[test]
fn dispatch_first_trace() {
    let mut second = crate::reatk_b1_420000::m07::CountedNotify { count: 0, state: 4, expected: 1, target: 8 };
    let mut calls: Vec<u32> = Vec::new();
    let mut notified: Vec<u32> = Vec::new();
    dispatch_first(5, 66, Some(&mut second), Some(true), &mut |v| calls.push(v), &mut |t| notified.push(t));
    assert_eq!(calls, vec![66]);
    assert_eq!(notified, vec![8]);
    // state が 6 なら何もしない
    let mut calls2: Vec<u32> = Vec::new();
    dispatch_first(6, 66, None, None, &mut |v| calls2.push(v), &mut |_| panic!("no notify"));
    assert!(calls2.is_empty());
}

#[test]
fn value_ctor_traces() {
    let mut ev: Vec<i32> = Vec::new();
    let x = ValueCtor::new(10, 20, 0xDB7DFC, &mut |v| ev.push(v));
    assert_eq!(ev, vec![20]);
    assert_eq!(x.value28, 10);
    assert_eq!(x.value2c, 0);
    assert_eq!(x.value38, 0);
    assert_eq!(x.vtable_tag, 0xDB7DFC);
    let y = ValueCtor2::new(10, 20, &mut |_| {});
    assert_eq!(y.value28, 10);
    assert_eq!(y.value2c, 0);
    assert_eq!(y.table_tag, 0xDB7E8C);
    assert_eq!(y.field_40, 0);
    assert_eq!(y.field_44, 0);
}

#[test]
fn call_v15_trace() {
    let mut calls = 0;
    call_v15(&mut || calls += 1);
    assert_eq!(calls, 1);
}

#[test]
fn ensure_ref_trace() {
    // ref があり v10 が真 → apply(6)、v34 も呼ばれる
    let mut ev: Vec<(&str, u32)> = Vec::new();
    ensure_ref(
        "name",
        &mut |kind, v| ev.push((kind, v)),
        &mut |_| "path".to_string(),
        &mut |_| 1,
        &mut |_| 2,
        &mut |_| 3,
        &mut |_| 4,
        &mut |_| true,
    );
    assert_eq!(ev, vec![("apply", 6), ("v34", 4)]);
    // ref が無ければ holder 経路、v34 は呼ばれない
    let mut ev2: Vec<(&str, u32)> = Vec::new();
    ensure_ref(
        "name",
        &mut |kind, v| ev2.push((kind, v)),
        &mut |_| "path".to_string(),
        &mut |_| 1,
        &mut |_| 2,
        &mut |_| 3,
        &mut |_| 0,
        &mut |_| panic!("no v10"),
    );
    assert_eq!(ev2, vec![("holder", 3), ("holder_init", 3)]);
    // entry が無ければ何もしない
    let mut ev3: Vec<(&str, u32)> = Vec::new();
    ensure_ref(
        "name",
        &mut |kind, v| ev3.push((kind, v)),
        &mut |_| "path".to_string(),
        &mut |_| 0,
        &mut |_| panic!("no source"),
        &mut |_| panic!("no create"),
        &mut |_| panic!("no v0c"),
        &mut |_| panic!("no v10"),
    );
    assert!(ev3.is_empty());
}
