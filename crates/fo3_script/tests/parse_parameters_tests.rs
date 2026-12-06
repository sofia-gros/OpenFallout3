//! トレースだけから書いた期待値テスト。
//! 根拠: 正典本体 (f3_decomp f3blk_00500000_o2.cpp の当該関数定義) の
//! 計算トレースと、バイナリ実測のパラメータ型テーブル。

use fo3_script::parse_parameters::*;
use std::collections::HashMap;

#[derive(Default)]
struct FakeScript {
    compiled: bool,
    refs: HashMap<i16, ReferencedObject>,
    number_result: Option<f64>,
    number_calls: Vec<bool>,
    error_reports: Vec<u32>,
}

impl ScriptAccess for FakeScript {
    fn is_compiled(&self) -> bool {
        self.compiled
    }
    fn resolve_reference(&self, index: i16, _locals: &ScriptLocals) -> Option<&ReferencedObject> {
        self.refs.get(&index)
    }
    fn extract_number(
        &mut self,
        _data: &[u8],
        _offset: &mut u32,
        _ctx: &CallContext,
        evaluate: bool,
    ) -> Option<f64> {
        self.number_calls.push(evaluate);
        self.number_result
    }
    fn report_unimplemented_param_type(&mut self, type_code: u32) {
        self.error_reports.push(type_code);
    }
}

fn ctx() -> CallContext {
    CallContext { reference_handle: 0, container_handle: 0 }
}

fn locals() -> ScriptLocals {
    ScriptLocals
}

fn form(form_type: u8, is_reference_form: bool, handle: usize) -> ScriptForm {
    ScriptForm {
        handle,
        form_type,
        is_reference_form,
        spell_cast: None,
        magic_cast: None,
        effect_cast: None,
        book_enchantment: None,
    }
}

fn data_with_count(count: i16, rest: &[u8]) -> Vec<u8> {
    let mut v = count.to_le_bytes().to_vec();
    v.extend_from_slice(rest);
    v
}

#[test]
fn null_parameters_returns_false() {
    let mut s = FakeScript::default();
    let mut off = 0u32;
    let mut outs: Vec<ParamOutput> = Vec::new();
    assert!(!parse_parameters(None, &[], &mut off, &mut s, &locals(), &ctx(), &mut outs));
}

#[test]
fn zero_count_returns_true_and_advances_two() {
    let mut s = FakeScript { compiled: true, ..Default::default() };
    let data = data_with_count(0, &[]);
    let mut off = 0u32;
    let mut outs: Vec<ParamOutput> = Vec::new();
    let params = [ParamDef { type_code: 5 }];
    assert!(parse_parameters(Some(&params), &data, &mut off, &mut s, &locals(), &ctx(), &mut outs));
    assert_eq!(off, 2);
}

#[test]
fn text_type0_compiled_copies_and_terminates() {
    let mut s = FakeScript { compiled: true, ..Default::default() };
    // count=1, length=3, "abc"
    let mut rest = 3i16.to_le_bytes().to_vec();
    rest.extend_from_slice(b"abc");
    let data = data_with_count(1, &rest);
    let mut buf = [0u8; 8];
    let mut off = 0u32;
    let params = [ParamDef { type_code: 0 }];
    let ok = {
        let mut outs = vec![ParamOutput::Text(&mut buf)];
        parse_parameters(Some(&params), &data, &mut off, &mut s, &locals(), &ctx(), &mut outs)
    };
    assert!(ok);
    assert_eq!(&buf[..4], b"abc\0");
    assert_eq!(off, 7);
}

