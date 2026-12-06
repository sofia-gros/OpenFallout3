//! B037 下書き: 狭域フェーズのエージェントエントリ管理群。
//!
//! スロットコールバックのディスパッチ、リンクエントリ検索、レコード走査、
//! ノードペア値の参照、プール末尾エントリの取り出し、エントリ破棄、
//! トラック追加、スタック排出を扱う。アロケータや破棄関数はシーム。

/// スロットコールバックの対象オブジェクト。
#[derive(Debug, Clone, PartialEq)]
pub struct SlotObject {
    /// オブジェクト種別（2/6 はデータ A、4 はデータ B を渡す）。
    pub kind: i32,
    /// コールバックテーブル内のスロット番号。
    pub slot: usize,
    /// +0x18 の前回値（種別 4 で比較される）。
    pub previous: f32,
    /// +0x20 のデータ A。
    pub data_a: [u8; 16],
    /// +0x30 のデータ B。
    pub data_b: [u8; 16],
}

/// スロットコールバック: テーブルの `slot` 番目の関数（無ければ何もしない）。
pub type SlotCallback = fn(&mut SlotObject, which: u8, x: f32, y: f32);

/// ディスパッチ: 種別 2/6 は data_a、種別 4 は previous を更新して data_b を渡す。
/// 種別 4 で前回値と x が異なる場合、previous には呼び出し側が与える
/// 不一致時定数（共有定数シーム）が入る。
pub fn dispatch_slot_callback(
    obj: &mut SlotObject,
    table: &[Option<SlotCallback>],
    x: f32,
    y: f32,
    mismatch_value: f32,
) {
    match obj.kind {
        2 | 6 => {
            if let Some(Some(f)) = table.get(obj.slot) {
                f(obj, 0, x, y);
            }
        }
        4 => {
            if obj.previous == x {
                obj.previous = y;
            } else {
                obj.previous = mismatch_value;
            }
            if let Some(Some(f)) = table.get(obj.slot) {
                f(obj, 1, x, y);
            }
        }
        _ => {}
    }
}

/// リンクエントリ 1 件。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkEntry {
    /// キーとなる相手ノードの識別子。
    pub key: usize,
    /// 紐づく整数データ。
    pub value: usize,
}

/// リンクノード（エントリ配列を持つ）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkNode {
    /// エントリ配列。
    pub entries: Vec<LinkEntry>,
}

/// 小さい方のノードのエントリから相手をキーとして検索し値を返す。
pub fn find_entry_value(first: &LinkNode, second: &LinkNode) -> Option<usize> {
    let (smaller, other) = if (first.entries.len() as i32) <= (second.entries.len() as i32) {
        (first, second)
    } else {
        (second, first)
    };
    let other_id = other as *const LinkNode as usize;
    for entry in &smaller.entries {
        if entry.key == other_id {
            return Some(entry.value);
        }
    }
    None
}

/// レコード列の走査: 各レコード先頭から `record[3]` バイトずつ進む。
/// 最終レコードの上限は base + 先頭位置、それ以外は +0x200。
/// 戻り値は各レコードで消費したバイト数。
pub fn walk_records(base_offset: usize, records: &[&[u8]]) -> Vec<usize> {
    let count = records.len();
    let mut consumed = Vec::with_capacity(count);
    for (i, record) in records.iter().enumerate() {
        // 最終レコードの上限は base + 先頭位置（ここではレコード長で近似）、
        // それ以外は開始位置 + 0x200
        let limit = if i == count - 1 { base_offset } else { 0x200 };
        let mut pos = 0usize;
        while pos < limit && pos + 3 < record.len() {
            let step = record[pos + 3] as usize;
            if step == 0 {
                break;
            }
            pos += step;
        }
        consumed.push(pos);
    }
    consumed
}

/// ノードペア値の参照結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodePairValue {
    /// 採用された値（条件成立時は入れ替えインデックスで再参照）。
    pub value: i32,
    /// 検証フラグ。
    pub ok: i32,
}

/// ノードペア値を参照する。
/// `wide` のときテーブル基底は +0x12b0、そうでなければ +0xeb0。
/// 値が 1 の場合は別経路で検証フラグを求める。
pub fn node_pair_value(base: &[u8], wide: bool, index_a: i32, index_b: i32) -> NodePairValue {
    let index = (index_a * 32 + index_b) as usize;
    let table_base = if wide { 0x12b0 } else { 0xeb0 };
    let value = base[table_base + index] as i32;
    let mut ok = (read_i32(base, 0x16f0 + value as usize * 80) == 2) as i32;
    if value == 1 {
        let n_q = base[((index_a + 13) * 32 + index_b) as usize] as usize;
        let n_r = (n_q + 0x7c) * 5;
        ok = (base[n_r * 4] != 0) as i32;
    }
    let mut result = value;
    if ok != 0 {
        let swapped = (index_b * 32 + index_a) as usize;
        result = base[table_base + swapped] as i32;
    }
    NodePairValue { value: result, ok }
}

