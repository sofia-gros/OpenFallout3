//! ストリーム読み書きと転送の下書き群 (後半)。

/// シェル保存対象のデータ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShellData {
    /// 第 1 値。
    pub first: u32,
    /// 第 2 値。
    pub second: u32,
    /// 値 C8。
    pub value_c8: u32,
    /// 値 CC。
    pub value_cc: u32,
    /// 値 B4。
    pub value_b4: u32,
    /// 連結形状識別子。
    pub linked: Option<u32>,
    /// フラグバイト。
    pub flag: u8,
}
/// シェル保存: 基底シームの後、第 1 値・第 2 値・C8・CC・B4 を順に直列化し、
/// 形状保存シームを呼び、連結形状があればフラグを直列化する。
pub fn save_shell(data: &ShellData, base: &mut dyn FnMut(), serialize: &mut dyn FnMut(u32), save_shape: &mut dyn FnMut(Option<u32>)) {
    base();
    serialize(data.first);
    serialize(data.second);
    serialize(data.value_c8);
    serialize(data.value_cc);
    serialize(data.value_b4);
    save_shape(data.linked);
    if data.linked.is_some() {
        serialize(data.flag as u32);
    }
}

/// ユーザーデータ読み込み: 先頭ブロック読み込みシームの後、28・24・2c・30 の順に値を直列化処理し、終了シームを呼ぶ。
pub fn load_user_data(order: [u32; 4], first_block: &mut dyn FnMut(), serialize: &mut dyn FnMut(u32), finish: &mut dyn FnMut()) {
    first_block();
    for value in order {
        serialize(value);
    }
    finish();
}

/// エントリ転送: エントリのスロット 15 シームを呼び、次に全体シームを呼ぶ。
pub fn forward_entry(stream_tag: u32, entry_slot15: &mut dyn FnMut(u32), global: &mut dyn FnMut(u32)) {
    entry_slot15(stream_tag);
    global(stream_tag);
}

/// 等価判定対象 (オフセット 0x14 のフィールドで比較する)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EqualsTarget {
    /// 比較フィールド。
    pub field14: i32,
}
impl EqualsTarget {
    /// 基底等価シームが真の場合のみフィールド比較で結果を上書きし、結果を返す。
    pub fn equals(&self, other: &Self, base_equals: &mut dyn FnMut(&Self) -> bool) -> bool {
        let mut result = base_equals(other);
        if result {
            result = self.field14 == other.field14;
        }
        result
    }
}

/// 入れ子ノード (根→中間→葉)。
pub struct NestedLeaf {
    /// 葉への到達可否。
    pub present: bool,
}
/// 入れ子中間ノード。
pub struct NestedMid {
    /// 葉 (オフセット 0x08)。
    pub leaf: Option<NestedLeaf>,
}
/// 入れ子根ノード。
pub struct NestedRoot {
    /// 中間 (オフセット 0x18)。
    pub mid: Option<NestedMid>,
}
/// 入れ子転送: 根・中間・葉が全て存在する場合のみ葉のスロット 54 シームを呼び、
/// 全体シームは条件に関わらず最後に必ず呼ぶ。
pub fn forward_nested(root: Option<&NestedRoot>, value: i32, leaf_slot54: &mut dyn FnMut(i32), global: &mut dyn FnMut(i32)) {
    if let Some(root) = root {
        if let Some(mid) = &root.mid {
            if let Some(leaf) = &mid.leaf {
                if leaf.present {
                    leaf_slot54(value);
                }
            }
        }
    }
    global(value);
}

/// スロット 0 転送: 対象の先頭スロットシームへ引数をそのまま渡す。
pub fn forward_slot0(arg: i32, slot0: &mut dyn FnMut(i32)) { slot0(arg); }

/// 解決付き読み込み: 解決シームで対象を得て、中間シームを呼び、スロット 28 シームへ解決結果を渡す。
pub fn load_with_resolve(resolve: &mut dyn FnMut() -> u32, middle: &mut dyn FnMut(), slot28: &mut dyn FnMut(u32)) {
    let resolved = resolve();
    middle();
    slot28(resolved);
}

