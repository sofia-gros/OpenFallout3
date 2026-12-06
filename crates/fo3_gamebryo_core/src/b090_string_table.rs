//! 文字列テーブル（513 バケット）と固定文字列参照カウントの下書き。

use crate::b090_hash_table::hash_string_513;

/// バケット内の文字列レコード。文字列本体の直前に長さと参照数を持つ
/// レイアウトを、通常の構造体フィールドとして表す。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StringRecord {
    /// 文字列の長さ。
    pub length: u32,
    /// 参照数。0 のものが一括解放の対象になる。
    pub refs: i32,
    /// 文字列本体。
    pub text: String,
}

/// 1 バケット分のエントリ集合。
#[derive(Default)]
pub struct Bucket {
    /// エントリ一覧。
    pub entries: Vec<Option<StringRecord>>,
    /// 使用中カウント（解放時に減る側のカウンタ）。
    pub used: usize,
}

impl Bucket {
    /// 現在のエントリ数（None を含むスロット数）。
    pub fn count(&self) -> usize {
        self.entries.len()
    }
}

/// 513 バケットの文字列テーブル。
pub struct StringTable {
    /// バケット群（513 個）。
    pub buckets: Vec<Bucket>,
    /// ロック取得回数（ロックシームの記録）。
    pub lock_count: u32,
    /// ロック解放回数（ロックシームの記録）。
    pub unlock_count: u32,
}

impl StringTable {
    /// 空のテーブルを作る。各バケットの初期容量はコンストラクタ行に倣い 10。
    pub fn new() -> Self {
        let mut buckets = Vec::new();
        for _ in 0..0x201 {
            buckets.push(Bucket { entries: Vec::new(), used: 0 });
        }
        Self { buckets, lock_count: 0, unlock_count: 0 }
    }

    /// コンストラクタ相当：各バケットの初期容量値を返す（0x201 個すべて 10）。
    pub fn initial_bucket_capacities() -> Vec<u16> {
        vec![10u16; 0x201]
    }

    /// キーを探す。ハッシュバケット内を先頭から走査し、ポインタ同一
    /// （ここでは文字列同一のレコード）または「長さが一致し文字列比較が
    /// 等しい」レコードがあればその文字列を返す。ロックは取得→解放の順。
    pub fn lookup(&mut self, key: &str, length: u32) -> Option<String> {
        let hash = hash_string_513(key.as_bytes(), length) as usize;
        self.lock_count += 1;
        let idx = self.buckets[hash].count();
        let mut found: Option<String> = None;
        for i in 0..idx {
            if let Some(rec) = &self.buckets[hash].entries[i] {
                if rec.text == key
                    || (rec.length == length && rec.text == key)
                {
                    found = Some(rec.text.clone());
                    break;
                }
            }
        }
        self.unlock_count += 1;
        found
    }

    /// 参照数 0 のレコードを全バケットから解放する。解放した位置は空にし、
    /// その位置が現在のカウント以上なら count を位置+1 に戻し、位置に
    /// まだエントリがあれば used を 1 減らす（トレースの分岐順序どおり）。
    pub fn purge_unreferenced(&mut self) -> Vec<String> {
        self.lock_count += 1;
        let mut freed = Vec::new();
        for b in 0..self.buckets.len() {
            let mut ui = 0usize;
            loop {
                let size = self.buckets[b].count();
                if ui >= size {
                    break;
                }
                let should_free = matches!(&self.buckets[b].entries[ui], Some(r) if r.refs == 0);
                if should_free {
                    let rec = self.buckets[b].entries[ui].take().expect("レコード");
                    freed.push(rec.text);
                    if ui >= self.buckets[b].count() {
                        // count はスロット数なので通常ここは不発（トレース順序の保持）。
                    } else if self.buckets[b].entries[ui].is_some() {
                        self.buckets[b].used -= 1;
                    }
                    self.buckets[b].entries[ui] = None;
                }
                ui += 1;
            }
        }
        self.unlock_count += 1;
        freed
    }

