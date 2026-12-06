//! B070 下書き: 変換の書き出し・ストリーム保存/読み込み・メタデータ参照。
//!
//! 台帳要素トレースの計算順序をそのまま写す下書き。未知の被呼び出しは
//! 名前つきシーム (クロージャ引数) として明示する。検証は後段フェーズ。

use super::b070_havok_copies::Vec4;

// ---------------------------------------------------------------------------
// G030:260 行列から変換値を作って変換シームへ渡す
// ---------------------------------------------------------------------------

/// 変換値 (3つの列ベクトルと位置)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ConvertedTransform {
    /// 列 0。
    pub c0: Vec4,
    /// 列 1。
    pub c1: Vec4,
    /// 列 2。
    pub c2: Vec4,
    /// 位置 (元の定数ベクトル。既定は零ベクトルとして記録)。
    pub position: Vec4,
}

/// 元行列の3列をコピーし、位置へ定数ベクトルを置いて変換シームを呼ぶ。
///
/// 位置の定数ベクトルの実値は未同定のため引数で受け取る (部分着地)。
pub fn convert_matrix_to_transform(
    source_cols: &[Vec4; 3],
    position_constant: Vec4,
    convert: &dyn Fn(&ConvertedTransform),
) {
    let value = ConvertedTransform {
        c0: source_cols[0],
        c1: source_cols[1],
        c2: source_cols[2],
        position: position_constant,
    };
    convert(&value);
}

// ---------------------------------------------------------------------------
// G030:405 / 406 ストリーム保存 (ブロック交換つき)
// ---------------------------------------------------------------------------

/// 保存対象の内部データ。
#[derive(Clone, Debug, PartialEq)]
pub struct SaveInner {
    /// 4バイト値。
    pub buf1c: [u8; 4],
    /// 1バイト値。
    pub buf20: u8,
    /// 第1ブロック (0x40 バイト)。
    pub block30: [u8; 0x40],
    /// 第2ブロック (0x40 バイト)。
    pub block70: [u8; 0x40],
}

impl Default for SaveInner {
    fn default() -> Self {
        SaveInner {
            buf1c: [0; 4],
            buf20: 0,
            block30: [0; 0x40],
            block70: [0; 0x40],
        }
    }
}

/// 書き込みの記録 (要素サイズ・個数の組)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WriteRecord {
    /// バイト長。
    pub size: usize,
    /// 要素サイズ引数。
    pub elem: usize,
    /// 個数引数。
    pub count: usize,
}

/// 保存ストリームのモデル。書き込みごとに記録し、合計を数える。
#[derive(Clone, Debug, Default)]
pub struct SaveStream {
    /// 書き込み合計 (コールバック戻り値の累積)。
    pub counter: u64,
    /// 書き込み記録列。
    pub writes: Vec<WriteRecord>,
}

impl SaveStream {
    /// 書き込みコールバック相当。書いた要素数を返す。
    pub fn write(&mut self, size: usize, elem: usize, count: usize) -> u64 {
        self.writes.push(WriteRecord { size, elem, count });
        size as u64
    }
}

/// G030:406 形式の保存: 先にブロック交換 (フラグが 1 でない場合)、基底保存、
/// 4回の書き込み、最後に再度ブロック交換する。
///
/// ブロック交換・基底保存・要素サイズ換算はシームとして受け取る (部分着地)。
pub fn save_with_block_swap(
    inner: &mut SaveInner,
    stream: &mut SaveStream,
    swap_needed: bool,
    swap_block: &dyn Fn(&mut [u8; 0x40]),
    save_base: &dyn Fn(&mut SaveStream),
    component_size: &dyn Fn(usize) -> usize,
) {
    if swap_needed {
        swap_block(&mut inner.block30);
        swap_block(&mut inner.block70);
    }
    save_base(stream);
    stream.counter += stream.write(4, component_size(4), 1);
    stream.counter += stream.write(1, component_size(1), 1);
    stream.counter += stream.write(0x40, component_size(0x40), 1);
    stream.counter += stream.write(0x40, component_size(0x40), 1);
    if swap_needed {
        swap_block(&mut inner.block30);
        swap_block(&mut inner.block70);
    }
}

