//! float ブレンド補間器の下書き（基底ブレンド状態＋現在値）。
//!
//! 計算トレースの要点: 生成時に現在値は無効値センチネルへ初期化され、
//! 単一補間器経路は時刻センチネルで早期に失敗し、複数項目経路は
//! 正規化済み重みで加重平均し、重み合計で割る。

use crate::b027_anim_common::{ViewerStrings, INVALID_FLOAT, INVALID_TIME};

/// ブレンド項目 1 件分の評価シーム結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlendFloatItem {
    /// 正規化済み重み。
    pub normalized_weight: f32,
    /// 補間器が存在するか。
    pub has_interpolator: bool,
    /// ブレンド更新時刻の取得結果（None は取得失敗）。
    pub blend_update_time: Option<f32>,
    /// その時刻での補間器評価結果（None は評価失敗）。
    pub update_result: Option<f32>,
}

/// float ブレンド補間器のモデル。
#[derive(Clone, Debug, PartialEq)]
pub struct BlendFloatInterpolator {
    /// 最も重い項目だけを使うか。
    pub only_use_highest_weight: bool,
    /// 重みしきい値。
    pub weight_threshold: f32,
    /// 項目配列サイズ。
    pub array_size: u8,
    /// 現在値（無効時はセンチネル）。
    pub float_value: f32,
    /// 単一補間器モード時の固定時刻を使うオブジェクトフラグ bit0。
    pub use_single_time: bool,
    /// 単一補間器モードの固定時刻。
    pub single_interpolator_time: f32,
    /// 最終更新時刻。
    pub last_time: f32,
    /// 登録済み補間器数。
    pub interp_count: u8,
}

impl BlendFloatInterpolator {
    /// コンストラクタトレース: 基底へ引数を渡し、現在値をセンチネルへ。
    pub fn new(only_use_highest_weight: bool, weight_threshold: f32, array_size: u8) -> Self {
        Self {
            only_use_highest_weight,
            weight_threshold,
            array_size,
            float_value: INVALID_FLOAT,
            use_single_time: false,
            single_interpolator_time: 0.0,
            last_time: 0.0,
            interp_count: 0,
        }
    }

    /// 生成トレース: 確保シームが成功すれば構築し、失敗すれば None。
    pub fn create_object(alloc_ok: bool) -> Option<Self> {
        if !alloc_ok {
            return None;
        }
        Some(Self::new(false, 0.0, 0))
    }

    /// 複製トレース: 構築→メンバー複写シーム→現在値を複写元で上書き。
    pub fn create_clone(&self, alloc_ok: bool, copy_members: &mut dyn FnMut(&mut Self)) -> Option<Self> {
        if !alloc_ok {
            return None;
        }
        let mut clone = Self::new(false, 0.0, 0);
        copy_members(&mut clone);
        clone.float_value = self.float_value;
        Some(clone)
    }

    /// 単一補間器の累積経路。
    ///
    /// フラグ bit0 があれば時刻を固定時刻へ差し替え、時刻がセンチネルなら
    /// false。評価シーム成功で現在値を出力へ、失敗で両者をセンチネルへ。
    pub fn update_accumulated_transform(
        &mut self,
        mut time: f32,
        update_single: &mut dyn FnMut(f32, &mut f32) -> bool,
        value: &mut f32,
    ) -> bool {
        if self.use_single_time {
            time = self.single_interpolator_time;
        }
        if time == INVALID_TIME {
            return false;
        }
        if update_single(time, &mut self.float_value) {
            *value = self.float_value;
            return true;
        }
        self.float_value = INVALID_FLOAT;
        *value = INVALID_FLOAT;
        false
    }

    /// 複数項目のブレンド評価経路。
    ///
    /// 現在値を 0・有効フラグを false・重み合計を 1.0 で開始し、重み正の
    /// 項目だけを順に評価する。時刻取得失敗・評価失敗ではその項目の重みを
    /// 合計から引く。最後に重み合計で割り、有効な項目がなければ出力と
    /// 現在値をセンチネルにして false。
    pub fn update_single_interpolator(&mut self, items: &[BlendFloatItem], value: &mut f32) -> bool {
        self.float_value = 0.0;
        let mut valid = false;
        let mut total_weight = 1.0f32;
        for item in items.iter().take(self.array_size as usize) {
            if item.has_interpolator && item.normalized_weight > 0.0 {
                if item.blend_update_time.is_none() {
                    total_weight -= item.normalized_weight;
                } else if let Some(current) = item.update_result {
                    valid = true;
                    self.float_value += item.normalized_weight * current;
                } else {
                    total_weight -= item.normalized_weight;
                }
            }
        }
        self.float_value /= total_weight;
        if !valid {
            *value = INVALID_FLOAT;
            self.float_value = INVALID_FLOAT;
            return false;
        }
        *value = self.float_value;
        true
    }

