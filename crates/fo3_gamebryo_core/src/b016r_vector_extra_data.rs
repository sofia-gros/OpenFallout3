//! # ベクトル追加データ
//!
//! 4成分ベクトルを保持する追加データの等価判定、読み込み、保存、
//! ビューア文字列を扱う。ストリームと文字列列は名前つきシームとして
//! 分離し、版分岐と代入順序を再現する。

/// ベクトル追加データ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VectorExtraData {
    /// 4つのベクトル成分。
    pub components: [f32; 4],
}

impl VectorExtraData {
    /// 等価判定。相手があれば成分を0から3まで順に比較し、異なる
    /// 成分があれば即座に偽を返す。すべて等しければ真。
    /// 相手が無ければ偽を返す。
    pub fn is_vector_equal(&self, other: Option<&VectorExtraData>) -> bool {
        if let Some(other) = other {
            for i in 0..4 {
                if self.components[i] != other.components[i] {
                    return false;
                }
            }
            return true;
        }
        false
    }
}

/// ベクトル読み込みのシーム。
pub trait VectorLoadSeams {
    /// 基底部分の読み込み。
    fn load_base(&mut self);
    /// ストリームのバージョン値（オフセット 0xd8 相当）。
    fn stream_version(&self) -> u32;
    /// 3成分の一時ベクトルを読み込む（旧版経路）。
    fn load_temp_vector(&mut self) -> [f32; 3];
    /// 成分を1つ書き出す（新版経路のファイル書き込み）。
    fn write_component(&mut self, value: f32);
}

/// 旧版境界（この値未満では一時ベクトル経由で読み込む）。
pub const VECTOR_LEGACY_VERSION_BOUNDARY: u32 = 0x0500_000e;

/// ベクトル追加データを読み込む。
///
/// 基底読み込みの後、旧版では一時ベクトルを読み取って成分0〜2へ
/// 移し、成分3を 0.0 にする。新版では4成分を順に書き出し経路へ
/// 渡す（原典の当該関数は新版で書き込みを行う形になっており、
/// トレースのとおりに再現する）。
pub fn load_vector_extra_data(data: &mut VectorExtraData, seams: &mut dyn VectorLoadSeams) {
    seams.load_base();
    if seams.stream_version() < VECTOR_LEGACY_VERSION_BOUNDARY {
        let tmp = seams.load_temp_vector();
        data.components[0] = tmp[0];
        data.components[1] = tmp[1];
        data.components[2] = tmp[2];
        data.components[3] = 0.0;
        return;
    }
    for i in 0..4 {
        let value = data.components[i];
        seams.write_component(value);
    }
}

/// ベクトル保存のシーム。
pub trait VectorSaveSeams {
    /// 基底部分の保存。
    fn save_base(&mut self);
    /// 浮動小数値を1つ保存する。
    fn save_float(&mut self, value: f32);
}

/// ベクトル追加データを保存する。基底保存の後、4成分を順に保存する。
pub fn save_vector_extra_data(data: &VectorExtraData, seams: &mut dyn VectorSaveSeams) {
    seams.save_base();
    for i in 0..4 {
        seams.save_float(data.components[i]);
    }
}

/// 文字列列のモデル（ビューア文字列用）。
#[derive(Clone, Debug, Default)]
pub struct ViewerStringArray {
    /// 文字列列。
    pub items: Vec<String>,
    /// 現在位置。
    pub position: usize,
    /// 容量（不足時に拡張する単位）。
    pub capacity: usize,
}

impl ViewerStringArray {
    /// 現在位置へ文字列を設定する。位置が件数以上なら容量を
    /// 「容量＋位置」まで拡張してから設定し、位置を1つ進める。
    pub fn set_at_current(&mut self, text: String) {
        if self.position >= self.items.len() {
            let new_len = self.capacity + self.position;
            self.items.resize(new_len, String::new());
        }
        self.items[self.position] = text;
        self.position += 1;
    }
}

/// ベクトル追加データのビューア文字列を生成する。
///
/// 基底文字列の後、種別名文字列を現在位置へ設定し、次に
/// 「Vector = (x,y,z,w)」形式（各成分は幅5・小数3桁）の文字列を
/// 生成して現在位置へ設定する。
pub fn collect_vector_viewer_strings(
    data: &VectorExtraData,
    array: &mut ViewerStringArray,
    base_strings: &mut dyn FnMut(&mut ViewerStringArray),
    type_name: &str,
) {
    base_strings(array);
    array.set_at_current(type_name.to_string());
    let text = format!(
        "Vector = ({:5.3},{:5.3},{:5.3},{:5.3})",
        data.components[0], data.components[1], data.components[2], data.components[3]
    );
    array.set_at_current(text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector_equal_cases() {
        let a = VectorExtraData { components: [1.0, 2.0, 3.0, 4.0] };
        assert!(a.is_vector_equal(Some(&VectorExtraData { components: [1.0, 2.0, 3.0, 4.0] })));
        assert!(!a.is_vector_equal(Some(&VectorExtraData { components: [1.0, 2.0, 3.0, 5.0] })));
        assert!(!a.is_vector_equal(None));
    }

    struct LoadSeams {
        version: u32,
        temp: [f32; 3],
        written: Vec<f32>,
    }

    impl VectorLoadSeams for LoadSeams {
        fn load_base(&mut self) {}
        fn stream_version(&self) -> u32 { self.version }
        fn load_temp_vector(&mut self) -> [f32; 3] { self.temp }
        fn write_component(&mut self, value: f32) { self.written.push(value); }
    }

    #[test]
    fn legacy_load_zeroes_fourth() {
        let mut data = VectorExtraData { components: [9.0; 4] };
        let mut seams = LoadSeams { version: 0x0500_000d, temp: [1.0, 2.0, 3.0], written: vec![] };
        load_vector_extra_data(&mut data, &mut seams);
        assert_eq!(data.components, [1.0, 2.0, 3.0, 0.0]);
    }

    #[test]
    fn modern_load_writes_components() {
        let mut data = VectorExtraData { components: [1.0, 2.0, 3.0, 4.0] };
        let mut seams = LoadSeams { version: 0x0500_000e, temp: [0.0; 3], written: vec![] };
        load_vector_extra_data(&mut data, &mut seams);
        assert_eq!(seams.written, vec![1.0, 2.0, 3.0, 4.0]);
    }

    #[test]
    fn viewer_strings_format() {
        let data = VectorExtraData { components: [1.0, 2.5, -3.25, 0.0] };
        let mut array = ViewerStringArray { capacity: 4, ..Default::default() };
        let mut noop = |_: &mut ViewerStringArray| {};
        collect_vector_viewer_strings(&data, &mut array, &mut noop, "VectorExtraData");
        assert_eq!(array.items[0], "VectorExtraData");
        assert_eq!(array.items[1], "Vector = (1.000,2.500,-3.250,0.000)");
    }
}
