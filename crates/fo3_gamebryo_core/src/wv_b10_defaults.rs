//! 既定値の書き込み、消去、初期化の処理。
//! 代入の順序は正典本文の順序をそのまま保つ。

/// オフセット 0x30／0x34 のポインタ値と 0x38 の語を持つレコード。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PointerPairRecord {
    /// オフセット 0x30 の値。
    pub value_at_0x30: usize,
    /// オフセット 0x34 の値。
    pub value_at_0x34: usize,
    /// オフセット 0x38 の値。
    pub value_at_0x38: u32,
}

impl PointerPairRecord {
    /// 順に 0x30 を 0、0x34 を 0、0x38 を 1 にする。
    pub fn clear_pointers_and_set_one(&mut self) {
        self.value_at_0x30 = 0;
        self.value_at_0x34 = 0;
        self.value_at_0x38 = 1;
    }
}

/// オフセット 0x28 のバイトと 0x30／0x34 のポインタ値を持つレコード。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BytePointerRecord {
    /// オフセット 0x28 のバイト。
    pub value_at_0x28: u8,
    /// オフセット 0x30 の値。
    pub value_at_0x30: usize,
    /// オフセット 0x34 の値。
    pub value_at_0x34: usize,
}

impl BytePointerRecord {
    /// 順に 0x28、0x30、0x34 を 0 にする。
    pub fn clear_values(&mut self) {
        self.value_at_0x28 = 0;
        self.value_at_0x30 = 0;
        self.value_at_0x34 = 0;
    }
}

/// 3 つの語へ 0、1、2 を書くレコード。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TripleWordRecord {
    /// オフセット 0x2c の値。
    pub value_at_0x2c: u32,
    /// オフセット 0x38 の値。
    pub value_at_0x38: u32,
    /// オフセット 0x3c の値。
    pub value_at_0x3c: u32,
}

impl TripleWordRecord {
    /// 順に 0x2c へ 0、0x38 へ 1、0x3c へ 2 を書く。
    pub fn write_sequence(&mut self) {
        self.value_at_0x2c = 0;
        self.value_at_0x38 = 1;
        self.value_at_0x3c = 2;
    }
}

/// 2 つの語を 0 にするレコード。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PairWordRecord {
    /// オフセット 0x18 の値。
    pub value_at_0x18: u32,
    /// オフセット 0x1c の値。
    pub value_at_0x1c: u32,
}

impl PairWordRecord {
    /// 順に 0x18、0x1c を 0 にする。
    pub fn clear_values(&mut self) {
        self.value_at_0x18 = 0;
        self.value_at_0x1c = 0;
    }
}

/// 整数 4 つと小数 6 つの既定値を書くレコード。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MixedDefaultsRecord {
    /// オフセット 0x38 の整数。
    pub int_at_0x38: i32,
    /// オフセット 0x3c の整数。
    pub int_at_0x3c: i32,
    /// オフセット 0x40 の整数。
    pub int_at_0x40: i32,
    /// オフセット 0x44 の整数。
    pub int_at_0x44: i32,
    /// オフセット 0x48 の小数。
    pub float_at_0x48: f32,
    /// オフセット 0x4c の小数。
    pub float_at_0x4c: f32,
    /// オフセット 0x50 の小数。
    pub float_at_0x50: f32,
    /// オフセット 0x54 の小数。
    pub float_at_0x54: f32,
    /// オフセット 0x58 の小数。
    pub float_at_0x58: f32,
    /// オフセット 0x5c の小数。
    pub float_at_0x5c: f32,
}

impl MixedDefaultsRecord {
    /// 正典の代入順序で既定値を書く。
    pub fn write_defaults(&mut self) {
        self.float_at_0x50 = 1.0;
        self.int_at_0x38 = 2;
        self.int_at_0x3c = 2;
        self.float_at_0x48 = 0.0;
        self.int_at_0x40 = 0;
        self.float_at_0x4c = 0.0;
        self.int_at_0x44 = 3;
        self.float_at_0x54 = 0.0;
        self.float_at_0x58 = 0.0;
        self.float_at_0x5c = 0.0;
    }
}

