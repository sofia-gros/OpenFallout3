//! 車両アナログドライバ入力の変換（逆転時符号反転、負値クランプ、2 区間
//! 折れ線出力）と、再生ファイル読込み手順の下書き。

/// アナログドライバ入力のパラメータと状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnalogDriverInput {
    /// 上昇側折れ点。
    pub slope_up: f32,
    /// 不感帯係数。
    pub dead_zone: f32,
    /// 下降側折れ点。
    pub slope_down: f32,
    /// 自動逆転の有効有無。
    pub auto_reverse: bool,
}

impl AnalogDriverInput {
    /// 既定構築。全て 0、自動逆転は無効。
    pub fn new() -> Self {
        Self {
            slope_up: 0.0,
            dead_zone: 0.0,
            slope_down: 0.0,
            auto_reverse: false,
        }
    }

    /// 逆転変換。逆転中かつ自動逆転有効なら入力を反転する。自動逆転無効で
    /// 逆転中なら 1.0 を返す。結果が正なら 0、そうでなければ符号反転した
    /// 絶対値を返す。
    pub fn reverse_transform(&self, reversing: bool, raw: f32) -> f32 {
        let v = if reversing && self.auto_reverse {
            -raw
        } else {
            raw
        };
        if !self.auto_reverse && reversing {
            return 1.0;
        }
        if v > 0.0 {
            return 0.0;
        }
        v * -1.0
    }

    /// フィルタ済み入力の取得。逆転中かつ自動逆転有効なら反転し、
    /// 負値は 0 にクランプする。
    pub fn filtered_value(&self, reversing: bool, filter_value: f32) -> f32 {
        let v = if reversing && self.auto_reverse {
            -filter_value
        } else {
            filter_value
        };
        if v < 0.0 {
            0.0
        } else {
            v
        }
    }

    /// 出力折れ線。絶対値が下降折れ点未満なら 0。上昇折れ点未満なら
    /// 不感帯係数を掛けた第 1 区間、それ以上は第 2 傾斜で補間し、
    /// 最後に入力の符号を掛ける。
    pub fn get_output(&self, position_x: f32) -> f32 {
        let x = position_x;
        let abs_x = x.abs();
        if abs_x < self.slope_down {
            return 0.0;
        }
        let sign = if x > 0.0 { 1.0 } else { -1.0 };
        if abs_x < self.slope_up {
            let v = (abs_x - self.slope_down) * self.dead_zone;
            return v * sign;
        }
        let change_y = (self.slope_up - self.slope_down) * self.dead_zone;
        let second_slope =
            (1.0 - change_y) / ((1.0 - self.slope_down) - (self.slope_up - self.slope_down));
        let v = change_y + (abs_x - self.slope_up) * second_slope;
        v * sign
    }
}

/// ボタン結果の判定材料。閾値は外部定数シームとして渡す。
pub struct ButtonThresholds {
    /// 低速判定の閾値。
    pub slow_limit: f32,
    /// 入力有効判定の閾値。
    pub input_limit: f32,
    /// 内積判定の閾値。
    pub dot_limit: f32,
}

/// ボタン結果。自動逆転無効なら入力フラグをそのまま返す。有効時は速度の
/// 大小と入力・内積の条件で 0/1 を決める原典分岐の写し。
#[allow(clippy::too_many_arguments)]
pub fn button_result(
    auto_reverse: bool,
    input_flag: i32,
    reversing: bool,
    speed_len: f32,
    filter_value: f32,
    dot: Option<f32>,
    th: &ButtonThresholds,
) -> i32 {
    if !auto_reverse {
        return input_flag;
    }
    let less = speed_len < th.slow_limit;
    let res;
    if filter_value > th.input_limit {
        res = 1;
        if speed_len > th.dot_limit {
            if let Some(d) = dot {
                if d < th.dot_limit {
                    return 1;
                }
            }
        }
    } else {
        res = 0;
    }
    if reversing {
        if less {
            return res;
        }
        1
    } else {
        if less && res != 0 {
            return 1;
        }
        0
    }
}

