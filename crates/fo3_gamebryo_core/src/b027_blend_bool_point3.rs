//! bool ブレンド補間器と 3成分点ブレンド補間器の下書き。
//!
//! bool 版: 現在値はバイトで保持され、無効時はセンチネルバイトになる。
//! 累積評価は真値を重み付きで数え、合計重みで割って 0.5 未満かどうかで決める。
//! 点版: ゼロ点から加重和を作り、最後に重み合計の逆数を掛ける。

use crate::b027_anim_common::{ViewerStrings, INVALID_POINT, INVALID_TIME, ZERO_POINT, Point3};

/// bool 無効値センチネルバイト（トレースは大域バイトを指すのみで値は未記載のため
/// シーム定数として置く。後段の照合で実値を確定する）。
pub const BOOL_INVALID_SENTINEL: u8 = 0xFF;

/// bool ブレンド項目の評価シーム結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlendBoolItem {
    /// 正規化済み重み。
    pub normalized_weight: f32,
    /// 補間器が存在するか。
    pub has_interpolator: bool,
    /// 更新時刻取得の成否。
    pub update_time_ok: bool,
    /// 補間器評価結果（None は評価失敗）。
    pub update_result: Option<bool>,
}

/// bool ブレンド補間器のモデル（現在値はバイト保持）。
#[derive(Clone, Debug, PartialEq)]
pub struct BlendBoolInterpolator {
    /// 現在値バイト（0/1、無効時はセンチネル）。
    pub bool_value: u8,
    /// 単一経路で固定時刻を使うオブジェクトフラグ bit0。
    pub use_single_time: bool,
    /// 固定時刻として使う最終時刻フィールド。
    pub single_time_source: f32,
    /// 最終更新時刻。
    pub last_time: f32,
    /// 登録済み補間器数。
    pub interp_count: u8,
    /// 項目配列サイズ。
    pub array_size: u8,
}

impl BlendBoolInterpolator {
    /// 構築トレース: 基底構築シームの後に現在値をセンチネルバイトへ。
    pub fn new(array_size: u8) -> Self {
        Self { bool_value: BOOL_INVALID_SENTINEL, use_single_time: false, single_time_source: 0.0, last_time: 0.0, interp_count: 0, array_size }
    }

    /// 生成トレース: 確保成功時のみ構築して返す。
    pub fn create_object(alloc_ok: bool) -> Option<Self> {
        if alloc_ok { Some(Self::new(0)) } else { None }
    }

    /// 複製トレース: 構築→メンバー複写シーム→現在値を最後に複写。
    pub fn create_clone(&self, alloc_ok: bool, copy_members: &mut dyn FnMut(&mut Self)) -> Option<Self> {
        if !alloc_ok {
            return None;
        }
        let mut clone = Self::new(0);
        copy_members(&mut clone);
        clone.bool_value = self.bool_value;
        Some(clone)
    }

    /// 単一補間器経路。
    ///
    /// フラグ bit0 があれば時刻を最終時刻フィールドで置換し、センチネル時刻
    /// なら false。成功で出力値を現在値へ取り込み、失敗で出力は false・
    /// 現在値はセンチネルになる。
    pub fn update_single_path(
        &mut self,
        mut time: f32,
        update_single: &mut dyn FnMut(f32, &mut bool) -> bool,
        value: &mut bool,
    ) -> bool {
        if self.use_single_time {
            time = self.single_time_source;
        }
        if time == INVALID_TIME {
            return false;
        }
        if update_single(time, value) {
            self.bool_value = *value as u8;
            return true;
        }
        *value = false;
        self.bool_value = BOOL_INVALID_SENTINEL;
        false
    }

    /// 累積ブレンド評価経路。
    ///
    /// 真値の重み合計と重み総量（初期 1.0）を数え、取得失敗・評価失敗の
    /// 項目は総量から重みを引く。変更がなければ出力 false・現在値センチネル
    /// で false。比率が 0.5 未満なら false、以上なら true を出力と現在値へ。
    pub fn update_accumulated(&mut self, items: &[BlendBoolItem], time: f32, value: &mut bool) -> bool {
        let mut total_value = 0.0f32;
        let mut total_weight = 1.0f32;
        let mut modified = false;
        for item in items.iter().take(self.array_size as usize) {
            if item.has_interpolator && item.normalized_weight > 0.0 {
                if !item.update_time_ok {
                    total_weight -= item.normalized_weight;
                    continue;
                }
                let _ = time;
                match item.update_result {
                    Some(interp_value) => {
                        total_value += item.normalized_weight * interp_value as u8 as f32;
                        modified = true;
                    }
                    None => total_weight -= item.normalized_weight,
                }
            }
        }
        if !modified {
            *value = false;
            self.bool_value = BOOL_INVALID_SENTINEL;
            return false;
        }
        let ratio = total_value / total_weight;
        let result = ratio >= 0.5;
        *value = result;
        self.bool_value = result as u8;
        true
    }

