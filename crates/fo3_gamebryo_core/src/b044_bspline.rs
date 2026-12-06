//! B スプライン変換補間器のチャンネル操作と評価。
//!
//! チャンネルは 0=平行移動、1=回転、2=拡大縮小。ハンドルは符号なし
//! 32 ビットで、無効値は 0xFFFF。

/// 無効なコントロールポイントハンドル。
pub const INVALID_HANDLE: u32 = 0xFFFF;

/// チャンネルごとの値の個数（第 1 表）。
/// 0→3、1→4、2→1、それ以外→0。
pub fn channel_value_count(channel: u16) -> u32 {
    match channel {
        0 => 3,
        1 => 4,
        2 => 1,
        _ => 0,
    }
}

/// チャンネルごとの値の個数（第 2 表）。
/// 0→3、1→3、2→3、それ以外→0。
pub fn channel_value_count_uniform(channel: u16) -> u32 {
    match channel {
        0 | 1 | 2 => 3,
        _ => 0,
    }
}

/// B スプライン変換補間器の下書きモデル。
#[derive(Clone, Debug, PartialEq)]
pub struct BSplineTransformInterpolator {
    /// 平行移動ハンドル。
    pub translation_handle: u32,
    /// 回転ハンドル。
    pub rotation_handle: u32,
    /// 拡大縮小ハンドル。
    pub scale_handle: u32,
    /// 既定変換（平行移動、回転 4 成分、拡大縮小）。
    pub default_translation: [f32; 3],
    /// 既定回転。
    pub default_rotation: [f32; 4],
    /// 既定拡大縮小。
    pub default_scale: f32,
    /// チャンネルごとのコントロールポイント数。
    pub control_point_counts: [u32; 3],
    /// チャンネルごとの現在値（有効判定用）。
    pub channel_values: [u32; 3],
    /// 開始時刻。
    pub start_time: f32,
    /// 終了時刻。
    pub end_time: f32,
    /// 最終評価時刻。
    pub last_time: f32,
    /// 現在の平行移動。
    pub translation: [f32; 3],
    /// 現在の回転。
    pub rotation: [f32; 4],
    /// 現在の拡大縮小。
    pub scale: f32,
}

impl Default for BSplineTransformInterpolator {
    fn default() -> Self {
        Self {
            translation_handle: INVALID_HANDLE,
            rotation_handle: INVALID_HANDLE,
            scale_handle: INVALID_HANDLE,
            default_translation: [0.0; 3],
            default_rotation: [0.0, 0.0, 0.0, 1.0],
            default_scale: 1.0,
            control_point_counts: [0; 3],
            channel_values: [0; 3],
            start_time: 0.0,
            end_time: 0.0,
            last_time: f32::NEG_INFINITY,
            translation: [0.0; 3],
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: 1.0,
        }
    }
}

impl BSplineTransformInterpolator {
    /// チャンネルのハンドルを取得する。範囲外は 0xFFFF。
    pub fn channel_handle(&self, channel: u16) -> u32 {
        match channel {
            0 => self.translation_handle,
            1 => self.rotation_handle,
            2 => self.scale_handle,
            _ => INVALID_HANDLE,
        }
    }

    /// チャンネルのハンドルを設定する。範囲外は何もしない。
    pub fn set_control_point_handle(&mut self, handle: u32, channel: u16) {
        match channel {
            0 => self.translation_handle = handle,
            1 => self.rotation_handle = handle,
            2 => self.scale_handle = handle,
            _ => {}
        }
    }

    /// チャンネルが有効かどうか。
    /// コントロールポイントが 1 つでもあれば無効（false）。
    /// そうでなければ現在値が無効マーカーと異なるかで判定する。
    pub fn channel_is_valid(&self, channel: u16, invalid_marker: u32) -> bool {
        match channel {
            0 | 1 | 2 => {
                if self.control_point_counts[channel as usize] > 0 {
                    return false;
                }
                self.channel_values[channel as usize] != invalid_marker
            }
            _ => false,
        }
    }

    /// 変換が有効かどうか（拡大縮小が 0 でなく回転が単位である必要はない簡易判定シーム）。
    pub fn transform_valid(&self) -> bool {
        self.scale != 0.0
    }

    /// スプライン評価。同じ時刻なら現在の変換を書き戻して有効判定を返す。
    /// そうでなければ比率 `(time - start) / (end - start)` を求め、
    /// ハンドルが有効なチャンネルだけ評価シームで値を得て反映する。
    pub fn evaluate_spline(
        &mut self,
        time: f32,
        sampler: &dyn Fn(f32, u32, usize) -> Vec<f32>,
    ) -> (bool, ([f32; 3], [f32; 4], f32)) {
        if self.last_time == time {
            return (self.transform_valid(), (self.translation, self.rotation, self.scale));
        }
        let ratio = (time - self.start_time) / (self.end_time - self.start_time);
        if self.translation_handle != INVALID_HANDLE {
            let v = sampler(ratio, self.translation_handle, 3);
            if v.len() >= 3 {
                self.translation = [v[0], v[1], v[2]];
            }
        }
        if self.rotation_handle != INVALID_HANDLE {
            let v = sampler(ratio, self.rotation_handle, 4);
            if v.len() >= 4 {
                let mut q = [v[0], v[1], v[2], v[3]];
                let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
                if len != 0.0 {
                    for c in q.iter_mut() {
                        *c /= len;
                    }
                }
                self.rotation = q;
            }
        }
        if self.scale_handle != INVALID_HANDLE {
            let v = sampler(ratio, self.scale_handle, 1);
            if !v.is_empty() {
                self.scale = v[0];
            }
        }
        let out = (self.translation, self.rotation, self.scale);
        if !self.transform_valid() {
            return (false, out);
        }
        self.last_time = time;
        (true, out)
    }