/// 通知エントリ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NotifyEntry {
    /// 受信者識別子。
    pub receiver: Option<u32>,
}
/// 通知コレクション。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotifyCollection {
    /// 要素数。
    pub count: u32,
    /// エントリ列。
    pub entries: Vec<Option<NotifyEntry>>,
}
/// 通知所有者。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotifyOwner {
    /// コレクション。
    pub collection: Option<NotifyCollection>,
}
impl NotifyOwner {
    /// コレクションがあればその要素数、無ければ 0 を反復回数とし、各回でコレクションを取り直し、
    /// 非空エントリの非空受信者へ通知シームを呼ぶ。最後に後処理シームを必ず呼ぶ。
    pub fn notify_all(&self, context: i32, notify: &mut dyn FnMut(u32, i32), after: &mut dyn FnMut(i32)) {
        let count = self.collection.as_ref().map(|c| c.count).unwrap_or(0);
        for index in 0..count {
            if let Some(collection) = &self.collection {
                if let Some(Some(entry)) = collection.entries.get(index as usize) {
                    if let Some(receiver) = entry.receiver {
                        notify(receiver, context);
                    }
                }
            }
        }
        after(context);
    }
}

/// アイテム詳細。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ItemDetails {
    /// フラグ値。
    pub flags: u32,
}
/// アイテムエントリ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ItemEntry {
    /// 詳細。
    pub details: Option<ItemDetails>,
}
/// アイテムコンテナ。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemContainer {
    /// 最終インデックス。
    pub last_index: u32,
    /// エントリ列。
    pub entries: Vec<Option<ItemEntry>>,
}
/// アイテムコレクション。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemCollection {
    /// コンテナ。
    pub container: Option<ItemContainer>,
    /// 既定フラグ。
    pub default_flags: u32,
}
impl ItemCollection {
    /// インデックスが最大値でなく、最終インデックス以下で、エントリと詳細が存在する場合は
    /// 詳細フラグの下位 5 ビットを返し、それ以外は既定フラグの下位 5 ビットを返す。
    pub fn item_flags(&self, index: u32) -> u32 {
        if index != u32::MAX {
            let last_index = self.container.as_ref().map(|c| c.last_index).unwrap_or(0);
            if index <= last_index {
                if let Some(container) = &self.container {
                    if let Some(Some(entry)) = container.entries.get(index as usize) {
                        if let Some(details) = &entry.details {
                            return details.flags & 0x1f;
                        }
                    }
                }
            }
        }
        self.default_flags & 0x1f
    }
}

/// 部分オブジェクト呼び出し: オフセット 0xb0 の部分対象へ (引数, オフセット 0x20 の自アドレス相当) を渡すシームを呼ぶ。
pub fn call_subobject(arg: i32, subobject: &mut dyn FnMut(i32, i32)) {
    subobject(arg, 0x20);
}

/// トレース記録バッファ (名前と時刻の組を容量まで記録する)。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceBuffer {
    /// 記録列。
    pub entries: Vec<(&'static str, u32)>,
    /// 記録容量 (件数)。
    pub capacity: usize,
}
impl TraceBuffer {
    /// 容量に空きがあれば (名前, 時刻) を 1 件追加する。
    pub fn record(&mut self, name: &'static str, timestamp: u32) {
        if self.entries.len() < self.capacity {
            self.entries.push((name, timestamp));
        }
    }
}
/// 接触トレース: 第 1 対象の問い合わせシームが非空を返した場合のみ、第 2 対象のシームを呼び、
/// 開始マーカーを記録し、中間処理シーム (引数 0x1a) を呼び、終了マーカーを記録する。
pub fn trace_contact_pair(query: &mut dyn FnMut() -> bool, second: &mut dyn FnMut(), buffer: &mut TraceBuffer, timestamp: &mut dyn FnMut() -> u32, middle: &mut dyn FnMut(i32)) {
    if query() {
        second();
        buffer.record("TtClrSurfVel", timestamp());
        middle(0x1a);
        buffer.record("Et", timestamp());
    }
}

/// パラメータ付き構築: 形状生成シームへ値を渡し、カウンタを 1 増やす。
pub fn construct_with_param(value: u32, counter: &mut u32, create_shape: &mut dyn FnMut(u32)) {
    create_shape(value);
    *counter += 1;
}

/// ハンドル転送: 対象のハンドルシームへ値を渡し、値をそのまま返す。
pub fn forward_handle(value: u32, handle: &mut dyn FnMut(u32)) -> u32 {
    handle(value);
    value
}

