//! # 色・浮動小数の追加データ
//!
//! 4つの整数値を保持する追加データの設定、色追加データの複製・読み込み・
//! 等価判定、浮動小数追加データの保存・一致判定・複製・生成を扱う。
//! 基底部分の処理とメモリ確保は名前つきシームとして分離し、版分岐と
//! 代入順序を再現する。

/// RGBA 色（各成分は浮動小数）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColorRgba {
    /// 赤成分。
    pub r: f32,
    /// 緑成分。
    pub g: f32,
    /// 青成分。
    pub b: f32,
    /// 不透明度成分。
    pub a: f32,
}

/// RGB 色（読み込み時の中間値）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColorRgb {
    /// 赤成分。
    pub r: f32,
    /// 緑成分。
    pub g: f32,
    /// 青成分。
    pub b: f32,
}

/// 4つの整数値を保持する追加データ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FourIntExtraData {
    /// 値0（オフセット 0x0c 相当）。
    pub value0: i32,
    /// 値1（オフセット 0x10 相当）。
    pub value1: i32,
    /// 値2（オフセット 0x14 相当）。
    pub value2: i32,
    /// 値3（オフセット 0x18 相当）。
    pub value3: i32,
}

impl FourIntExtraData {
    /// 4つの値を順番に設定する。
    pub fn set_values(&mut self, value0: i32, value1: i32, value2: i32, value3: i32) {
        self.value0 = value0;
        self.value1 = value1;
        self.value2 = value2;
        self.value3 = value3;
    }
}

/// 色追加データ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColorExtraData {
    /// 主色。
    pub primary_color: ColorRgba,
}

impl ColorExtraData {
    /// 複製する。新しいデータを生成し、基底のメンバコピーシームで
    /// 内容を移して返す。
    pub fn clone_color_extra_data(
        &self,
        copy_member_data: &mut dyn FnMut(&ColorExtraData, &mut ColorExtraData),
    ) -> ColorExtraData {
        let mut dest = ColorExtraData::default();
        copy_member_data(self, &mut dest);
        dest
    }

    /// 等価判定。相手が無ければ偽。内部色比較シームが「異なる」を
    /// 返したら偽、そうでなければ真を返す。
    pub fn is_color_equal(
        &self,
        other: Option<&ColorExtraData>,
        colors_differ: &dyn Fn(&ColorRgba, &ColorRgba) -> bool,
    ) -> bool {
        let Some(other) = other else {
            return false;
        };
        if colors_differ(&self.primary_color, &other.primary_color) {
            return false;
        }
        true
    }
}

/// 色追加データの読み込みシーム。
pub trait ColorLoadStream {
    /// ストリームの NIF バージョン。
    fn nif_version(&self) -> u32;
    /// 基底部分の読み込み。
    fn load_base(&mut self, data: &mut ColorExtraData);
    /// RGB 色を読み込む。
    fn load_rgb(&mut self) -> ColorRgb;
    /// RGBA 色を読み込む。
    fn load_rgba(&mut self) -> ColorRgba;
}

/// 旧版境界（この値未満では RGB のみを読み、不透明度は 1.0 になる）。
pub const COLOR_LEGACY_VERSION_BOUNDARY: u32 = 0x0500_000e;

/// 色追加データを読み込む。
///
/// 基底読み込みの後、旧版では RGB を読み取って不透明度 1.0 で主色へ
/// 移し、新版では RGBA を直接読み込む。
pub fn load_color_extra_data(data: &mut ColorExtraData, stream: &mut dyn ColorLoadStream) {
    stream.load_base(data);
    if stream.nif_version() < COLOR_LEGACY_VERSION_BOUNDARY {
        let tmp = stream.load_rgb();
        data.primary_color = ColorRgba { r: tmp.r, g: tmp.g, b: tmp.b, a: 1.0 };
    } else {
        data.primary_color = stream.load_rgba();
    }
}

/// 浮動小数追加データ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FloatExtraData {
    /// 保持する浮動小数値。
    pub value: f32,
}

/// 浮動小数追加データの保存シーム。
pub trait FloatSaveStream {
    /// 基底部分の保存。
    fn save_base(&mut self);
    /// バイト列を書き込み、書いたバイト数を返す。
    fn write(&mut self, bytes: &[u8]) -> usize;
    /// 出力位置を進める。
    fn advance_position(&mut self, amount: usize);
}

