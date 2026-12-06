//! 物理ワールドの操作ユーティリティ（保留操作・一覧操作・並べ替え）の下書き。
//!
//! 中核の条件評価・代入順序は台帳トレース通りに実装し、ワールド本体への
//! 作用は名前つきシームとして分離する。

/// 二つの保留操作を実行する順序付き呼び出し。
pub fn run_two_pending_ops(first: impl FnOnce(), second: impl FnOnce()) {
    first();
    second();
}

/// 参照カウンタ付き追加：加算→登録→通知（任意）→減算→空なら後始末。
pub fn add_with_refcount(
    counter: &mut i32,
    pending_flag: u8,
    has_pending: bool,
    should_notify: bool,
    mut register: impl FnMut(),
    mut notify: impl FnMut(),
    mut finalize: impl FnMut(),
) {
    *counter += 1;
    register();
    if should_notify {
        notify();
    }
    *counter -= 1;
    if *counter == 0 && pending_flag == 0 && has_pending {
        finalize();
    }
}

/// 記録の切り離し条件：文脈の通知先があれば通知して切り離す。
pub fn detach_if_notifier_present(has_notifier: bool) -> bool {
    has_notifier
}

/// 衝突可能フラグの更新：ビット 1 を落としてビット 0 を立てる。
pub fn mark_collidable_flags(flags: u32) -> u32 {
    (flags & !2) | 1
}

/// 再入カウンタ付き切り離し：通知後に減算し、残りと保留がなければ実行する。
pub fn detach_with_reentry(
    depth: &mut i32,
    fire_callbacks: bool,
    has_notifier: bool,
    pending_nonzero: bool,
    has_executor: bool,
    mut notify_detach: impl FnMut(),
    mut execute_pending: impl FnMut(),
) {
    *depth += 1;
    if fire_callbacks && has_notifier {
        notify_detach();
    }
    *depth -= 1;
    if *depth != 0 {
        return;
    }
    if pending_nonzero {
        return;
    }
    if has_executor {
        execute_pending();
    }
}

/// クリーンアップ一覧の破棄順：第一列を末尾から、第二列を末尾から、最後に単体。
pub fn cleanup_order(first_count: i32, second_count: i32) -> Vec<(u8, i32)> {
    let mut order = Vec::new();
    let mut i = first_count - 1;
    while i >= 0 {
        order.push((0, i));
        i -= 1;
    }
    let mut j = second_count - 1;
    while j >= 0 {
        order.push((1, j));
        j -= 1;
    }
    order.push((2, 0));
    order
}

/// 順序比較：第二がなければ偽、第一がなければ真、あれば内部キー同士の比較。
pub fn less_by_inner_key(a: Option<u32>, b: Option<u32>) -> bool {
    match b {
        None => false,
        Some(_) if a.is_none() => true,
        Some(bv) => a.unwrap() < bv,
    }
}

/// スロット参照の解除：インデックスが 0xffff でなければ該当スロットを 0 に
/// してインデックスを 0xffff へ戻す。
pub fn clear_slot_reference(slots: &mut [i32], index: &mut u16) {
    if *index != 0xffff {
        slots[*index as usize] = 0;
        *index = 0xffff;
    }
}

/// 一覧からの除去（スワップ除去）：区分フラグの下位 2 ビットが 0 なら第二列、
/// そうでなければ第一列から末尾要素と入れ替えて数を減らす。
pub fn remove_list_item_swap(
    first: &mut Vec<i32>,
    second: &mut Vec<i32>,
    flags: u32,
    edge_index: usize,
) -> bool {
    if flags & 3 == 0 {
        let last = second.len() - 1;
        second[edge_index] = second[last];
        second.truncate(last);
        true // 第二列側はスロット解除も行う
    } else {
        let last = first.len() - 1;
        first[edge_index] = first[last];
        first.truncate(last);
        false
    }
}

/// グループ活動の集計：フレーム数が 5 以下なら有効化し、件数を加算する。
pub fn accumulate_group_activity(
    frames_a: i32,
    frames_b: i32,
    count_source: u16,
    active: &mut i32,
    sizes: &mut i32,
) {
    let frames = frames_a.max(frames_b);
    if frames <= 5 {
        *active = 1;
        let count = 1.max(count_source as i32);
        *sizes += count;
    }
}