/// 状態リセット部品: 先行シームを呼び、リセットシームの結果を返す。
pub fn reset_state_part(before: &mut dyn FnMut(), reset: &mut dyn FnMut() -> u32) -> u32 {
    before();
    reset()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn shell_order() {
        let d = ShellData { first: 1, second: 2, value_c8: 3, value_cc: 4, value_b4: 5, linked: Some(9), flag: 6 };
        let log = std::cell::RefCell::new(Vec::new());
        save_shell(&d, &mut || log.borrow_mut().push(0), &mut |v| log.borrow_mut().push(v as i32), &mut |_| log.borrow_mut().push(99));
        assert_eq!(*log.borrow(), [0, 1, 2, 3, 4, 5, 99, 6]);
    }
    #[test] fn equals_short_circuit() {
        let a = EqualsTarget { field14: 3 };
        assert!(!a.equals(&EqualsTarget { field14: 3 }, &mut |_| false));
        assert!(a.equals(&EqualsTarget { field14: 3 }, &mut |_| true));
        assert!(!a.equals(&EqualsTarget { field14: 4 }, &mut |_| true));
    }
    #[test] fn nested_global_always() {
        let log = std::cell::RefCell::new(Vec::new());
        forward_nested(None, 7, &mut |v| log.borrow_mut().push(v), &mut |v| log.borrow_mut().push(100 + v));
        assert_eq!(*log.borrow(), [107]);
        let root = NestedRoot { mid: Some(NestedMid { leaf: Some(NestedLeaf { present: true }) }) };
        let log2 = std::cell::RefCell::new(Vec::new());
        forward_nested(Some(&root), 7, &mut |v| log2.borrow_mut().push(v), &mut |v| log2.borrow_mut().push(100 + v));
        assert_eq!(*log2.borrow(), [7, 107]);
    }
    #[test] fn notify_and_after() {
        let owner = NotifyOwner { collection: Some(NotifyCollection { count: 3, entries: vec![Some(NotifyEntry { receiver: Some(1) }), None, Some(NotifyEntry { receiver: None })] }) };
        let log = std::cell::RefCell::new(Vec::new());
        owner.notify_all(5, &mut |r, c| log.borrow_mut().push((r as i32, c)), &mut |c| log.borrow_mut().push((99, c)));
        assert_eq!(*log.borrow(), [(1, 5), (99, 5)]);
        let empty = NotifyOwner { collection: None };
        let log2 = std::cell::RefCell::new(Vec::new());
        empty.notify_all(5, &mut |r, c| log2.borrow_mut().push((r as i32, c)), &mut |c| log2.borrow_mut().push((99, c)));
        assert_eq!(*log2.borrow(), [(99, 5)]);
    }
    #[test] fn item_flags_paths() {
        let c = ItemCollection { container: Some(ItemContainer { last_index: 1, entries: vec![Some(ItemEntry { details: Some(ItemDetails { flags: 0xff }) }), None] }), default_flags: 0x60 };
        assert_eq!(c.item_flags(0), 0x1f);
        assert_eq!(c.item_flags(1), 0x00);
        assert_eq!(c.item_flags(9), 0x00);
        assert_eq!(c.item_flags(u32::MAX), 0x00);
    }
    #[test] fn trace_pair() {
        let mut buf = TraceBuffer { entries: Vec::new(), capacity: 4 };
        let mut tick = 10u32;
        trace_contact_pair(&mut || true, &mut || {}, &mut buf, &mut || { tick += 1; tick }, &mut |_| {});
        assert_eq!(buf.entries, [("TtClrSurfVel", 11), ("Et", 12)]);
        let mut buf2 = TraceBuffer { entries: Vec::new(), capacity: 4 };
        trace_contact_pair(&mut || false, &mut || {}, &mut buf2, &mut || 0, &mut |_| {});
        assert!(buf2.entries.is_empty());
    }
    #[test] fn misc_forwards() {
        let mut counter = 0u32;
        let mut seen = 0u32;
        construct_with_param(42, &mut counter, &mut |v| seen = v);
        assert_eq!((seen, counter), (42, 1));
        assert_eq!(forward_handle(7, &mut |_| {}), 7);
        assert_eq!(reset_state_part(&mut || {}, &mut || 55), 55);
        let mut got = (0, 0);
        call_subobject(3, &mut |a, b| got = (a, b));
        assert_eq!(got, (3, 0x20));
    }
}
