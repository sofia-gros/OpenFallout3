//! 圧縮スプライン補間器（点3成分・色4成分）の下書き：等価判定、時刻評価の
//! キャッシュ、複製、生成、色補間器のメンバ複写。
//!
//! スプライン評価本体は名前つきシームで表し、キャッシュ条件・正規化時刻・
//! 引数順序はトレースどおりに再現する。

/// 無効な制御点インデックス。
pub const INVALID_INDEX: u16 = 0xffff;
/// 時刻キャッシュの無効値。
pub const INVALID_TIME: f32 = -3.402823466e38;

/// 圧縮スプライン補間器の共通状態。
#[derive(Debug, Clone, PartialEq)]
pub struct CompSplineState {
    /// 基底の等価判定に使う値。
    pub base_equal_key: u32,
    /// オフセット＋半範囲のペア（2組）。
    pub offset_and_half_range: [f32; 2],
    /// 前回評価時刻。
    pub last_time: f32,
    /// 開始時刻。
    pub start_time: f32,
    /// 終了時刻。
    pub end_time: f32,
    /// 制御点インデックス（0xffff = なし）。
    pub control_point_index: u16,
    /// スケール（評価シームへ渡す）。
    pub scale: f32,
    /// バイアス（評価シームへ渡す）。
    pub bias: f32,
    /// 成分オフセット。
    pub component_offset: u32,
}

impl CompSplineState {
    /// 既定状態（インデックス無効、時刻無効）。
    pub fn new() -> Self {
        Self {
            base_equal_key: 0,
            offset_and_half_range: [0.0; 2],
            last_time: INVALID_TIME,
            start_time: 0.0,
            end_time: 0.0,
            control_point_index: INVALID_INDEX,
            scale: 0.0,
            bias: 0.0,
            component_offset: 0,
        }
    }

    /// 等価判定。基底判定が偽なら偽。続いてオフセット＋半範囲の2組が双方
    /// 一致する場合だけ真。
    pub fn is_equal(&self, other: &Self, base_equal: bool) -> bool {
        if !base_equal {
            return false;
        }
        for i in 0..2 {
            if self.offset_and_half_range[i] != other.offset_and_half_range[i] {
                return false;
            }
        }
        true
    }
}

impl Default for CompSplineState {
    fn default() -> Self {
        Self::new()
    }
}

/// 点3成分の圧縮スプライン補間器。評価結果のキャッシュを持つ。
#[derive(Debug, Clone, PartialEq)]
pub struct CompPoint3Interpolator {
    /// 共通状態。
    pub state: CompSplineState,
    /// キャッシュ済み評価値。
    pub last_value: [f32; 3],
    /// 開始値（複製で引き継ぐ）。
    pub start_value: f32,
    /// 終了値（複製で引き継ぐ）。
    pub end_value: f32,
}

impl CompPoint3Interpolator {
    /// 時刻で評価する。前回と同時刻ならキャッシュを書き出して真。
    /// 制御点インデックスが有効なら正規化時刻で評価シームを呼び、サンプル
    /// 3成分をキャッシュへ入れる。最後にキャッシュを書き出し、時刻を記録
    /// して真を返す。
    pub fn evaluate(
        &mut self,
        time: f32,
        sample: impl FnOnce(f32, &mut [f32; 3], u32, u16, f32, f32),
        out: &mut [f32; 3],
    ) -> bool {
        if self.state.last_time == time {
            *out = self.last_value;
            return true;
        }
        if self.state.control_point_index != INVALID_INDEX {
            let normalized =
                (time - self.state.start_time) / (self.state.end_time - self.state.start_time);
            let mut samples = [0.0f32; 3];
            sample(
                normalized,
                &mut samples,
                self.state.component_offset,
                self.state.control_point_index,
                self.state.scale,
                self.state.bias,
            );
            self.last_value = samples;
        }
        *out = self.last_value;
        self.state.last_time = time;
        true
    }

    /// 複製する。新規生成（開始・終了値は無効値で初期化）→メンバ複写シーム→
    /// 開始値・終了値を元から上書きする順序を再現する。
    pub fn create_clone(&self, copy_members: impl FnOnce(&mut Self)) -> Self {
        let mut cloned = Self {
            state: CompSplineState::new(),
            last_value: [0.0; 3],
            start_value: INVALID_TIME,
            end_value: INVALID_TIME,
        };
        copy_members(&mut cloned);
        cloned.start_value = self.start_value;
        cloned.end_value = self.end_value;
        cloned
    }
}

/// 色4成分の圧縮スプライン補間器。
#[derive(Debug, Clone, PartialEq)]
pub struct CompColorInterpolator {
    /// 共通状態。
    pub state: CompSplineState,
    /// キャッシュ済み色（RGBA）。
    pub cached_color: [f32; 4],
    /// 開始値。
    pub start_value: f32,
    /// 終了値。
    pub end_value: f32,
}

