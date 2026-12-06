//! 蓄積型ブレンド補間器の拡張操作: 配列拡張・項目蓄積更新・複写・更新統括。
//!
//! 根拠: 台帳要素トレース（蓄積ブレンド補間器本体ファイルの各行）。
//! 本体型は `b047_blend_accum` にある。

use crate::b047_blend_accum::{
    AccumDataItem, BlendAccumTransformInterpolator, INVALID_TIME,
};
use crate::b047_quat_transform::{matrix_mul_point, quat_to_matrix, QuatTransform, INVALID_VALUE};
use crate::b047_quaternion::Quaternion;

impl BlendAccumTransformInterpolator {
    /// （名前つきシーム）基底の配列拡張: 蓄積データが項目数に足りなければ true。
    pub fn grow_array_base(&self) -> bool {
        self.accum_data.len() < self.items.len()
    }

    /// 項目配列の拡張に合わせて蓄積データ配列を作り直す（旧要素は保持）。
    pub fn resize_items(&mut self) -> bool {
        let old_count = self.accum_data.len();
        if !self.grow_array_base() {
            return false;
        }
        let mut new_data = vec![AccumDataItem::default(); self.items.len()];
        new_data[..old_count].copy_from_slice(&self.accum_data);
        self.accum_data = new_data;
        true
    }

    /// 項目 1 件の蓄積状態更新: 差分と回転行列を時刻に応じて再計算する。
    pub fn update_item_accumulation(&mut self, index: usize, time: f32) {
        let has_source = self.items[index].source.is_some();
        if !has_source || self.accum_data[index].time == time {
            let state = &mut self.accum_data[index];
            state.delta.set_translate_rotate_identity();
            state.delta.scale = 1.0;
            state.time = time;
            return;
        }
        if self.reset_accumulation || self.accum_data[index].value.is_invalid() {
            let value = self.items[index].source.as_ref().unwrap().borrow_mut().update(time);
            self.accum_data[index].value = value;
            let first_rotation = if self.accumulated_transform.rotate.x != INVALID_VALUE {
                self.accumulated_transform.rotate
            } else {
                Quaternion::IDENTITY
            };
            let second_rotation = if self.accum_data[index].value.rotate.x != INVALID_VALUE {
                self.accum_data[index].value.rotate.conjugate()
            } else {
                Quaternion::IDENTITY
            };
            let product = first_rotation.multiply(&second_rotation);
            self.accum_data[index].rotation = quat_to_matrix(&product);
        }
        if time < self.accum_data[index].time && !self.reset_accumulation {
            let (begin, end) = self.items[index].source.as_ref().unwrap().borrow().range();
            let mut source = self.items[index].source.as_ref().unwrap().borrow_mut();
            let last = source.update(end);
            let first = source.update(begin);
            let current = source.update(time);
            drop(source);
            let mut inverse = QuatTransform::default();
            self.accum_data[index].value.inverse_transform(&mut inverse);
            let mut delta = inverse.combine_transforms(&last);
            if delta.translate[0] != INVALID_VALUE {
                delta.translate = matrix_mul_point(&self.accum_data[index].rotation, &delta.translate);
            }
            self.accum_data[index].delta = delta;
            let second_rotation = if self.accumulated_transform.rotate.x != INVALID_VALUE {
                self.accumulated_transform.rotate
            } else {
                Quaternion::IDENTITY
            };
            let first_rotation = if first.rotate.x != INVALID_VALUE {
                first.rotate.conjugate()
            } else {
                Quaternion::IDENTITY
            };
            let product = second_rotation.multiply(&first_rotation);
            self.accum_data[index].rotation = quat_to_matrix(&product);
            let mut inverse = QuatTransform::default();
            first.inverse_transform(&mut inverse);
            let mut value = inverse.combine_transforms(&current);
            if value.translate[0] != INVALID_VALUE {
                value.translate = matrix_mul_point(&self.accum_data[index].rotation, &value.translate);
            }
            self.accum_data[index].value = value;
            let combined = self.accum_data[index].delta.combine_transforms(&value);
            self.accum_data[index].delta = combined;
            self.accum_data[index].value = current;
        } else {
            let current = self.items[index].source.as_ref().unwrap().borrow_mut().update(time);
            let mut inverse = QuatTransform::default();
            self.accum_data[index].value.inverse_transform(&mut inverse);
            let mut delta = inverse.combine_transforms(&current);
            if delta.translate[0] != INVALID_VALUE {
                delta.translate = matrix_mul_point(&self.accum_data[index].rotation, &delta.translate);
            }
            self.accum_data[index].delta = delta;
            self.accum_data[index].value = current;
        }
        self.reset_accumulation = false;
        self.accum_data[index].time = time;
    }

    /// （名前つきシーム）基底のメンバ複写: 呼び出し側で項目と蓄積を写す前に
    /// スカラー類を写す。
    pub fn base_copy_members(&self, dest: &mut Self) {
        dest.object_flags = self.object_flags;
        dest.interp_count = self.interp_count;
        dest.single_idx = self.single_idx;
        dest.single_interpolator_time = self.single_interpolator_time;
        dest.last_time = self.last_time;
        dest.has_accumulation = self.has_accumulation;
        dest.reset_accumulation = self.reset_accumulation;
    }