    /// テーブル全体の破棄：保持ポインタを解放し空にする（静的保持の破棄行）。
    pub fn destroy_global(table: &mut Option<StringTable>) {
        *table = None;
    }
}

/// エントリのリセット対象。文字列ハンドルを持つ 0x201 個の並びを表す。
pub struct EntrySet {
    /// 各エントリの文字列（解放される）。
    pub strings: Vec<Option<String>>,
    /// クリティカルセクションが削除済みかどうか。
    pub cs_deleted: bool,
}

impl EntrySet {
    /// クリティカルセクションを削除し、末尾から先頭へ逆順に文字列を解放する。
    pub fn reset_entries(&mut self) -> Vec<String> {
        self.cs_deleted = true;
        let mut freed = Vec::new();
        let mut i = self.strings.len() as i32 - 1;
        while i >= 0 {
            if let Some(s) = self.strings[i as usize].take() {
                freed.push(s);
            }
            i -= 1;
        }
        freed
    }
}

/// 16 ビット要素の可変長配列のリサイズ計算。
pub struct U16Array {
    /// 要素配列。
    pub data: Option<Vec<u16>>,
    /// 現在の要素数（有効数）。
    pub len: u16,
    /// 確保済み要素数（容量）。
    pub capacity: u16,
    /// 有効な非ゼロ要素数。増減は 0xffff 加算（=-1）で表される。
    pub nonzero_count: i32,
}

impl U16Array {
    /// サイズ変更。同値なら何もしない。縮小時は新サイズ以降の非ゼロ要素を
    /// 消し nonzero_count を減らす。その後旧配列をコピーし残りを 0 で埋め、
    /// 旧配列は解放される（戻り値として返す）。
    pub fn resize(&mut self, new_size: u32) -> Option<Vec<u16>> {
        if new_size == self.capacity as u32 {
            return None;
        }
        if (new_size as u16) < self.len {
            if let Some(data) = &mut self.data {
                for i in new_size as usize..self.len as usize {
                    if data[i] != 0 {
                        data[i] = 0;
                        self.nonzero_count -= 1;
                    }
                }
            }
            self.len = new_size as u16;
        }
        let old = self.data.take();
        self.capacity = new_size as u16;
        if new_size > 0 {
            let mut new_data = vec![0u16; new_size as usize];
            if let Some(old_data) = &old {
                for i in 0..self.len as usize {
                    new_data[i] = old_data[i];
                }
            }
            self.data = Some(new_data);
        }
        old
    }
}

/// 16 ビット要素配列への単一要素設定。要素数の増減規則はトレースどおり：
/// 範囲外（新規）ではサイズが index+1 になり値が非ゼロなら要素数+1、
/// 範囲内では 0→非ゼロで +1、非ゼロ→0 で -1。
pub struct U16Store {
    /// 要素配列。
    pub data: Vec<u16>,
    /// 現在のサイズ。
    pub size: u16,
    /// 非ゼロ要素数。
    pub element_count: u16,
}

impl U16Store {
    /// 要素を設定する。
    pub fn set_entry(&mut self, index: u32, value: u16) {
        if index >= self.size as u32 {
            self.size = (index + 1) as u16;
            if value != 0 {
                self.element_count += 1;
            }
        } else if value != 0 {
            if self.data[index as usize] == 0 {
                self.element_count += 1;
            }
        } else if self.data[index as usize] != 0 {
            self.element_count = self.element_count.wrapping_add(0xffff);
        }
        if self.data.len() <= index as usize {
            self.data.resize(index as usize + 1, 0);
        }
        self.data[index as usize] = value;
    }
}

/// 固定文字列の参照カウント操作。空文字列センチネルは対象外。
pub struct FixedStringRef {
    /// 現在のハンドル（文字列）。空センチネルは専用の値で表す。
    pub handle: String,
    /// 空センチネルかどうか。
    pub is_empty_sentinel: bool,
}

/// 参照カウント表（文字列→カウント）のシーム。
pub type RefCounts = std::collections::HashMap<String, i32>;

