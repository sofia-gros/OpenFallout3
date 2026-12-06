//! 連続シミュレーション：収集・探索・振り分けユーティリティの下書き。

/// 飽和していないオブジェクトの収集に使う所有者情報。
#[derive(Debug, Clone, Copy)]
pub struct UnsaturatedOwner {
    /// 種別（7 は特殊扱い）。
    pub kind: i32,
    /// フラグ列へのインデックス。
    pub edge_index: usize,
    /// 対象オブジェクトのレベル値。
    pub level_value: i32,
    /// オブジェクト識別子。
    pub object: u32,
}

/// 収集対象の走査：レベル不足は飛ばし、種別 7 以外でフラグが 8 以上なら
/// 飛ばす。種別 7 以外でフラグが 0 なら 1 にして初期化シームを呼ぶ。
/// 最後に対象を出力列へ追加する。
pub fn collect_unsaturated(
    items: &[UnsaturatedOwner],
    level: i32,
    value: f32,
    flags: &mut [u8],
    init_motion: &mut dyn FnMut(f32, u32),
    out: &mut Vec<u32>,
) {
    for it in items {
        if level > it.level_value {
            continue;
        }
        if it.kind != 7 && flags[it.edge_index] >= 8 {
            continue;
        }
        if it.kind != 7 && flags[it.edge_index] == 0 {
            flags[it.edge_index] = 1;
            init_motion(value, it.object);
        }
        out.push(it.object);
    }
}

/// 絶対値最大要素の探索。
/// 先頭の基準値（行列要素 × 係数）を超える最大の絶対値を探し、
/// そのインデックスを返す。4 要素ずつのブロック処理の後、余りを処理する。
pub fn find_max_abs_index(
    scale: f32,
    baseline: f32,
    values: &[f32],
) -> i32 {
    let mut best = baseline;
    let mut idx: i32 = -1;
    let count = values.len() as i32;
    let mut i: i32 = 0;
    if count >= 4 {
        let limit = count - 3;
        while i < limit {
            for k in 0..4 {
                let v = values[(i + k) as usize].abs() * scale;
                if v > best {
                    best = v;
                    idx = i + k;
                }
            }
            i += 4;
        }
    }
    while i < count {
        let v = values[i as usize].abs() * scale;
        if v > best {
            best = v;
            idx = i;
        }
        i += 1;
    }
    idx
}

/// モーションペアの振り分け：走査範囲のうち、どちらかの種別が
/// 7 または 6 のペアを前方スロットへ交換して集める。
pub fn partition_motion_pairs<T: Clone>(
    entries: &mut [T],
    pair_kinds: &[(i32, i32)],
    fixed_count: &mut usize,
    start_offset: usize,
) {
    let mut index = entries.len() - start_offset;
    while index < entries.len() {
        let (ka, kb) = pair_kinds[index];
        if ka == 7 || ka == 6 || kb == 7 || kb == 6 {
            let slot = *fixed_count;
            *fixed_count = slot + 1;
            entries.swap(slot, index);
        }
        index += 1;
    }
}

/// 両端のテーブル値がともに 0x10 のエントリを前方へ集める。
pub fn gather_marked_entries<T: Clone>(
    entries: &mut [T],
    pair_table_index: &[(usize, usize)],
    index: &mut usize,
    table: &[u8],
) {
    for i in *index..entries.len() {
        let (a, b) = pair_table_index[i];
        if table[a] == 0x10 && table[b] == 0x10 {
            let j = *index;
            *index += 1;
            entries.swap(j, i);
        }
    }
}

