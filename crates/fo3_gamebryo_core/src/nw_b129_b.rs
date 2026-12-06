//! B129 下書き (b): 連結リスト走査・カーソル・保存列書き出しのモデル。
//!
//! ノード列は `Vec` 上のインデックス連鎖で表し、センチネル
//! (後続なし・要素なし) での停止条件をトレースどおりに再現する。
//! 要素への作用は名前付きシームとして分離する。

/// ポインタの代替トークン (0 = 無効)。
pub type Token = usize;

/// 連結ノード。next は次ノードのインデックス。
#[derive(Clone, Copy, Default)]
pub struct Node {
    /// 次ノード。
    pub next: Option<usize>,
    /// 要素トークン (0 = 無し)。
    pub item: Token,
    /// 値トークン (0 = 無し)。
    pub value: Token,
}

/// ノード列に対する走査ヘルパ群。
pub struct NodeList {
    /// ノード実体。
    pub nodes: Vec<Node>,
    /// 先頭インデックス。
    pub head: Option<usize>,
    /// 検索キャッシュ (原典 0x006c6600)。
    pub cached: Option<usize>,
}

impl NodeList {
    /// 原典 0x006c65d0: カーソルを 1 つ進め、要素があれば 1。
    pub fn cursor_advance(cursor: &mut Option<usize>, nodes: &[Node]) -> i32 {
        if let Some(cur) = *cursor {
            *cursor = nodes[cur].next;
        }
        if let Some(cur) = *cursor {
            if nodes[cur].value != 0 {
                return 1;
            }
        }
        0
    }

    /// 原典 0x006c6600: 値でノードを探し、見つかればキャッシュする。
    /// 所有者が無い場合は先頭から辿らない (トークン 0 を返す)。
    pub fn find_value(&mut self, present: bool, value: Token) -> Option<usize> {
        let mut node = if present { self.head } else { None };
        while let Some(cur) = node {
            let n = self.nodes[cur];
            if n.next.is_none() && n.value == 0 {
                break;
            }
            if value == n.value {
                self.cached = Some(cur);
                break;
            }
            node = n.next;
        }
        node
    }

    /// 原典 0x006c6850: 各要素へ後始末シームを呼ぶ (センチネルで停止)。
    pub fn for_each_item_cleanup(&self, start: Option<usize>, cleanup: &mut dyn FnMut(Token)) {
        let mut cur = start;
        while let Some(i) = cur {
            let n = self.nodes[i];
            if n.next.is_none() && n.item == 0 {
                break;
            }
            cleanup(n.item);
            cur = n.next;
        }
    }

    /// 原典 0x006c6900: 値を持つノード全てへ設定シームを呼ぶ。
    pub fn for_each_value_set(&self, start: Option<usize>, v: i32, set: &mut dyn FnMut(Token, i32)) {
        let mut cur = start;
        while let Some(i) = cur {
            let n = self.nodes[i];
            if n.value != 0 {
                set(n.value, v);
            }
            cur = n.next;
        }
    }

    /// 原典 0x006c6930: 値を持つノード全てへ再初期化シームを呼ぶ。
    pub fn for_each_value_reset(&self, start: Option<usize>, reset: &mut dyn FnMut(Token)) {
        let mut cur = start;
        while let Some(i) = cur {
            let n = self.nodes[i];
            if n.next.is_none() && n.value == 0 {
                break;
            }
            if n.value != 0 {
                reset(n.value);
            }
            cur = n.next;
        }
    }

    /// 原典 0x006c6fd0: キーの位置を返す。空ノードで停止し、無ければ 0。
    /// 空判定はシーム。
    pub fn index_of(&self, start: Option<usize>, key: Token, is_empty: &dyn Fn(&Node) -> bool) -> u16 {
        let mut index: u16 = 0;
        let mut cur = start;
        while let Some(i) = cur {
            let n = self.nodes[i];
            if is_empty(&n) {
                break;
            }
            if key == n.value {
                return index;
            }
            cur = n.next;
            index = index.wrapping_add(1);
        }
        0
    }

    /// 原典 0x006c7000: 番号で要素を引く。要素も後続も無いノードは数えない。
    pub fn at_index(&self, start: Option<usize>, index: u16) -> Token {
        let mut current: u16 = 0;
        let mut cur = start;
        while let Some(i) = cur {
            let n = self.nodes[i];
            if !(n.next.is_some() || n.value != 0) {
                break;
            }
            if current == index {
                return n.value;
            }
            current = current.wrapping_add(1);
            cur = n.next;
        }
        0
    }

