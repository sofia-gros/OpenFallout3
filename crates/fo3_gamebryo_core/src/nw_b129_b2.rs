//! B129 下書き (b2): 保持・排出・除去のモデル。

/// ポインタの代替トークン (0 = 無効)。
pub use crate::nw_b129_b::Token;

use crate::nw_b129_b::Node;

/// 原典 0x006c7e20: 対象の +0xC フィールドを保持し、その指す値で判定する。
pub struct DwordHolder {
    /// 保持したポインタトークン。
    pub field20: Token,
}

impl DwordHolder {
    /// 値ポインタを受け取り保持する。空、または指す値が 0 なら 0。
    pub fn probe(&mut self, value_ptr: Token, read_value: &dyn Fn(Token) -> i32) -> i32 {
        self.field20 = value_ptr;
        if value_ptr == 0 || read_value(value_ptr) == 0 {
            return 0;
        }
        1
    }
}

/// 原典 0x006c91d0: リストを空になるまで取り出して処理する所有者。
pub struct DrainOwner {
    /// 補助フィールド (排出時に 0 へ戻す)。
    pub field0c: i32,
}

impl DrainOwner {
    /// 空判定・取り出し・処理・破棄はシーム。処理へは取り出し後の
    /// 空判定結果を渡す。
    pub fn drain(
        &mut self,
        is_empty: &dyn Fn() -> bool,
        pop_head: &mut dyn FnMut() -> Token,
        process: &mut dyn FnMut(Token, bool),
        destroy: &mut dyn FnMut(Token),
    ) {
        self.field0c = 0;
        while !is_empty() {
            let n = pop_head();
            let now_empty = is_empty();
            process(n, now_empty);
            destroy(n);
        }
    }
}

/// 原典 0x006dd040: 値が既にあれば何もせず、無ければ追加シームを呼ぶ。
pub fn ensure_value_present(nodes: &[Node], head: Option<usize>, value: i32, values: &dyn Fn(&Node) -> i32, append: &mut dyn FnMut(i32)) {
    let mut cur = head;
    while let Some(i) = cur {
        let n = nodes[i];
        if values(&n) == value {
            return;
        }
        cur = n.next;
    }
    append(value);
}

/// 原典 0x006ddfb0: 要素が見つかれば除去シームを呼んで戻る。
pub fn remove_item_if_present(nodes: &[Node], head: Option<usize>, item: Token, remove: &mut dyn FnMut(Token)) {
    let mut cur = head;
    while let Some(i) = cur {
        let n = nodes[i];
        if n.item == item {
            remove(item);
            return;
        }
        cur = n.next;
    }
}

/// 原典 0x006dcd50: フラグビット 14 が落ちている時だけ転送シームを呼ぶ。
pub fn forward_unless_flag14(flags: u32, payload: Token, arg: i32, forward: &mut dyn FnMut(Token, i32)) {
    if ((flags >> 14) & 1) == 0 {
        forward(payload, arg);
    }
}

/// 原典 0x006c6ee0: 情報があり題名述語が偽の時だけ、消去と適用を順に呼ぶ。
pub fn topic_apply_if_unflagged(
    info: Token,
    character: Token,
    arg: i32,
    flag_pred: &dyn Fn(Token) -> bool,
    clear: &mut dyn FnMut(Token),
    apply: &mut dyn FnMut(Token, i32, Token),
) {
    if info != 0 && !flag_pred(info) {
        clear(info);
        apply(info, arg, character);
    }
}

/// 原典 0x006c6f10: 保持ポインタがあれば、解決→変換シームで置き換える。
pub fn replace_via_resolve(
    slot: &mut Token,
    resolve: &dyn Fn(Token) -> Token,
    convert: &dyn Fn(Token, i32, Token, Token, i32) -> Token,
    const_a: Token,
    const_b: Token,
) {
    if *slot != 0 {
        *slot = convert(resolve(*slot), 0, const_a, const_b, 0);
    }
}

/// 原典 0x006c6f40: 参照があれば解決して型変換シーム結果を保持し、無ければ 0。
pub fn refresh_reference(
    slot: &mut Token,
    resolve: &dyn Fn(u32) -> Token,
    cast: &dyn Fn(Token) -> Token,
) {
    *slot = if *slot != 0 { cast(resolve(*slot as u32)) } else { 0 };
}


#[cfg(test)]
mod tests {
    use crate::nw_b129_b::*;

    fn list3() -> NodeList {
        NodeList {
            nodes: vec![
                Node { next: Some(1), item: 10, value: 100 },
                Node { next: Some(2), item: 20, value: 200 },
                Node { next: None, item: 0, value: 0 },
            ],
            head: Some(0),
            cached: None,
        }
    }

    #[test]
    fn index_and_at() {
        let l = list3();
        let empty = |n: &Node| n.next.is_none() && n.value == 0;
        assert_eq!(l.index_of(Some(0), 200, &empty), 1);
        assert_eq!(l.index_of(Some(0), 999, &empty), 0);
        assert_eq!(l.at_index(Some(0), 0), 100);
        assert_eq!(l.at_index(Some(0), 1), 200);
        assert_eq!(l.at_index(Some(0), 5), 0);
    }

    #[test]
    fn total_size_sums() {
        let l = list3();
        let size = |_t: Token| 3u16;
        assert_eq!(l.total_size(Some(0), &size), 1 + 3 + 3 + 17);
    }

    #[test]
    fn cursor_ops() {
        let l = list3();
        let mut cur = Some(0);
        assert_eq!(NodeList::cursor_advance(&mut cur, &l.nodes), 1);
        assert_eq!(cur, Some(1));
        let mut cur2 = Some(0);
        assert_eq!(cursor_next_has_item(&mut cur2, &l.nodes), 1);
        let mut cur3 = Some(1);
        assert_eq!(cursor_next_has_item(&mut cur3, &l.nodes), 0);
    }

    #[test]
    fn scan_begin_skip() {
        let l = list3();
        let mut sc = ScanCursor { start: Some(0), current: None };
        assert_eq!(sc.begin(&l.nodes, false), 1);
        assert_eq!(sc.current, Some(0));
        let mut sc2 = ScanCursor { start: Some(0), current: None };
        assert_eq!(sc2.begin(&l.nodes, true), 1);
        assert_eq!(sc2.current, Some(1));
        let mut sc3 = ScanCursor { start: None, current: None };
        assert_eq!(sc3.begin(&l.nodes, true), 0);
    }

    #[test]
    fn seek_second() {
        let l = list3();
        let mut cur = None;
        assert_eq!(seek_from_second(Some(0), &l.nodes, 0, &mut cur), 1);
        assert_eq!(cur, Some(1));
    }
}
