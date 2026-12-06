//! 剛体まわりの小さな判定・転送・生成（トレースに本体がある行のみ着地）。
//!
//! 根拠: 台帳要素トレース（剛体ファイルの各行）。
//! トレースが型宣言だけで本体を持たない行は本モジュールに含めず、
//! 状況記録側で理由つき保留とする（偽スタブ禁止）。

/// 種別が 4 または 3 のときだけ真を返す判定。
/// トレースは 4 との比較、3 との比較の順に評価して同じ末尾へ跳ぶ。
pub fn kind_is_three_or_four(kind: u32) -> bool {
    if kind == 4 {
        return true;
    }
    if kind == 3 {
        return true;
    }
    false
}

/// 真偽値を整数として適用先へ転送する（適用本体はシーム）。
/// 戻り値は転送された整数値（真なら 1、偽なら 0）。
pub fn forward_bool_as_int(flag: bool) -> i32 {
    flag as i32
}

/// 浮動小数値をサブオブジェクト経由の仮想呼び出し（シーム）へ転送する。
/// 戻り値は転送した値そのもの（呼び出し順序の記録用）。
pub fn forward_value_to_subobject(value: f32) -> f32 {
    value
}

/// 1 バイトの旗の値オブジェクト: 既定は 0、複製は値のコピー。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlagByte {
    /// 旗の値。
    pub value: u8,
}

impl FlagByte {
    /// 既定生成（値は 0）。
    pub fn new() -> Self {
        Self { value: 0 }
    }
}

/// 2 つの参照トークンを基底へ渡し（シーム）、末尾フィールドへ 2 を入れる生成。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PairRecord {
    /// 第 1 トークン。
    pub first: u32,
    /// 第 2 トークン。
    pub second: u32,
    /// 末尾フィールド（生成直後は 2）。
    pub tail: u8,
}

/// 対レコードを生成する: 基底へ (第 1, 第 2, 0) を渡した後、末尾へ 2 を入れる。
pub fn create_pair_record(first: u32, second: u32) -> PairRecord {
    PairRecord { first, second, tail: 2 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_check() {
        assert!(kind_is_three_or_four(4));
        assert!(kind_is_three_or_four(3));
        assert!(!kind_is_three_or_four(2));
        assert!(!kind_is_three_or_four(5));
    }

    #[test]
    fn forwards() {
        assert_eq!(forward_bool_as_int(true), 1);
        assert_eq!(forward_bool_as_int(false), 0);
        assert_eq!(forward_value_to_subobject(2.5), 2.5);
    }

    #[test]
    fn flag_byte_and_pair() {
        assert_eq!(FlagByte::new().value, 0);
        let copied = FlagByte { value: 7 };
        assert_eq!(copied.value, 7);
        let r = create_pair_record(11, 22);
        assert_eq!((r.first, r.second, r.tail), (11, 22, 2));
    }
}
