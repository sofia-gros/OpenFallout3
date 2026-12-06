//! 蓄積型ブレンド補間器: 複数の補間結果を蓄積トランスフォームへ合成する。
//!
//! 根拠: 台帳要素トレース（蓄積ブレンド補間器本体ファイルの各行）。
//! 補間元は [`AccumSource`] として名前つきシームで受ける。基底クラスの
//! 追加・重み正規化・配列拡張は名前つきシームとして明示する。

use std::cell::RefCell;
use std::rc::Rc;

use crate::b047_quat_transform::{QuatTransform, INVALID_VALUE};
use crate::b047_quaternion::Quaternion;

/// 時刻センチネル（無効な時刻）。
pub const INVALID_TIME: f32 = INVALID_VALUE;
/// 追加失敗を表すインデックス。
pub const INVALID_INDEX: u8 = 255;

/// 補間元（名前つきシーム）: 時刻範囲と、時刻に対するトランスフォーム評価。
pub trait AccumSource {
    /// 有効時刻範囲 (begin, end)。
    fn range(&self) -> (f32, f32);
    /// 時刻 time におけるトランスフォーム。
    fn update(&mut self, time: f32) -> QuatTransform;
}

/// ブレンド項目: 補間元と重み情報。
#[derive(Clone)]
pub struct BlendItem {
    /// 補間元（なし = 空きスロット）。
    pub source: Option<Rc<RefCell<dyn AccumSource>>>,
    /// 重み。
    pub weight: f32,
    /// 正規化済み重み。
    pub normalized_weight: f32,
    /// 優先度。
    pub priority: u8,
    /// イーズ値。
    pub ease: f32,
    /// 項目ごとの保存時刻（単一補間フラグ時に使う）。
    pub time: f32,
}

impl Default for BlendItem {
    fn default() -> Self {
        BlendItem { source: None, weight: 0.0, normalized_weight: 0.0, priority: 0, ease: 0.0, time: INVALID_TIME }
    }
}

/// 蓄積データ項目: 現在値・蓄積値・差分・回転行列・最終評価時刻。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AccumDataItem {
    /// 現在値。
    pub value: QuatTransform,
    /// 蓄積値（サイクル量）。
    pub accum: QuatTransform,
    /// 差分。
    pub delta: QuatTransform,
    /// 回転行列（行優先）。
    pub rotation: [[f32; 3]; 3],
    /// 最終評価時刻。
    pub time: f32,
}

impl Default for AccumDataItem {
    fn default() -> Self {
        AccumDataItem {
            value: QuatTransform::default(),
            accum: QuatTransform::default(),
            delta: QuatTransform::default(),
            rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            time: INVALID_TIME,
        }
    }
}

/// 蓄積データ項目を無効化する: 値と蓄積値の三成分・時刻へセンチネルを置き、
/// 回転行列を単位行列へ戻す。
pub fn invalidate_accumulated_value(item: &mut AccumDataItem) {
    item.accum.make_scale_invalid();
    item.accum.make_rotate_invalid();
    item.accum.make_translate_invalid();
    item.value.make_scale_invalid();
    item.value.make_rotate_invalid();
    item.value.make_translate_invalid();
    item.time = INVALID_VALUE;
    item.rotation = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
}

/// 蓄積型ブレンド補間器の状態。
#[derive(Clone, Default)]
pub struct BlendAccumTransformInterpolator {
    /// オブジェクトフラグ（ビット 0 = 単一補間時刻を使う）。
    pub object_flags: u32,
    /// 有効な補間元の数。
    pub interp_count: u8,
    /// 単一補間元のインデックス。
    pub single_idx: u8,
    /// 単一補間用の保存時刻。
    pub single_interpolator_time: f32,
    /// 最終更新時刻。
    pub last_time: f32,
    /// ブレンド項目の配列。
    pub items: Vec<BlendItem>,
    /// 蓄積データの配列。
    pub accum_data: Vec<AccumDataItem>,
    /// 蓄積トランスフォーム。
    pub accumulated_transform: QuatTransform,
    /// 蓄積が存在するか。
    pub has_accumulation: bool,
    /// 蓄積リセットフラグ。
    pub reset_accumulation: bool,
}

impl BlendAccumTransformInterpolator {
    /// 構築: 蓄積トランスフォームは恒等、蓄積データポインタは空、各種 0。
    pub fn new() -> Self {
        BlendAccumTransformInterpolator {
            accumulated_transform: QuatTransform::identity(),
            ..Default::default()
        }
    }

