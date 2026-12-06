//! 制約系の単純値返しと情報取り出し（B013 残り分）。

/// ヒンジ系の種別問い合わせ: 常に 1 を返す。
pub fn hinge_type_code() -> i32 {
    1
}

/// 切断可能制約系の種別問い合わせ: 常に 0xc を返す。
pub fn breakable_type_code() -> i32 {
    0xc
}

/// 切断可能制約の情報対を取り出す。
///
/// 書き出し順序: 第 2 要素（オフセット 0x1e の 2 バイト値）を先に、
/// 第 1 要素（オフセット 0x1c の 2 バイト値に 0x34 を加えたもの）を後に書く。
pub fn breakable_info_pair(field_1c: u16, field_1e: u16, out: &mut [i32; 2]) {
    out[1] = field_1e as i32;
    out[0] = field_1c as i32 + 0x34;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_codes() {
        assert_eq!(hinge_type_code(), 1);
        assert_eq!(breakable_type_code(), 12);
    }

    #[test]
    fn info_pair_values() {
        let mut out = [0; 2];
        breakable_info_pair(10, 20, &mut out);
        assert_eq!(out, [10 + 0x34, 20]);
    }
}