/// AABB 一括更新の制御（部分着地）。
///
/// 要素数が 0 なら即座に戻る。各要素について有効性を確認し、
/// 無効なら再計算シームを呼ぶ。ブロードフェーズのロック下で
/// 更新シームを呼び、ロックを解除する。新規・削除ペアの合計が
/// 正なら重複除去シームを呼ぶ。最後にソルバ待機シーム、
/// ペア付け替えシームを呼び、全要素のマークを解除する。
#[allow(clippy::too_many_arguments)]
pub fn update_aabbs_control(
    count: usize,
    valid: &[bool],
    recalc: &mut dyn FnMut(usize),
    lock: &mut dyn FnMut(),
    update: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
    new_pairs: usize,
    del_pairs: usize,
    dedup: &mut dyn FnMut(),
    wait_solver: &mut dyn FnMut(),
    swap_pairs: &mut dyn FnMut(),
    unmark: &mut dyn FnMut(usize),
) {
    if count == 0 {
        return;
    }
    for i in (0..count).rev() {
        if !valid[i] {
            recalc(i);
        }
    }
    lock();
    update();
    unlock();
    if new_pairs + del_pairs > 0 {
        dedup();
    }
    wait_solver();
    swap_pairs();
    for i in 0..count {
        unmark(i);
    }
}


/// アイランド処理の制御（部分着地）。
///
/// 各ボディについて保証シーム、状態 8 の書込、収集シームを順に呼ぶ。
/// 区間を保存し、終了時刻と逆数を設定してディスパッチシームを呼び、
/// 保存区間へ戻す。最後に各ボディの状態へ 16 を書き、奴隷要素の
/// 訪問後に新規追加分が 2 件以上なら整列シームを呼ぶ（アイテム列、
/// ボディ列の順）。
#[allow(clippy::too_many_arguments)]
pub fn island_process_control(
    bodies: &[usize],
    storage_index: &[usize],
    states: &mut [i32],
    time: f32,
    ensure: &mut dyn FnMut(usize),
    collect: &mut dyn FnMut(usize),
    dispatch: &mut dyn FnMut(),
    visit: &mut dyn FnMut(usize, &mut Vec<u32>, &mut Vec<u32>),
    sort_items: &mut dyn FnMut(&mut [u32]),
    sort_bodies: &mut dyn FnMut(&mut [u32]),
    out_bodies: &mut Vec<u32>,
    out_items: &mut Vec<u32>,
) {
    for &b in bodies {
        ensure(b);
        states[storage_index[b]] = 8;
        collect(b);
    }
    let _ = time;
    dispatch();
    for &b in bodies {
        states[storage_index[b]] = 16;
        let first_item = out_items.len();
        let first_body = out_bodies.len();
        visit(b, out_bodies, out_items);
        let n = out_items.len() - first_item;
        if n > 1 {
            sort_items(&mut out_items[first_item..]);
        }
        let n = out_bodies.len() - first_body;
        if n > 1 {
            sort_bodies(&mut out_bodies[first_body..]);
        }
    }
}

/// TOI ソルバ呼出の入口制御（部分着地）。
///
/// 資源参照を取り出し、対象ペアのイベントを組み立てて
/// ソルバ本体シームへ委ね、その結果コードをそのまま返す。
pub fn toi_solver_entry(
    pair_event: i32,
    solve: &mut dyn FnMut(i32) -> i32,
) -> i32 {
    solve(pair_event)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_abs_and_partition() {
        assert_eq!(find_max_abs_index(1.0, 0.5, &[0.1, -3.0, 2.0, 0.2, 1.0]), 1);
        assert_eq!(find_max_abs_index(1.0, 10.0, &[0.1, 0.2]), -1);
        let mut entries = vec![0, 1, 2, 3];
        let kinds = [(0, 0), (7, 0), (0, 0), (0, 6)];
        let mut fixed = 0;
        partition_motion_pairs(&mut entries, &kinds, &mut fixed, 4);
        assert_eq!(fixed, 2);
        assert_eq!(entries, vec![1, 3, 2, 0]);
    }

    #[test]
    fn aabb_zero_count() {
        let mut called = false;
        update_aabbs_control(0, &[], &mut |_| called = true, &mut || {}, &mut || {}, &mut || {}, 0, 0, &mut || {}, &mut || {}, &mut || {}, &mut |_| {});
        assert!(!called);
    }
    #[test]
    fn gather_marked() {
        let mut entries = vec![0, 1, 2];
        let pairs = [(0usize, 1usize), (2, 3), (0, 2)];
        let table = [0x10u8, 0x10, 0x10, 0x00];
        let mut idx = 0;
        gather_marked_entries(&mut entries, &pairs, &mut idx, &table);
        assert_eq!(idx, 2);
    }
}
