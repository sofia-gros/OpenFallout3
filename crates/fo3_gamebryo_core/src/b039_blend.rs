//! ブレンド補間子のランタイム状態と重み正規化。
//!
//! 複数の子補間子を優先度・重み・イーズスピナーで混合する補間子の
//! 項目配列を保持し、追加・削除・正規化・複製・読み込みを行う。
//! 子補間子は参照カウント付きポインタの代わりに不透明なハンドル
//! (`u32`) で表し、参照カウントの増減そのものは所有権の仕組みとして
//! このモジュールの外に置く（ハンドル 0 は「なし」を表すため使わない）。

/// 評価時刻の無効値。負の最大有限浮動小数点数であり、
/// 「まだ評価されていない」ことを示す番兵として使われる。
pub const INVALID_EVALUATION_TIME: f32 = f32::MIN;

/// 重み合計キャッシュの無効値。番兵として評価時刻の無効値と同値を使う。
pub const INVALID_WEIGHT_SUM: f32 = f32::MIN;

/// ブレンド項目配列の 1 要素。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlendItem {
    /// 制御補間子のハンドル（なし = 空きスロット）
    pub interpolator: Option<u32>,
    /// 生の重み
    pub weight: f32,
    /// 正規化済み重み
    pub normalized_weight: f32,
    /// 優先度（大きい方が優先）
    pub priority: i8,
    /// イーズスピナー（0.0 から 1.0 の遷移係数）
    pub ease_spinner: f32,
    /// 最終評価時刻（無効値 = 未評価）
    pub last_evaluation_time: f32,
}

impl Default for BlendItem {
    fn default() -> Self {
        Self {
            interpolator: None,
            weight: 0.0,
            normalized_weight: 0.0,
            priority: 0,
            ease_spinner: 0.0,
            last_evaluation_time: INVALID_EVALUATION_TIME,
        }
    }
}

impl BlendItem {
    /// 代入演算。補間子ハンドルと 5 つの数値フィールドを相手から複写する。
    /// 旧ハンドルの解放と新ハンドルの取得は所有権シーム側で行われる。
    pub fn assign_from(&mut self, other: &BlendItem) {
        self.interpolator = other.interpolator;
        self.weight = other.weight;
        self.normalized_weight = other.normalized_weight;
        self.priority = other.priority;
        self.ease_spinner = other.ease_spinner;
        self.last_evaluation_time = other.last_evaluation_time;
    }

    /// 等価比較。6 フィールドを順に比較し、最初に異なる時点で偽を返す。
    pub fn equals(&self, other: &BlendItem) -> bool {
        if self.interpolator != other.interpolator {
            return false;
        }
        if self.weight != other.weight {
            return false;
        }
        if self.normalized_weight != other.normalized_weight {
            return false;
        }
        if self.priority != other.priority {
            return false;
        }
        if self.ease_spinner != other.ease_spinner {
            return false;
        }
        if self.last_evaluation_time != other.last_evaluation_time {
            return false;
        }
        true
    }
}

/// ブレンド補間子の全体状態。
#[derive(Clone, Debug, PartialEq)]
pub struct BlendInterpolatorState {
    /// オブジェクトフラグ（bit1 = 最高重みのみ、bit2 = 重み汚染）
    pub object_flags: u32,
    /// 項目配列（長さが配列サイズ）
    pub items: Vec<BlendItem>,
    /// 有効な項目数
    pub interp_count: u8,
    /// 単一項目時のその添字（単一でない場合は 0xff）
    pub single_idx: u8,
    /// 最高優先度（項目がない場合は -128）
    pub high_priority: i8,
    /// 次点の優先度（項目がない場合は -128）
    pub next_high_priority: i8,
    /// 単一項目時の補間子ハンドル
    pub single_interpolator: Option<u32>,
    /// 重みしきい値（これ未満の正規化重みは切り捨てられる）
    pub weight_threshold: f32,
    /// 単一補間子の評価時刻
    pub single_interpolator_time: f32,
    /// 最高優先度レベルの重み合計キャッシュ
    pub high_sum_of_weights: f32,
    /// 次点優先度レベルの重み合計キャッシュ
    pub next_high_sum_of_weights: f32,
    /// 最高優先度レベルの最大イーズスピナー
    pub trailing_ease_spinner: f32,
}