/// 種別バイトと 5 つの語を持つフォームの構築時既定値。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypedFormDefaults {
    /// オフセット 0x04 の種別バイト。
    pub type_at_0x04: u8,
    /// オフセット 0x2c の語。
    pub word_at_0x2c: u32,
    /// オフセット 0x30 の語。
    pub word_at_0x30: u32,
    /// オフセット 0x34 の語。
    pub word_at_0x34: u32,
    /// オフセット 0x38 の語。
    pub word_at_0x38: u32,
    /// オフセット 0x3c の語。
    pub word_at_0x3c: u32,
}

impl TypedFormDefaults {
    /// 正典の代入順序（0x30、0x34、種別、0x2c、0x38、0x3c）で構築する。
    pub fn new_with_defaults() -> Self {
        let mut record = Self { type_at_0x04: 0, word_at_0x2c: 0, word_at_0x30: 0, word_at_0x34: 0, word_at_0x38: 0, word_at_0x3c: 0 };
        record.word_at_0x30 = 0;
        record.word_at_0x34 = 0;
        record.type_at_0x04 = 0x62;
        record.word_at_0x2c = 0;
        record.word_at_0x38 = 1;
        record.word_at_0x3c = 2;
        record
    }
}

/// 単純配列の状態。消去時は保持データを手放し、容量と件数を 0 にする
/// （解放そのものはアロケータ層の殻として扱う）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SimpleArrayState {
    /// 保持データ（なしは空ポインタ相当）。
    pub data: Option<Vec<u32>>,
    /// 件数。
    pub size: u16,
    /// 容量。
    pub capacity: u16,
}

impl SimpleArrayState {
    /// データを手放し、容量、件数の順に 0 にする。
    pub fn clear(&mut self) {
        self.data = None;
        self.capacity = 0;
        self.size = 0;
    }
}

/// 天候状態のリセット対象。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WeatherResetState {
    /// オフセット 0x40 の値。
    pub value_at_0x40: i32,
    /// オフセット 0x74 の値。
    pub value_at_0x74: i32,
    /// オフセット 0x78 の値。
    pub value_at_0x78: i32,
    /// オフセット 0x7c の値。
    pub value_at_0x7c: f32,
    /// オフセット 0x80 から 4 語のブロック。
    pub block_at_0x80: [i32; 4],
    /// オフセット 0xc8 の値。
    pub value_at_0xc8: f32,
    /// オフセット 0xcc の値。
    pub value_at_0xcc: f32,
    /// 内蔵の単純配列。
    pub array: SimpleArrayState,
}

impl WeatherResetState {
    /// 正典の順序で各値をリセットする。
    pub fn reset_values(&mut self) {
        self.value_at_0x40 = 0;
        self.value_at_0x7c = 0.0;
        self.value_at_0x74 = 0;
        self.value_at_0x78 = 0;
        self.value_at_0xc8 = -2048.0;
        self.value_at_0xcc = 0.0;
        self.array.clear();
        self.block_at_0x80 = [0; 4];
    }
}

/// カメラレコードの構築時既定値。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CameraDefaults {
    /// オフセット 0x04 の種別バイト。
    pub type_at_0x04: u8,
    /// オフセット 0x20 の値。
    pub value_at_0x20: usize,
    /// オフセット 0x24 の値。
    pub value_at_0x24: usize,
    /// オフセット 0x28 のフラグバイト。
    pub flags_at_0x28: u8,
    /// オフセット 0x2c の値。
    pub value_at_0x2c: usize,
    /// オフセット 0x30 の値。
    pub value_at_0x30: usize,
    /// オフセット 0x34 の値。
    pub value_at_0x34: usize,
}

