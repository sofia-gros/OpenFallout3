//! 配列要素の消去・破棄・削除。

/// 配列要素（ポインタ相当と 2 つの小フィールド）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrayEntry {
    /// 要素ポインタ相当（識別子でモデル化）。
    pub ptr: Option<u32>,
    /// フィールド 0x04。
    pub field04: u16,
    /// フィールド 0x06。
    pub field06: u16,
}

/// 先頭から count 個の要素について、ポインタがあれば解放シームを呼び、
/// ポインタと両フィールドを 0 にする。
pub fn clear_array_entries(entries: &mut [ArrayEntry], mut dealloc: impl FnMut(u32)) {
    for e in entries.iter_mut() {
        if let Some(p) = e.ptr {
            dealloc(p);
        }
        e.ptr = None;
        e.field06 = 0;
        e.field04 = 0;
    }
}

/// 破棄対象の配列。
#[derive(Clone, Debug)]
pub struct OwnedArray {
    /// 要素列。
    pub entries: Vec<ArrayEntry>,
    /// 容量。
    pub capacity: usize,
    /// テーブル差し替え済みか。
    pub table_replaced: bool,
}

/// 配列破棄: テーブルを差し替え、データがあれば要素消去とデータ解放を行い
/// サイズと容量を 0 にし、フラグの bit0 が立っていれば self 解放シームを呼ぶ。常に self を返す想定の処理。
pub fn destroy_array(
    array: &mut OwnedArray,
    flags: u8,
    dealloc: impl FnMut(u32),
    free_data: impl FnOnce(),
    free_self: impl FnOnce(),
) {
    array.table_replaced = true;
    if !array.entries.is_empty() {
        clear_array_entries(&mut array.entries, dealloc);
        free_data();
        array.entries.clear();
        array.capacity = 0;
    }
    if flags & 1 != 0 {
        free_self();
    }
}

/// 容量つき配列（削除処理の対象）。
#[derive(Clone, Debug)]
pub struct FlexArray {
    /// 要素列（長さ = サイズ）。
    pub entries: Vec<ArrayEntry>,
    /// 容量。
    pub capacity: usize,
}

/// 要素を 1 つ削除する。縮小条件を満たせば新容量で作り直し、そうでなければ詰める。
/// 縮小条件: flag が真で容量 > 0x400 かつ size <= 容量 - 0x800、または
/// flag が偽で size <= 容量 / 4。
pub fn remove_at(array: &mut FlexArray, index: usize, flag: bool, dealloc: impl FnMut(u32)) {
    let cap = array.capacity;
    let size = array.entries.len();
    let shrink = if flag {
        cap > 0x400 && size <= cap - 0x800
    } else {
        size <= (cap >> 2)
    };
    if !shrink {
        clear_array_entries(&mut array.entries[index..index + 1], dealloc);
        array.entries.remove(index);
        return;
    }
    let newcap = if cap > 0x800 { cap - 0x400 } else { cap >> 1 };
    let mut data: Vec<ArrayEntry> = array.entries[..index].to_vec();
    clear_array_entries(&mut array.entries[index..index + 1], dealloc);
    data.extend_from_slice(&array.entries[index + 1..]);
    array.entries = data;
    array.capacity = newcap;
}
