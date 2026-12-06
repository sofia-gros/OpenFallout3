//! 参照オブジェクトのフラグ判定の下書き。
//! いずれもフィールド読み取り、条件評価、ビット抽出の順序を原典どおりに保つ。

/// 参照先フォームの最小表現: 種別バイトだけを持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LinkedForm {
    /// フォーム種別。
    pub form_type: u8,
}

/// フラグワードと参照先フォームを持つ参照オブジェクト。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlaggedReference {
    /// 先行フィールド (未使用)。
    pub leading_a: i32,
    /// 先行フィールド (未使用)。
    pub leading_b: i32,
    /// フラグワード。
    pub flags: u32,
    /// 後続フィールド (未使用)。
    pub trailing_a: i32,
    /// 後続フィールド (未使用)。
    pub trailing_b: i32,
    /// 後続フィールド (未使用)。
    pub trailing_c: i32,
    /// 後続フィールド (未使用)。
    pub trailing_d: i32,
    /// 参照先フォーム。原典は無条件に参照するため、存在を前提とする。
    pub linked: LinkedForm,
}

impl FlaggedReference {
    /// 参照先の種別が 0x1c でなければフラグのビット 8 を返し、そうでなければ 0 を返す。
    ///
    /// 評価順序: まず参照先の種別を 0x1c と比較する。不一致の場合だけ
    /// フラグを 8 ビット右シフトして下位バイトを取り、ビット 0 だけを残して返す。
    /// 一致した場合はフラグを読まずに 0 を返す。
    pub fn flag_bit8_unless_linked_type_1c(&self) -> u8 {
        if self.linked.form_type != 0x1c {
            let mut value = (self.flags >> 8) as u8;
            value &= 1;
            return value;
        }
        0
    }
}

/// フラグワード (オフセット 8) を持つ単純なオブジェクト。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlagWord {
    /// 先行フィールド (未使用)。
    pub leading_a: i32,
    /// 先行フィールド (未使用)。
    pub leading_b: i32,
    /// フラグワード。
    pub flags: u32,
}

impl FlagWord {
    /// フラグのビット 18 (0x40000) が立っていれば 1、そうでなければ 0 を返す。
    pub fn flag_bit18_as_byte(&self) -> u8 {
        ((self.flags & 0x40000) != 0) as u8
    }

    /// フラグのビット 10 (0x400) が立っていれば true、そうでなければ false を返す。
    pub fn flag_bit10(&self) -> bool {
        if self.flags & 0x400 != 0 {
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(form_type: u8, flags: u32) -> FlaggedReference {
        FlaggedReference {
            flags,
            linked: LinkedForm { form_type },
            ..Default::default()
        }
    }

    #[test]
    fn bit8_extracted_when_linked_type_differs() {
        // フラグ 0x100: ビット 8 = 1。
        assert_eq!(reference(0x00, 0x100).flag_bit8_unless_linked_type_1c(), 1);
        // フラグ 0x200: 右シフト後の下位バイトは 2、ビット 0 を残すと 0。
        assert_eq!(reference(0x00, 0x200).flag_bit8_unless_linked_type_1c(), 0);
        // フラグ 0x300: 右シフト後は 3、ビット 0 を残すと 1。
        assert_eq!(reference(0x2a, 0x300).flag_bit8_unless_linked_type_1c(), 1);
        // 下位バイト側のビットは右シフトで落ちる。
        assert_eq!(reference(0x00, 0x0ff).flag_bit8_unless_linked_type_1c(), 0);
    }

    #[test]
    fn zero_when_linked_type_is_1c() {
        assert_eq!(reference(0x1c, 0x100).flag_bit8_unless_linked_type_1c(), 0);
        assert_eq!(reference(0x1c, u32::MAX).flag_bit8_unless_linked_type_1c(), 0);
    }

    #[test]
    fn bit18_as_byte() {
        let mut word = FlagWord::default();
        word.flags = 0x40000;
        assert_eq!(word.flag_bit18_as_byte(), 1);
        word.flags = 0x20000;
        assert_eq!(word.flag_bit18_as_byte(), 0);
        word.flags = u32::MAX;
        assert_eq!(word.flag_bit18_as_byte(), 1);
        word.flags = 0;
        assert_eq!(word.flag_bit18_as_byte(), 0);
    }

    #[test]
    fn bit10_as_bool() {
        let mut word = FlagWord::default();
        word.flags = 0x400;
        assert!(word.flag_bit10());
        word.flags = 0x800;
        assert!(!word.flag_bit10());
        word.flags = u32::MAX;
        assert!(word.flag_bit10());
        word.flags = 0;
        assert!(!word.flag_bit10());
    }
}