/// 島ワールドからの本体除去に伴うフラグ：ビット 1 を落としてビット 0 を立てる。
pub fn island_body_flags(flags: u32) -> u32 {
    (flags & !2) | 1
}

/// 所有者からの除去条件：スロットが有効で保留がなくワールドフラグがある。
pub fn should_remove_from_owner(slot_valid: bool, pending_zero: bool, world_flag: bool) -> bool {
    slot_valid && pending_zero && world_flag
}

/// 要素の再配置判定に使うキー展開：上位ビットが所有者区分と一致すれば
/// 7 ビットずらして取り出し、そうでなければ下位 7 ビットだけ取る。
pub fn expand_remap_key(value: u32, owner_tag: u32) -> u32 {
    if owner_tag == (value >> 14) {
        (value >> 7) & 0x7f
    } else {
        value & 0x7f
    }
}

/// 再配置の使用判定：2 キーの最大値が 5 以下なら使用する。
pub fn remap_entry_used(key_a: u32, key_b: u32) -> bool {
    (key_a & 0x7f).max(key_b & 0x7f) <= 5
}

/// 並べ替え後の掃除：要素数が 1 超なら整列し、末尾から取り出して
/// スロットを無効化し、区分ビットを処理する。
pub fn sorted_cleanup_slot(slot: &mut u16, flags: &mut u8) {
    *slot = 0xffff;
    if *flags & 0x30 != 0 {
        *flags &= 0xcf;
    }
}

/// 遅延登録のタグ：深さが正なら遅延キューへ回す（タグ 3）。
pub fn deferred_shape_tag(depth: i32) -> Option<u8> {
    if depth != 0 {
        Some(3)
    } else {
        None
    }
}

/// 境界の拡張：最小角は展開量を引いた値、最大角は足した値。
pub fn expand_aabb(min: [i32; 3], max: [i32; 3], exp_min: [i32; 3], exp_max: [i32; 3], shift: u32) -> ([i32; 3], [i32; 3]) {
    let mut lo = [0; 3];
    let mut hi = [0; 3];
    for i in 0..3 {
        lo[i] = min[i] - (exp_min[i] << shift);
        hi[i] = max[i] + (exp_max[i] << shift);
    }
    (lo, hi)
}

/// 保留タグ付き引数：所有者側のカウンタがあればタグ 0xc で委譲する。
pub fn shape_pair_tag(counter_nonzero: bool) -> Option<u8> {
    if counter_nonzero {
        Some(0xc)
    } else {
        None
    }
}

/// 子への状態伝播：低位状態で列を選び、フラグの下位 2 ビットを落とす。
pub fn propagation_list_choice(low_state: u32) -> bool {
    low_state != 0 // 真なら第一列、偽なら第二列
}

/// 容量値の取得：次の値が保持値と一致すれば保持値を、そうでなければ 0x200。
pub fn capacity_or_default(stored: i32, value: i32) -> i32 {
    if value + 1 == stored {
        stored
    } else {
        0x200
    }
}

/// 統計の蓄積：最大値と合計を更新する。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatsAccumulator {
    /// 最大値。
    pub max_value: i32,
    /// 合計 0。
    pub sum0: i32,
    /// 合計 1。
    pub sum1: i32,
    /// 合計 2。
    pub sum2: i32,
}

/// 統計を 1 件分蓄積する。順序はトレース通り。
pub fn accumulate_stats(acc: &mut StatsAccumulator, box_sums: &mut [i32; 3], stats: &[i32; 4]) {
    let t = stats[0];
    acc.max_value = acc.max_value.max(t);
    acc.max_value = acc.max_value.max(stats[1]);
    acc.sum0 += stats[1];
    acc.sum1 += stats[2];
    acc.sum2 += stats[3];
    let nc = box_sums[2] + stats[3];
    let na = box_sums[0] + stats[1];
    box_sums[1] += stats[2];
    box_sums[2] = nc;
    box_sums[0] = na;
    acc.max_value = acc.max_value.max(box_sums[0]);
}