impl CompColorInterpolator {
    /// 時刻で色を評価する。前回と同時刻ならキャッシュを書き出して 1。
    /// 開始インデックスが有効なら正規化時刻で評価シーム（成分4、バイアス→
    /// 乗数の順）を呼び、サンプルから色を作ってキャッシュする。最後に
    /// キャッシュを書き出し、時刻を記録して 1 を返す。
    pub fn evaluate_color(
        &mut self,
        time: f32,
        sample: impl FnOnce(f32, &mut [f32; 4], u32, u16, f32, f32),
        out: &mut [f32; 4],
    ) -> u8 {
        if self.state.last_time == time {
            *out = self.cached_color;
            return 1;
        }
        if self.state.control_point_index != INVALID_INDEX {
            let normalized =
                (time - self.state.start_time) / (self.state.end_time - self.state.start_time);
            let mut values = [0.0f32; 4];
            sample(
                normalized,
                &mut values,
                self.state.component_offset,
                self.state.control_point_index,
                self.state.bias,
                self.state.scale,
            );
            self.cached_color = values;
        }
        *out = self.cached_color;
        self.state.last_time = time;
        1
    }

    /// 複製する。生成（開始・終了値は無効値）→メンバ複写シーム→開始値・
    /// 終了値の上書き、の順序を再現する。
    pub fn create_clone(&self, copy_members: impl FnOnce(&mut Self)) -> Self {
        let mut cloned = Self {
            state: CompSplineState::new(),
            cached_color: [0.0; 4],
            start_value: INVALID_TIME,
            end_value: INVALID_TIME,
        };
        copy_members(&mut cloned);
        cloned.start_value = self.start_value;
        cloned.end_value = self.end_value;
        cloned
    }
}

/// 点3成分補間器のバイナリ読み込み。基底読み込みシームの後に、シーケンス
/// オフセットの2要素（f32×2）を配列として読み込む。
pub fn load_point3_binary(
    sequence_offset: &mut [f32; 2],
    values: [f32; 2],
    base_load: impl FnOnce(),
) {
    base_load();
    *sequence_offset = values;
}

/// 生成時の初期スカラー（開始・終了値のペアは無効値）。
pub fn created_scalar_pair() -> [f32; 2] {
    [INVALID_TIME, INVALID_TIME]
}

/// 色補間器のメンバ複写。基底複写シームの後、対象のオフセット 0x1c から
/// 0x2c までの 5 つの整数（色値＋ハンドル）を元からコピーする。
pub fn copy_color_members(source: &[i32; 5], target: &mut [i32; 5], base_copy: impl FnOnce()) {
    base_copy();
    *target = *source;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state_with_index() -> CompSplineState {
        let mut s = CompSplineState::new();
        s.control_point_index = 3;
        s.start_time = 1.0;
        s.end_time = 3.0;
        s
    }

    #[test]
    fn equal_requires_base_and_pairs() {
        let a = CompSplineState::new();
        let b = CompSplineState::new();
        assert!(a.is_equal(&b, true));
        assert!(!a.is_equal(&b, false));
        let mut c = CompSplineState::new();
        c.offset_and_half_range[1] = 1.0;
        assert!(!a.is_equal(&c, true));
    }

    #[test]
    fn point3_cache_hit_skips_sample() {
        let mut it = CompPoint3Interpolator {
            state: state_with_index(),
            last_value: [7.0, 8.0, 9.0],
            start_value: 0.0,
            end_value: 0.0,
        };
        it.state.last_time = 2.0;
        let mut out = [0.0; 3];
        let ok = it.evaluate(
            2.0,
            |_, _, _, _, _, _| panic!("sample must not be called"),
            &mut out,
        );
        assert!(ok);
        assert_eq!(out, [7.0, 8.0, 9.0]);
    }

    #[test]
    fn point3_normalized_time() {
        let mut it = CompPoint3Interpolator {
            state: state_with_index(),
            last_value: [0.0; 3],
            start_value: 0.0,
            end_value: 0.0,
        };
        let mut out = [0.0; 3];
        it.evaluate(
            2.0,
            |t, samples, _, _, _, _| {
                assert_eq!(t, 0.5);
                *samples = [1.0, 2.0, 3.0];
            },
            &mut out,
        );
        assert_eq!(out, [1.0, 2.0, 3.0]);
        assert_eq!(it.state.last_time, 2.0);
    }

    #[test]
    fn color_clone_overwrites_pair() {
        let src = CompColorInterpolator {
            state: CompSplineState::new(),
            cached_color: [0.0; 4],
            start_value: 5.0,
            end_value: 6.0,
        };
        let cloned = src.create_clone(|_| {});
        assert_eq!(cloned.start_value, 5.0);
        assert_eq!(cloned.end_value, 6.0);
        assert_eq!(created_scalar_pair(), [INVALID_TIME, INVALID_TIME]);
    }

    #[test]
    fn copy_five_ints() {
        let mut target = [0i32; 5];
        copy_color_members(&[1, 2, 3, 4, 5], &mut target, || {});
        assert_eq!(target, [1, 2, 3, 4, 5]);
    }
}
