//! 連結リスト走査の下書き群。走査順序・早期終了条件はトレースどおり。

/// リストノード（キー／値／次）。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Node<K, V> {
    pub key: K,
    pub value: V,
    pub next: Option<usize>,
}

/// VA 00773090: 先頭から走査し、キーが一致した最初の要素の値を返す。無ければ 0。
pub fn find_value_by_key(nodes: &[Node<i32, i8>], head: Option<usize>, x: i32) -> i8 {
    let mut n = head;
    while let Some(i) = n {
        // トレース: item があり key が一致したらその値を返す
        if nodes[i].key == x {
            return nodes[i].value;
        }
        n = nodes[i].next;
    }
    0
}

/// VA 007730c0: キーが存在すれば 1、無ければ 0（値の有無で走査を打ち切る版は
/// 呼び出し側のデータ前提に依存するため、ここでは通常走査として写す）。
pub fn has_key(nodes: &[Node<i32, i32>], head: Option<usize>, k: i32) -> i8 {
    let mut n = head;
    while let Some(i) = n {
        if nodes[i].key == k {
            return 1;
        }
        n = nodes[i].next;
    }
    0
}

/// VA 00773130: キーが一致した最初の要素の添字を返す。
pub fn find_index_by_key(nodes: &[Node<i32, i32>], head: Option<usize>, k: i32) -> Option<usize> {
    let mut n = head;
    while let Some(i) = n {
        if nodes[i].key == k {
            return Some(i);
        }
        n = nodes[i].next;
    }
    None
}

/// VA 007745e0: item を持つノードの個数を数える（present フラグで表現）。
pub fn count_present(present: &[bool]) -> i32 {
    let mut n = 0i32;
    for p in present {
        if *p {
            n += 1;
        }
    }
    n
}

/// VA 00774630: x が非 0 で、リスト内に一致する値があれば 1。
pub fn contains_value(nodes: &[Node<i32, i32>], head: Option<usize>, x: i32) -> i32 {
    if x != 0 {
        let mut n = head;
        while let Some(i) = n {
            if nodes[i].value == x {
                return 1;
            }
            n = nodes[i].next;
        }
    }
    0
}

/// VA 007747d0: id が一致した要素について disabled でないかを返す。無ければ false。
pub fn entry_enabled(nodes: &[Node<i32, bool>], head: Option<usize>, id: i32) -> bool {
    let mut n = head;
    while let Some(i) = n {
        if nodes[i].key == id {
            return !nodes[i].value;
        }
        n = nodes[i].next;
    }
    false
}

/// VA 007747a0: キーが一致した最初の要素の添字を返す（while 版）。
pub fn find_by_key(nodes: &[Node<u32, i32>], head: Option<usize>, key: u32) -> Option<usize> {
    let mut n = head;
    while let Some(i) = n {
        if nodes[i].key == key {
            return Some(i);
        }
        n = nodes[i].next;
    }
    None
}

/// VA 00774cb0: 全要素の値（per-item 計算結果）の合計。
pub fn sum_item_values(values: &[i32]) -> i32 {
    let mut total = 0i32;
    for v in values {
        total += *v;
    }
    total
}

/// VA 007614c0: id が 0 なら何もしない。既に存在すれば何もせず、
/// 無ければ末尾追加シームを呼ぶ。リスト有無は呼び出し側が管理する。
pub fn insert_unique_id(
    existing: &[i32],
    id: i32,
    mut append: impl FnMut(i32),
) -> bool {
    if id == 0 {
        return false;
    }
    for e in existing {
        if *e == id {
            return false;
        }
    }
    append(id);
    true
}

/// VA 0076d7a0: 73 要素について、修飾が 0 でなく参照集合に無いものを 0 に戻す。
pub fn clear_stale_modifiers(modifiers: &mut [f32; 73], is_referenced: impl Fn(usize) -> bool) {
    for i in 0..73 {
        if modifiers[i] != 0.0 && !is_referenced(i) {
            modifiers[i] = 0.0;
        }
    }
}

/// VA 0076e130: 全要素を 0 にし、size と effectiveSize を 0 にする。
pub fn clear_array(data: &mut [i32], size: &mut u16, effective: &mut u16) {
    let n = *size as usize;
    for i in 0..n {
        data[i] = 0;
    }
    *size = 0;
    *effective = 0;
}

/// VA 0076aa70: リスト長＋（フラグがあれば大域件数）を 5 倍して 2 を足す。
pub fn list_size_formula(node_present: &[bool], flag: bool, global_count: u16) -> u16 {
    let mut count: u16 = 0;
    for p in node_present {
        if *p {
            count += 1;
        }
    }
    let mut value: u16 = if flag { global_count } else { 0 };
    value = value.wrapping_add(count);
    value = value.wrapping_mul(5);
    value = value.wrapping_add(2);
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nodes() -> Vec<Node<i32, i8>> {
        vec![
            Node { key: 1, value: 10, next: Some(1) },
            Node { key: 2, value: 20, next: Some(2) },
            Node { key: 3, value: 30, next: None },
        ]
    }

    #[test]
    fn t_find_value() {
        let n = nodes();
        assert_eq!(find_value_by_key(&n, Some(0), 2), 20);
        assert_eq!(find_value_by_key(&n, Some(0), 9), 0);
        assert_eq!(find_value_by_key(&n, None, 1), 0);
    }

    #[test]
    fn t_contains() {
        let n: Vec<Node<i32, i32>> = vec![
            Node { key: 0, value: 5, next: Some(1) },
            Node { key: 0, value: 7, next: None },
        ];
        assert_eq!(contains_value(&n, Some(0), 7), 1);
        assert_eq!(contains_value(&n, Some(0), 0), 0);
        assert_eq!(contains_value(&n, Some(0), 6), 0);
    }

    #[test]
    fn t_size_formula() {
        // count=2, flag無し → (0+2)*5+2 = 12
        assert_eq!(list_size_formula(&[true, true, false], false, 99), 12);
        // count=1, flag有り global=3 → (3+1)*5+2 = 22
        assert_eq!(list_size_formula(&[true], true, 3), 22);
    }

    #[test]
    fn t_clear_stale() {
        let mut m = [0.0f32; 73];
        m[0] = 1.0;
        m[1] = 2.0;
        clear_stale_modifiers(&mut m, |i| i == 0);
        assert_eq!(m[0], 1.0);
        assert_eq!(m[1], 0.0);
    }

    #[test]
    fn t_insert_unique() {
        let mut appended = Vec::new();
        assert!(!insert_unique_id(&[1, 2], 0, |v| appended.push(v)));
        assert!(!insert_unique_id(&[1, 2], 2, |v| appended.push(v)));
        assert!(insert_unique_id(&[1, 2], 3, |v| appended.push(v)));
        assert_eq!(appended, vec![3]);
    }
}