/// クイックソート（中点ピボット、再帰）の下書き。比較は呼び出し側が与える。
pub fn quicksort_items<T: Copy>(
    items: &mut [T],
    low: i32,
    high: i32,
    less: &dyn Fn(&T, &T) -> bool,
) {
    let lo = low;
    let hi = high;
    let pivot = items[((lo + hi) >> 1) as usize];
    let mut i = hi;
    let mut j = lo;
    loop {
        while less(&items[j as usize], &pivot) {
            j += 1;
        }
        while less(&pivot, &items[i as usize]) {
            i -= 1;
        }
        if i >= j {
            if i != j {
                items.swap(i as usize, j as usize);
            }
            i -= 1;
            j += 1;
        }
        if j > i {
            break;
        }
    }
    if lo < i {
        quicksort_items(items, lo, i, less);
    }
    if j < hi {
        quicksort_items(items, j, hi, less);
    }
}

/// ノードの差分適用：保持側に実体があれば各成分を減算し、対象ノードもずらす。
pub fn apply_holder_delta(
    sums: &mut [i32; 3],
    node: Option<&mut [i32; 3]>,
    delta: &[i32; 3],
) {
    if let Some(n) = node {
        sums[0] -= delta[0];
        sums[1] -= delta[1];
        sums[2] -= delta[2];
        let dy = n[2] - delta[2];
        let dx = n[0] - delta[0];
        n[1] -= delta[1] as i32;
        n[0] = dx;
        n[2] = dy;
    }
}

/// 移動なし判定：線形・角速度の拘束が両方ともゼロベクトルなら移動なし。
pub fn constraint_is_zero(v: &[f32; 4]) -> bool {
    v[0] == 0.0 && v[1] == 0.0 && v[2] == 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_and_slots() {
        assert_eq!(mark_collidable_flags(0b1110), 0b1101);
        assert_eq!(island_body_flags(2), 1);
        let mut slots = vec![10, 20, 30];
        let mut idx = 1u16;
        clear_slot_reference(&mut slots, &mut idx);
        assert_eq!(slots[1], 0);
        assert_eq!(idx, 0xffff);
        clear_slot_reference(&mut slots, &mut idx);
        assert_eq!(capacity_or_default(5, 4), 5);
        assert_eq!(capacity_or_default(5, 3), 0x200);
    }

    #[test]
    fn cleanup_and_compare() {
        assert_eq!(
            cleanup_order(2, 1),
            vec![(0, 1), (0, 0), (1, 0), (2, 0)]
        );
        assert!(!less_by_inner_key(Some(1), None));
        assert!(less_by_inner_key(None, Some(1)));
        assert!(less_by_inner_key(Some(1), Some(2)));
        assert!(!less_by_inner_key(Some(2), Some(1)));
    }

    #[test]
    fn group_and_remap() {
        let mut active = 0;
        let mut sizes = 0;
        accumulate_group_activity(3, 5, 4, &mut active, &mut sizes);
        assert_eq!((active, sizes), (1, 4));
        accumulate_group_activity(9, 6, 4, &mut active, &mut sizes);
        assert_eq!(sizes, 4);
        assert_eq!(expand_remap_key(0x4000 | (5 << 7), 1), 5);
        assert_eq!(expand_remap_key(0x7f, 9), 0x7f);
        assert!(remap_entry_used(3, 5));
        assert!(!remap_entry_used(3, 6));
    }

    #[test]
    fn sort_and_stats() {
        let mut v = vec![5i32, 1, 4, 2, 3];
        quicksort_items(&mut v, 0, 4, &|a, b| a < b);
        assert_eq!(v, vec![1, 2, 3, 4, 5]);
        let mut acc = StatsAccumulator { max_value: 0, sum0: 0, sum1: 0, sum2: 0 };
        let mut bx = [0, 0, 0];
        accumulate_stats(&mut acc, &mut bx, &[2, 3, 4, 5]);
        assert_eq!(acc.sum0, 3);
        assert_eq!(acc.sum1, 4);
        assert_eq!(acc.sum2, 5);
        assert_eq!(bx, [3, 4, 5]);
        assert_eq!(acc.max_value, 3);
        let (lo, hi) = expand_aabb([10, 10, 10], [20, 20, 20], [1, 1, 1], [2, 2, 2], 1);
        assert_eq!(lo, [8, 8, 8]);
        assert_eq!(hi, [24, 24, 24]);
    }
}
