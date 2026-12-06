//! テクスチャ保持リスト、ファイル名標準化、二重リンクリスト操作の下書き。

/// 優先度キーを持つテクスチャ要素のシーム。
pub trait PriorityKey {
    /// 並べ替えに使う優先度値を返す。
    fn priority(&self) -> i32;
}

/// 挿入ソートで整列を保つテクスチャ保持リスト。
/// 追加時は参照カウントを +1 し、容量不足なら容量を 2 倍+1 に広げ、
/// 末尾の空きを 0 で埋めた後、末尾から前方へ優先度差を見て入れ替える。
/// 差が 0 の要素が見つかればその要素を削除して追加は失敗する。
pub struct TextureHolder<T: PriorityKey + Clone> {
    /// 要素配列（容量分は None で埋まる）。
    pub data: Vec<Option<T>>,
    /// 有効要素数。
    pub count: usize,
    /// 容量（要素スロット数）。
    pub capacity: usize,
    /// 削除された要素の記録（削除シーム）。
    pub deleted: Vec<T>,
}

impl<T: PriorityKey + Clone> TextureHolder<T> {
    /// 空の保持リスト。
    pub fn new() -> Self {
        Self { data: Vec::new(), count: 0, capacity: 0, deleted: Vec::new() }
    }

    /// 要素を追加する。成功で true、優先度が重複すれば要素を削除して false。
    pub fn add(&mut self, item: T) -> bool {
        if self.capacity < 1 {
            self.count = 1;
            self.capacity = 1;
            self.data = vec![Some(item)];
            return true;
        }
        if self.count == self.capacity {
            self.capacity = self.capacity * 2 + 1;
            let mut new_data: Vec<Option<T>> = Vec::new();
            new_data.extend(self.data.iter().cloned());
            new_data.resize(self.capacity, None);
            self.data = new_data;
        }
        // 末尾へ置く前に count を増やし、末尾以降を空で埋める。
        self.data[self.count] = Some(item);
        self.count += 1;
        for j in self.count..self.capacity {
            self.data[j] = None;
        }
        let mut j = self.count - 1;
        while j > 0 {
            let prev = self.data[j - 1].as_ref().expect("要素").priority();
            let cur = self.data[j].as_ref().expect("要素").priority();
            let diff = prev - cur;
            if diff == 0 {
                let removed = self.data[j].take().expect("要素");
                self.deleted.push(removed);
                self.count -= 1;
                return false;
            }
            if diff <= 0 {
                break;
            }
            self.data.swap(j - 1, j);
            j -= 1;
        }
        true
    }
}

/// ファイルパスを標準化するシームの結果を表す固定文字列スロット。
pub struct PathSlot {
    /// 現在のハンドル文字列。
    pub handle: String,
    /// 空センチネルかどうか。
    pub is_empty_sentinel: bool,
}

/// パス文字列をコピーし標準化シームを通し、結果が旧ハンドルと異なれば
/// テーブルへ登録した新しいハンドルへ差し替え、旧側（センチネル除く）の
/// 参照カウントを 1 減らす。戻り値は (差し替え後のハンドル, 減算された旧ハンドル)。
pub fn standardize_path(
    slot: &mut PathSlot,
    standardize: impl Fn(&str) -> String,
    register: impl Fn(&str) -> String,
    counts: &mut std::collections::HashMap<String, i32>,
) -> String {
    let copied = slot.handle.clone();
    let standardized = standardize(&copied);
    let old = slot.handle.clone();
    if old != standardized {
        slot.handle = register(&standardized);
        if !slot.is_empty_sentinel {
            *counts.entry(old).or_insert(0) -= 1;
            slot.is_empty_sentinel = false;
        }
    }
    slot.handle.clone()
}

/// 二重リンクリストのノード（テクスチャリスト表示用）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListNode {
    /// ノード識別子。
    pub id: i32,
    /// 前ノードのインデックス。
    pub prev: Option<usize>,
    /// 次ノードのインデックス。
    pub next: Option<usize>,
}

/// 先頭・末尾ポインタを持つ二重リンクリスト。
pub struct DoubleList {
    /// ノード群。
    pub nodes: Vec<ListNode>,
    /// 先頭ノードのインデックス。
    pub head: Option<usize>,
    /// 末尾ノードのインデックス。
    pub tail: Option<usize>,
    /// ロック取得回数。
    pub lock_count: u32,
    /// ロック解放回数。
    pub unlock_count: u32,
}

