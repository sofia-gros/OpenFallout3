//! 座標キーの詰め込み・展開、バイト順入れ替え、固定長コピー、単純コピー。

/// 2 つの 16 ビット座標を 1 つの 32 ビットキーに詰める。
/// 上位に x、下位に y（符号なしとして）が入る。
pub fn pack_cell_key(x: i16, y: i16) -> u32 {
    (((x as i32) << 16) as u32) | ((y as u16) as u32)
}

/// 32 ビットキーを 2 つの 16 ビット座標に展開する。
pub fn unpack_cell_key(key: u32, x: &mut i16, y: &mut i16) {
    *x = ((key >> 16) as u16) as i16;
    *y = (key as u16) as i16;
}

/// 32 ビット語 2 つと 16 ビット語 4 つを持つレコードのバイト順を入れ替える。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MixedEndianRecord {
    /// オフセット 0x00 の 32 ビット値。
    pub word_at_0x00: u32,
    /// オフセット 0x04 の 32 ビット値。
    pub word_at_0x04: u32,
    /// オフセット 0x08 の 16 ビット値。
    pub half_at_0x08: u16,
    /// オフセット 0x0a の 16 ビット値。
    pub half_at_0x0a: u16,
    /// オフセット 0x0c の 16 ビット値。
    pub half_at_0x0c: u16,
    /// オフセット 0x0e の 16 ビット値。
    pub half_at_0x0e: u16,
}

impl MixedEndianRecord {
    /// 正典の順序（32 ビット×2、次に 16 ビット×4）でバイト順を入れ替える。
    pub fn swap_all_bytes(&mut self) {
        self.word_at_0x00 = self.word_at_0x00.swap_bytes();
        self.word_at_0x04 = self.word_at_0x04.swap_bytes();
        self.half_at_0x08 = self.half_at_0x08.swap_bytes();
        self.half_at_0x0a = self.half_at_0x0a.swap_bytes();
        self.half_at_0x0c = self.half_at_0x0c.swap_bytes();
        self.half_at_0x0e = self.half_at_0x0e.swap_bytes();
    }
}

/// 32 ビット語 5 つを持つレコード。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FiveWordRecord {
    /// オフセット順の 5 語。
    pub words: [u32; 5],
}

impl FiveWordRecord {
    /// 全語を順にバイト順入れ替えする。
    pub fn swap_all_bytes(&mut self) {
        for word in self.words.iter_mut() {
            *word = word.swap_bytes();
        }
    }
}

/// 32 ビット語 8 つを持つレコード。正典の入れ替え順は
/// 0x10、0x14、0x00、0x04、0x08、0x0c、0x18、0x1c。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EightWordRecord {
    /// オフセット順の 8 語。
    pub words: [u32; 8],
}

impl EightWordRecord {
    /// 正典の順序でバイト順を入れ替える。
    pub fn swap_all_bytes(&mut self) {
        for index in [4usize, 5, 0, 1, 2, 3, 6, 7] {
            self.words[index] = self.words[index].swap_bytes();
        }
    }
}

/// 32 ビット語 10 本を持つレコード。正典の入れ替え順は
/// 0x10、0x14、0x18、0x00、0x04、0x08、0x0c、0x1c、0x20、0x24。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TenWordRecord {
    /// オフセット順の 10 語。
    pub words: [u32; 10],
}

impl TenWordRecord {
    /// 正典の順序でバイト順を入れ替える。
    pub fn swap_all_bytes(&mut self) {
        for index in [4usize, 5, 6, 0, 1, 2, 3, 7, 8, 9] {
            self.words[index] = self.words[index].swap_bytes();
        }
    }
}

/// 32 ビット語 14 本を持つレコード。正典の入れ替え順は
/// 0x00、0x14、0x1c、0x20、0x04、0x08、0x0c、0x18、0x24、0x28、0x2c、0x30、0x34
/// （オフセット 0x10 の語は入れ替え対象に含まれない）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FourteenWordRecord {
    /// オフセット順の 14 語。
    pub words: [u32; 14],
}

