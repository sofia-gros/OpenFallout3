//! m07 のテスト。期待値は実装前に原典トレースだけから書いた。
use crate::reatk_b1_420000::m07::*;

#[test]
fn obj_init_trace() {
    let mut events: Vec<(&str, u32)> = Vec::new();
    let mut o = ObjInit::default();
    obj_init(&mut o, 42, 777, 0xDB7B54, &mut |kind, v| events.push((kind, v)));
    assert_eq!(o.item, 42);
    assert_eq!(o.value34, 0);
    assert_eq!(o.value38, 0);
    assert!(!o.flag);
    assert_eq!(o.field_0c, 5);
    // item は 0 に初期化された直後なので old は 0、減算は起きず加算だけ起きる
    assert_eq!(events, vec![("set_from", 777), ("inc", 42)]);
    // replacement が 0 なら加算も起きない
    let mut events2: Vec<(&str, u32)> = Vec::new();
    let mut o2 = ObjInit::default();
    obj_init(&mut o2, 0, 777, 0xDB7B54, &mut |kind, v| events2.push((kind, v)));
    assert_eq!(events2, vec![("set_from", 777)]);
    assert_eq!(o2.item, 0);
}

#[test]
fn storage_check_25ec0() {
    // フラグ 4 が無ければ基本処理だけ
    let mut ev: Vec<&str> = Vec::new();
    let o = StorageOwner { storage: 0, field_0c: 0, flags: 0 };
    storage_check_flagged(&o, &mut |s| ev.push(s), &mut |_| panic!("no empty check"));
    assert_eq!(ev, vec!["base"]);
    // フラグ 4 あり・ストレージ空・field_0c=0 → slot44
    let mut ev2: Vec<&str> = Vec::new();
    let o2 = StorageOwner { storage: 9, field_0c: 0, flags: 4 };
    storage_check_flagged(&o2, &mut |s| ev2.push(s), &mut |_| true);
    assert_eq!(ev2, vec!["slot44"]);
    // 空でないなら何もしない
    let mut ev3: Vec<&str> = Vec::new();
    storage_check_flagged(&o2, &mut |s| ev3.push(s), &mut |_| false);
    assert!(ev3.is_empty());
    // ストレージ自体が無い場合は空扱いで field_0c!=0 → base
    let mut ev4: Vec<&str> = Vec::new();
    let o4 = StorageOwner { storage: 0, field_0c: 3, flags: 4 };
    storage_check_flagged(&o4, &mut |s| ev4.push(s), &mut |_| panic!("storage is null"));
    assert_eq!(ev4, vec!["base"]);
}

#[test]
fn storage_check_26440() {
    let mut ev: Vec<&str> = Vec::new();
    let o = StorageOwner { storage: 0, field_0c: 0, flags: 0 };
    storage_check_plain(&o, &mut |s| ev.push(s), &mut |_| panic!("no check"));
    assert_eq!(ev, vec!["slot44"]);
}

#[test]
fn tls_lookup_trace() {
    let mut events: Vec<(&str, i32, i32)> = Vec::new();
    tls_lookup(10, 20, &mut |kind, a, b| {
        events.push((kind, a, b));
        if kind == "query" {
            77
        } else {
            0
        }
    });
    assert_eq!(events, vec![("guard_enter", 0, 0), ("query", 10, 20), ("apply", 10, 77), ("guard_exit", 0, 0)]);
}

#[test]
fn pair_ctor_trace() {
    let mut events: Vec<(&str, i32)> = Vec::new();
    let x = PairCtor::new(111, 222, &mut |kind, v| events.push((kind, v)));
    assert_eq!(x.base_arg, 222);
    assert!(x.vt_registered);
    assert_eq!(events, vec![("set_arg", 111), ("reset", 0)]);
}

#[test]
fn string_holder_ctor_trace() {
    let mut events: Vec<(&str, u32)> = Vec::new();
    let x = StringHolderCtor::new(0x9000, 33, &mut |kind, v| events.push((kind, v)));
    assert_eq!(x.base_arg, 33);
    assert_eq!(x.field_30, 0x9000);
    assert_eq!(x.field_34, 0);
    assert_eq!(x.field_0c, 5);
    // old は 0 初期化直後なので解放は無く、+0xC ずらした取得だけが起きる
    assert_eq!(events, vec![("acquire", 0x900C)]);
}