impl DoubleList {
    /// ノードを末尾へ挿入する。先頭が空なら先頭にもなり、旧末尾の次と
    /// 新ノードの前を相互に結び、新ノードの次は空になる。
    pub fn insert_tail(&mut self, node_idx: usize) {
        self.lock_count += 1;
        if self.head.is_none() {
            self.head = Some(node_idx);
        }
        if let Some(tail) = self.tail {
            self.nodes[tail].next = Some(node_idx);
            self.nodes[node_idx].prev = Some(tail);
        } else {
            self.nodes[node_idx].prev = None;
        }
        self.tail = Some(node_idx);
        self.nodes[node_idx].next = None;
        self.unlock_count += 1;
    }

    /// ノードをリストから外す。先頭／末尾の一致を先に直し、その後
    /// 前後の相互リンクを繋ぎ直す。
    pub fn remove_node(&mut self, node_idx: usize) {
        self.lock_count += 1;
        if self.head == Some(node_idx) {
            self.head = self.nodes[node_idx].next;
        }
        if self.tail == Some(node_idx) {
            self.tail = self.nodes[node_idx].prev;
        }
        let prev = self.nodes[node_idx].prev;
        let next = self.nodes[node_idx].next;
        if let Some(p) = prev {
            self.nodes[p].next = next;
        }
        if let Some(n) = next {
            self.nodes[n].prev = prev;
        }
        self.unlock_count += 1;
    }
}

/// テクスチャのピクセルデータ読み込み。名前がセンチネルでなく、保持データも
/// 永続データも無い場合だけ、変換シームへファイル名を渡して読み込む。
pub fn load_pixel_data(
    name_is_sentinel: bool,
    has_pixel_data: bool,
    has_persistent: bool,
    filename: &str,
    loader: impl Fn(&str) -> Option<String>,
) -> Option<String> {
    if !name_is_sentinel && !has_pixel_data && !has_persistent {
        return loader(filename);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Item(i32);
    impl PriorityKey for Item {
        fn priority(&self) -> i32 {
            self.0
        }
    }

    #[test]
    fn holder_sorts_and_rejects_duplicate() {
        let mut h: TextureHolder<Item> = TextureHolder::new();
        assert!(h.add(Item(5)));
        assert!(h.add(Item(3)));
        assert!(h.add(Item(9)));
        let vals: Vec<i32> = h.data[..h.count].iter().map(|o| o.as_ref().unwrap().0).collect();
        assert_eq!(vals, vec![3, 5, 9]);
        assert!(!h.add(Item(5)));
        assert_eq!(h.deleted.len(), 1);
    }

    #[test]
    fn list_insert_remove() {
        let mut list = DoubleList {
            nodes: vec![
                ListNode { id: 1, prev: None, next: None },
                ListNode { id: 2, prev: None, next: None },
                ListNode { id: 3, prev: None, next: None },
            ],
            head: None,
            tail: None,
            lock_count: 0,
            unlock_count: 0,
        };
        list.insert_tail(0);
        list.insert_tail(1);
        list.insert_tail(2);
        assert_eq!(list.head, Some(0));
        assert_eq!(list.tail, Some(2));
        assert_eq!(list.nodes[0].next, Some(1));
        assert_eq!(list.nodes[2].prev, Some(1));
        list.remove_node(1);
        assert_eq!(list.nodes[0].next, Some(2));
        assert_eq!(list.nodes[2].prev, Some(0));
        list.remove_node(0);
        assert_eq!(list.head, Some(2));
    }

    #[test]
    fn standardize_replaces_only_when_different() {
        let mut counts = std::collections::HashMap::new();
        let mut slot = PathSlot { handle: "a\\b".into(), is_empty_sentinel: false };
        let out = standardize_path(&mut slot, |s| s.replace('\\', "/"), |s| s.to_string(), &mut counts);
        assert_eq!(out, "a/b");
        assert_eq!(counts["a\\b"], -1);
        let mut slot2 = PathSlot { handle: "x".into(), is_empty_sentinel: false };
        let out2 = standardize_path(&mut slot2, |s| s.to_string(), |s| s.to_string(), &mut counts);
        assert_eq!(out2, "x");
        assert!(!counts.contains_key("x"));
    }

    #[test]
    fn pixel_data_gates() {
        assert_eq!(load_pixel_data(false, false, false, "f.dds", |f| Some(f.to_string())), Some("f.dds".to_string()));
        assert_eq!(load_pixel_data(true, false, false, "f.dds", |f| Some(f.to_string())), None);
        assert_eq!(load_pixel_data(false, true, false, "f.dds", |f| Some(f.to_string())), None);
    }
}
