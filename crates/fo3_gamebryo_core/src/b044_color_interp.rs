//! 色補間器の値保持・更新・定数キー畳み込み。
//!
//! 色は 4 成分の単精度浮動小数で保持する。既定色は全成分 0 とする
//! （原典の既定色定数の数値はトレースに現れないため、比較対象として
//! 呼び出し側から渡す形のシームにする箇所を明示する）。

/// RGBA 色（4 成分）。
pub type RgbaColor = [f32; 4];

/// 色キーの種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorKeyType {
    /// 線形キー。
    Linear,
    /// ステップキー。
    Step,
    /// その他。
    Other,
}

/// 色キー 1 件。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorKey {
    /// キーの色。
    pub color: RgbaColor,
}

/// 色補間器の下書きモデル。
#[derive(Clone, Debug, PartialEq)]
pub struct ColorInterpolator {
    /// 現在の色値。
    pub color_value: RgbaColor,
    /// 色データを持つかどうか（参照保持の有無）。
    pub has_color_data: bool,
    /// 色キー列（データがある場合）。
    pub keys: Vec<ColorKey>,
    /// キー種類。
    pub key_type: ColorKeyType,
    /// 最後に使ったキー番号。
    pub last_key_index: u32,
    /// 最終更新時刻。
    pub last_time: f32,
    /// 派生値再計算の対象範囲（前方計算シームへ渡した引数の記録）。
    pub last_fill_range: Option<(f32, f32)>,
}

impl Default for ColorInterpolator {
    fn default() -> Self {
        Self {
            color_value: [0.0; 4],
            has_color_data: false,
            keys: Vec::new(),
            key_type: ColorKeyType::Other,
            last_key_index: 0,
            last_time: f32::NEG_INFINITY,
            last_fill_range: None,
        }
    }
}

impl ColorInterpolator {
    /// 4 つの符号なし成分から色値を作って構築する。データなし、最終キー番号 0。
    pub fn from_components(r: u32, g: u32, b: u32, a: u32) -> Self {
        let mut s = Self::default();
        s.color_value = [r as f32, g as f32, b as f32, a as f32];
        s
    }

    /// 色値を設定し、色データを破棄する（保持参照を外す）。
    pub fn set_color_value(&mut self, color: RgbaColor) {
        self.has_color_data = false;
        self.keys.clear();
        self.color_value = color;
    }

    /// 派生値の前方計算。データがある場合だけ範囲を記録するシーム。
    pub fn fill_derived_values(&mut self, start: f32, end: f32) {
        if self.has_color_data {
            self.last_fill_range = Some((start, end));
        }
    }

    /// 定数色キーの畳み込み。
    /// データなしなら何もしない。キー 0 件ならデータを捨てて既定色へ。
    /// 先頭キーの色を基準に、線形／ステップでは全キー同色かを確認し、
    /// 同色（またはキー 1 件）ならデータを捨ててその色を現在値にする。
    pub fn collapse_constant_color_keys(&mut self, default_color: RgbaColor) {
        if !self.has_color_data {
            return;
        }
        if self.keys.is_empty() {
            self.has_color_data = false;
            self.keys.clear();
            self.color_value = default_color;
            return;
        }
        let value = self.keys[0].color;
        if self.keys.len() != 1 {
            let mut all_equal = false;
            if matches!(self.key_type, ColorKeyType::Linear | ColorKeyType::Step) {
                all_equal = true;
                for key in self.keys.iter().skip(1) {
                    if key.color != value {
                        all_equal = false;
                        break;
                    }
                }
            }
            if !all_equal {
                return;
            }
        }
        self.has_color_data = false;
        self.keys.clear();
        self.color_value = value;
    }

    /// 時刻で更新する。同じ時刻なら現在値を書き戻し、既定色と等しいかで成否を返す。
    /// データがありキーがあれば補間シームの結果（先頭キー色）を現在値にする。
    pub fn update(&mut self, time: f32, default_color: RgbaColor) -> (bool, RgbaColor) {
        if self.last_time == time {
            let out = self.color_value;
            return (self.color_value != default_color, out);
        }
        if self.has_color_data && !self.keys.is_empty() {
            // 補間計算そのものは名前つきシーム（補間器本体の後段実装）。
            self.color_value = interpolate_color_keys_seam(self, time);
        }
        if self.color_value == default_color {
            return (false, self.color_value);
        }
        let out = self.color_value;
        self.last_time = time;
        (true, out)
    }