#[test]
fn uncompiled_nonref_params_consume_no_outputs_but_advance() {
    let mut s = FakeScript { compiled: false, ..Default::default() };
    // count=2: type0 text len 2 "hi", then type5 short -7
    let mut rest = 2i16.to_le_bytes().to_vec();
    rest.extend_from_slice(b"hi");
    rest.extend_from_slice(&(-7i16).to_le_bytes());
    let data = data_with_count(2, &rest);
    let mut int_out: i32 = 999;
    let mut off = 0u32;
    let params = [ParamDef { type_code: 0 }, ParamDef { type_code: 5 }];
    let ok = {
        let mut outs = vec![ParamOutput::Int(&mut int_out)];
        parse_parameters(Some(&params), &data, &mut off, &mut s, &locals(), &ctx(), &mut outs)
    };
    assert!(ok);
    // 未コンパイル時はどの引数も出力へ書かない (正典トレース)
    assert_eq!(int_out, 999);
    assert_eq!(off, 2 + 2 + 2 + 2);
}

#[test]
fn int_type1_truncates_number_toward_zero() {
    for (value, expected) in [(42.9f64, 42i32), (-3.7, -3)] {
        let mut s = FakeScript { compiled: true, number_result: Some(value), ..Default::default() };
        let data = data_with_count(1, &[]);
        let mut int_out: i32 = 0;
        let mut off = 0u32;
        let params = [ParamDef { type_code: 1 }];
        let ok = {
            let mut outs = vec![ParamOutput::Int(&mut int_out)];
            parse_parameters(Some(&params), &data, &mut off, &mut s, &locals(), &ctx(), &mut outs)
        };
        assert!(ok);
        assert_eq!(int_out, expected);
        assert_eq!(s.number_calls, vec![true]); // evaluate=true で呼ばれる
    }
}

#[test]
fn float_type2_writes_float() {
    let mut s = FakeScript { compiled: true, number_result: Some(1.5), ..Default::default() };
    let data = data_with_count(1, &[]);
    let mut float_out: f32 = 0.0;
    let mut off = 0u32;
    let params = [ParamDef { type_code: 2 }];
    let ok = {
        let mut outs = vec![ParamOutput::Float(&mut float_out)];
        parse_parameters(Some(&params), &data, &mut off, &mut s, &locals(), &ctx(), &mut outs)
    };
    assert!(ok);
    assert_eq!(float_out, 1.5f32);
}

#[test]
fn number_failure_returns_false() {
    let mut s = FakeScript { compiled: true, number_result: None, ..Default::default() };
    let data = data_with_count(1, &[]);
    let mut int_out: i32 = 0;
    let mut off = 0u32;
    let params = [ParamDef { type_code: 23 }];
    let ok = {
        let mut outs = vec![ParamOutput::Int(&mut int_out)];
        parse_parameters(Some(&params), &data, &mut off, &mut s, &locals(), &ctx(), &mut outs)
    };
    assert!(!ok);
}

#[test]
fn byte_type8_reads_single_byte() {
    let mut s = FakeScript { compiled: true, ..Default::default() };
    let data = data_with_count(1, &[0xAB]);
    let mut byte_out: u8 = 0;
    let mut off = 0u32;
    let params = [ParamDef { type_code: 8 }];
    let ok = {
        let mut outs = vec![ParamOutput::Byte(&mut byte_out)];
        parse_parameters(Some(&params), &data, &mut off, &mut s, &locals(), &ctx(), &mut outs)
    };
    assert!(ok);
    assert_eq!(byte_out, 0xAB);
    assert_eq!(off, 3);
}

#[test]
fn short_type5_sign_extends() {
    let mut s = FakeScript { compiled: true, ..Default::default() };
    let data = data_with_count(1, &(-12345i16).to_le_bytes());
    let mut int_out: i32 = 0;
    let mut off = 0u32;
    let params = [ParamDef { type_code: 5 }];
    let ok = {
        let mut outs = vec![ParamOutput::Int(&mut int_out)];
        parse_parameters(Some(&params), &data, &mut off, &mut s, &locals(), &ctx(), &mut outs)
    };
    assert!(ok);
    assert_eq!(int_out, -12345);
    assert_eq!(off, 4);
}