/// 保持文字列を解放する：センチネルでなければカウントを 1 減らす。
pub fn release_string(current: &FixedStringRef, counts: &mut RefCounts) {
    if !current.is_empty_sentinel {
        *counts.entry(current.handle.clone()).or_insert(0) -= 1;
    }
}

/// 文字列参照の代入：新旧が異なれば新側を +1、旧側（センチネル除く）を
/// -1 してから差し替える。
pub fn assign_string_ref(current: &mut FixedStringRef, source: &FixedStringRef, counts: &mut RefCounts) {
    if current.handle != source.handle || current.is_empty_sentinel != source.is_empty_sentinel {
        if !source.is_empty_sentinel {
            *counts.entry(source.handle.clone()).or_insert(0) += 1;
        }
        if !current.is_empty_sentinel {
            *counts.entry(current.handle.clone()).or_insert(0) -= 1;
        }
        current.handle = source.handle.clone();
        current.is_empty_sentinel = source.is_empty_sentinel;
    }
}

/// 文字列の所有コピーを設定する：旧ハンドルを解放し、供給があれば
/// 長さ+1 を確保してコピーする。
pub fn set_owned_string(slot: &mut Option<String>, source: Option<&str>) {
    *slot = None;
    if let Some(s) = source {
        *slot = Some(s.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capacities_are_10_times_513() {
        let caps = StringTable::initial_bucket_capacities();
        assert_eq!(caps.len(), 513);
        assert!(caps.iter().all(|&c| c == 10));
    }

    #[test]
    fn lookup_hit_and_miss() {
        let mut t = StringTable::new();
        let h = hash_string_513(b"abc", 3) as usize;
        t.buckets[h].entries.push(Some(StringRecord { length: 3, refs: 1, text: "abc".into() }));
        assert_eq!(t.lookup("abc", 3), Some("abc".to_string()));
        assert_eq!(t.lookup("zzz", 3), None);
        assert_eq!(t.lock_count, t.unlock_count);
    }

    #[test]
    fn purge_frees_zero_refs_only() {
        let mut t = StringTable::new();
        t.buckets[0].entries = vec![
            Some(StringRecord { length: 1, refs: 0, text: "a".into() }),
            Some(StringRecord { length: 1, refs: 2, text: "b".into() }),
        ];
        let freed = t.purge_unreferenced();
        assert_eq!(freed, vec!["a".to_string()]);
        assert!(t.buckets[0].entries[0].is_none());
        assert!(t.buckets[0].entries[1].is_some());
    }

    #[test]
    fn resize_shrink_counts() {
        let mut a = U16Array { data: Some(vec![1, 0, 3, 4]), len: 4, capacity: 4, nonzero_count: 3 };
        let old = a.resize(2);
        assert_eq!(old, Some(vec![1u16, 0, 0, 0]));
        assert_eq!(a.nonzero_count, 1);
        assert_eq!(a.data, Some(vec![1, 0]));
        assert_eq!(a.capacity, 2);
    }

    #[test]
    fn set_entry_rules() {
        let mut s = U16Store { data: vec![0, 5], size: 2, element_count: 1 };
        s.set_entry(0, 7);
        assert_eq!(s.element_count, 2);
        s.set_entry(1, 0);
        assert_eq!(s.element_count, 1);
        s.set_entry(5, 9);
        assert_eq!(s.size, 6);
        assert_eq!(s.element_count, 2);
        assert_eq!(s.data[5], 9);
    }

    #[test]
    fn assign_ref_counts() {
        let mut counts = RefCounts::new();
        let mut cur = FixedStringRef { handle: "old".into(), is_empty_sentinel: false };
        let src = FixedStringRef { handle: "new".into(), is_empty_sentinel: false };
        assign_string_ref(&mut cur, &src, &mut counts);
        assert_eq!(counts["new"], 1);
        assert_eq!(counts["old"], -1);
        assert_eq!(cur.handle, "new");
    }
}
