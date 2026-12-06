//! m05 のテスト。期待値は実装前に原典トレースだけから書いた。
use crate::reatk_b1_420000::m05::*;

#[test]
fn field_or_null_slot_traces() {
    let mut slot = 123;
    assert_eq!(field_or_null_slot(1000, &mut slot, 0x116d104), 1004);
    assert_eq!(slot, 123);
    assert_eq!(field_or_null_slot(0, &mut slot, 0x116d104), 0x116d104);
    assert_eq!(slot, 0);
}

#[test]
fn call_member_slot_traces() {
    let mut seen: Vec<u32> = Vec::new();
    call_member_slot(0, &mut |p| seen.push(p));
    call_member_slot(0x5000, &mut |p| seen.push(p));
    assert_eq!(seen, vec![0, 0x500C]);
}

#[test]
fn call_field_callable_trace() {
    let mut calls = 0;
    call_field_callable(&mut || calls += 1);
    assert_eq!(calls, 1);
}

#[test]
fn dispatch_local_traces() {
    let data = DispatchData { inner: 1, f04: 10, f08: 20, f0c: 30, f10: 40, f14: 50, f18: 60 };
    let inners = vec![DispatchInner { f0c: 777 }];
    // オブジェクトが作れなければ即戻る
    let mut processed = 0;
    dispatch_with_local(&data, &inners, &mut |_| 0, &mut |_| processed += 1, &mut |_, _, _, _, _, _, _| panic!("no process"), &mut |_, _| panic!("no vf"));
    assert_eq!(processed, 0);
    // 正常系: ローカルが inner の値で初期化され、引数順どおり処理へ渡り、vf が呼ばれる
    let mut args: Vec<i32> = Vec::new();
    let mut vf: Vec<(u32, i32)> = Vec::new();
    dispatch_with_local(
        &data,
        &inners,
        &mut |flag| {
            assert_eq!(flag, 1);
            88
        },
        &mut |_| {},
        &mut |a, b, c, local, d, e, f| {
            args = vec![a, b, c, d, e, f];
            assert_eq!(local.f00, 0);
            assert_eq!(local.f04, 88);
            assert_eq!(local.f08, 777);
        },
        &mut |obj, flag| vf.push((obj, flag)),
    );
    assert_eq!(args, vec![10, 20, 30, 50, 60, 40]);
    assert_eq!(vf, vec![(88, 1)]);
}

struct MockSeams {
    p2_result: i32,
    p1_result: i32,
    cast1: u32,
    cast2: u32,
    inner_obj: u32,
    inner_field: u8,
    inner_value: i32,
    combined: i32,
    calls: Vec<&'static str>,
}
impl DispatchSeams for MockSeams {
    fn param2_result(&mut self) -> i32 {
        self.calls.push("p2_result");
        self.p2_result
    }
    fn param1_paren_result(&mut self) -> i32 {
        self.calls.push("p1_result");
        self.p1_result
    }
    fn cast_first(&mut self, _p1: u32) -> u32 {
        self.calls.push("cast1");
        self.cast1
    }
    fn cast_second(&mut self, _p1: u32, _off: u32) -> u32 {
        self.calls.push("cast2");
        self.cast2
    }
    fn param2_inner(&mut self) -> u32 {
        self.calls.push("p2_inner");
        self.inner_obj
    }
    fn obj_field04(&mut self, _obj: u32) -> u8 {
        self.inner_field
    }
    fn obj_value(&mut self, _obj: u32) -> i32 {
        self.calls.push("obj_value");
        self.inner_value
    }
    fn second_combine(&mut self, _second: u32, value: i32) -> i32 {
        self.calls.push("combine");
        assert_eq!(value, self.inner_value);
        self.combined
    }
}