    /// 範囲で切り取った新しい補間器を作るシーム。
    /// データがある場合はキー列と種類を引き継ぎ、最終キー番号を 0 に戻す。
    pub fn create_clipped(&self, _start: f32, _end: f32) -> Self {
        let mut out = Self::default();
        out.color_value = self.color_value;
        if self.has_color_data {
            out.has_color_data = true;
            out.keys = self.keys.clone();
            out.key_type = self.key_type;
            out.last_key_index = 0;
        }
        out
    }

    /// メンバを別の補間器へコピーする（色、データ有無、最終キー番号）。
    pub fn copy_members_to(&self, dest: &mut Self) {
        dest.color_value = self.color_value;
        dest.has_color_data = self.has_color_data;
        dest.keys = self.keys.clone();
        dest.key_type = self.key_type;
        dest.last_key_index = self.last_key_index;
    }

    /// 保持データの内側ポインタ相当（データがある場合の先頭キー色への参照）。
    pub fn nested_color(&self) -> Option<&RgbaColor> {
        if !self.has_color_data {
            return None;
        }
        self.keys.first().map(|k| &k.color)
    }

    /// ビューア表示用の項目名一覧を作る。
    pub fn viewer_string_names(&self) -> Vec<String> {
        vec![
            "m_kColorValue".to_string(),
            "m_spColorData".to_string(),
        ]
    }
}

/// 色キー補間の名前つきシーム。現段階では先頭キー色を返す中核近似ではなく、
/// 呼び出し側が差し替える前提の明示シーム（部分着地の残部）。
pub fn interpolate_color_keys_seam(interp: &ColorInterpolator, _time: f32) -> RgbaColor {
    interp.keys.first().map(|k| k.color).unwrap_or(interp.color_value)
}

/// 新しい色補間器を確保して構築する（既定色、データなし、最終キー番号 0）。
pub fn create_color_interpolator_object() -> ColorInterpolator {
    ColorInterpolator::default()
}

/// 既存の補間器を複製して新しい補間器を作る（メンバコピー）。
pub fn clone_color_interpolator(source: &ColorInterpolator) -> ColorInterpolator {
    let mut out = ColorInterpolator::default();
    source.copy_members_to(&mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_value_clears_data() {
        let mut c = ColorInterpolator { has_color_data: true, keys: vec![ColorKey { color: [1.0; 4] }], ..Default::default() };
        c.set_color_value([2.0, 3.0, 4.0, 5.0]);
        assert!(!c.has_color_data);
        assert_eq!(c.color_value, [2.0, 3.0, 4.0, 5.0]);
    }

    #[test]
    fn collapse_literals() {
        let mut c = ColorInterpolator {
            has_color_data: true,
            key_type: ColorKeyType::Linear,
            keys: vec![ColorKey { color: [1.0, 0.0, 0.0, 1.0] }, ColorKey { color: [1.0, 0.0, 0.0, 1.0] }],
            ..Default::default()
        };
        c.collapse_constant_color_keys([9.0; 4]);
        assert!(!c.has_color_data);
        assert_eq!(c.color_value, [1.0, 0.0, 0.0, 1.0]);
        let mut d = ColorInterpolator { has_color_data: true, keys: vec![], ..Default::default() };
        d.collapse_constant_color_keys([9.0; 4]);
        assert_eq!(d.color_value, [9.0; 4]);
    }

    #[test]
    fn update_same_time() {
        let mut c = ColorInterpolator { color_value: [1.0, 2.0, 3.0, 4.0], last_time: 2.0, ..Default::default() };
        let (ok, out) = c.update(2.0, [0.0; 4]);
        assert!(ok);
        assert_eq!(out, [1.0, 2.0, 3.0, 4.0]);
        let (ok2, _) = c.update(2.0, [1.0, 2.0, 3.0, 4.0]);
        assert!(!ok2);
    }

    #[test]
    fn components_and_nested() {
        let c = ColorInterpolator::from_components(10, 20, 30, 40);
        assert_eq!(c.color_value, [10.0, 20.0, 30.0, 40.0]);
        assert_eq!(c.last_key_index, 0);
        assert_eq!(c.nested_color(), None);
    }
}
