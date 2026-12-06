//! インデックス・リスト・ペア探索の下書き（純粋計算の中核）。

#[derive(Debug, Clone, PartialEq)]
pub struct LinkedNode {
    pub field04: usize,
    pub next: Option<usize>,
}

/// 順序: 第1リストを末尾まで辿り末尾を記録し先頭の補助値を記録、次に第2リストも同様、最後に有効フラグを立てる。
pub fn set_lists(
    first: &[LinkedNode],
    second: &[LinkedNode],
    holder: &mut ListHolder,
) {
    let mut tail = 0usize;
    while let Some(n) = first[tail].next {
        tail = n;
    }
    holder.tail_first = tail;
    holder.head_field_first = first[0].field04;
    let mut tail2 = 0usize;
    while let Some(n) = second[tail2].next {
        tail2 = n;
    }
    holder.tail_second = tail2;
    holder.head_field_second = second[0].field04;
    holder.valid_flag = 1;
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct ListHolder {
    pub tail_first: usize,
    pub head_field_first: usize,
    pub tail_second: usize,
    pub head_field_second: usize,
    pub valid_flag: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReplaceList {
    pub head: i32,
    pub cached: Option<usize>,
    pub entries: Vec<ReplaceEntry>,
}

/// 置換リストの要素。
#[derive(Debug, Clone, PartialEq)]
pub struct ReplaceEntry {
    /// 書込み先スロット（識別子保持部）。
    pub link_slot: i32,
    /// 16ビット値。
    pub value: u16,
    /// 次要素識別子。
    pub next: i32,
    /// 自身の識別子。
    pub id: i32,
}

/// キャッシュ要素へ新要素と値を書く補助。
fn write_cached(list: &mut ReplaceList, new_entry: i32, value: u16) {
    if let Some(c) = list.cached {
        list.entries[c].link_slot = new_entry;
        list.entries[c].value = value;
    }
}

/// リスト内の旧要素を新要素へ置換する。
/// 先頭が0ならキャッシュだけ書いて終了。先頭が旧要素なら先頭を替えキャッシュも書く。
/// それ以外は次リンクを辿り、旧要素の直前要素のリンクと値を書き換える。
pub fn replace_entry(list: &mut ReplaceList, old: i32, new_entry: i32, value: u16) {
    let head = list.head;
    if head == 0 {
        write_cached(list, new_entry, value);
        return;
    }
    if head == old {
        list.head = new_entry;
        write_cached(list, new_entry, value);
        return;
    }
    // head要素から辿る: 現在要素の次が旧要素になるまで進む
    let mut cur_id = head;
    loop {
        let idx = list.entries.iter().position(|e| e.id == cur_id).unwrap();
        let nxt = list.entries[idx].next;
        if nxt == old {
            list.entries[idx].next = new_entry;
            list.entries[idx].value = value;
            return;
        }
        cur_id = nxt;
    }
}

/// ペアノード（2本リンクのXORで相手を表すエントリ群）。
#[derive(Debug, Clone, PartialEq)]
pub struct PairNode {
    /// エントリ数。
    pub entries: Vec<PairEntry>,
    /// 自身のアドレス代用識別子。
    pub self_id: usize,
}

/// ペアエントリ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PairEntry {
    /// リンク0。
    pub link0: usize,
    /// リンク1。
    pub link1: usize,
    /// 衝突エージェントへの参照値。
    pub agent: usize,
}

/// 二つのノード間で共有されるエントリのエージェント値を探す。
/// A,Bの順に各エントリを走査し、link1^link0^自身 が相手と一致したらそのエージェントを返す。無ければ0。
pub fn find_shared_entry_value(a: &PairNode, b: &PairNode) -> usize {
    let pair = [a, b];
    for i in 0..2 {
        let itself = pair[i];
        let other = pair[1 - i];
        for e in &itself.entries {
            if (e.link1 ^ e.link0 ^ itself.self_id) == other.self_id {
                return e.agent;
            }
        }
    }
    0
}

/// 型番号付きノード（0x17以上で継続）。
#[derive(Debug, Clone, PartialEq)]
pub struct TypedNode {
    /// 型番号。
    pub kind: u32,
    /// 次ノードインデックス。
    pub next: Option<usize>,
}

/// 型が0x17未満になる直前のノードを探す。
/// 開始ノードが無ければNone。次の型が0x17未満なら開始を返す。以後は次へ進みながら同条件で止まる。
pub fn find_last_high_typed(nodes: &[TypedNode], start: Option<usize>) -> Option<usize> {
    let mut p = start?;
    let mut n = nodes[p].next?;
    if nodes[n].kind < 0x17 {
        return Some(p);
    }
    loop {
        p = n;
        n = nodes[p].next?;
        if nodes[n].kind < 0x17 {
            break;
        }
    }
    Some(p)
}

/// インデックス配列を構築し全要素を-1で初期化する。
pub fn build_index_array(indices: &mut [i32]) {
    for v in indices.iter_mut() {
        *v = -1;
    }
}

/// Union-Find（親配列。根では負のサイズを保持する慣例）。
#[derive(Debug, Clone, PartialEq)]
pub struct UnionFind {
    /// 親配列（根は負値＝要素数）。
    pub parent: Vec<i32>,
}

impl UnionFind {
    /// 指定ノードの根を探す（シーム: 原典は内部探索関数を呼ぶ。本下書きは親を辿る標準形で中核を着地）。
    pub fn find_root(&self, mut x: i32) -> i32 {
        while self.parent[x as usize] >= 0 {
            x = self.parent[x as usize];
        }
        x
    }
    /// 二つのノードを統合する。先に大小を揃え、根が異なれば小さい根側へ大きい根をぶら下げサイズを加算する分岐と、その逆分岐を原典順序で実行する。
    pub fn union_nodes(&mut self, mut a: i32, mut b: i32) {
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        let root_a = self.find_root(a);
        let root_b = self.find_root(b);
        if root_a != root_b {
            let size_a = self.parent[root_a as usize];
            if root_a < root_b {
                self.parent[root_a as usize] += self.parent[root_b as usize];
                self.parent[root_b as usize] = root_a;
            } else {
                self.parent[root_b as usize] += size_a;
                self.parent[root_a as usize] = root_b;
            }
        }
    }
}

/// 連結インデックスの平坦化: 非負要素について参照先が非負の間は辿って置き換える。
pub fn flatten_linked_indices(values: &mut [i32]) {
    let mut current = 0usize;
    while current != values.len() {
        if values[current] >= 0 {
            while values[values[current] as usize] >= 0 {
                let idx = values[current] as usize;
                values[current] = values[idx];
            }
        }
        current += 1;
    }
}

/// インデックス再配置の出力バッファ（シーム: 容量不足時の拡張は呼び出し側）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct IndexOutput {
    /// 出力データ。
    pub data: Vec<i32>,
}

