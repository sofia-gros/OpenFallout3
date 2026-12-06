//! 連結チェーンの走査・比較・挿入／除去と文字列検索（B136 下書き）。
//! チェーンはスライスで表し、None の要素は null ノード／null アイテムに
//! 対応する。走査の打ち切り条件と順序はトレースどおりに保つ。

/// 条件シームに最初に一致した要素を返す。None の要素で打ち切る。
pub fn find_first_match<T: Copy>(
    chain: &[Option<T>],
    mut matches: impl FnMut(&T) -> bool,
) -> Option<T> {
    let mut result = None;
    for node in chain {
        let item = match node {
            None => break,
            Some(v) => *v,
        };
        if matches(&item) {
            result = Some(item);
            break;
        }
    }
    result
}

/// ID を持つ要素。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IdItem {
    pub id: i32,
}

/// ID ノード: アイテムは null のことがある。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IdNode {
    pub item: Option<IdItem>,
}

/// 先頭ノードから走査し、id が一致する最初のアイテムを返す。
pub fn find_by_id(chain: &[IdNode], target_id: i32) -> Option<IdItem> {
    for cur in chain {
        if let Some(item) = cur.item {
            if item.id == target_id {
                return Some(item);
            }
        }
    }
    None
}

/// 2つのチェーンの要素列が一致するかを do-while 意味論で判定する。
/// どちらかが null（空）なら false、先頭から順に比較し、
/// 片方だけ残れば false、両方同時に尽きれば true。
pub fn chains_equal<T: PartialEq>(a: &[T], b: &[T]) -> bool {
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let mut i = 0usize;
    loop {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
        if !(i < a.len() && i < b.len()) {
            break;
        }
    }
    if i < a.len() || i < b.len() {
        return false;
    }
    true
}

/// アイテムの添字を符号付き char で返す。無ければ -1。
/// 件数が正のときだけ do-while で走査する。
pub fn index_of_item(items: &[usize], item: usize) -> i8 {
    let mut res: i8 = -1;
    let mut i = 0usize;
    let n = items.len();
    if n > 0 {
        loop {
            if items[i] == item {
                res = i as i8;
                break;
            }
            i += 1;
            if i >= n {
                break;
            }
        }
    }
    res
}

/// 部分文字列検索。count==0 かつ off<=size なら off を返し、
/// それ以外は memchr 相当の走査で最初の一致位置を返す。
/// 見つからなければ u32 の -1 相当を返す。
pub fn string_find(haystack: &[u8], off: u32, needle: &[u8]) -> u32 {
    let size = haystack.len() as u32;
    let count = needle.len() as u32;
    if count == 0 && off <= size {
        return off;
    }
    if off < size && count <= size - off {
        let mut nm = size - off - count + 1;
        let mut vptr = off as usize;
        while nm > 0 {
            let window = &haystack[vptr..vptr + nm as usize];
            let found = window.iter().position(|&c| c == needle[0]);
            let uptr = match found {
                None => break,
                Some(p) => vptr + p,
            };
            if &haystack[uptr..uptr + count as usize] == needle {
                return uptr as u32;
            }
            nm -= (uptr - vptr) as u32 + 1;
            vptr = uptr + 1;
        }
    }
    u32::MAX
}

/// アリーナ上の双方向ノード。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArenaNode {
    pub prev: Option<usize>,
    pub next: Option<usize>,
    pub owned: bool,
}

/// アリーナで表す双方向リスト。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArenaList {
    pub nodes: Vec<ArenaNode>,
    pub head: Option<usize>,
    pub tail: Option<usize>,
    pub count: i32,
}

impl ArenaList {
    pub fn new() -> Self {
        ArenaList::default()
    }

    /// 末尾へ挿入する（トレースの順序どおり）:
    /// after=tail、node.prev=after、after があればその後ろへ連結し、
    /// node.next が無ければ tail、node.prev が無ければ head を更新、
    /// count を増やして所属を記録する。
    pub fn push_node(&mut self) -> usize {
        let node = self.nodes.len();
        self.nodes.push(ArenaNode { prev: None, next: None, owned: false });
        let after = self.tail;
        self.nodes[node].prev = after;
        if let Some(a) = after {
            self.nodes[node].next = self.nodes[a].next;
            if let Some(an) = self.nodes[a].next {
                self.nodes[an].prev = Some(node);
            }
            self.nodes[a].next = Some(node);
        } else {
            self.nodes[node].next = None;
        }
        if self.nodes[node].next.is_none() {
            self.tail = Some(node);
        }
        if self.nodes[node].prev.is_none() {
            self.head = Some(node);
        }
        self.count += 1;
        self.nodes[node].owned = true;
        node
    }

    /// ノードを外す（トレースの順序どおり）:
    /// head/tail の付け替え、前後の連結、所属クリア、count 減算。
    pub fn unlink(&mut self, node: usize) {
        if self.head == Some(node) {
            self.head = self.nodes[node].next;
        }
        if self.tail == Some(node) {
            self.tail = self.nodes[node].prev;
        }
        if let Some(p) = self.nodes[node].prev {
            self.nodes[p].next = self.nodes[node].next;
        }
        if let Some(n) = self.nodes[node].next {
            self.nodes[n].prev = self.nodes[node].prev;
        }
        self.nodes[node].owned = false;
        self.count -= 1;
    }
}

/// 述語シームが真で、チェーン内に同一アイテムがあれば true。
/// アイテムが null、または述語が偽なら走査しない。
pub fn chain_contains<T: PartialEq>(
    chain: &[Option<T>],
    item: Option<&T>,
    mut predicate: impl FnMut(&T) -> bool,
) -> bool {
    let mut result = false;
    if let Some(it) = item {
        if predicate(it) {
            for node in chain {
                if node.as_ref() == Some(it) {
                    result = true;
                    break;
                }
            }
        }
    }
    result
}