    /// 更新ディスパッチ: 登録数 1 なら単一経路、それ以外で 0 超なら重み
    /// 正規化シームの後に累積評価。最後に最終時刻を記録する。
    pub fn update(
        &mut self,
        time: f32,
        items: &[BlendBoolItem],
        normalize_weights: &mut dyn FnMut(),
        update_single: &mut dyn FnMut(f32, &mut bool) -> bool,
        value: &mut bool,
    ) -> bool {
        let result = if self.interp_count == 1 {
            self.update_single_path(time, update_single, value)
        } else if self.interp_count > 0 {
            normalize_weights();
            self.update_accumulated(items, time, value)
        } else {
            false
        };
        self.last_time = time;
        result
    }

    /// ビューア文字列トレース: 基底追記シーム→クラス名→現在値の書式化文字列。
    pub fn append_viewer_strings(&self, strings: &mut ViewerStrings, base_append: &mut dyn FnMut(&mut ViewerStrings), class_name: &str) {
        base_append(strings);
        strings.push(class_name.to_string());
        strings.push(format!("m_bBoolValue = {}", self.bool_value));
    }
}

/// 点ブレンド項目の評価シーム結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlendPoint3Item {
    /// 正規化済み重み。
    pub normalized_weight: f32,
    /// 補間器が存在するか。
    pub has_interpolator: bool,
    /// 更新時刻取得の成否。
    pub update_time_ok: bool,
    /// 補間器評価結果（None は評価失敗）。
    pub update_result: Option<Point3>,
}

/// 3成分点ブレンド補間器のモデル。
#[derive(Clone, Debug, PartialEq)]
pub struct BlendPoint3Interpolator {
    /// 現在値（無効時は既定点）。
    pub point_value: Point3,
    /// 現在値が有効か。
    pub value_valid: bool,
    /// 単一経路で固定時刻を使うオブジェクトフラグ bit0。
    pub use_single_time: bool,
    /// 単一補間器モードの固定時刻。
    pub single_interpolator_time: f32,
    /// 最終更新時刻。
    pub last_time: f32,
    /// 登録済み補間器数。
    pub interp_count: u8,
    /// 項目配列サイズ。
    pub array_size: u8,
}

impl BlendPoint3Interpolator {
    /// 構築トレース: 基底構築の後に既定点と無効フラグを置く。
    pub fn new(array_size: u8) -> Self {
        Self { point_value: INVALID_POINT, value_valid: false, use_single_time: false, single_interpolator_time: 0.0, last_time: 0.0, interp_count: 0, array_size }
    }

    /// 生成トレース: 確保成功時のみ構築して返す。
    pub fn create_object(alloc_ok: bool) -> Option<Self> {
        if alloc_ok { Some(Self::new(0)) } else { None }
    }

    /// 複製トレース: 構築（既定点入り）→メンバー複写シーム→現在値と有効フラグを複写。
    pub fn create_clone(&self, alloc_ok: bool, copy_members: &mut dyn FnMut(&mut Self)) -> Option<Self> {
        if !alloc_ok {
            return None;
        }
        let mut clone = Self::new(0);
        copy_members(&mut clone);
        clone.point_value = self.point_value;
        clone.value_valid = self.value_valid;
        Some(clone)
    }

    /// 単一補間器の累積経路（float 版と同じ時刻センチネル規則）。
    pub fn update_accumulated_transform(
        &mut self,
        mut time: f32,
        update_single: &mut dyn FnMut(f32, &mut Point3) -> bool,
        value: &mut Point3,
    ) -> bool {
        if self.use_single_time {
            time = self.single_interpolator_time;
        }
        if time == INVALID_TIME {
            return false;
        }
        if update_single(time, &mut self.point_value) {
            *value = self.point_value;
            return true;
        }
        self.point_value = INVALID_POINT;
        *value = self.point_value;
        false
    }