    /// 原典 0x006c7040: 全要素サイズの合計 + 18 (初期 1 + 終端 17)。
    /// サイズ取得はシーム。加算は 16 ビットで回り込む。
    pub fn total_size(&self, start: Option<usize>, item_size: &dyn Fn(Token) -> u16) -> u32 {
        let mut size: u16 = 1;
        let mut cur = start;
        if cur.is_some() {
            loop {
                let i = match cur { Some(i) => i, None => break };
                let n = self.nodes[i];
                if n.next.is_none() && n.item == 0 {
                    break;
                }
                size = size.wrapping_add(item_size(n.item));
                cur = n.next;
                if cur.is_none() {
                    break;
                }
            }
        }
        size as u32 + 17
    }

    /// 原典 0x006c7260: 名前が 2 文字以上の要素を通知シームへ渡す。
    pub fn notify_named_items(
        &self,
        start: Option<usize>,
        names: &dyn Fn(Token) -> Option<String>,
        payload: &dyn Fn(Token) -> Token,
        emit: &mut dyn FnMut(Token, u32, i32),
    ) {
        let mut cur = start;
        while let Some(i) = cur {
            let n = self.nodes[i];
            if n.next.is_none() && n.item == 0 {
                break;
            }
            if let Some(name) = names(n.item) {
                if name.len() > 1 {
                    emit(payload(n.item), 0x2010_0001, 0);
                }
            }
            cur = n.next;
        }
    }

    /// 原典 0x006c6fa0: 先頭を 1 つ外し、新しい先頭の有無を返す。
    pub fn pop_head_flag(&mut self, link_field: usize) -> bool {
        // link_field は各ノードの「次」として next を使う前提の識別子であり、
        // 本モデルでは next 連鎖そのものが対象フィールドである。
        let _ = link_field;
        if let Some(h) = self.head {
            self.head = self.nodes[h].next;
        }
        self.head.is_some()
    }
}

/// 原典 0x006c7e40: カーソルを進め、要素の有無を返す。
pub fn cursor_next_has_item(cursor: &mut Option<usize>, nodes: &[Node]) -> i32 {
    if let Some(cur) = *cursor {
        *cursor = nodes[cur].next;
    }
    match *cursor {
        Some(cur) if nodes[cur].item != 0 => 1,
        _ => 0,
    }
}

/// 原典 0x006c7e80: イテレータを進め、値があれば true。
pub fn iter_next_has_value(cursor: &mut Option<usize>, nodes: &[Node]) -> bool {
    if let Some(cur) = *cursor {
        *cursor = nodes[cur].next;
        if let Some(now) = *cursor {
            if nodes[now].value != 0 {
                return true;
            }
        }
    }
    false
}

/// 原典 0x006c83c0: 走査開始。skip 時は先頭の次から始める。
pub struct ScanCursor {
    /// 開始ノード。
    pub start: Option<usize>,
    /// 現在ノード。
    pub current: Option<usize>,
}

impl ScanCursor {
    /// 開始位置を決め、現在ノードに要素があれば 1。
    pub fn begin(&mut self, nodes: &[Node], skip: bool) -> i32 {
        let n = self.start;
        self.current = n;
        if skip {
            match n {
                None => return 0,
                Some(i) => self.current = nodes[i].next,
            }
        }
        match self.current {
            Some(i) if nodes[i].item != 0 => 1,
            _ => 0,
        }
    }
}

/// 原典 0x006c83f0: 先頭の次から数えて index 番目へ移動する。
/// 戻り値は移動先に要素があるか。
pub fn seek_from_second(head: Option<usize>, nodes: &[Node], index: i32, current: &mut Option<usize>) -> i32 {
    let mut n = head;
    let mut i: i32 = 0;
    if let Some(h) = n {
        n = nodes[h].next;
        while let Some(cur) = n {
            if i >= index {
                break;
            }
            n = nodes[cur].next;
            i += 1;
        }
        if let Some(cur) = n {
            *current = Some(cur);
            if nodes[cur].item != 0 {
                return 1;
            }
        }
    }
    0
}