impl Default for BlendInterpolatorState {
    fn default() -> Self {
        Self {
            object_flags: 0,
            items: Vec::new(),
            interp_count: 0,
            single_idx: 0xff,
            high_priority: -128,
            next_high_priority: -128,
            single_interpolator: None,
            weight_threshold: 0.0,
            single_interpolator_time: INVALID_EVALUATION_TIME,
            high_sum_of_weights: INVALID_WEIGHT_SUM,
            next_high_sum_of_weights: INVALID_WEIGHT_SUM,
            trailing_ease_spinner: INVALID_WEIGHT_SUM,
        }
    }
}

impl BlendInterpolatorState {
    /// 項目を追加し、その添字を返す。
    ///
    /// 最初の空きスロットを使い、空きがなければ `grow` シームで配列を
    /// 拡張する。拡張にも失敗した場合は 0xff を返す。
    /// 優先度の最高・次点、単一補間子状態、重みキャッシュの無効化を
    /// 追加のたびに更新する。
    pub fn add_interpolator_item(
        &mut self,
        interpolator: u32,
        weight: f32,
        priority: i8,
        ease_spinner: f32,
        grow: &mut dyn FnMut(&mut Vec<BlendItem>) -> bool,
    ) -> u8 {
        let mut index = 0usize;
        while index < self.items.len() {
            if self.items[index].interpolator.is_none() {
                break;
            }
            index += 1;
        }
        if index == self.items.len() && !grow(&mut self.items) {
            return 0xff;
        }
        let item = &mut self.items[index];
        item.interpolator = Some(interpolator);
        item.weight = weight;
        item.priority = priority;
        item.normalized_weight = 0.0;
        item.ease_spinner = ease_spinner;
        item.last_evaluation_time = INVALID_EVALUATION_TIME;

        if priority > self.next_high_priority {
            if priority > self.high_priority {
                self.next_high_priority = self.high_priority;
                self.high_priority = priority;
            } else if priority != self.high_priority {
                self.next_high_priority = priority;
            }
        }
        self.interp_count += 1;
        if self.interp_count == 1 {
            self.single_idx = index as u8;
            self.single_interpolator = Some(interpolator);
        } else {
            self.single_interpolator_time = INVALID_EVALUATION_TIME;
            self.single_idx = 0xff;
            self.single_interpolator = None;
        }
        self.high_sum_of_weights = INVALID_WEIGHT_SUM;
        self.object_flags |= 4;
        self.next_high_sum_of_weights = INVALID_WEIGHT_SUM;
        self.trailing_ease_spinner = INVALID_WEIGHT_SUM;
        index as u8
    }

    /// 添字の項目を取り除く。
    ///
    /// 取り除いた項目の優先度が最高・次点のどちらかだった場合のみ、
    /// 残り項目を走査して優先度を -128 から再計算する。
    /// 単一・ゼロ項目状態と重みキャッシュ無効化も合わせて更新する。
    pub fn remove_interpolator_at(&mut self, index: u8) {
        let priority = self.items[index as usize].priority;
        self.items[index as usize].interpolator = None;
        if priority == self.high_priority || priority == self.next_high_priority {
            self.next_high_priority = -128;
            self.high_priority = -128;
            for current in 0..self.items.len() {
                let candidate = self.items[current];
                if candidate.interpolator.is_some()
                    && candidate.priority > self.next_high_priority
                {
                    if candidate.priority > self.high_priority {
                        self.next_high_priority = self.high_priority;
                        self.high_priority = candidate.priority;
                    } else if candidate.priority < self.high_priority {
                        self.next_high_priority = candidate.priority;
                    }
                }
            }
        }
        self.interp_count -= 1;
        if self.interp_count == 1 {
            if self.items.len() == 2 {
                // 論理否定（0 なら 1、1 なら 0）で残りの添字を得る
                self.single_idx = if index == 0 { 1 } else { 0 };
            } else {
                for current in 0..self.items.len() {
                    if self.items[current].interpolator.is_some() {
                        self.single_idx = current as u8;
                        break;
                    }
                }
            }
            let single = self.items[self.single_idx as usize];
            self.single_interpolator = single.interpolator;
            self.single_interpolator_time = single.last_evaluation_time;
        } else if self.interp_count == 0 {
            self.single_interpolator_time = INVALID_EVALUATION_TIME;
            self.next_high_priority = -128;
            self.high_priority = -128;
            self.single_idx = 0xff;
            self.single_interpolator = None;
        }
        self.high_sum_of_weights = INVALID_WEIGHT_SUM;
        self.object_flags |= 4;
        self.next_high_sum_of_weights = INVALID_WEIGHT_SUM;
        self.trailing_ease_spinner = INVALID_WEIGHT_SUM;
    }