    /// 複数項目のブレンド評価経路。
    ///
    /// 重み合計 1.0・無効フラグ・現在値ゼロ点で開始し、成功項目は
    /// 重み倍した点を現在値へ加算して有効化、失敗項目は重みを引く。
    /// 有効項目がなければ既定点を出力して false。最後に重み合計の逆数を掛ける。
    pub fn update_single_interpolator(&mut self, items: &[BlendPoint3Item], value: &mut Point3) -> bool {
        let mut weight = 1.0f32;
        self.value_valid = false;
        self.point_value = ZERO_POINT;
        for item in items.iter().take(self.array_size as usize) {
            if item.has_interpolator && item.normalized_weight > 0.0 {
                if !item.update_time_ok {
                    weight -= item.normalized_weight;
                    continue;
                }
                match item.update_result {
                    Some(temp) => {
                        for c in 0..3 {
                            self.point_value[c] += temp[c] * item.normalized_weight;
                        }
                        self.value_valid = true;
                    }
                    None => weight -= item.normalized_weight,
                }
            }
        }
        if !self.value_valid {
            self.point_value = INVALID_POINT;
            *value = self.point_value;
            return false;
        }
        let inverse = 1.0 / weight;
        for c in 0..3 {
            self.point_value[c] *= inverse;
        }
        *value = self.point_value;
        true
    }

    /// 更新ディスパッチ: 登録数 1 なら累積経路、1 超なら正規化後にブレンド評価。
    /// 最後に最終時刻を記録する。
    pub fn update(
        &mut self,
        time: f32,
        items: &[BlendPoint3Item],
        normalize_weights: &mut dyn FnMut(),
        update_single: &mut dyn FnMut(f32, &mut Point3) -> bool,
        value: &mut Point3,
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

    /// ビューア文字列トレース: 基底追記シーム→クラス名→現在値の書式化文字列。
    pub fn append_viewer_strings(&self, strings: &mut ViewerStrings, base_append: &mut dyn FnMut(&mut ViewerStrings), class_name: &str) {
        base_append(strings);
        strings.push(class_name.to_string());
        strings.push(format!("m_kPoint3Value = ({}, {}, {})", self.point_value[0], self.point_value[1], self.point_value[2]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bool_ratio_threshold() {
        let mut interp = BlendBoolInterpolator::new(2);
        // 真(重み0.25) + 偽(重み0.25): 比率 0.25/1.0 = 0.25 < 0.5 → false
        let items = [
            BlendBoolItem { normalized_weight: 0.25, has_interpolator: true, update_time_ok: true, update_result: Some(true) },
            BlendBoolItem { normalized_weight: 0.25, has_interpolator: true, update_time_ok: true, update_result: Some(false) },
        ];
        let mut value = true;
        assert!(interp.update_accumulated(&items, 0.0, &mut value));
        assert!(!value);
        assert_eq!(interp.bool_value, 0);
    }

    #[test]
    fn bool_no_modified_sets_sentinel() {
        let mut interp = BlendBoolInterpolator::new(1);
        interp.bool_value = 1;
        let items = [BlendBoolItem { normalized_weight: 0.5, has_interpolator: true, update_time_ok: false, update_result: None }];
        let mut value = true;
        assert!(!interp.update_accumulated(&items, 0.0, &mut value));
        assert!(!value);
        assert_eq!(interp.bool_value, BOOL_INVALID_SENTINEL);
    }

    #[test]
    fn point_blend_weighted_average() {
        let mut interp = BlendPoint3Interpolator::new(2);
        // 成功(重み0.5, 点(2,0,0)) / 失敗(重み0.5): 合計重み 0.5、和 (1,0,0) → ×2 = (2,0,0)
        let items = [
            BlendPoint3Item { normalized_weight: 0.5, has_interpolator: true, update_time_ok: true, update_result: Some([2.0, 0.0, 0.0]) },
            BlendPoint3Item { normalized_weight: 0.5, has_interpolator: true, update_time_ok: true, update_result: None },
        ];
        let mut value = ZERO_POINT;
        assert!(interp.update_single_interpolator(&items, &mut value));
        assert_eq!(value, [2.0, 0.0, 0.0]);
    }

    #[test]
    fn point_blend_invalid_when_none_valid() {
        let mut interp = BlendPoint3Interpolator::new(1);
        let items = [BlendPoint3Item { normalized_weight: 1.0, has_interpolator: false, update_time_ok: true, update_result: Some([1.0, 1.0, 1.0]) }];
        let mut value = ZERO_POINT;
        assert!(!interp.update_single_interpolator(&items, &mut value));
        assert_eq!(value, INVALID_POINT);
    }
}
