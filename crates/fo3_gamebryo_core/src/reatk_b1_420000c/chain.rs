//! 先頭ノード埋め込み型単方向リストの共通モデル。
//!
//! 原典の各リストは「先頭ノードが所有者に埋め込まれ、各ノードが item と next を持つ」
//! 形をしている。ここではノード列を item の並び（`items`）で表す:
//! - `items[0]` が先頭ノードの item、以降が next チェーンの各ノードの item。
//! - 空リストは `items == [0]`（item が null の先頭ノードのみ）。
//! - item の値 0 は null ポインタを表す。実データへの参照はアリーナの添字+1 で表す。

/// 先頭埋め込みリスト。
#[derive(Clone, Debug, PartialEq)]
pub struct Chain {
    /// ノード順の item 列。常に要素数 1 以上。
    pub items: Vec<u32>,
}

impl Chain {
    /// 空リスト（item が null の先頭ノードのみ）。
    pub fn new() -> Self {
        Chain { items: vec![0] }
    }

    /// item 列から直接作る（テスト・復元用）。
    pub fn from_items(items: Vec<u32>) -> Self {
        assert!(!items.is_empty());
        Chain { items }
    }

    /// 添字 `idx` のノードが「末尾かつ item が null」か。
    pub fn is_terminal_empty(&self, idx: usize) -> bool {
        idx + 1 == self.items.len() && self.items[idx] == 0
    }

    /// 非 null item の個数（原典 Count のトレース: 全ノードを走査し item 非 null を数える）。
    pub fn count_non_null(&self) -> i32 {
        let mut count = 0i32;
        for &item in &self.items {
            if item != 0 {
                count += 1;
            }
        }
        count
    }
}

impl Default for Chain {
    fn default() -> Self {
        Self::new()
    }
}

/// 先頭への挿入（原典の head-swap 型 Prepend / リスト挿入のトレース）。
///
/// - 先頭 item が非 null: 旧先頭 item を持つ新ノードを 2 番目へ挿し、先頭 item を `value` にする。
/// - 先頭 item が null: 先頭 item を `value` にするだけ。
pub fn chain_prepend(chain: &mut Chain, value: u32) {
    if chain.items[0] != 0 {
        let old_head = chain.items[0];
        chain.items.insert(1, old_head);
    }
    chain.items[0] = value;
}

/// 先頭への追加（原典 AddHead のトレース: `value` が null なら何もしない）。
pub fn chain_add_head(chain: &mut Chain, value: u32) {
    if value == 0 {
        return;
    }
    chain_prepend(chain, value);
}

/// キーでエントリを引く共通トレース（原典のキー検索ヘルパー）。
///
/// 先頭から走査し、末尾の空ノードで打ち切る。各ノードで item を読み、次へ進んでから
/// キーを比較する（読み取り→前進→比較の順序まで原典どおり）。
/// 戻り値はアリーナ添字（0 始まり）。見つからなければ None。
pub fn chain_find_by_key<K: Copy + PartialEq>(
    chain: &Chain,
    keys: impl Fn(u32) -> K,
    key: K,
) -> Option<u32> {
    let mut idx = 0usize;
    loop {
        if chain.is_terminal_empty(idx) {
            break;
        }
        let value = chain.items[idx];
        idx += 1;
        if keys(value) == key {
            return Some(value);
        }
        if idx >= chain.items.len() {
            break;
        }
    }
    None
}