impl CameraDefaults {
    /// 正典の代入順序で構築する。
    pub fn new_with_defaults() -> Self {
        let mut record = Self { type_at_0x04: 0, value_at_0x20: 0, value_at_0x24: 0, flags_at_0x28: 0, value_at_0x2c: 0, value_at_0x30: 0, value_at_0x34: 0 };
        record.value_at_0x20 = 0;
        record.value_at_0x24 = 0;
        record.type_at_0x04 = 0x5c;
        record.value_at_0x2c = 0;
        record.flags_at_0x28 = 0;
        record.value_at_0x30 = 0;
        record.value_at_0x34 = 0;
        record
    }
}

/// 衝突データ集合の構築時既定値。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImpactSetDefaults {
    /// オフセット 0x04 の種別バイト。
    pub type_at_0x04: u8,
    /// オフセット 0x1c から 0x30 バイトのブロック。
    pub block_at_0x1c: [u8; 0x30],
}

impl ImpactSetDefaults {
    /// 種別を書き、ブロックを 0 で埋める順序で構築する。
    pub fn new_with_defaults() -> Self {
        let mut record = Self { type_at_0x04: 0, block_at_0x1c: [0xff; 0x30] };
        record.type_at_0x04 = 0x5f;
        record.block_at_0x1c = [0; 0x30];
        record
    }
}

/// グローバル値レコードの構築時既定値。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlobalValueDefaults {
    /// オフセット 0x04 の種別バイト。
    pub type_at_0x04: u8,
    /// 書式バイト。
    pub format_byte: u8,
    /// 小数値。
    pub value: f32,
}

impl GlobalValueDefaults {
    /// 正典の代入順序（値、書式、種別）で構築する。
    pub fn new_with_defaults() -> Self {
        let mut record = Self { type_at_0x04: 0, format_byte: 0, value: 0.0 };
        record.value = 0.0;
        record.format_byte = b's';
        record.type_at_0x04 = 6;
        record
    }
}

/// 解析コンテキストのリセット対象。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseContextReset {
    /// 先頭 0x200 バイトのゼロ化ブロック。
    pub zero_block: [u8; 0x200],
    /// オフセット 0x200 の語。
    pub word_at_0x200: u32,
    /// オフセット 0x204 のバイト。
    pub byte_at_0x204: u8,
    /// オフセット 0x208 の語。
    pub word_at_0x208: u32,
    /// オフセット 0x20c の語。
    pub word_at_0x20c: u32,
    /// オフセット 0x210 の語。
    pub word_at_0x210: u32,
}

impl Default for ParseContextReset {
    fn default() -> Self {
        Self { zero_block: [0; 0x200], word_at_0x200: 0, byte_at_0x204: 0, word_at_0x208: 0, word_at_0x20c: 0, word_at_0x210: 0 }
    }
}

impl ParseContextReset {
    /// 正典の順序で各値を 0 にし、最後に先頭ブロックをゼロ化して自分を返す。
    pub fn reset(&mut self) -> &mut Self {
        self.word_at_0x200 = 0;
        self.word_at_0x20c = 0;
        self.byte_at_0x204 = 0;
        self.word_at_0x208 = 0;
        self.word_at_0x210 = 0;
        self.zero_block = [0; 0x200];
        self
    }
}

/// 解析行バッファのリセット対象。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseLineReset {
    /// 行番号。
    pub line: u32,
    /// 入力バッファ 512 バイト。
    pub input: [u8; 512],
    /// 入力長。
    pub input_length: u32,
    /// 入力オフセット。
    pub input_offset: u32,
    /// 出力バッファ 512 バイト。
    pub output: [u8; 512],
    /// 出力長。
    pub output_length: u32,
    /// オフセット 0x410 の語（リセット対象外）。
    pub word_at_0x410: u32,
    /// オフセット 0x414 の語（リセット対象外）。
    pub word_at_0x414: u32,
    /// オフセット 0x418 の語。
    pub word_at_0x418: u32,
}

impl Default for ParseLineReset {
    fn default() -> Self {
        Self { line: 0, input: [0; 512], input_length: 0, input_offset: 0, output: [0; 512], output_length: 0, word_at_0x410: 0, word_at_0x414: 0, word_at_0x418: 0 }
    }
}