    /// 等価判定。基底の等価シームが真で、既定変換と 3 ハンドルが全て一致すれば真。
    pub fn is_equal(&self, other: &Self, base_equal: bool) -> bool {
        base_equal
            && self.default_translation == other.default_translation
            && self.default_rotation == other.default_rotation
            && self.default_scale == other.default_scale
            && other.translation_handle == self.translation_handle
            && other.rotation_handle == self.rotation_handle
            && other.scale_handle == self.scale_handle
    }

    /// 複製を作る。既定変換と 3 ハンドルを引き継ぐ（基底コピーはシーム）。
    pub fn create_clone(&self) -> Self {
        let mut out = Self::default();
        out.default_translation = self.default_translation;
        out.default_rotation = self.default_rotation;
        out.default_scale = self.default_scale;
        out.translation_handle = self.translation_handle;
        out.rotation_handle = self.rotation_handle;
        out.scale_handle = self.scale_handle;
        out
    }

    /// ビューア表示用の項目名一覧（変換、平行移動ハンドル、回転ハンドル、拡大縮小ハンドル）。
    pub fn viewer_string_names(&self) -> Vec<String> {
        vec![
            "m_kTransform".to_string(),
            "m_uiTranslationHandle".to_string(),
            "m_uiRotationHandle".to_string(),
            "m_uiScaleHandle".to_string(),
        ]
    }
}

/// 新しい B スプライン変換補間器オブジェクトを作る（ハンドルは全て無効）。
pub fn create_bspline_transform_interpolator_object() -> BSplineTransformInterpolator {
    BSplineTransformInterpolator::default()
}

/// B スプライン補間器の基底部（2 つの参照保持と開始・終了の既定値）。
#[derive(Clone, Debug, PartialEq)]
pub struct BSplineInterpolatorBase {
    /// 第 1 参照の有無。
    pub first_present: bool,
    /// 第 2 参照の有無。
    pub second_present: bool,
    /// 開始側の既定値。
    pub start_default: f32,
    /// 終了側の既定値。
    pub end_default: f32,
}

/// 基底部のメンバコピーの結果記録。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CopyMembersRecord {
    /// 値 0x10 のコピー先値。
    pub value10: u32,
    /// 値 0x0c のコピー先値。
    pub value0c: u32,
    /// 第 1 参照が差し替わったか。
    pub first_swapped: bool,
    /// 第 2 参照の複製が作られたか。
    pub second_cloned: bool,
}

/// 基底部のメンバコピー。値 2 つを写し、参照が異なれば差し替え、
/// 第 2 参照があれば複製を作る流れを記録として返す。
pub fn copy_bspline_base_members(
    source: &BSplineInterpolatorBase,
    target: &mut BSplineInterpolatorBase,
    value10: u32,
    value0c: u32,
) -> CopyMembersRecord {
    let mut rec = CopyMembersRecord { value10, value0c, ..Default::default() };
    if target.first_present != source.first_present {
        target.first_present = source.first_present;
        rec.first_swapped = true;
    }
    if source.second_present {
        target.second_present = true;
        rec.second_cloned = true;
    }
    rec
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_tables() {
        assert_eq!(channel_value_count(0), 3);
        assert_eq!(channel_value_count(1), 4);
        assert_eq!(channel_value_count(2), 1);
        assert_eq!(channel_value_count(9), 0);
        assert_eq!(channel_value_count_uniform(0), 3);
        assert_eq!(channel_value_count_uniform(1), 3);
        assert_eq!(channel_value_count_uniform(2), 3);
        assert_eq!(channel_value_count_uniform(9), 0);
    }

    #[test]
    fn handles() {
        let mut s = BSplineTransformInterpolator::default();
        assert_eq!(s.channel_handle(0), 0xFFFF);
        s.set_control_point_handle(12, 1);
        assert_eq!(s.channel_handle(1), 12);
        assert_eq!(s.channel_handle(7), 0xFFFF);
        s.set_control_point_handle(3, 7);
        assert_eq!(s.channel_handle(7), 0xFFFF);
    }

    #[test]
    fn valid_channel() {
        let mut s = BSplineTransformInterpolator::default();
        s.channel_values = [5, 0, 0];
        assert!(s.channel_is_valid(0, 0));
        assert!(!s.channel_is_valid(1, 0));
        s.control_point_counts[0] = 2;
        assert!(!s.channel_is_valid(0, 0));
        assert!(!s.channel_is_valid(9, 0));
    }

    #[test]
    fn evaluate_ratio() {
        let mut s = BSplineTransformInterpolator { start_time: 0.0, end_time: 10.0, translation_handle: 1, ..Default::default() };
        let sampler = |ratio: f32, _h: u32, _n: usize| vec![ratio * 10.0, ratio * 20.0, 0.0, 1.0];
        let (ok, out) = s.evaluate_spline(5.0, &sampler);
        assert!(ok);
        assert_eq!(out.0, [5.0, 10.0, 0.0]);
        assert_eq!(s.last_time, 5.0);
    }

    #[test]
    fn equal_and_clone() {
        let a = BSplineTransformInterpolator { translation_handle: 3, ..Default::default() };
        let b = a.create_clone();
        assert!(a.is_equal(&b, true));
        assert!(!a.is_equal(&b, false));
    }
}
