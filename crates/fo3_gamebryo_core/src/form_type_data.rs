//! ファイル範囲のフォーム種別データの下書き。
//! 値 0x2a と 0x2b の 2 種だけを持つ列挙で、スケール選択の分岐などで消費される。

/// 特殊なフォーム種別 (2 値)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum AfFormType {
    /// 値 0x2a の種別。
    Type2A = 0x2a,
    /// 値 0x2b の種別。
    Type2B = 0x2b,
}

impl AfFormType {
    /// 列挙値を元の数値に戻す。
    pub fn value(self) -> u8 {
        self as u8
    }

    /// 数値から列挙値へ変換する。0x2a / 0x2b 以外は該当なし。
    pub fn from_value(value: u8) -> Option<AfFormType> {
        match value {
            0x2a => Some(AfFormType::Type2A),
            0x2b => Some(AfFormType::Type2B),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_round_trip() {
        assert_eq!(AfFormType::Type2A.value(), 0x2a);
        assert_eq!(AfFormType::Type2B.value(), 0x2b);
        assert_eq!(AfFormType::from_value(0x2a), Some(AfFormType::Type2A));
        assert_eq!(AfFormType::from_value(0x2b), Some(AfFormType::Type2B));
    }

    #[test]
    fn other_values_have_no_variant() {
        assert_eq!(AfFormType::from_value(0x00), None);
        assert_eq!(AfFormType::from_value(0x2c), None);
        assert_eq!(AfFormType::from_value(0x1c), None);
    }
}