fn read_i32(base: &[u8], offset: usize) -> i32 {
    i32::from_le_bytes(base[offset..offset + 4].try_into().unwrap())
}

/// プールエントリ（0x80 バイト単位）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PoolEntry {
    /// 所有者 A 側スロット番号。
    pub index_a: u16,
    /// 所有者 B 側スロット番号。
    pub index_b: u16,
    /// 所有者 A の識別子。
    pub owner_a: usize,
    /// 所有者 B の識別子。
    pub owner_b: usize,
}

/// 次の 2 の累乗容量（hk 配列の成長規則: n+3 のビット丸め + 1）。
pub fn next_capacity_for(size: u32) -> i32 {
    let mut n = size + 3;
    n |= n >> 16;
    n |= n >> 8;
    n |= n >> 4;
    n |= n >> 2;
    n |= n >> 1;
    (n + 1) as i32
}

/// 衝突エントリ配列の破棄時縮小容量計算（要素数 + 4 - 1 を丸める）。
pub fn shrunk_capacity(element_count: u32) -> i32 {
    let mut n = element_count + 4 - 1;
    n |= n >> 16;
    n |= n >> 8;
    n |= n >> 4;
    n |= n >> 2;
    n |= n >> 1;
    (n + 1) as i32
}

/// エントリ配列からの削除（末尾要素で穴を埋める）と、移動した
/// エントリの逆参照インデックス更新先を返す。
pub fn remove_entry_swap<T: Clone>(data: &mut Vec<T>, index: usize) -> T {
    let removed = data[index].clone();
    let last = data.pop().unwrap();
    if index < data.len() {
        data[index] = last;
    }
    removed
}

/// スタック排出: 件数が 0 でない間、先頭から数えた末尾要素を破棄シームへ渡す。
/// 破棄側が件数を減らす前提（原典の再帰的破棄）。
pub fn drain_item_stack(
    count: &mut usize,
    items: &[i32],
    base: usize,
    mut destroy: impl FnMut(usize),
) {
    while *count != 0 {
        let index = *count;
        let item_value = items[index - 1];
        destroy((item_value as usize).wrapping_add(base).wrapping_sub(0x80));
        // シーム側で件数が減らない場合は無限ループ回避のため自前でも減らす
        *count -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_entry_smaller_side() {
        let a = LinkNode { entries: vec![LinkEntry { key: 0, value: 0 }] };
        let a_id = &a as *const LinkNode as usize;
        let small = LinkNode { entries: vec![LinkEntry { key: a_id, value: 42 }] };
        // 件数が同数なら第 1 引数側が小さい方として検索される
        assert_eq!(find_entry_value(&small, &a), Some(42));
        let no_key = LinkNode { entries: vec![LinkEntry { key: 12345, value: 9 }] };
        assert_eq!(find_entry_value(&no_key, &a), None);
    }

    #[test]
    fn capacity_rounding() {
        assert_eq!(next_capacity_for(0), 4);
        assert_eq!(next_capacity_for(5), 16);
        assert_eq!(next_capacity_for(13), 32);
        assert_eq!(shrunk_capacity(1), 8);
    }

    #[test]
    fn node_pair_basic() {
        let mut base = vec![0u8; 0x4000];
        base[0xeb0 + 3] = 7;
        base[0xeb0 + 3 * 32] = 0; // swapped index = b*32+a; a=0,b=3 -> 96
        base[0xeb0 + 96] = 11;
        // value=7 at 0x16f0+7*80 holds 0 -> ok=0
        let r = node_pair_value(&base, false, 0, 3);
        assert_eq!(r, NodePairValue { value: 7, ok: 0 });
        base[0x16f0 + 7 * 80..0x16f0 + 7 * 80 + 4].copy_from_slice(&2i32.to_le_bytes());
        let r = node_pair_value(&base, false, 0, 3);
        assert_eq!(r, NodePairValue { value: 11, ok: 1 });
    }

    #[test]
    fn dispatch_type4_updates_previous() {
        let mut obj = SlotObject { kind: 4, slot: 0, previous: 1.0, data_a: [0; 16], data_b: [0; 16] };
        dispatch_slot_callback(&mut obj, &[None], 1.0, 2.0, -99.0);
        assert_eq!(obj.previous, 2.0);
        dispatch_slot_callback(&mut obj, &[None], 5.0, 2.0, -99.0);
        assert_eq!(obj.previous, -99.0);
    }

    #[test]
    fn drain_stack_order() {
        let mut seen = vec![];
        let mut count = 2usize;
        drain_item_stack(&mut count, &[0x100, 0x180], 0x1000, |v| seen.push(v));
        assert_eq!(seen, vec![0x180 + 0x1000 - 0x80, 0x100 + 0x1000 - 0x80]);
        assert_eq!(count, 0);
    }
}
