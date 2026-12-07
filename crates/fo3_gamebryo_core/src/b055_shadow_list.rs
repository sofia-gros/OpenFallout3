//! 参照カウント要素の双方向リスト操作群。
//!
//! 先頭・末尾からの取り出し、位置指定の除去、要素指定の除去、
//! 保留リストから有効リストへの移動、およびスカラー削除デストラクタの
//! 判定を、条件評価と代入の順序を保って記述する。

/// 双方向リスト。ノードは添字で保持し、先頭・末尾・個数を管理する。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RefList<T: Clone> {
    /// ノード列。`None` は解放済みスロット。
    pub nodes: Vec<Option<ListNode<T>>>,
    /// 先頭ノードの添字。
    pub head: Option<usize>,
    /// 末尾ノードの添字。
    pub tail: Option<usize>,
    /// 要素数。
    pub count: u32,
}

/// リストの 1 ノード。
#[derive(Clone, Debug, PartialEq)]
pub struct ListNode<T: Clone> {
    /// 前ノードの添字。
    pub prev: Option<usize>,
    /// 次ノードの添字。
    pub next: Option<usize>,
    /// 要素。
    pub element: T,
}

impl<T: Clone> RefList<T> {
    /// 末尾へ追加する（テストと有効化シーム用の補助）。
    pub fn push_back(&mut self, element: T) {
        let idx = self.nodes.len();
        let prev = self.tail;
        self.nodes.push(Some(ListNode { prev, next: None, element }));
        if let Some(t) = prev {
            if let Some(n) = self.nodes[t].as_mut() { n.next = Some(idx); }
        } else {
            self.head = Some(idx);
        }
        self.tail = Some(idx);
        self.count += 1;
    }

    /// 先頭を取り出す。ノードを取り外し、次ノードの前リンクを消し、
    /// 次が無ければ末尾も消す。要素を控えてからノードを解放し、個数を減らす。
    pub fn pop_front(&mut self) -> Option<T> {
        let node_idx = self.head?;
        let next = self.nodes[node_idx].as_ref()?.next;
        self.head = next;
        match next {
            Some(n) => { if let Some(node) = self.nodes[n].as_mut() { node.prev = None; } }
            None => { self.tail = None; }
        }
        let node = self.nodes[node_idx].take()?;
        let element = node.element;
        self.count -= 1;
        Some(element)
    }

    /// 末尾を取り出す。末尾を前ノードへ移し、前があればその次リンクを消し、
    /// 無ければ先頭も消す。要素を控えてからノードを解放し、個数を減らす。
    pub fn pop_back(&mut self) -> Option<T> {
        let node_idx = self.tail?;
        let prev = self.nodes[node_idx].as_ref()?.prev;
        self.tail = prev;
        match prev {
            Some(p) => { if let Some(node) = self.nodes[p].as_mut() { node.next = None; } }
            None => { self.head = None; }
        }
        let node = self.nodes[node_idx].take()?;
        let element = node.element;
        self.count -= 1;
        Some(element)
    }

    /// 要素と一致する最初のノード添字を探す。
    pub fn find_pos(&self, element: &T) -> Option<usize> where T: PartialEq {
        let mut cur = self.head;
        while let Some(i) = cur {
            let node = self.nodes[i].as_ref()?;
            if node.element == *element { return Some(i); }
            cur = node.next;
        }
        None
    }

    /// 位置（ノード添字）指定で除去する。位置は次ノードへ進めて返す。
    /// 先頭なら先頭除去、末尾なら末尾除去、それ以外は前後を繋ぎ直す。
    pub fn remove_at(&mut self, position: &mut Option<usize>) -> Option<T> {
        let item = (*position)?;
        if Some(item) == self.head {
            *position = self.nodes[item].as_ref()?.next;
            return self.pop_front();
        }
        if Some(item) == self.tail {
            *position = None;
            return self.pop_back();
        }
        let (previous, next) = {
            let node = self.nodes[item].as_ref()?;
            (node.prev, node.next)
        };
        *position = next;
        if let Some(p) = previous { if let Some(n) = self.nodes[p].as_mut() { n.next = next; } }
        if let Some(n) = next { if let Some(node) = self.nodes[n].as_mut() { node.prev = previous; } }
        let node = self.nodes[item].take()?;
        let element = node.element;
        self.count -= 1;
        Some(element)
    }

    /// 要素指定で除去する。見つからなければ要素そのものを返す。
    pub fn remove_element(&mut self, element: &T) -> Option<T> where T: PartialEq {
        match self.find_pos(element) {
            Some(pos) => { let mut p = Some(pos); self.remove_at(&mut p) }
            None => Some(element.clone()),
        }
    }
}

/// 保留リストと有効リストの組。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MultiBoundLists<T: Clone> {
    /// 保留リスト。
    pub pending: RefList<T>,
    /// 有効リスト（追加は末尾）。
    pub active: Vec<T>,
}

impl<T: Clone> MultiBoundLists<T> {
    /// 保留があれば末尾を取り出して有効リストへ追加し、その要素を返す。
    /// 保留が空なら既定値（`None`）を返す。
    pub fn activate_pending(&mut self) -> Option<T> {
        let mut result = None;
        if self.pending.count > 0 {
            result = self.pending.pop_back();
            if let Some(v) = result.clone() { self.active.push(v); }
        }
        result
    }
}

/// スカラー削除デストラクタの処理順序。
/// 本体破棄を先に行い、フラグの第 1 ビットが立っている場合だけ解放する。
/// 戻り値は対象そのもの。
pub fn scalar_deleting_destructor<T>(
    target: T,
    flags: i32,
    allocation_size: usize,
    destroy: impl FnOnce(&T),
    free: impl FnOnce(&T, usize),
) -> T {
    destroy(&target);
    if flags & 1 != 0 { free(&target, allocation_size); }
    target
}

/// 引数をそのまま大域スロットへ格納する設定ストア（2 スロット分）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ArgStore {
    /// 第 1 スロット。
    pub first: i32,
    /// 第 2 スロット。
    pub second: i32,
}

impl ArgStore {
    /// 第 1 スロットへ格納する。
    pub fn set_first(&mut self, value: i32) { self.first = value; }
    /// 第 2 スロットへ格納する。
    pub fn set_second(&mut self, value: i32) { self.second = value; }
}