#[test]
fn resolve_if_invalid_trace() {
    let mut o = ValidatedRef { ptr: 50, id28: 7, flags: 0 };
    let mut events: Vec<(&str, u32)> = Vec::new();
    resolve_if_invalid(&mut o, &mut |kind, v| events.push((kind, v)), &mut |_, _| false, &mut |_, _| 999);
    assert_eq!(o.ptr, 999);
    assert_eq!(events, vec![("set", 999), ("v28", 0)]);
    // フラグ 1 があると検証自体をしない
    let mut o2 = ValidatedRef { ptr: 50, id28: 7, flags: 1 };
    let mut events2: Vec<(&str, u32)> = Vec::new();
    resolve_if_invalid(&mut o2, &mut |kind, v| events2.push((kind, v)), &mut |_, _| panic!("no check"), &mut |_, _| panic!("no resolve"));
    assert_eq!(events2, vec![("v28", 0)]);
    assert_eq!(o2.ptr, 50);
}

#[test]
fn counted_notify_trace() {
    let mut o = CountedNotify { count: 0, state: 4, expected: 2, target: 8 };
    let mut notified: Vec<u32> = Vec::new();
    counted_notify(&mut o, Some(true), &mut |t| notified.push(t));
    assert_eq!(o.count, 1);
    assert!(notified.is_empty()); // expected と一致しない
    counted_notify(&mut o, Some(true), &mut |t| notified.push(t));
    assert_eq!(notified, vec![8]);
    // state が 4 未満なら数えるだけ
    let mut o2 = CountedNotify { count: 0, state: 3, expected: 1, target: 8 };
    counted_notify(&mut o2, None, &mut |t| notified.push(t));
    assert_eq!(o2.count, 1);
    assert_eq!(notified, vec![8]);
}

#[test]
fn forward_with_byte_trace() {
    let mut got: Vec<(u32, u8)> = Vec::new();
    let mut finished = 0;
    forward_with_byte(1234, 0xAB, &mut |d, b| got.push((d, b)), &mut || finished += 1);
    assert_eq!(got, vec![(1234, 0xAB)]);
    assert_eq!(finished, 1);
}

#[test]
fn fetch_pair_trace() {
    let mut events: Vec<&str> = Vec::new();
    let mut o = PairOwner { source: 5, source_type: 7, first: 0, second: 0 };
    fetch_pair(&mut o, &mut |kind, a, b| {
        events.push(kind);
        if kind == "get_pair" {
            *a = 101;
            *b = 102;
        }
    });
    assert_eq!(o.first, 101);
    assert_eq!(o.second, 102);
    assert_eq!(events, vec!["pre", "guard_enter", "get_pair", "process", "post", "guard_exit"]);
    // 種別が 7 でなければ process は無い
    let mut events2: Vec<&str> = Vec::new();
    let mut o2 = PairOwner { source: 5, source_type: 6, first: 0, second: 0 };
    fetch_pair(&mut o2, &mut |kind, a, b| {
        events2.push(kind);
        if kind == "get_pair" {
            *a = 1;
            *b = 2;
        }
    });
    assert_eq!(events2, vec!["pre", "guard_enter", "get_pair", "post", "guard_exit"]);
}

#[test]
fn bind_reference_trace() {
    let mut refs = vec![RefObj::default(), RefObj::default(), RefObj::default()];
    let mut events: Vec<(&str, u32, u32)> = Vec::new();
    // reference=3（プレイヤーではない）、first=1, second=2
    bind_reference(&mut refs, 1, 2, 3, 400, 400, 999, &mut |kind, a, b| events.push((kind, a, b)));
    assert_eq!(
        events,
        vec![("context_enter", 0x37, 0), ("receive", 3, 400), ("notify", 1, 400), ("notify", 2, 400)]
    );
    // owner は second → first の順に設定される（観測は最終状態のみ）
    assert_eq!(refs[0].owner, 3);
    assert_eq!(refs[1].owner, 3);
    // プレイヤー本人なら notify は無い
    let mut refs2 = vec![RefObj::default(), RefObj::default()];
    let mut events2: Vec<(&str, u32, u32)> = Vec::new();
    bind_reference(&mut refs2, 1, 0, 999, 400, 400, 999, &mut |kind, a, b| events2.push((kind, a, b)));
    assert_eq!(events2, vec![("context_enter", 0x37, 0), ("receive", 999, 400)]);
    assert_eq!(refs2[0].owner, 999);
}

#[test]
fn format_name_trace() {
    let mut got: Vec<(i32, i32, u32, String)> = Vec::new();
    let ok = format_name(1, 2, 0xDB7CC4, "door name", &mut |a, b, tag, text| got.push((a, b, tag, text.to_string())));
    assert!(ok);
    assert_eq!(got, vec![(1, 2, 0xDB7CC4, "door name".to_string())]);
}
