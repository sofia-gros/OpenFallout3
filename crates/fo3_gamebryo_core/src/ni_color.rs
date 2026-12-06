//! 色 (RGBA 4 成分) の基本演算と、色状態の書き出しのモデル。
//!
//! 設定: 4 成分を引数順に格納し、自分自身を返す。
//! 加算・減算: 成分ごとの和・差で新しい色を作る。
//! 符号反転: 出力配列へ各成分の負値を書く。
//! 初期化 (0083bf60 の行): 7 引数を決まった順序でフィールドへ書く。
//! 書き順は a1 -> 先頭、flag -> +0x18、a2 -> +0x04、a3 -> +0x08、
//! a4 -> +0x0c、a5 -> +0x10、a6 -> +0x14 で、結果は変わらないが
//! 書き込み順序そのものが原典の順序である。
//!
//! 色状態の書き出し: ストリームのライタを毎回取り直しながら、
//! 赤・緑・青・アルファ・しきい値・混合モードを各 4 バイト、
//! 最後に所有者の先頭 1 バイトを書き、書けた分だけ
//! 書き込み済みバイト数へ加算する。ライタは名前付きシーム。

/// RGBA 色。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColorA {
    /// 赤。
    pub r: f32,
    /// 緑。
    pub g: f32,
    /// 青。
    pub b: f32,
    /// アルファ。
    pub a: f32,
}

impl ColorA {
    /// 4 成分を設定し自分を返す。
    pub fn set(&mut self, a: f32, b: f32, c: f32, d: f32) -> &mut Self {
        self.r = a;
        self.g = b;
        self.b = c;
        self.a = d;
        self
    }

    /// 成分ごとの和。
    pub fn add(&self, other: &ColorA) -> ColorA {
        ColorA {
            r: self.r + other.r,
            g: self.g + other.g,
            b: self.b + other.b,
            a: self.a + other.a,
        }
    }

    /// 成分ごとの差。
    pub fn subtract(&self, other: &ColorA) -> ColorA {
        ColorA {
            r: self.r - other.r,
            g: self.g - other.g,
            b: self.b - other.b,
            a: self.a - other.a,
        }
    }

    /// 各成分の負値を出力配列へ書く。
    pub fn negate(&self, out: &mut [f32; 4]) {
        out[0] = -self.r;
        out[1] = -self.g;
        out[2] = -self.b;
        out[3] = -self.a;
    }
}

/// 6 浮動小数 + フラグバイトの初期化対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SixFloatInit {
    /// +0x00。
    pub f00: f32,
    /// +0x04。
    pub f04: f32,
    /// +0x08。
    pub f08: f32,
    /// +0x0c。
    pub f0c: f32,
    /// +0x10。
    pub f10: f32,
    /// +0x14。
    pub f14: f32,
    /// +0x18 のフラグバイト。
    pub flag18: u8,
}

impl SixFloatInit {
    /// 引数を原典順に書き込む。
    pub fn init(
        &mut self,
        a1: f32,
        a2: f32,
        a3: f32,
        a4: f32,
        a5: f32,
        a6: f32,
        flag: u8,
    ) -> &mut Self {
        self.f00 = a1;
        self.flag18 = flag;
        self.f04 = a2;
        self.f08 = a3;
        self.f0c = a4;
        self.f10 = a5;
        self.f14 = a6;
        self
    }
}

/// 書き出し用ライタのシーム。
pub trait BinaryWriter {
    /// バイト列を書き、書けたバイト数を返す。
    fn write(&mut self, bytes: &[u8]) -> usize;
}

/// 色状態 (書き出し対象)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColorState {
    /// 赤。
    pub red: f32,
    /// 緑。
    pub green: f32,
    /// 青。
    pub blue: f32,
    /// アルファ。
    pub alpha: f32,
    /// しきい値。
    pub threshold: f32,
    /// 混合モード (4 バイトワードとして書かれる)。
    pub blend_mode: u32,
    /// 所有者先頭バイト (最後に 1 バイト書かれる)。
    pub first_byte: u8,
}

impl ColorState {
    /// ライタを取り直して書くシーム経由で 7 項目を順に書く。
    /// シームは「現在のライタを取得して書く」操作そのもので、
    /// 戻り値は書き込み済みバイト数の合計。
    pub fn write_to(&self, write_field: &mut dyn FnMut(&[u8]) -> usize) -> usize {
        let mut total = 0usize;
        let fields: [u32; 6] = [
            self.red.to_bits(),
            self.green.to_bits(),
            self.blue.to_bits(),
            self.alpha.to_bits(),
            self.threshold.to_bits(),
            self.blend_mode,
        ];
        for word in fields {
            total += write_field(&word.to_ne_bytes());
        }
        total += write_field(&[self.first_byte]);
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_and_return() {
        let mut c = ColorA::default();
        c.set(1.0, 2.0, 3.0, 4.0);
        assert_eq!(c, ColorA { r: 1.0, g: 2.0, b: 3.0, a: 4.0 });
    }

    #[test]
    fn add_subtract() {
        let a = ColorA { r: 1.5, g: 2.0, b: 3.0, a: 4.0 };
        let b = ColorA { r: 0.5, g: 1.0, b: 1.5, a: 2.0 };
        assert_eq!(a.add(&b), ColorA { r: 2.0, g: 3.0, b: 4.5, a: 6.0 });
        assert_eq!(a.subtract(&b), ColorA { r: 1.0, g: 1.0, b: 1.5, a: 2.0 });
    }

    #[test]
    fn negate_writes() {
        let a = ColorA { r: 1.0, g: -2.0, b: 3.0, a: -4.0 };
        let mut out = [0.0f32; 4];
        a.negate(&mut out);
        assert_eq!(out, [-1.0, 2.0, -3.0, 4.0]);
    }

    #[test]
    fn init_places_fields() {
        let mut s = SixFloatInit::default();
        s.init(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7);
        assert_eq!(
            s,
            SixFloatInit { f00: 1.0, f04: 2.0, f08: 3.0, f0c: 4.0, f10: 5.0, f14: 6.0, flag18: 7 }
        );
    }

    struct VecWriter(Vec<u8>);
    impl BinaryWriter for VecWriter {
        fn write(&mut self, bytes: &[u8]) -> usize {
            self.0.extend_from_slice(bytes);
            bytes.len()
        }
    }

    #[test]
    fn color_state_writes_25_bytes_in_order() {
        let state = ColorState {
            red: 1.0,
            green: 0.5,
            blue: 0.25,
            alpha: 1.0,
            threshold: 0.0,
            blend_mode: 3,
            first_byte: 0xab,
        };
        let mut writer = VecWriter(Vec::new());
        let total = state.write_to(&mut |bytes| writer.write(bytes));
        assert_eq!(total, 25);
        let bytes = &writer.0;
        assert_eq!(bytes.len(), 25);
        assert_eq!(&bytes[0..4], &1.0f32.to_ne_bytes());
        assert_eq!(&bytes[4..8], &0.5f32.to_ne_bytes());
        assert_eq!(&bytes[20..24], &3u32.to_ne_bytes());
        assert_eq!(bytes[24], 0xab);
    }
}