impl FourteenWordRecord {
    /// 正典の順序でバイト順を入れ替える。
    pub fn swap_all_bytes(&mut self) {
        for index in [0usize, 5, 7, 8, 1, 2, 3, 6, 9, 10, 11, 12, 13] {
            self.words[index] = self.words[index].swap_bytes();
        }
    }
}

/// 36 バイト（32 ビット語 9 つ）の固定長データ。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Data36 {
    /// 9 語の内容。
    pub words: [i32; 9],
}

impl Data36 {
    /// 供給元があれば 36 バイト全体を複写する。なければ何もしない。
    pub fn copy_from(&mut self, source: Option<&Data36>) {
        if let Some(source) = source {
            *self = *source;
        }
    }
    /// 相手が空なら 1、36 バイト比較が不一致なら 1、一致なら 0 を返す。
    pub fn differs_from(&self, other: Option<&Data36>) -> u8 {
        if other.is_none() {
            return 1;
        }
        (self.words != other.unwrap().words) as u8
    }
}

/// 32 ビット値をポインタ越しに複写する。
pub fn copy_word(output: &mut u32, input: &u32) {
    *output = *input;
}

/// 32 ビット符号付き値をポインタ越しに複写する。
pub fn copy_signed_word(source: &i32, destination: &mut i32) {
    *destination = *source;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_unpack_round_trip() {
        assert_eq!(pack_cell_key(1, 2), 0x0001_0002);
        assert_eq!(pack_cell_key(-1, -2), 0xffff_fffe);
        let (mut x, mut y) = (0i16, 0i16);
        unpack_cell_key(0x8001_fffe, &mut x, &mut y);
        assert_eq!((x, y), (-32767, -2));
    }

    #[test]
    fn mixed_endian_swaps_each_width() {
        let mut r = MixedEndianRecord { word_at_0x00: 0x0102_0304, word_at_0x04: 0xa0b0_c0d0, half_at_0x08: 0x0102, half_at_0x0a: 0x0304, half_at_0x0c: 0x0506, half_at_0x0e: 0x0708 };
        r.swap_all_bytes();
        assert_eq!(r.word_at_0x00, 0x0403_0201);
        assert_eq!(r.half_at_0x0e, 0x0807);
    }

    #[test]
    fn word_records_swap_all_listed_words_only() {
        let mut five = FiveWordRecord { words: [0x0102_0304; 5] };
        five.swap_all_bytes();
        assert!(five.words.iter().all(|&w| w == 0x0403_0201));
        let mut eight = EightWordRecord { words: [0x0102_0304; 8] };
        eight.swap_all_bytes();
        assert!(eight.words.iter().all(|&w| w == 0x0403_0201));
        let mut ten = TenWordRecord { words: [0x0102_0304; 10] };
        ten.swap_all_bytes();
        assert!(ten.words.iter().all(|&w| w == 0x0403_0201));
        let mut fourteen = FourteenWordRecord { words: [0x0102_0304; 14] };
        fourteen.swap_all_bytes();
        assert_eq!(fourteen.words[4], 0x0102_0304);
        assert_eq!(fourteen.words[0], 0x0403_0201);
        assert_eq!(fourteen.words[13], 0x0403_0201);
    }

    #[test]
    fn data36_copy_and_diff() {
        let src = Data36 { words: [1, 2, 3, 4, 5, 6, 7, 8, 9] };
        let mut dst = Data36::default();
        dst.copy_from(None);
        assert_eq!(dst, Data36::default());
        dst.copy_from(Some(&src));
        assert_eq!(dst, src);
        assert_eq!(dst.differs_from(None), 1);
        assert_eq!(dst.differs_from(Some(&src)), 0);
        let other = Data36 { words: [9; 9] };
        assert_eq!(dst.differs_from(Some(&other)), 1);
    }

    #[test]
    fn plain_copies() {
        let mut out = 0u32;
        copy_word(&mut out, &42);
        assert_eq!(out, 42);
        let mut dst = 0i32;
        copy_signed_word(&-7, &mut dst);
        assert_eq!(dst, -7);
    }
}
