//! グローバルな単語ペアから 3 スロットへの複写のモデル。
//!
//! 各本体はソース側の隣接する 2 単語を読み、1 つ目を宛先の
//! オフセット 0 と +0x18 のスロットへ、2 つ目を +0x48 のスロットへ、
//! この順序で書く。読みは格納の前に 1 回ずつだけ行われるため、
//! ソースと宛先が重なっても値は読み時のものが伝わる。

/// 複写元の隣接ペア。
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct GlobalWordPair {
    /// 1 つ目の単語 (オフセット 0)。
    pub first_word: i32,
    /// 2 つ目の単語 (オフセット +4)。
    pub second_word: i32,
}

/// 複写先の 3 スロット。スロット間隔は本体が使うオフセットそのものである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct GlobalWordTriple {
    /// オフセット 0 のスロット。
    pub first_slot: i32,
    _pad_0x4: [u8; 20],
    /// オフセット +0x18 のスロット。
    pub second_slot: i32,
    _pad_0x1c: [u8; 44],
    /// オフセット +0x48 のスロット。
    pub third_slot: i32,
}

impl Default for GlobalWordTriple {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}

/// ソースペアを宛先 3 スロットへ本体の順序で複写する。
pub fn copy_global_word_pair_to_triple(source: &GlobalWordPair, destination: &mut GlobalWordTriple) {
    let first = source.first_word;
    destination.first_slot = first;
    destination.second_slot = first;
    destination.third_slot = source.second_word;
}

#[cfg(test)]
#[allow(dead_code)]
mod tests {
    use super::*;
    #[test]
    fn triple_copy() {
        let source = GlobalWordPair { first_word: 111, second_word: -222 };
        let mut destination = GlobalWordTriple::default();
        copy_global_word_pair_to_triple(&source, &mut destination);
        assert_eq!(destination.first_slot, 111);
        assert_eq!(destination.second_slot, 111);
        assert_eq!(destination.third_slot, -222);
        assert_eq!(std::mem::offset_of!(GlobalWordTriple, second_slot), 0x18);
        assert_eq!(std::mem::offset_of!(GlobalWordTriple, third_slot), 0x48);
    }
}