/// インデックスを再配置する。先に平坦化し、負値は符号を反転して出力へ追加し連番を書き戻し、非負値は参照先の値で置き換える。
pub fn remap_indices(entries: &mut [i32], output: &mut IndexOutput) {
    flatten_linked_indices(entries);
    let mut next_index: i32 = 0;
    for i in 0..entries.len() {
        let value = entries[i];
        if value < 0 {
            let v = -value;
            output.data.push(v);
            entries[i] = next_index;
            next_index += 1;
        } else {
            entries[i] = entries[value as usize];
        }
    }
}

/// 最大要素を先頭へ移動する対象。
#[derive(Debug, Clone, PartialEq)]
pub struct LargestTarget {
    /// 参照インデックス群。
    pub indices: Vec<i32>,
}

/// 最大要素を先頭と入れ替え、参照インデックスへ写像（先頭⇔最大位置）を適用する。最大が先頭なら0を返し何もしない。
/// シーム: 一時写像領域の確保/解放は原典ではスレッド局所アロケータ。本下書きはヒープVecで中核計算を着地。
pub fn move_largest_to_first(target: &mut LargestTarget, values: &mut [i32]) -> usize {
    let mut largest = 0usize;
    let size = values.len();
    let mut max = values[0];
    for i in 1..size {
        if values[i] > max {
            max = values[i];
            largest = i;
        }
    }
    if largest == 0 {
        return 0;
    }
    let mut mapping: Vec<i32> = (0..size as i32).collect();
    mapping[0] = largest as i32;
    mapping[largest] = 0;
    values.swap(0, largest);
    for r in target.indices.iter_mut() {
        *r = mapping[*r as usize];
    }
    largest
}