/// G030:405 形式の保存: 基底保存の後、書き込みパラメータが異なる4回を行い、
/// フラグが 1 でない場合は各ブロックの4ワード交換と仕上げを呼ぶ。
///
/// ワード交換・仕上げ・サイズ換算はシームとして受け取る (部分着地)。
pub fn save_with_word_swap(
    inner: &mut SaveInner,
    stream: &mut SaveStream,
    swap_needed: bool,
    save_base: &dyn Fn(&mut SaveStream),
    size_of: &dyn Fn(usize) -> usize,
    swap_word: &dyn Fn(&mut [u8; 0x40], usize),
    finish_block: &dyn Fn(&mut [u8; 0x40]),
) {
    save_base(stream);
    stream.counter += stream.write(4, size_of(4), 1);
    stream.counter += stream.write(1, size_of(1), 1);
    stream.counter += stream.write(0x40, 0, 0);
    stream.counter += stream.write(0x40, 0, 0);
    if swap_needed {
        for off in [0x30usize, 0x34, 0x38, 0x3c] {
            swap_word(&mut inner.block30, off);
        }
        finish_block(&mut inner.block30);
        for off in [0x30usize, 0x34, 0x38, 0x3c] {
            swap_word(&mut inner.block70, off);
        }
        finish_block(&mut inner.block70);
    }
}

// ---------------------------------------------------------------------------
// G030:407 ストリーム読み込みで得た記述子を対象へ反映する
// ---------------------------------------------------------------------------

/// 読み込み記述子。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LoadDescriptor {
    /// 浮動小数値。
    pub value: f32,
    /// フラグ。
    pub flag: bool,
    /// 変換スロット A。
    pub transform_a: [f32; 16],
    /// 変換スロット B。
    pub transform_b: [f32; 16],
}

/// 反映先。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LoadTarget {
    /// 浮動小数値。
    pub value: f32,
    /// フラグ。
    pub flag: bool,
    /// スロット A。
    pub slot_a: [f32; 16],
    /// スロット B。
    pub slot_b: [f32; 16],
}

/// 記述子が与えられなければ読み込みシームで局所記述子へ読み、
/// 基底読み込みシームの後、対象へ値を反映する (部分着地)。
pub fn load_descriptor_into(
    target: &mut LoadTarget,
    desc: Option<LoadDescriptor>,
    read_desc: &dyn Fn() -> LoadDescriptor,
    load_base: &dyn Fn(&LoadDescriptor),
) {
    let local;
    let desc = match desc {
        Some(d) => d,
        None => {
            local = read_desc();
            local
        }
    };
    load_base(&desc);
    target.value = desc.value;
    target.flag = desc.flag;
    target.slot_a = desc.transform_a;
    target.slot_b = desc.transform_b;
}

// ---------------------------------------------------------------------------
// G030:408 量子化しきい値の二分探索 (23回)
// ---------------------------------------------------------------------------

/// 2つの大域境界の間で二分探索を23回行い、中央値から定数を引いて返す。
///
/// 量子化変換はシームとして受け取り、境界と減算定数は未同定のため
/// 引数で受け取る (部分着地)。
pub fn quantized_threshold(
    low: f32,
    high: f32,
    subtract: f32,
    convert: &dyn Fn(f32) -> u16,
) -> f32 {
    let mut l = low;
    let mut h = high;
    for _ in 0..23 {
        let m = (h + l) * 0.5;
        let out = convert(m);
        if out < 11 {
            l = m;
        } else {
            h = m;
        }
    }
    (h + l) * 0.5 - subtract
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threshold_binary_search_monotonic() {
        // convert が m*100 の切り捨てなら、out<11 の境界は m<0.11。
        let v = quantized_threshold(0.0, 1.0, 0.0, &|m: f32| (m * 100.0) as u16);
        assert!((v - 0.11).abs() < 0.001);
    }

    #[test]
    fn save_swap_order() {
        let mut inner = SaveInner::default();
        let mut stream = SaveStream::default();
        let calls = std::cell::RefCell::new(Vec::new());
        let swap = |b: &mut [u8; 0x40]| {
            calls.borrow_mut().push("swap");
            b[0] ^= 0xff;
        };
        let base = |_s: &mut SaveStream| calls.borrow_mut().push("base");
        save_with_block_swap(&mut inner, &mut stream, true, &swap, &base, &|n| n);
        assert_eq!(stream.writes.len(), 4);
        assert_eq!(stream.counter, 4 + 1 + 0x40 + 0x40);
        let c = calls.borrow();
        assert_eq!(c.as_slice(), ["swap", "swap", "base", "swap", "swap"]);
    }
}
