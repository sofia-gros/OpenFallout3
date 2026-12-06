//! シェルソート。

/// gap を 1 から上限（末尾添字 / 9）を超えるまで 3 倍 +1 で増やし、
/// その後 gap を 3 で割りながら挿入ソートを行う。
/// 比較はシーム（小さい順で負を返す）。
pub fn shell_sort<T: Clone, F: Fn(&T, &T) -> i32>(items: &mut [T], compare: F) {
    let count = items.len() as i32;
    let last = count - 1;
    let mut gap: i32 = 1;
    let limit = last / 9;
    while gap <= limit {
        gap = 3 * gap + 1;
    }
    while gap > 0 {
        let mut i = gap;
        while i <= last {
            let mut j = i;
            let value = items[i as usize].clone();
            while j >= gap && compare(&value, &items[(j - gap) as usize]) < 0 {
                items[j as usize] = items[(j - gap) as usize].clone();
                j -= gap;
            }
            items[j as usize] = value;
            i += 1;
        }
        gap /= 3;
    }
}