    /// 全項目の補間子を畳む。単一項目時は単一補間子だけを畳む。
    /// 子補間子ごとの畳み込み処理は `collapse_child` シームへ委ねる。
    pub fn collapse_all_interps(&self, collapse_child: &mut dyn FnMut(u32)) {
        if self.interp_count == 1 {
            if let Some(single) = self.single_interpolator {
                collapse_child(single);
            }
            return;
        }
        for item in &self.items {
            if let Some(interpolator) = item.interpolator {
                collapse_child(interpolator);
            }
        }
    }

    /// 複製処理。子の複製処理を順に呼び、単一補間子を複製マップで引き直す。
    /// 基底側の複製処理は呼び出し側シームに置く。
    pub fn process_clone(
        &self,
        clone: &mut BlendInterpolatorState,
        remap: &dyn Fn(u32) -> Option<u32>,
        process_child: &mut dyn FnMut(u32),
    ) {
        for item in &self.items {
            if let Some(interpolator) = item.interpolator {
                process_child(interpolator);
            }
        }
        if let Some(single) = self.single_interpolator {
            clone.single_interpolator = Some(remap(single).unwrap_or(single));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grow_one(items: &mut Vec<BlendItem>) -> bool {
        items.push(BlendItem::default());
        true
    }

    #[test]
    fn add_tracks_priorities_and_single() {
        let mut state = BlendInterpolatorState::default();
        let mut grow = grow_one;
        assert_eq!(state.add_interpolator_item(10, 1.0, 5, 1.0, &mut grow), 0);
        assert_eq!(state.single_idx, 0);
        assert_eq!(state.single_interpolator, Some(10));
        assert_eq!(state.high_priority, 5);
        assert_eq!(state.add_interpolator_item(11, 2.0, 9, 0.5, &mut grow), 1);
        assert_eq!(state.high_priority, 9);
        assert_eq!(state.next_high_priority, 5);
        assert_eq!(state.single_idx, 0xff);
        assert_eq!(state.interp_count, 2);
    }

    #[test]
    fn add_returns_ff_when_grow_fails() {
        let mut state = BlendInterpolatorState::default();
        let mut no_grow = |_: &mut Vec<BlendItem>| false;
        assert_eq!(
            state.add_interpolator_item(10, 1.0, 0, 1.0, &mut no_grow),
            0xff
        );
    }

    #[test]
    fn remove_recomputes_priorities_from_floor() {
        let mut state = BlendInterpolatorState::default();
        let mut grow = grow_one;
        state.add_interpolator_item(10, 1.0, 9, 1.0, &mut grow);
        state.add_interpolator_item(11, 1.0, 3, 1.0, &mut grow);
        state.remove_interpolator_at(0);
        assert_eq!(state.interp_count, 1);
        assert_eq!(state.high_priority, 3);
        assert_eq!(state.next_high_priority, -128);
        assert_eq!(state.single_idx, 1);
        assert_eq!(state.single_interpolator, Some(11));
        state.remove_interpolator_at(1);
        assert_eq!(state.high_priority, -128);
        assert_eq!(state.single_idx, 0xff);
    }

    #[test]
    fn normalize_single_item_gives_one() {
        let mut state = BlendInterpolatorState::default();
        let mut grow = grow_one;
        state.add_interpolator_item(10, 3.0, 0, 1.0, &mut grow);
        state.update_normalized_weights();
        assert_eq!(state.items[0].normalized_weight, 1.0);
    }

    #[test]
    fn normalize_two_equal_priority_splits_by_weight() {
        let mut state = BlendInterpolatorState::default();
        let mut grow = grow_one;
        state.add_interpolator_item(10, 1.0, 0, 1.0, &mut grow);
        state.add_interpolator_item(11, 3.0, 0, 1.0, &mut grow);
        state.update_normalized_weights();
        assert_eq!(state.items[0].normalized_weight, 0.25);
        assert_eq!(state.items[1].normalized_weight, 0.75);
    }

    #[test]
    fn item_equals_compares_all_fields() {
        let a = BlendItem {
            interpolator: Some(1),
            weight: 1.0,
            normalized_weight: 0.5,
            priority: 2,
            ease_spinner: 0.25,
            last_evaluation_time: 3.0,
        };
        let mut b = a;
        assert!(a.equals(&b));
        b.last_evaluation_time = 4.0;
        assert!(!a.equals(&b));
    }

}