#[test]
fn dispatch_value_branches() {
    // param2 の対象一致が最優先
    let mut m = MockSeams { p2_result: 11, p1_result: 22, cast1: 1, cast2: 2, inner_obj: 3, inner_field: b'*', inner_value: 44, combined: 55, calls: Vec::new() };
    let p1 = Param1View { id: 100, field04: b'(' };
    let p2 = Param2View { field1c: 100 };
    assert_eq!(dispatch_value(Some(&p1), Some(&p2), &mut m), 11);
    assert_eq!(m.calls, vec!["p2_result"]);
    // param1 の '(' 分岐
    let mut m2 = MockSeams { p2_result: 11, p1_result: 22, cast1: 1, cast2: 2, inner_obj: 3, inner_field: b'*', inner_value: 44, combined: 55, calls: Vec::new() };
    let p2b = Param2View { field1c: 999 };
    assert_eq!(dispatch_value(Some(&p1), Some(&p2b), &mut m2), 22);
    assert_eq!(m2.calls, vec!["p1_result"]);
    // 変換 1 が成功すればそのまま
    let mut m3 = MockSeams { p2_result: 11, p1_result: 22, cast1: 314, cast2: 2, inner_obj: 3, inner_field: b'*', inner_value: 44, combined: 55, calls: Vec::new() };
    let p1c = Param1View { id: 100, field04: 0 };
    assert_eq!(dispatch_value(Some(&p1c), None, &mut m3), 314);
    assert_eq!(m3.calls, vec!["cast1"]);
    // 変換 1 が 0 で変換 2 が成功: param2 内部の '*' オブジェクトの値で結合
    let mut m4 = MockSeams { p2_result: 11, p1_result: 22, cast1: 0, cast2: 2, inner_obj: 3, inner_field: b'*', inner_value: 44, combined: 55, calls: Vec::new() };
    assert_eq!(dispatch_value(Some(&p1c), Some(&p2b), &mut m4), 55);
    assert_eq!(m4.calls, vec!["cast1", "cast2", "p2_inner", "obj_value", "combine"]);
    // '*' でなければ値は 0 で結合される
    let mut m5 = MockSeams { p2_result: 11, p1_result: 22, cast1: 0, cast2: 2, inner_obj: 3, inner_field: b'x', inner_value: 44, combined: 66, calls: Vec::new() };
    m5.inner_value = 0;
    assert_eq!(dispatch_value(Some(&p1c), Some(&p2b), &mut m5), 66);
}

#[test]
fn global_target_value_trace() {
    assert_eq!(global_target_value(30, 12), 42);
}

#[test]
fn check_positive_field_traces() {
    assert_eq!(check_positive_field(None), 0);
    assert_eq!(check_positive_field(Some(&FieldA0 { field_a0: 0 })), 0);
    assert_eq!(check_positive_field(Some(&FieldA0 { field_a0: -3 })), 0);
    assert_eq!(check_positive_field(Some(&FieldA0 { field_a0: 5 })), 1);
}

#[test]
fn hash_ctor_trace() {
    // sum = fnv(b, 0x10000) + (初期ワード & (0xffffffffff00ffffu64 as i64))
    let x = HashWord::new(0x41, 0xDB78B0, 0x1122334455667788, &mut |v, seed| {
        assert_eq!(v, 0x41);
        assert_eq!(seed, 0x10000);
        0x1000
    });
    assert_eq!(x.vtable_tag, 0xDB78B0);
    assert_eq!(x.word, 0x1000 + (0x1122334455667788i64 & (0xffffffffff00ffffu64 as i64)));
}

#[test]
fn query_target_trace() {
    assert!(!query_target(None, &mut || panic!("no query")));
    assert!(query_target(Some(9), &mut || true));
    assert!(!query_target(Some(9), &mut || false));
}

#[test]
fn named_ref_ctor_trace() {
    let mut allocs: Vec<usize> = Vec::new();
    let e = NamedRefEntry::new("hello", 42, &mut |n| allocs.push(n));
    assert_eq!(allocs, vec![6]); // strlen + 1
    assert_eq!(e.name, "hello");
    assert_eq!(e.refr, 42);
    assert_eq!(e.field_04, 0);
    assert_eq!(e.field_08, 0);
}
