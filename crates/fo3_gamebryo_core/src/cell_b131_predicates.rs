//! 小さな述語・取得メソッド群のモデル。
//!
//! 本モジュールは、素の所有者構造体に属する数命令だけの
//! 述語と取得処理を集めたものである。所有者ごとにフィールドが
//! 異なるため、所有者ごとに小さな構造体としてモデル化する。
//! 大域値や相手オブジェクトの問い合わせは名前つきシームで分離する。

/// 対象の種別だけを見る述語の所有者。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeTargetOwner {
    /// 対象の種別。対象が不在なら None。
    pub target_type: Option<u32>,
}

impl TypeTargetOwner {
    /// 対象が存在し、その種別が 0x27 のときだけ真。
    pub fn is_target_type_27(&self) -> bool {
        match self.target_type {
            Some(t) => t == 0x27,
            None => false,
        }
    }
}

/// 二つのバイトフィールドを見る述語の所有者。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TwoByteOwner {
    pub byte_ad: u8,
    pub byte_ab: u8,
}

impl TwoByteOwner {
    /// どちらかのバイトが非 0 なら真。評価は ad 側から。
    pub fn any_byte_nonzero(&self) -> bool {
        self.byte_ad != 0 || self.byte_ab != 0
    }
}

/// 種別範囲の述語の所有者。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeRangeOwner {
    pub form_type: u32,
}

impl TypeRangeOwner {
    /// 種別が符号なしで 61 以上 64 以下なら真。
    pub fn type_in_61_to_64(&self) -> bool {
        self.form_type >= 61 && self.form_type <= 64
    }
}

/// 対象の件数を見る所有者。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountTargetOwner {
    /// 対象の件数。対象が不在なら None。
    pub target_count: Option<i32>,
}

impl CountTargetOwner {
    /// 対象が存在し件数が正なら 1、そうでなければ 0。
    pub fn count_positive_as_int(&self) -> i32 {
        let mut result: i32 = 0;
        if let Some(count) = self.target_count {
            result = (count > 0) as i32;
        }
        result
    }
}

/// テキストと大きさを持つ所有者。
#[derive(Debug, Clone, PartialEq)]
pub struct TextSizeOwner {
    pub text: String,
    pub size: u32,
}

impl TextSizeOwner {
    /// 大きさが 0xffff のときはテキストのバイト長を返し、
    /// それ以外のときは大きさそのものを返す。
    pub fn effective_size(&self) -> u32 {
        if self.size == 0xffff {
            return self.text.len() as u32;
        }
        self.size
    }
}

/// 値があればそれを、無ければ代替値を返す取得。
/// 代替値は同定できない大域値のため引数で分離する。
pub fn value_or_fallback(value: Option<u32>, fallback: u32) -> u32 {
    match value {
        Some(v) => v,
        None => fallback,
    }
}

/// 子オブジェクトがあればその値を、無ければ代替定数を返す取得。
/// 代替定数は同定できない大域値のため引数で分離する。
pub fn child_value_or_fallback(child_value: Option<f32>, fallback: f32) -> f32 {
    match child_value {
        Some(v) => v,
        None => fallback,
    }
}

/// 整数化してから割る取得。除数は同定できない大域値のため
/// 引数で分離する。値はまず符号付き 32 ビットへ変換される。
pub fn int_divided_as_float(value: f32, divisor: f32) -> f32 {
    (value as i32) as f32 / divisor
}

/// 四つのフィールドを 0 にする所有者。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FourFieldOwner {
    pub first: u32,
    pub second: u32,
    pub third: u32,
    pub fourth: u32,
}

impl FourFieldOwner {
    /// 四つのフィールドを順に 0 にする。
    pub fn clear_four(&mut self) {
        self.first = 0;
        self.second = 0;
        self.third = 0;
        self.fourth = 0;
    }
}

/// 基底オフセット取得の結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OffsetResult {
    /// 基底に 0x1b0 を加えた位置。
    Offset(u32),
    /// 基底が無い場合の大域代替位置。
    Fallback,
}

/// 基底位置を持つ所有者。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseOffsetOwner {
    /// 基底位置。0 は不在として扱う。
    pub base: u32,
}

impl BaseOffsetOwner {
    /// 基底が非 0 なら基底 + 0x1b0、そうでなければ代替。
    pub fn offset_or_fallback(&self) -> OffsetResult {
        if self.base != 0 {
            return OffsetResult::Offset(self.base + 0x1b0);
        }
        OffsetResult::Fallback
    }
}

/// 設定ブロック取得の結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsResult {
    /// 所有者の設定ブロック。
    OwnerSettings,
    /// 既定の設定ブロック。
    DefaultSettings,
}

/// 設定の所有者への参照を持つ保持者。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsHolder {
    pub has_owner: bool,
}

impl SettingsHolder {
    /// 所有者がいればその設定、無ければ既定設定。
    pub fn settings(&self) -> SettingsResult {
        if self.has_owner {
            return SettingsResult::OwnerSettings;
        }
        SettingsResult::DefaultSettings
    }
}

/// 問い合わせ結果を反転する所有者のシーム。
pub trait QuerySeam {
    fn query(&mut self) -> bool;
}

/// 問い合わせが真なら偽、偽なら真を返す。
pub fn query_negated<S: QuerySeam>(seam: &mut S) -> bool {
    if seam.query() {
        false
    } else {
        true
    }
}

/// 対象へ問い合わせをそのまま転送するシーム。
pub trait TargetQuerySeam {
    fn target_query(&mut self) -> i32;
}