    /// （名前つきシーム）基底の追加処理: 最初の空きスロットへ入れ、
    /// なければ末尾へ追加する。単一インデックスは要素が 1 個のときに設定。
    pub fn base_add_interpolator(
        &mut self,
        source: Rc<RefCell<dyn AccumSource>>,
        weight: f32,
        priority: u8,
        ease: f32,
    ) -> u8 {
        let index = match self.items.iter().position(|item| item.source.is_none()) {
            Some(i) => i,
            None => {
                if self.items.len() >= 255 {
                    return INVALID_INDEX;
                }
                self.items.push(BlendItem::default());
                self.accum_data.push(AccumDataItem::default());
                self.items.len() - 1
            }
        };
        let item = &mut self.items[index];
        item.source = Some(source);
        item.weight = weight;
        item.priority = priority;
        item.ease = ease;
        self.interp_count += 1;
        if self.interp_count == 1 {
            self.single_idx = index as u8;
        }
        index as u8
    }

    /// 補間元を追加する: 基底追加の後、新スロットを無効化し、要素数に応じて
    /// 蓄積フラグの設定や旧単一スロットの取り込みを行う。
    pub fn add_interpolator(
        &mut self,
        source: Rc<RefCell<dyn AccumSource>>,
        weight: f32,
        priority: u8,
        ease: f32,
    ) -> u8 {
        let old_index = self.single_idx;
        let new_index = self.base_add_interpolator(source, weight, priority, ease);
        if new_index != INVALID_INDEX {
            invalidate_accumulated_value(&mut self.accum_data[new_index as usize]);
            if self.interp_count == 1 {
                self.has_accumulation = true;
            } else if self.interp_count == 2 {
                if !self.accumulated_transform.is_marked_invalid()
                    && !self.accum_data[old_index as usize].value.is_marked_invalid()
                {
                    self.accumulated_transform = self
                        .accumulated_transform
                        .combine_transforms(&self.accum_data[old_index as usize].value);
                }
                invalidate_accumulated_value(&mut self.accum_data[old_index as usize]);
            }
        }
        new_index
    }

    /// 現在値を取り出す: 蓄積が無効なら false。単一要素なら単一項目の現在値と
    /// 蓄積を合成し、そうでなければ蓄積そのものを返す。
    pub fn current_value(&self, out: &mut QuatTransform) -> bool {
        if self.accumulated_transform.is_invalid() {
            return false;
        }
        if self.interp_count == 1 {
            *out = self
                .accumulated_transform
                .combine_transforms(&self.accum_data[self.single_idx as usize].value);
            return true;
        }
        *out = self.accumulated_transform;
        true
    }

    /// 項目 1 件の蓄積更新: 時刻が巻き戻った場合はサイクル量を蓄積へ取り込む。
    pub fn update_single_item(&mut self, index: usize, time: f32) {
        let (has_source, item_time) = (self.items[index].source.is_some(), self.accum_data[index].time);
        if !has_source {
            return;
        }
        if item_time != time {
            if item_time > time {
                let mut cycle = self.accum_data[index].accum;
                if cycle.is_invalid() {
                    let (begin, end) = self.items[index].source.as_ref().unwrap().borrow().range();
                    let mut source = self.items[index].source.as_ref().unwrap().borrow_mut();
                    let first = source.update(begin);
                    let last = source.update(end);
                    let mut inverse = QuatTransform::default();
                    first.inverse_transform(&mut inverse);
                    cycle = last.combine_transforms(&inverse);
                    self.accum_data[index].accum = cycle;
                }
                if !self.accumulated_transform.is_invalid() {
                    self.accumulated_transform = self.accumulated_transform.combine_transforms(&cycle);
                }
            }
            let value = self.items[index].source.as_ref().unwrap().borrow_mut().update(time);
            self.accum_data[index].value = value;
        }
        self.accum_data[index].time = time;
    }

    /// 全項目の蓄積更新（内部補助）。
    pub fn update_accumulation(&mut self, time: f32) {
        for i in 0..self.items.len() {
            self.update_single_item(i, time);
        }
    }

    /// 蓄積トランスフォームを最新化して結果を返す。
    pub fn update_accumulated_transform(&mut self, time: f32, result: &mut QuatTransform) -> bool {
        let mut time = time;
        if self.object_flags & 1 != 0 {
            time = self.single_interpolator_time;
        }
        if time == INVALID_TIME {
            return false;
        }
        self.update_accumulation(time);
        if self.has_accumulation || self.accumulated_transform.is_marked_invalid() {
            let mut inverse = QuatTransform::identity();
            self.accum_data[self.single_idx as usize].value.inverse_transform(&mut inverse);
            if self.accumulated_transform.is_marked_invalid() {
                self.accumulated_transform = inverse;
            } else {
                self.accumulated_transform = self.accumulated_transform.combine_transforms(&inverse);
            }
            self.has_accumulation = false;
        }
        if self.accumulated_transform.is_marked_invalid() {
            return false;
        }
        *result = self
            .accumulated_transform
            .combine_transforms(&self.accum_data[self.single_idx as usize].value);
        true
    }