impl ParseLineReset {
    /// 正典の順序でリセットし、自分を返す。0x410／0x414 は触らない。
    pub fn reset(&mut self) -> &mut Self {
        self.line = 0;
        self.input_length = 0;
        self.input_offset = 0;
        self.output_length = 0;
        self.word_at_0x418 = 0;
        self.input = [0; 512];
        self.output = [0; 512];
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_and_sequence_records() {
        let mut a = PointerPairRecord { value_at_0x30: 9, value_at_0x34: 9, value_at_0x38: 9 };
        a.clear_pointers_and_set_one();
        assert_eq!(a, PointerPairRecord { value_at_0x30: 0, value_at_0x34: 0, value_at_0x38: 1 });
        let mut b = BytePointerRecord { value_at_0x28: 3, value_at_0x30: 4, value_at_0x34: 5 };
        b.clear_values();
        assert_eq!(b, BytePointerRecord::default());
        let mut c = TripleWordRecord::default();
        c.write_sequence();
        assert_eq!((c.value_at_0x2c, c.value_at_0x38, c.value_at_0x3c), (0, 1, 2));
        let mut d = PairWordRecord { value_at_0x18: 1, value_at_0x1c: 2 };
        d.clear_values();
        assert_eq!(d, PairWordRecord::default());
    }

    #[test]
    fn mixed_defaults_values() {
        let mut r = MixedDefaultsRecord::default();
        r.write_defaults();
        assert_eq!(r.float_at_0x50, 1.0);
        assert_eq!(r.int_at_0x38, 2);
        assert_eq!(r.int_at_0x44, 3);
        assert_eq!(r.float_at_0x48, 0.0);
    }

    #[test]
    fn constructor_defaults() {
        let f = TypedFormDefaults::new_with_defaults();
        assert_eq!((f.type_at_0x04, f.word_at_0x38, f.word_at_0x3c), (0x62, 1, 2));
        let c = CameraDefaults::new_with_defaults();
        assert_eq!(c.type_at_0x04, 0x5c);
        let i = ImpactSetDefaults::new_with_defaults();
        assert_eq!(i.type_at_0x04, 0x5f);
        assert!(i.block_at_0x1c.iter().all(|&b| b == 0));
        let g = GlobalValueDefaults::new_with_defaults();
        assert_eq!((g.type_at_0x04, g.format_byte, g.value), (6, b's', 0.0));
    }

    #[test]
    fn weather_reset_clears_array_and_block() {
        let mut w = WeatherResetState { value_at_0x40: 1, value_at_0x74: 2, value_at_0x78: 3, value_at_0x7c: 9.0, block_at_0x80: [1; 4], value_at_0xc8: 5.0, value_at_0xcc: 6.0, array: SimpleArrayState { data: Some(vec![1, 2]), size: 2, capacity: 4 } };
        w.reset_values();
        assert_eq!(w.value_at_0xc8, -2048.0);
        assert_eq!(w.array, SimpleArrayState::default());
        assert_eq!(w.block_at_0x80, [0; 4]);
    }

    #[test]
    fn parse_resets_preserve_untouched_words() {
        let mut ctx = ParseContextReset { zero_block: [7; 0x200], word_at_0x200: 1, byte_at_0x204: 2, word_at_0x208: 3, word_at_0x20c: 4, word_at_0x210: 5 };
        ctx.reset();
        assert_eq!(ctx, ParseContextReset::default());
        let mut line = ParseLineReset { line: 9, input: [8; 512], input_length: 3, input_offset: 2, output: [6; 512], output_length: 4, word_at_0x410: 111, word_at_0x414: 222, word_at_0x418: 5 };
        line.reset();
        assert_eq!(line.word_at_0x410, 111);
        assert_eq!(line.word_at_0x414, 222);
        assert_eq!(line.word_at_0x418, 0);
        assert!(line.input.iter().all(|&b| b == 0));
    }
}
