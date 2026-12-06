//! B025 ドラフト: コンストレイントソルバ準備 (ブロック確保可否・状態
//! リセット) とシミュレーションアイランド (要素除去・マージ・連結判定)
//! の関数群。
//!
//! 純粋計算はトレース通りに写し、所有者への通知や和集合探索の内部は
//! 名前付きシームとして明示する。

// ------------------------------------------------------------ ソルバ準備

/// ブロック確保が可能かどうか。原典トレース: 使用可能量は終端 - 現在位置。
/// 現在位置が開始位置と等しい場合は要求ブロック数を 1 増やし、
/// 要求 * 128 が 使用可能量 - 16 より大きい場合は偽、そうでなければ真。
pub fn solver_can_allocate_blocks(
    range_start: isize,
    range_current: isize,
    range_end: isize,
    num_blocks: i32,
) -> bool {
    let available = range_end - range_current;
    let mut num_blocks = num_blocks;
    if range_current == range_start {
        num_blocks += 1;
    }
    if (num_blocks as isize) * 128 > available - 16 {
        return false;
    }
    true
}

/// ソルババッファ状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SolverBufferState {
    /// 現在の書き込み位置を表す値列。
    pub values: Vec<f32>,
    /// リセット値 A。
    pub reset_a: i32,
    /// 現在値 A。
    pub current_a: i32,
    /// 目標値 A。
    pub desired_a: i32,
    /// リセット値 B。
    pub reset_b: i32,
    /// 現在値 B。
    pub current_b: i32,
    /// 目標値 B。
    pub desired_b: i32,
}

/// 状態のリセット。原典トレース: リセット指定が 0 の場合のみ、現在値 A/B
/// をリセット値へ戻し、値列を全て 0 で埋め、現在値 A が目標 A と異なる
/// 場合は所有者へ通知 (シーム) し、B も同様に処理した後、現在値 A/B を
/// 目標値へ設定する。
pub fn solver_reset_state(
    state: &mut SolverBufferState,
    reset: i32,
    notify: &mut impl FnMut(i32),
) {
    if reset == 0 {
        state.current_a = state.reset_a;
        state.current_b = state.reset_b;
        for value in state.values.iter_mut() {
            *value = 0.0;
        }
        if state.current_a != state.desired_a {
            notify(state.current_a);
        }
        if state.current_b != state.desired_b {
            notify(state.current_b);
        }
        state.current_a = state.desired_a;
        state.current_b = state.desired_b;
    }
}

// ------------------------------------------------------------ アイランド

/// アイランドの要素。原典トレース: 自身のインデックスを保持する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IslandItem {
    /// リスト内インデックス (除去時は 0xffff)。
    pub index: u16,
    /// 付随フラグ値 (除去時は 0)。
    pub aux: u32,
}

/// 順序なしリストからの要素除去 (末尾との交換)。原典トレース: 除去要素の
/// 位置へ末尾要素を移し、移した要素のインデックスを書き直し、個数を
/// 減らし、除去要素の付随値を 0・インデックスを 0xffff にし、フラグは
/// ビット 1 を落としてビット 0 を立てる。
pub fn island_remove_item(items: &mut Vec<IslandItem>, flags: &mut u8, item_index: usize) {
    let count = items.len();
    let removed_index = items[item_index].index;
    items[removed_index as usize] = items[count - 1];
    items[removed_index as usize].index = removed_index;
    items.truncate(count - 1);
    // 除去された要素そのものへの書き込みは呼び出し側の保持分へ反映する
    // ため、ここでは戻り値ではなく引数の要素を直接扱う形にする。
    let _ = item_index;
    *flags = (*flags & !2) | 1;
}

/// 除去された要素への後書き。原典トレース: 付随値 0、インデックス 0xffff。
pub fn island_finalize_removed(item: &mut IslandItem) {
    item.aux = 0;
    item.index = 0xffff;
}

/// エントリ配列からの除去。原典トレース: 線形探索で対象を探し、見つかれば
/// その位置へ 0 を書き、対象の付随値を 0 にし、フラグは 0xdd でマスク
/// して 0x11 を立てる。見つからない場合は位置 -1 のまま同じ後処理が
/// 行われる (原典の制御フロー通り、呼び出し側で存在を確認すること)。
pub fn island_remove_entry(
    entries: &mut [Option<u64>],
    target: u64,
    target_aux: &mut u32,
    flags: &mut u8,
) -> i32 {
    let mut index: i32 = -1;
    for (i, entry) in entries.iter().enumerate() {
        if *entry == Some(target) {
            index = i as i32;
            break;
        }
    }
    if index >= 0 {
        entries[index as usize] = None;
    }
    *target_aux = 0;
    *flags = (*flags & 0xdd) | 0x11;
    index
}

/// 統計値のマージ。原典トレース: 第 1 値は大きい方を取り、第 2・第 3 値は
/// 加算し、第 4 値は相手の値を加算した上で、相手の第 4 値 (加算前の値)
/// を返す。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IslandStats {
    /// 第 1 値 (最大を取る)。
    pub value_a: i32,
    /// 第 2 値 (加算)。
    pub value_b: i32,
    /// 第 3 値 (加算)。
    pub value_c: i32,
    /// 第 4 値 (加算)。
    pub value_d: i32,
}