    /// 複数項目の蓄積合成: 有効成分ごとに重み付き平均を作り蓄積へ合成する。
    pub fn combine_all(&mut self, output: &mut QuatTransform) -> bool {
        let mut position_weight = 1.0f32;
        let mut current = 1.0f32;
        let mut first_rotation = Quaternion::new(0.0, 0.0, 0.0, 0.0);
        let mut accumulated_position = [0.0f32; 3];
        let mut has_translate = false;
        let mut has_rotation = false;
        let mut scale_sum = 0.0f32;
        let mut has_scale = false;
        let marked_invalid = self.accumulated_transform.is_marked_invalid();
        if marked_invalid {
            self.accumulated_transform.set_translate_rotate_identity();
            self.accumulated_transform.scale = 1.0;
        }
        let mut first_rotation_seen = true;
        for i in 0..self.items.len() {
            if self.items[i].source.is_none() || !(self.items[i].weight > 0.00001f32) {
                continue;
            }
            let weight = self.items[i].weight;
            let source_transform = if marked_invalid {
                self.accum_data[i].value
            } else {
                self.accum_data[i].accum
            };
            if source_transform.translate[0] != INVALID_VALUE {
                has_translate = true;
                accumulated_position[0] += source_transform.translate[0] * weight;
                accumulated_position[1] += source_transform.translate[1] * weight;
                accumulated_position[2] += source_transform.translate[2] * weight;
            } else {
                position_weight -= weight;
            }
            if source_transform.rotate.x != INVALID_VALUE {
                let mut source_rotation = source_transform.rotate;
                if !first_rotation_seen {
                    let dot = first_rotation.w * source_rotation.w
                        + source_rotation.x * first_rotation.x
                        + source_rotation.y * first_rotation.y
                        + source_rotation.z * first_rotation.z;
                    if dot < 0.0 {
                        source_rotation = Quaternion::new(
                            -source_rotation.w,
                            -source_rotation.x,
                            -source_rotation.y,
                            -source_rotation.z,
                        );
                    }
                } else {
                    first_rotation_seen = false;
                }
                first_rotation.w += source_rotation.w * weight;
                first_rotation.x += source_rotation.x * weight;
                first_rotation.y += source_rotation.y * weight;
                first_rotation.z += source_rotation.z * weight;
                has_rotation = true;
            }
            if source_transform.scale != INVALID_VALUE {
                has_scale = true;
                scale_sum += weight * source_transform.scale;
            } else {
                current -= weight;
            }
        }
        if has_translate || has_rotation || has_scale {
            let mut iter = QuatTransform::identity();
            if has_translate {
                let inv = 1.0f32 / position_weight;
                accumulated_position[0] = inv * accumulated_position[0];
                accumulated_position[1] = (inv as f64 * accumulated_position[1] as f64) as f32;
                accumulated_position[2] = (inv as f64 * accumulated_position[2] as f64) as f32;
                iter.translate = accumulated_position;
            }
            if has_rotation {
                let length = ((first_rotation.w as f64 * first_rotation.w as f64
                    + first_rotation.x as f64 * first_rotation.x as f64
                    + first_rotation.y as f64 * first_rotation.y as f64
                    + first_rotation.z as f64 * first_rotation.z as f64)
                    .sqrt()) as f32;
                let inv_w = 1.0f32 / length;
                first_rotation.w = inv_w * first_rotation.w;
                let inv = inv_w as f64;
                first_rotation.x = (inv * first_rotation.x as f64) as f32;
                first_rotation.y = (first_rotation.y as f64 * inv) as f32;
                first_rotation.z = (first_rotation.z as f64 * inv) as f32;
                iter.rotate = first_rotation;
            }
            if has_scale && current > 0.00001f32 {
                iter.scale = (1.0f32 / current) * scale_sum;
            }
            self.accumulated_transform = self.accumulated_transform.combine_transforms(&iter);
            if self.accumulated_transform.is_marked_invalid() {
                return false;
            }
            *output = self.accumulated_transform;
            return true;
        }
        false
    }
}