#[test]
fn short_to_byte_type32_truncates() {
    let mut s = FakeScript { compiled: true, ..Default::default() };
    let data = data_with_count(1, &(0x1234i16).to_le_bytes());
    let mut byte_out: u8 = 0;
    let mut off = 0u32;
    let params = [ParamDef { type_code: 32 }];
    let ok = {
        let mut outs = vec![ParamOutput::Byte(&mut byte_out)];
        parse_parameters(Some(&params), &data, &mut off, &mut s, &locals(), &ctx(), &mut outs)
    };
    assert!(ok);
    assert_eq!(byte_out, 0x34);
}

#[test]
fn unknown_nonref_type_returns_false() {
    let mut s = FakeScript { compiled: true, ..Default::default() };
    let data = data_with_count(1, &[0, 0]);
    let mut off = 0u32;
    let mut outs: Vec<ParamOutput> = Vec::new();
    let params = [ParamDef { type_code: 22 }]; // テーブル上 非参照・本体にケース無し
    assert!(!parse_parameters(Some(&params), &data, &mut off, &mut s, &locals(), &ctx(), &mut outs));
}

fn ref_data(marker: u8, index: i16) -> Vec<u8> {
    let mut rest = vec![marker];
    rest.extend_from_slice(&index.to_le_bytes());
    data_with_count(1, &rest)
}

fn run_ref(type_code: u32, f: ScriptForm, compiled: bool) -> (bool, Option<usize>, FakeScript) {
    let mut s = FakeScript { compiled, ..Default::default() };
    s.refs.insert(1, ReferencedObject { form: Some(f) });
    let data = ref_data(b'r', 1);
    let mut form_out: Option<usize> = Some(usize::MAX);
    let mut off = 0u32;
    let params = [ParamDef { type_code }];
    let ok = {
        let mut outs = vec![ParamOutput::Form(&mut form_out)];
        parse_parameters(Some(&params), &data, &mut off, &mut s, &locals(), &ctx(), &mut outs)
    };
    // Some(usize::MAX) のままなら「出力に触れていない」、None なら「0 が書かれた」
    (ok, form_out, s)
}

#[test]
fn ref_type15_accepts_form_type12_only() {
    let (ok, out, _) = run_ref(15, form(12, false, 77), true);
    assert!(ok);
    assert_eq!(out, Some(77));
    let (ok, _, _) = run_ref(15, form(13, false, 77), true);
    assert!(!ok);
}

#[test]
fn ref_wrong_marker_returns_false() {
    let mut s = FakeScript { compiled: true, ..Default::default() };
    s.refs.insert(1, ReferencedObject { form: Some(form(12, false, 1)) });
    let data = ref_data(b'x', 1);
    let mut form_out: Option<usize> = None;
    let mut off = 0u32;
    let params = [ParamDef { type_code: 15 }];
    let ok = {
        let mut outs = vec![ParamOutput::Form(&mut form_out)];
        parse_parameters(Some(&params), &data, &mut off, &mut s, &locals(), &ctx(), &mut outs)
    };
    assert!(!ok);
}

#[test]
fn ref_requires_compiled_script() {
    let (ok, _, _) = run_ref(15, form(12, false, 77), false);
    assert!(!ok);
}

#[test]
fn ref_type3_predicate_and_reference_gate() {
    // 型24 は述語集合内。参照フォームなら受理
    let (ok, out, _) = run_ref(3, form(24, true, 55), true);
    assert!(ok);
    assert_eq!(out, Some(55));
    // 参照フォームでなければ出力は 0 に書かれて失敗
    let (ok, out, _) = run_ref(3, form(24, false, 55), true);
    assert!(!ok);
    assert_eq!(out, None);
    // 型10 は述語集合外 → 出力に触れず失敗
    let (ok, out, _) = run_ref(3, form(10, true, 55), true);
    assert!(!ok);
    assert_eq!(out, Some(usize::MAX));
}

