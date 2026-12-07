//! 比較シームによるクイックソート（ステップ終了ユーティリティの分割モジュール）。

/// 比較シームによるクイックソート。中央要素を軸に分割し、
/// 左側は再帰、右側は繰り返しで処理する。
pub fn quick_sort_entries<T: Copy>(entries: &mut [T], low: i32, high: i32, less: &dyn Fn(&T, &T) -> bool) {
    let mut low = low;
    let high = high;
    'restart: loop {
        let mut i = low;
        let mut right = high;
        let pivot = entries[((low + high) >> 1) as usize];
        while less(&entries[i as usize], &pivot) {
            i += 1;
        }
        while less(&pivot, &entries[right as usize]) {
            right -= 1;
        }
        if right >= i {
            if right != i {
                entries.swap(i as usize, right as usize);
            }
            right -= 1;
            i += 1;
        }
        while i <= right {
            while less(&entries[i as usize], &pivot) {
                i += 1;
            }
            while less(&pivot, &entries[right as usize]) {
                right -= 1;
            }
            if right >= i {
                if right != i {
                    entries.swap(i as usize, right as usize);
                }
                right -= 1;
                i += 1;
            }
        }
        if low < right {
            quick_sort_entries(entries, low, right, less);
        }
        if i < high {
            low = i;
            continue 'restart;
        }
        break;
    }
}