/// 対象の問い合わせ結果をそのまま返す。
pub fn target_query_forward<S: TargetQuerySeam>(seam: &mut S) -> i32 {
    seam.target_query()
}

/// 子の実数値を見る所有者のシーム。
pub trait SubValueSeam {
    fn sub_value(&mut self) -> f32;
}

/// 子の値が 0.0 より大きければ真。
pub fn sub_value_positive<S: SubValueSeam>(seam: &mut S) -> bool {
    if seam.sub_value() > 0.0 {
        return true;
    }
    false
}

/// ノード検査のシーム。結果は参照引数側へ書かれる。
pub trait NodeCheckSeam {
    fn check(&mut self, node: u32, result: &mut bool);
}

/// ノードが存在するときだけ検査し、結果を返す。
/// 検査結果の初期値は偽で、ノード不在なら検査は呼ばれない。
pub fn node_check<S: NodeCheckSeam>(seam: &mut S, node: Option<u32>) -> bool {
    let mut result = false;
    if let Some(n) = node {
        seam.check(n, &mut result);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type27_predicate() {
        assert!(!TypeTargetOwner { target_type: None }.is_target_type_27());
        assert!(TypeTargetOwner { target_type: Some(0x27) }.is_target_type_27());
        assert!(!TypeTargetOwner { target_type: Some(0x26) }.is_target_type_27());
    }

    #[test]
    fn two_byte_predicate() {
        assert!(!TwoByteOwner { byte_ad: 0, byte_ab: 0 }.any_byte_nonzero());
        assert!(TwoByteOwner { byte_ad: 1, byte_ab: 0 }.any_byte_nonzero());
        assert!(TwoByteOwner { byte_ad: 0, byte_ab: 2 }.any_byte_nonzero());
    }

    #[test]
    fn type_range_predicate() {
        assert!(!TypeRangeOwner { form_type: 60 }.type_in_61_to_64());
        assert!(TypeRangeOwner { form_type: 61 }.type_in_61_to_64());
        assert!(TypeRangeOwner { form_type: 64 }.type_in_61_to_64());
        assert!(!TypeRangeOwner { form_type: 65 }.type_in_61_to_64());
    }

    #[test]
    fn count_positive() {
        assert_eq!(CountTargetOwner { target_count: None }.count_positive_as_int(), 0);
        assert_eq!(CountTargetOwner { target_count: Some(3) }.count_positive_as_int(), 1);
        assert_eq!(CountTargetOwner { target_count: Some(0) }.count_positive_as_int(), 0);
        assert_eq!(CountTargetOwner { target_count: Some(-2) }.count_positive_as_int(), 0);
    }

    #[test]
    fn effective_size() {
        let o = TextSizeOwner { text: "abcd".to_string(), size: 7 };
        assert_eq!(o.effective_size(), 7);
        let o2 = TextSizeOwner { text: "abcd".to_string(), size: 0xffff };
        assert_eq!(o2.effective_size(), 4);
    }

    #[test]
    fn fallbacks() {
        assert_eq!(value_or_fallback(Some(9), 3), 9);
        assert_eq!(value_or_fallback(None, 3), 3);
        assert_eq!(child_value_or_fallback(Some(2.5), 1.5), 2.5);
        assert_eq!(child_value_or_fallback(None, 1.5), 1.5);
    }

    #[test]
    fn int_divided() {
        assert_eq!(int_divided_as_float(7.9, 2.0), 3.5);
        assert_eq!(int_divided_as_float(-7.9, 2.0), -3.5);
    }

    #[test]
    fn clear_four() {
        let mut o = FourFieldOwner { first: 1, second: 2, third: 3, fourth: 4 };
        o.clear_four();
        assert_eq!(o, FourFieldOwner { first: 0, second: 0, third: 0, fourth: 0 });
    }

    #[test]
    fn offset_and_settings() {
        assert_eq!(BaseOffsetOwner { base: 0x100 }.offset_or_fallback(), OffsetResult::Offset(0x100 + 0x1b0));
        assert_eq!(BaseOffsetOwner { base: 0 }.offset_or_fallback(), OffsetResult::Fallback);
        assert_eq!(SettingsHolder { has_owner: true }.settings(), SettingsResult::OwnerSettings);
        assert_eq!(SettingsHolder { has_owner: false }.settings(), SettingsResult::DefaultSettings);
    }

    struct Q(bool);
    impl QuerySeam for Q {
        fn query(&mut self) -> bool {
            self.0
        }
    }
    impl TargetQuerySeam for Q {
        fn target_query(&mut self) -> i32 {
            42
        }
    }

    #[test]
    fn query_variants() {
        assert!(!query_negated(&mut Q(true)));
        assert!(query_negated(&mut Q(false)));
        assert_eq!(target_query_forward(&mut Q(false)), 42);
    }

    struct Sub(f32);
    impl SubValueSeam for Sub {
        fn sub_value(&mut self) -> f32 {
            self.0
        }
    }

    #[test]
    fn sub_positive() {
        assert!(sub_value_positive(&mut Sub(0.5)));
        assert!(!sub_value_positive(&mut Sub(0.0)));
        assert!(!sub_value_positive(&mut Sub(-1.0)));
    }

    struct Chk {
        calls: u32,
    }
    impl NodeCheckSeam for Chk {
        fn check(&mut self, _node: u32, result: &mut bool) {
            self.calls += 1;
            *result = true;
        }
    }

    #[test]
    fn node_check_gate() {
        let mut c = Chk { calls: 0 };
        assert!(!node_check(&mut c, None));
        assert_eq!(c.calls, 0);
        assert!(node_check(&mut c, Some(5)));
        assert_eq!(c.calls, 1);
    }
}