#[test]
fn ref_type50_accepts_predicate_or_85() {
    assert!(run_ref(50, form(85, false, 9), true).0);
    assert!(run_ref(50, form(24, false, 9), true).0);
    assert!(!run_ref(50, form(10, false, 9), true).0);
}

#[test]
fn ref_type46_reports_unimplemented() {
    let (ok, _, s) = run_ref(46, form(12, false, 9), true);
    assert!(!ok);
    assert_eq!(s.error_reports, vec![46]);
}

#[test]
fn ref_type7_spell_cast_and_book_fallback() {
    // キャスト成功
    let mut f = form(30, false, 42);
    f.spell_cast = Some(4242);
    let (ok, out, _) = run_ref(7, f, true);
    assert!(ok);
    assert_eq!(out, Some(4242));
    // 本 (型25) ＋付与あり → 本自身が出力され受理
    let mut f = form(25, false, 43);
    f.book_enchantment = Some(7);
    let (ok, out, _) = run_ref(7, f, true);
    assert!(ok);
    assert_eq!(out, Some(43));
    // 本だが付与なし → 出力は本だが失敗
    let f = form(25, false, 44);
    let (ok, out, _) = run_ref(7, f, true);
    assert!(!ok);
    assert_eq!(out, Some(44));
    // それ以外 → 出力 0 で失敗
    let (ok, out, _) = run_ref(7, form(30, false, 45), true);
    assert!(!ok);
    assert_eq!(out, None);
}

#[test]
fn ref_type61_accepts_any_form() {
    assert!(run_ref(61, form(99, false, 3), true).0);
}

#[test]
fn ref_type4_accepts_58_to_64() {
    assert!(run_ref(4, form(60, false, 3), true).0);
    assert!(!run_ref(4, form(57, false, 3), true).0);
}

#[test]
fn ref_missing_object_returns_false() {
    let mut s = FakeScript { compiled: true, ..Default::default() };
    s.refs.insert(1, ReferencedObject { form: None });
    let data = ref_data(b'r', 1);
    let mut form_out: Option<usize> = None;
    let mut off = 0u32;
    let params = [ParamDef { type_code: 15 }];
    let ok = {
        let mut outs = vec![ParamOutput::Form(&mut form_out)];
        parse_parameters(Some(&params), &data, &mut off, &mut s, &locals(), &ctx(), &mut outs)
    };
    assert!(!ok);
}

#[test]
fn mixed_sequence_consumes_outputs_in_order() {
    let mut s = FakeScript { compiled: true, ..Default::default() };
    s.refs.insert(1, ReferencedObject { form: Some(form(12, false, 88)) });
    // count=2: type5 short 300, then 'r' + index 1 (type15)
    let mut rest = 300i16.to_le_bytes().to_vec();
    rest.push(b'r');
    rest.extend_from_slice(&1i16.to_le_bytes());
    let data = data_with_count(2, &rest);
    let mut int_out: i32 = 0;
    let mut form_out: Option<usize> = None;
    let mut off = 0u32;
    let params = [ParamDef { type_code: 5 }, ParamDef { type_code: 15 }];
    let ok = {
        let mut outs = vec![ParamOutput::Int(&mut int_out), ParamOutput::Form(&mut form_out)];
        parse_parameters(Some(&params), &data, &mut off, &mut s, &locals(), &ctx(), &mut outs)
    };
    assert!(ok);
    assert_eq!(int_out, 300);
    assert_eq!(form_out, Some(88));
    assert_eq!(off, 2 + 2 + 1 + 2);
}

#[test]
fn type_table_matches_binary_measurement() {
    assert!(param_type_is_reference(46));
    assert!(param_type_is_reference(61));
    assert!(param_type_is_reference(3));
    assert!(!param_type_is_reference(0));
    assert!(!param_type_is_reference(22));
    assert!(!param_type_is_reference(8));
}