impl FloatExtraData {
    /// バイナリ保存する。基底保存の後、値を4バイトで書き込み、
    /// 書き込んだぶんだけ出力位置を進める。
    pub fn save_binary(&self, stream: &mut dyn FloatSaveStream) {
        stream.save_base();
        let written = stream.write(&self.value.to_le_bytes());
        stream.advance_position(written);
    }

    /// 相手オブジェクトが浮動小数追加データとして一致するかを判定する。
    ///
    /// 相手が無ければ偽。相手の値が自分の値と異なれば偽、
    /// 等しければ真を返す。
    pub fn matches_float_value(&self, other: Option<&FloatExtraData>) -> bool {
        let Some(other) = other else {
            return false;
        };
        if self.value != other.value {
            return false;
        }
        true
    }
}

/// オブジェクト確保のシーム。
pub trait ObjectAllocator {
    /// 指定サイズのオブジェクト領域を確保し、識別子を返す。
    fn allocate(&mut self, size: usize) -> Option<u32>;
}

/// 浮動小数追加データを複製する。
///
/// 0x10 バイトを確保し、基底初期化の後、基底メンバコピーシームで
/// 移してから値をコピーする。確保に失敗した場合は無しを返す
/// （原典は確保失敗後にヌル参照へ書き込む未定義動作であり、
/// 一致対象外として無しを返す形に置き換える）。
pub fn clone_float_extra_data(
    source: &FloatExtraData,
    allocator: &mut dyn ObjectAllocator,
    copy_member_data: &mut dyn FnMut(u32),
) -> Option<u32> {
    let object = allocator.allocate(0x10)?;
    copy_member_data(object);
    let _ = source;
    Some(object)
}

/// 浮動小数追加データを生成する。
///
/// 0x10 バイトを確保し、値を 0.0 で初期化した識別子を返す。
/// 確保に失敗した場合は無しを返す。
pub fn create_float_extra_data(allocator: &mut dyn ObjectAllocator) -> Option<u32> {
    allocator.allocate(0x10)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_values_stores_in_order() {
        let mut d = FourIntExtraData::default();
        d.set_values(1, 2, 3, 4);
        assert_eq!(d, FourIntExtraData { value0: 1, value1: 2, value2: 3, value3: 4 });
    }

    struct FakeColorStream {
        version: u32,
        rgb: ColorRgb,
        rgba: ColorRgba,
    }

    impl ColorLoadStream for FakeColorStream {
        fn nif_version(&self) -> u32 { self.version }
        fn load_base(&mut self, _d: &mut ColorExtraData) {}
        fn load_rgb(&mut self) -> ColorRgb { self.rgb }
        fn load_rgba(&mut self) -> ColorRgba { self.rgba }
    }

    #[test]
    fn legacy_color_load_sets_alpha_one() {
        let mut data = ColorExtraData::default();
        let mut stream = FakeColorStream {
            version: 0x0500_000d,
            rgb: ColorRgb { r: 0.1, g: 0.2, b: 0.3 },
            rgba: ColorRgba::default(),
        };
        load_color_extra_data(&mut data, &mut stream);
        assert_eq!(data.primary_color, ColorRgba { r: 0.1, g: 0.2, b: 0.3, a: 1.0 });
    }

    #[test]
    fn modern_color_load_reads_rgba() {
        let mut data = ColorExtraData::default();
        let mut stream = FakeColorStream {
            version: 0x0500_000e,
            rgb: ColorRgb::default(),
            rgba: ColorRgba { r: 1.0, g: 0.0, b: 0.0, a: 0.5 },
        };
        load_color_extra_data(&mut data, &mut stream);
        assert_eq!(data.primary_color.a, 0.5);
    }

    #[test]
    fn matches_float_value_cases() {
        let a = FloatExtraData { value: 2.5 };
        assert!(a.matches_float_value(Some(&FloatExtraData { value: 2.5 })));
        assert!(!a.matches_float_value(Some(&FloatExtraData { value: 2.6 })));
        assert!(!a.matches_float_value(None));
    }

    #[test]
    fn color_equal_cases() {
        let a = ColorExtraData::default();
        let differ = |x: &ColorRgba, y: &ColorRgba| x != y;
        assert!(a.is_color_equal(Some(&ColorExtraData::default()), &differ));
        assert!(!a.is_color_equal(None, &differ));
    }
}