impl IslandStats {
    /// マージ本体。戻り値は相手の第 4 値 (加算前)。
    pub fn merge_from(&mut self, other: &IslandStats) -> i32 {
        let incoming = other.value_a;
        let current = self.value_a;
        let merged_a = if current > incoming { current } else { incoming };
        self.value_a = merged_a;
        self.value_b += other.value_b;
        self.value_c += other.value_c;
        let last = other.value_d;
        self.value_d += last;
        last
    }
}

/// 連結判定の入力 (1 エンティティ分)。原典トレースの 3 段走査を
/// データとして表す: 衝突相手の保存インデックス列、コンストレイント
/// 相手の保存インデックス列、アクション経由のエンティティ列。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IslandConnectivityInput {
    /// 固定でない衝突相手の保存インデックス列 (自身の番号との組)。
    pub collision_pairs: Vec<(i32, i32)>,
    /// 両端とも固定でないコンストレイントの保存インデックス組列。
    pub constraint_pairs: Vec<(i32, i32)>,
    /// アクション経由の、固定でないエンティティの保存インデックス列。
    pub action_groups: Vec<Vec<i32>>,
}

/// 連結判定。原典トレース: 衝突ペア、コンストレイントペア、アクション
/// 群 (先頭の非固定要素と残りを結合) の順に和集合へ結合 (シーム) し、
/// 結合のたびに 1 グループ化していれば即座に真を返す。最後に全体が
/// 1 グループかどうかを返す。
pub fn island_check_connected(
    input: &IslandConnectivityInput,
    unite: &mut impl FnMut(i32, i32),
    is_one_group: &impl Fn() -> bool,
) -> bool {
    for &(e, other) in &input.collision_pairs {
        unite(e, other);
        if is_one_group() {
            return true;
        }
    }
    for &(a, b) in &input.constraint_pairs {
        unite(a, b);
        if is_one_group() {
            return true;
        }
    }
    for group in &input.action_groups {
        if let Some((&first, rest)) = group.split_first() {
            for &member in rest {
                unite(first, member);
                if is_one_group() {
                    return true;
                }
            }
        }
    }
    is_one_group()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocate_blocks_thresholds() {
        // 使用可能量 1164、開始位置なら要求+1: (8+1)*128=1152 <= 1164-16=1148? 偽
        assert!(!solver_can_allocate_blocks(0, 0, 1164, 8));
        // (7+1)*128=1024 <= 1148 で真
        assert!(solver_can_allocate_blocks(0, 0, 1164, 7));
        // 開始位置でない場合は +1 なし: 8*128=1024 <= 1148 で真
        assert!(solver_can_allocate_blocks(0, 4, 1168, 8));
    }

    #[test]
    fn reset_state_zero_fills_and_notifies() {
        let mut state = SolverBufferState {
            values: vec![1.0, 2.0],
            reset_a: 3,
            current_a: 9,
            desired_a: 4,
            reset_b: 5,
            current_b: 5,
            desired_b: 5,
        };
        let mut notified = Vec::new();
        solver_reset_state(&mut state, 0, &mut |v| notified.push(v));
        assert_eq!(state.values, vec![0.0, 0.0]);
        assert_eq!(notified, vec![3]);
        assert_eq!(state.current_a, 4);
        assert_eq!(state.current_b, 5);
        // reset != 0 では何も起きない
        state.values = vec![7.0];
        solver_reset_state(&mut state, 1, &mut |v| notified.push(v));
        assert_eq!(state.values, vec![7.0]);
    }

    #[test]
    fn remove_item_swaps_last() {
        let mut items = vec![
            IslandItem { index: 0, aux: 1 },
            IslandItem { index: 1, aux: 2 },
            IslandItem { index: 2, aux: 3 },
        ];
        let mut flags = 0b110u8;
        island_remove_item(&mut items, &mut flags, 0);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0], IslandItem { index: 0, aux: 3 });
        assert_eq!(flags, 0b101);
        let mut removed = IslandItem { index: 0, aux: 9 };
        island_finalize_removed(&mut removed);
        assert_eq!(removed, IslandItem { index: 0xffff, aux: 0 });
    }

    #[test]
    fn remove_entry_clears_slot_and_flags() {
        let mut entries = vec![Some(10), Some(20), Some(30)];
        let mut aux = 7;
        let mut flags = 0xffu8;
        let index = island_remove_entry(&mut entries, 20, &mut aux, &mut flags);
        assert_eq!(index, 1);
        assert_eq!(entries[1], None);
        assert_eq!(aux, 0);
        assert_eq!(flags, (0xff & 0xdd) | 0x11);
    }

    #[test]
    fn merge_stats_takes_max_and_sums() {
        let mut stats = IslandStats { value_a: 5, value_b: 1, value_c: 2, value_d: 3 };
        let returned = stats.merge_from(&IslandStats { value_a: 9, value_b: 10, value_c: 20, value_d: 30 });
        assert_eq!(returned, 30);
        assert_eq!(stats, IslandStats { value_a: 9, value_b: 11, value_c: 22, value_d: 33 });
    }

    #[test]
    fn connectivity_short_circuits_on_one_group() {
        let input = IslandConnectivityInput {
            collision_pairs: vec![(0, 1)],
            constraint_pairs: vec![(2, 3)],
            action_groups: vec![],
        };
        let united = std::cell::RefCell::new(Vec::new());
        let result = island_check_connected(
            &input,
            &mut |a, b| united.borrow_mut().push((a, b)),
            &|| !united.borrow().is_empty(),
        );
        assert!(result);
        assert_eq!(*united.borrow(), vec![(0, 1)]);
    }
}