    /// 更新ディスパッチ: 登録数 1 なら累積経路、1 超なら重み正規化シームの
    /// 後にブレンド評価経路。どちらの経路でも最後に最終時刻を記録する。
    pub fn update(
        &mut self,
        time: f32,
        items: &[BlendFloatItem],
        normalize_weights: &mut dyn FnMut(),
        update_single: &mut dyn FnMut(f32, &mut f32) -> bool,
        value: &mut f32,
    ) -> bool {
        let result = if self.interp_count == 1 {
            self.update_accumulated_transform(time, update_single, value)
        } else if self.interp_count > 0 {
            normalize_weights();
            self.update_single_interpolator(items, value)
        } else {
            false
        };
        self.last_time = time;
        result
    }

    /// ビューア文字列トレース: 基底の追記シーム→クラス名文字列→現在値の書式化文字列。
    pub fn append_viewer_strings(
        &self,
        strings: &mut ViewerStrings,
        base_append: &mut dyn FnMut(&mut ViewerStrings),
        class_name: &str,
    ) {
        base_append(strings);
        strings.push(class_name.to_string());
        strings.push(format!("m_fFloatValue = {}", self.float_value));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(weight: f32, time: Option<f32>, result: Option<f32>) -> BlendFloatItem {
        BlendFloatItem { normalized_weight: weight, has_interpolator: true, blend_update_time: time, update_result: result }
    }

    #[test]
    fn new_sets_invalid_value() {
        let interp = BlendFloatInterpolator::new(true, 0.25, 4);
        assert_eq!(interp.float_value, INVALID_FLOAT);
        assert!(interp.only_use_highest_weight);
        assert_eq!(interp.array_size, 4);
    }

    #[test]
    fn accumulated_rejects_sentinel_time() {
        let mut interp = BlendFloatInterpolator::new(false, 0.0, 1);
        let mut value = 7.0;
        let ok = interp.update_accumulated_transform(INVALID_TIME, &mut |_, _| true, &mut value);
        assert!(!ok);
        assert_eq!(value, 7.0);
    }

    #[test]
    fn accumulated_failure_resets_both_to_sentinel() {
        let mut interp = BlendFloatInterpolator::new(false, 0.0, 1);
        interp.float_value = 3.0;
        let mut value = 0.0;
        let ok = interp.update_accumulated_transform(1.0, &mut |_, _| false, &mut value);
        assert!(!ok);
        assert_eq!(interp.float_value, INVALID_FLOAT);
        assert_eq!(value, INVALID_FLOAT);
    }

    #[test]
    fn single_blend_averages_and_subtracts_failed_weights() {
        let mut interp = BlendFloatInterpolator::new(false, 0.0, 3);
        // 項目: 成功(重み0.5,値4) / 時刻取得失敗(重み0.25) / 評価成功(重み0.25,値8)
        // 合計重み = 1.0 - 0.25 = 0.75、分子 = 0.5*4 + 0.25*8 = 4.0 → 4/0.75
        let items = [item(0.5, Some(0.0), Some(4.0)), item(0.25, None, None), item(0.25, Some(0.0), Some(8.0))];
        let mut value = 0.0;
        assert!(interp.update_single_interpolator(&items, &mut value));
        assert!((value - 4.0 / 0.75).abs() < 1e-6);
    }

    #[test]
    fn single_blend_no_valid_items_sets_sentinel() {
        let mut interp = BlendFloatInterpolator::new(false, 0.0, 1);
        let items = [item(0.5, Some(0.0), None)];
        let mut value = 1.0;
        assert!(!interp.update_single_interpolator(&items, &mut value));
        assert_eq!(value, INVALID_FLOAT);
    }

    #[test]
    fn update_records_last_time() {
        let mut interp = BlendFloatInterpolator::new(false, 0.0, 0);
        interp.interp_count = 0;
        let mut value = 0.0;
        let _ = interp.update(2.5, &[], &mut || {}, &mut |_, _| false, &mut value);
        assert_eq!(interp.last_time, 2.5);
    }
}