    /// メンバ複写: 基底複写の後、項目配列を新規に複写し蓄積を写す。
    pub fn copy_members(&self, dest: &mut Self) {
        self.base_copy_members(dest);
        dest.items = self.items.clone();
        dest.accum_data = vec![AccumDataItem::default(); self.accum_data.len()];
        dest.accumulated_transform = self.accumulated_transform;
    }

    /// （名前つきシーム）基底の重み正規化: 合計で割って正規化重みへ入れる。
    pub fn normalize_weights_base(&mut self) {
        let sum: f32 = self
            .items
            .iter()
            .filter(|item| item.source.is_some())
            .map(|item| item.weight)
            .sum();
        if sum != 0.0 {
            for item in self.items.iter_mut() {
                if item.source.is_some() {
                    item.normalized_weight = item.weight / sum;
                }
            }
        }
    }

    /// 更新: 単一要素なら蓄積トランスフォーム経由、複数なら各項目を更新して合成。
    pub fn update(&mut self, time: f32, value: &mut QuatTransform) -> bool {
        let mut result = false;
        if self.interp_count == 1 {
            result = self.update_accumulated_transform(time, value);
        } else if self.interp_count > 0 {
            self.normalize_weights_base();
            for i in 0..self.items.len() {
                if self.items[i].source.is_some() && self.items[i].weight != 0.0 {
                    let mut update_time = time;
                    if self.object_flags & 1 != 0 {
                        update_time = self.items[i].time;
                    }
                    if update_time != INVALID_TIME {
                        self.update_item_accumulation(i, update_time);
                    }
                }
            }
            result = self.combine_all(value);
        }
        self.last_time = time;
        result
    }

    /// 複製を作る: 構築してメンバ複写する。
    pub fn create_clone(&self) -> Self {
        let mut clone = BlendAccumTransformInterpolator::new();
        self.copy_members(&mut clone);
        clone
    }

    /// 表示用文字列の列: 基底分（名前つきシーム）の後にクラス名と
    /// 蓄積トランスフォームの文字列を加える。
    pub fn viewer_strings(&self) -> Vec<String> {
        let mut out = Vec::new();
        out.push("NiBlendAccumTransformInterpolator".to_string());
        out.extend(self.accumulated_transform.viewer_strings());
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b047_blend_accum::{invalidate_accumulated_value, AccumSource};
    use std::cell::RefCell;
    use std::rc::Rc;

    struct ConstSource(QuatTransform);
    impl AccumSource for ConstSource {
        fn range(&self) -> (f32, f32) {
            (0.0, 1.0)
        }
        fn update(&mut self, _time: f32) -> QuatTransform {
            self.0
        }
    }

    fn source(t: QuatTransform) -> Rc<RefCell<dyn AccumSource>> {
        Rc::new(RefCell::new(ConstSource(t)))
    }

    #[test]
    fn new_has_identity_accumulation() {
        let interp = BlendAccumTransformInterpolator::new();
        assert!(interp.accumulated_transform.equals(&QuatTransform::identity()));
        assert_eq!(interp.interp_count, 0);
    }

    #[test]
    fn invalidate_sets_sentinels() {
        let mut item = AccumDataItem::default();
        item.value = QuatTransform::identity();
        item.accum = QuatTransform::identity();
        item.time = 3.0;
        invalidate_accumulated_value(&mut item);
        assert!(item.value.is_invalid());
        assert!(item.accum.is_invalid());
        assert_eq!(item.time, INVALID_VALUE);
    }

    #[test]
    fn add_first_interpolator_sets_has_accumulation() {
        let mut interp = BlendAccumTransformInterpolator::new();
        let index = interp.add_interpolator(source(QuatTransform::identity()), 1.0, 0, 0.0);
        assert_eq!(index, 0);
        assert_eq!(interp.interp_count, 1);
        assert!(interp.has_accumulation);
        assert!(interp.accum_data[0].value.is_invalid());
    }

    #[test]
    fn current_value_false_when_accumulation_invalid() {
        let mut interp = BlendAccumTransformInterpolator::new();
        interp.accumulated_transform = QuatTransform {
            translate: [INVALID_VALUE, 0.0, 0.0],
            rotate: Quaternion { x: INVALID_VALUE, ..Quaternion::IDENTITY },
            scale: INVALID_VALUE,
        };
        let mut out = QuatTransform::default();
        assert!(!interp.current_value(&mut out));
    }

    #[test]
    fn update_with_invalid_time_is_false() {
        let mut interp = BlendAccumTransformInterpolator::new();
        interp.add_interpolator(source(QuatTransform::identity()), 1.0, 0, 0.0);
        let mut out = QuatTransform::default();
        assert!(!interp.update_accumulated_transform(INVALID_TIME, &mut out));
    }

    #[test]
    fn clone_copies_accumulated_transform() {
        let mut interp = BlendAccumTransformInterpolator::new();
        interp.add_interpolator(source(QuatTransform::identity()), 1.0, 0, 0.0);
        let clone = interp.create_clone();
        assert!(clone.accumulated_transform.equals(&QuatTransform::identity()));
        assert_eq!(clone.items.len(), 1);
    }
}