/// 複製のシーム対象。自身と同型の値を複製する。
pub fn clone_value<T: Copy>(value: &T) -> T {
    *value
}

/// 再生ファイルの読込みシーム群。
pub trait PlaybackSource {
    /// 発生元が既にあるか。
    fn has_source(&self) -> bool;
    /// 発生元を開く。成否を返す。
    fn open_source(&mut self, path: &str, quiet: bool, option: bool, sample: bool) -> bool;
    /// 第 1 の派生値を求める。
    fn derive_first(&mut self, sample: bool) -> f32;
    /// 第 2 の派生値を求める。
    fn derive_second(&mut self, first: f32, sample: bool) -> f32;
    /// 第 3 の派生値を求める。
    fn derive_third(&mut self, first: f32, sample: bool) -> f32;
    /// バッファを確保する。成否を返す。
    fn alloc_buffer(&mut self, size_a: i32, size_b: i32, kind: i32) -> bool;
    /// 失敗を通知する。
    fn report_failure(&mut self, path: &str);
}

/// 再生ファイルの読込み状態。
#[derive(Clone, Copy, Debug, Default)]
pub struct PlaybackState {
    /// 第 1 値。
    pub first: f32,
    /// 第 2 値。
    pub second: f32,
    /// 第 3 値。
    pub third: f32,
    /// 有効フラグ。
    pub active: i32,
}

/// 再生ファイルを開く。発生元が無く開くことにも失敗すれば偽。
/// 派生値を 3 つ順に求め、バッファ確保に失敗すれば静音でない場合に
/// 通知して有効フラグを 0 にして偽を返す。
pub fn open_playback<S: PlaybackSource>(
    src: &mut S,
    state: &mut PlaybackState,
    path: &str,
    quiet: bool,
    option: bool,
    sample: bool,
) -> bool {
    if !src.has_source() && !src.open_source(path, quiet, option, false) {
        return false;
    }
    let value = src.derive_first(sample);
    state.first = value;
    state.second = src.derive_second(value, sample);
    state.third = src.derive_third(state.first, sample);
    if !src.alloc_buffer(4, 256, 22) {
        if !quiet {
            src.report_failure(path);
        }
        state.active = 0;
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ctor_defaults() {
        let d = AnalogDriverInput::new();
        assert_eq!(d.slope_up, 0.0);
        assert_eq!(d.dead_zone, 0.0);
        assert_eq!(d.slope_down, 0.0);
        assert!(!d.auto_reverse);
    }

    #[test]
    fn filtered_clamps_negative() {
        let mut d = AnalogDriverInput::new();
        assert_eq!(d.filtered_value(false, -3.0), 0.0);
        assert_eq!(d.filtered_value(false, 2.5), 2.5);
        d.auto_reverse = true;
        assert_eq!(d.filtered_value(true, 2.0), 0.0);
        assert_eq!(d.filtered_value(true, -2.0), 2.0);
    }

    #[test]
    fn output_piecewise() {
        let d = AnalogDriverInput {
            slope_up: 0.8,
            dead_zone: 0.5,
            slope_down: 0.2,
            auto_reverse: false,
        };
        assert_eq!(d.get_output(0.1), 0.0);
        // 第1区間: (0.5-0.2)*0.5 = 0.15
        assert!((d.get_output(0.5) - 0.15).abs() < 1e-6);
        assert!((d.get_output(-0.5) + 0.15).abs() < 1e-6);
        // 第2区間: changeY=0.3, secondSlope=0.7/(0.8-0.6)=3.5, v=0.3+0.2*3.5=1.0
        assert!((d.get_output(1.0) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn reverse_transform_cases() {
        let mut d = AnalogDriverInput::new();
        assert_eq!(d.reverse_transform(true, -4.0), 1.0);
        d.auto_reverse = true;
        assert_eq!(d.reverse_transform(true, 4.0), 4.0);
        assert_eq!(d.reverse_transform(false, -4.0), 4.0);
        assert_eq!(d.reverse_transform(false, 4.0), 0.0);
    }
}