/// 3要素のキー表からキーを削除する（一致したら0xffffにして即終了）。
pub fn remove_key_from_table(table: &mut [u16; 3], key: u16) {
    for i in 0..3 {
        if table[i] == key {
            table[i] = 0xffff;
            return;
        }
    }
}

/// 3要素スロット配列の空き（0xffff）へ値を挿入する（空きが無ければ何もしない）。
pub fn insert_into_slot_array(slots: &mut [u16; 3], value: u16) {
    for i in 0..3 {
        if slots[i] == 0xffff {
            slots[i] = value;
            return;
        }
    }
}

/// キー付きエントリ表。
#[derive(Debug, Clone, PartialEq)]
pub struct KeyEntry {
    pub key: u16,
}

/// キーでエントリを削除する表（シーム: 実際の削除処理は表側の除去関数）。
#[derive(Debug, Clone, PartialEq)]
pub struct KeyTable {
    /// エントリ群（先頭2バイトが件数という原典レイアウトは、ここでは件数＝要素数で表現）。
    pub entries: Vec<KeyEntry>,
    /// 参照カウント保持側。
    pub ref_count: i32,
}

/// キー一致エントリを削除し参照カウントを減らす。戻り値の分岐（削除時は保持側、走査完了時は走査数、空時は0）を数値コードで返すシーム付き中核。
/// 戻り値: (コード, 値) コード0=削除し保持側を返す, 1=走査完了で走査数を返す, 2=空で0を返す。
pub fn remove_entry_by_key(table: &mut KeyTable, key: u16) -> (u8, usize) {
    let count = table.entries.len();
    if count > 0 {
        let mut i = 0usize;
        loop {
            if table.entries[i].key == key {
                table.entries.remove(i);
                table.ref_count -= 1;
                return (0, 0);
            }
            i += 1;
            if i >= count {
                break;
            }
        }
        return (1, i);
    }
    (2, 0)
}

/// 主張したエントリへ値を書く版（値引数付き）。
pub fn find_or_claim_entry_with_value(entries: &mut [KeyEntry], value: u16) -> usize {
    let mut i = 0usize;
    let n = entries.len();
    if n > 0 {
        loop {
            if entries[i].key == 0xffff {
                entries[i].key = value;
                break;
            }
            i += 1;
            if i >= n {
                break;
            }
        }
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn remove_and_insert_key() {
        let mut t = [1u16, 2, 3];
        remove_key_from_table(&mut t, 2);
        assert_eq!(t, [1, 0xffff, 3]);
        insert_into_slot_array(&mut t, 9);
        assert_eq!(t, [1, 9, 3]);
    }
    #[test]
    fn union_find_merges() {
        let mut uf = UnionFind { parent: vec![-1, -1, -1] };
        uf.union_nodes(2, 0);
        // a>bで交換後 root_a=0,root_b=2, root_a<root_bなので parent[0]+=-1 => -2, parent[2]=0
        assert_eq!(uf.parent, vec![-2, -1, 0]);
    }
    #[test]
    fn flatten_and_remap() {
        let mut v = vec![1, 2, -5];
        flatten_linked_indices(&mut v);
        assert_eq!(v, vec![2, 2, -5]);
        let mut e = vec![-3, -4];
        let mut out = IndexOutput::default();
        remap_indices(&mut e, &mut out);
        assert_eq!(out.data, vec![3, 4]);
        assert_eq!(e, vec![0, 1]);
    }
    #[test]
    fn move_largest() {
        let mut t = LargestTarget { indices: vec![0, 1, 2] };
        let mut v = vec![1, 9, 3];
        assert_eq!(move_largest_to_first(&mut t, &mut v), 1);
        assert_eq!(v, vec![9, 1, 3]);
        assert_eq!(t.indices, vec![1, 0, 2]);
    }
    #[test]
    fn shared_entry() {
        let a = PairNode { self_id: 0x10, entries: vec![PairEntry { link0: 1, link1: 0x10 ^ 0x20 ^ 1, agent: 77 }] };
        let b = PairNode { self_id: 0x20, entries: vec![] };
        assert_eq!(find_shared_entry_value(&a, &b), 77);
        assert_eq!(find_shared_entry_value(&b, &a), 77);
    }
    #[test]
    fn claim_entry() {
        let mut e = vec![KeyEntry { key: 5 }, KeyEntry { key: 0xffff }];
        assert_eq!(find_or_claim_entry_with_value(&mut e, 42), 1);
        assert_eq!(e[1].key, 42);
    }
}
