//! フィールドコピー、リセット列、コンストラクタ既定値の行群。
//!
//! 部分着地: 対象オブジェクト内部の呼び出しは名前つきシームとして
//! 残し、代入順序と条件分岐を中核として着地させる。

/// フィールドコピー対象の保持体。コピー対象フィールドを列挙する。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FieldBlock {
    /// フィールド群（トレースの代入順に並べた 17 個）。
    pub fields: [f32; 17],
    /// 追加フラグフィールド。
    pub extra_flag: bool,
}

impl FieldBlock {
    /// 同型ソースからコピーする。型変換に失敗したソース (None) では
    /// 何もしない。基底コピー → フィールド代入（トレース順）→
    /// サブオブジェクト初期化 → 条件つき通知、の順序を守る。
    pub fn copy_from(
        &mut self,
        source: Option<&FieldBlock>,
        mut base_copy: impl FnMut(),
        mut init_sub_object: impl FnMut(),
        flag14: impl Fn() -> bool,
        mut notify: impl FnMut(),
    ) {
        let Some(src) = source else {
            return;
        };
        base_copy();
        // 代入順: 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16 番フィールド。
        for i in 0..17 {
            self.fields[i] = src.fields[i];
        }
        init_sub_object();
        if !flag14() && !self.extra_flag {
            notify();
        }
    }
}

/// リセット列のシーム。
pub trait ResetSequence {
    /// 第 1 のリセット。
    fn reset_first(&mut self);
    /// 第 2 のリセット。
    fn reset_second(&mut self);
    /// 追加部があるかどうか。
    fn has_extra(&self) -> bool;
    /// 追加部のリセット。
    fn reset_extra(&mut self);
    /// 値 0 への参照を添えて格納する。
    fn store_zero(&mut self, index: i32, value: &i32);
}

/// リセット列を実行する。格納インデックスは 2, 3, 4 の順で、
/// 追加部がある場合のみ最後に 5 が入る。各格納の直前に値は 0 へ戻る。
pub fn run_reset_sequence(seq: &mut dyn ResetSequence) {
    seq.reset_first();
    let mut t = 0;
    seq.store_zero(2, &t);
    seq.reset_second();
    t = 0;
    seq.store_zero(3, &t);
    t = 0;
    seq.store_zero(4, &t);
    if seq.has_extra() {
        seq.reset_extra();
        t = 0;
        seq.store_zero(5, &t);
    }
}

/// コンストラクタの既定値保持体。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CtorDefaults {
    /// 真偽フィールド A。
    pub a: bool,
    /// 真偽フィールド B。
    pub b: bool,
    /// 真偽フィールド C。
    pub c: bool,
    /// 整数フィールド D。
    pub d: i32,
    /// 3 成分フィールド。
    pub vec3: [f32; 3],
    /// 整数フィールド E。
    pub e: i32,
}

impl Default for CtorDefaults {
    fn default() -> Self {
        CtorDefaults {
            a: false,
            b: false,
            c: false,
            d: 0,
            vec3: [0.0; 3],
            e: 0,
        }
    }
}

/// コンストラクタ内部初期化のシーム。
pub trait CtorSequence {
    /// オフセット 0x28 の部分へ引数 6 で初期化する。
    fn init_first_part(&mut self, n: i32);
    /// オフセット 0x58 の部分へ引数 4 で初期化する。
    fn init_second_part(&mut self, n: i32);
    /// 基底部の初期化。
    fn init_base(&mut self);
}

/// 既定値で初期化し、部分初期化 (6 → 4) と基底初期化を順に行う。
pub fn construct_with_defaults(seq: &mut dyn CtorSequence) -> CtorDefaults {
    let mut value = CtorDefaults::default();
    seq.init_first_part(6);
    value.vec3 = [0.0, 0.0, 0.0];
    value.e = 0;
    seq.init_second_part(4);
    seq.init_base();
    value
}


#[cfg(test)]
mod tests {
    use super::*;

    struct Seq { log: Vec<String>, extra: bool }
    impl ResetSequence for Seq {
        fn reset_first(&mut self) { self.log.push("r1".into()); }
        fn reset_second(&mut self) { self.log.push("r2".into()); }
        fn has_extra(&self) -> bool { self.extra }
        fn reset_extra(&mut self) { self.log.push("rx".into()); }
        fn store_zero(&mut self, index: i32, value: &i32) { self.log.push(format!("s{index}={value}")); }
    }

    #[test]
    fn reset_sequence_order_with_extra() {
        let mut seq = Seq { log: Vec::new(), extra: true };
        run_reset_sequence(&mut seq);
        assert_eq!(seq.log, vec!["r1","s2=0","r2","s3=0","s4=0","rx","s5=0"]);
    }

    #[test]
    fn copy_from_none_source_does_nothing() {
        let mut block = FieldBlock::default();
        block.copy_from(None, || panic!(), || panic!(), || panic!(), || panic!());
        assert_eq!(block.fields, [0.0; 17]);
    }

    struct CtorLog { log: Vec<i32> }
    impl CtorSequence for CtorLog {
        fn init_first_part(&mut self, n: i32) { self.log.push(n); }
        fn init_second_part(&mut self, n: i32) { self.log.push(n); }
        fn init_base(&mut self) { self.log.push(0); }
    }

    #[test]
    fn ctor_defaults_and_part_order() {
        let mut log = CtorLog { log: Vec::new() };
        let value = construct_with_defaults(&mut log);
        assert_eq!(log.log, vec![6, 4, 0]);
        assert_eq!((value.a, value.d, value.vec3), (false, 0, [0.0; 3]));
    }
}
