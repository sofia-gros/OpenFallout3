//! ブレンド補間子の優先度データと正規化重みの再計算。

use super::b039_blend::{BlendInterpolatorState, INVALID_WEIGHT_SUM};

impl BlendInterpolatorState {
    /// 最初の 2 つの有効項目について優先度データを再計算する。
    ///
    /// 実重み（重み×イーズスピナー）を優先度の高低で配分し、
    /// 最高重みのみフラグとしきい値処理を適用する。
    /// 有効項目が 2 つ未満の場合は原典では未定義のため何もしない。
    pub fn update_priority_data(&mut self) {
        let mut first: Option<usize> = None;
        let mut second: Option<usize> = None;
        for index in 0..self.items.len() {
            if self.items[index].interpolator.is_some() {
                if first.is_none() {
                    first = Some(index);
                } else {
                    second = Some(index);
                    break;
                }
            }
        }
        let (fi, si) = match (first, second) {
            (Some(f), Some(s)) => (f, s),
            _ => return,
        };
        let first_item = self.items[fi];
        let second_item = self.items[si];
        let first_weight = first_item.weight * first_item.ease_spinner;
        let second_weight = second_item.weight * second_item.ease_spinner;
        if first_weight == 0.0 && second_weight == 0.0 {
            self.items[fi].normalized_weight = 0.0;
            self.items[si].normalized_weight = 0.0;
            return;
        }
        if first_item.priority > second_item.priority {
            if first_item.ease_spinner == 1.0 {
                self.items[fi].normalized_weight = 1.0;
                self.items[si].normalized_weight = 0.0;
                return;
            }
            let remaining_ease = 1.0 - first_item.ease_spinner;
            let inverse = 1.0
                / (first_item.ease_spinner * first_weight + remaining_ease * second_weight);
            self.items[fi].normalized_weight =
                first_item.ease_spinner * first_weight * inverse;
            self.items[si].normalized_weight = remaining_ease * second_weight * inverse;
        } else if first_item.priority < second_item.priority {
            if second_item.ease_spinner == 1.0 {
                self.items[fi].normalized_weight = 0.0;
                self.items[si].normalized_weight = 1.0;
                return;
            }
            let remaining_ease = 1.0 - second_item.ease_spinner;
            let inverse = 1.0
                / (remaining_ease * first_weight + second_item.ease_spinner * second_weight);
            self.items[fi].normalized_weight = remaining_ease * first_weight * inverse;
            self.items[si].normalized_weight =
                second_item.ease_spinner * second_weight * inverse;
        } else {
            let inverse = 1.0 / (first_weight + second_weight);
            self.items[fi].normalized_weight = first_weight * inverse;
            self.items[si].normalized_weight = second_weight * inverse;
        }

        if self.object_flags & 2 != 0 {
            if self.items[fi].normalized_weight >= self.items[si].normalized_weight {
                self.items[fi].normalized_weight = 1.0;
                self.items[si].normalized_weight = 0.0;
            } else {
                self.items[fi].normalized_weight = 0.0;
                self.items[si].normalized_weight = 1.0;
            }
        } else if self.weight_threshold > 0.0 {
            let mut any_removed = false;
            if self.items[fi].normalized_weight < self.weight_threshold {
                self.items[fi].normalized_weight = 0.0;
                any_removed = true;
            }
            if self.items[si].normalized_weight < self.weight_threshold {
                self.items[si].normalized_weight = 0.0;
                any_removed = true;
            }
            if any_removed {
                self.items[si].normalized_weight = 1.0;
            }
        }
    }

    /// 正規化重みを再計算する。重み汚染フラグが立っていない場合は何もしない。
    pub fn update_normalized_weights(&mut self) {
        if self.object_flags & 4 == 0 {
            return;
        }
        self.object_flags &= !4;
        if self.interp_count == 1 {
            let idx = self.single_idx as usize;
            self.items[idx].normalized_weight = 1.0;
            return;
        } else if self.interp_count == 2 {
            self.update_priority_data();
            return;
        }

        if self.high_sum_of_weights == INVALID_WEIGHT_SUM {
            self.high_sum_of_weights = 0.0;
            self.next_high_sum_of_weights = 0.0;
            self.trailing_ease_spinner = 0.0;
            for index in 0..self.items.len() {
                let item = self.items[index];
                if item.interpolator.is_some() {
                    let real_weight = item.weight * item.ease_spinner;
                    if item.priority == self.high_priority {
                        self.high_sum_of_weights += real_weight;
                        if item.ease_spinner > self.trailing_ease_spinner {
                            self.trailing_ease_spinner = item.ease_spinner;
                        }
                    } else if item.priority == self.next_high_priority {
                        self.next_high_sum_of_weights += real_weight;
                    }
                }
            }
        }

        let one_minus_high_ease = 1.0 - self.trailing_ease_spinner;
        let total = self.trailing_ease_spinner * self.high_sum_of_weights
            + one_minus_high_ease * self.next_high_sum_of_weights;
        let one_over_total = if total > 0.0 { 1.0 / total } else { 0.0 };

        for index in 0..self.items.len() {
            if self.items[index].interpolator.is_some() {
                let item = &mut self.items[index];
                if item.priority == self.high_priority {
                    item.normalized_weight = self.trailing_ease_spinner
                        * item.weight
                        * item.ease_spinner
                        * one_over_total;
                } else if item.priority == self.next_high_priority {
                    item.normalized_weight = one_minus_high_ease
                        * item.weight
                        * item.ease_spinner
                        * one_over_total;
                } else {
                    item.normalized_weight = 0.0;
                }
            }
        }

        if self.weight_threshold > 0.0 {
            let mut sum = 0.0f32;
            for index in 0..self.items.len() {
                let item = &mut self.items[index];
                if item.interpolator.is_some() && item.normalized_weight != 0.0 {
                    if item.normalized_weight < self.weight_threshold {
                        item.normalized_weight = 0.0;
                    }
                    sum += item.normalized_weight;
                }
            }
            if sum != 1.0 {
                let one_over_sum = if sum > 0.0 { 1.0 / sum } else { 0.0 };
                for index in 0..self.items.len() {
                    if self.items[index].normalized_weight != 0.0 {
                        self.items[index].normalized_weight *= one_over_sum;
                    }
                }
            }
        }

        if self.object_flags & 2 != 0 {
            let mut high_index = 0xffusize;
            let mut highest = -1.0f32;
            for index in 0..self.items.len() {
                if self.items[index].normalized_weight > highest {
                    high_index = index;
                    highest = self.items[index].normalized_weight;
                }
                self.items[index].normalized_weight = 0.0;
            }
            if high_index != 0xff {
                self.items[high_index].normalized_weight = 1.0;
            }
        }
    }

}