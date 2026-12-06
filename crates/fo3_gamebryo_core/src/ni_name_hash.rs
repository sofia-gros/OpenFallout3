//! 名前ハッシュと比較、固定バケットハッシュ表の基本操作のモデル。
//!
//! 名前比較: 先頭から 1 文字ずつ小文字化して比べる。'.' に当たると、
//! 相手も '.' でなければ不一致。'.' の位置から 4 文字先 (比較開始位置
//! から数えて 5 文字目) が終端なら、残りを比べずに一致として打ち切る。
//! 先頭文字列が終端に達したら一致。
//!
//! 名前ハッシュ: 小文字化しながら hash = hash * 33 + c を積み、
//! '.' かつその 4 文字先が終端なら、その文字を積まずに打ち切る。
//! 結果は 713 で割った剰余。
//!
//! バケット番号 (004589e0 の行): 引数を所有者の除数フィールドで
//! 割った剰余を返す。
//!
//! 固定ハッシュ表の挿入: バケットは (key >> 4) % 1001。エントリへ
//! キーを書き、新しいノードをバケット先頭へつなぎ、件数を増やす。
//!
//! 固定ハッシュ表の削除: バケット内を走査し、キーが一致したノードを
//! 連結から外して解放し、その値を返す。値のキーは 0 に戻される。
//! 件数は 1 減る。一致が無ければ何もせず空を返す。
//!
//! 全域テーブルの先頭取得 (00828ea0 の行): 7 バケットを末尾
//! (インデックス 6) から逆順に試し、最初に見つかった結果を返す。
//! 全域テーブルは引数として渡す (名前付きシーム)。

/// C の tolower 相当 (ASCII 範囲のみ原典の走査対象)。
fn ascii_lower(b: u8) -> u8 {
    if b.is_ascii_uppercase() {
        b + 32
    } else {
        b
    }
}

/// 終端付きバイト列同士の名前比較。`a` の終端で一致。
/// `a[i+3]` の読みは範囲外を 0 として扱う (原典はメモリを読む)。
pub fn name_equals(a: &[u8], b: &[u8]) -> bool {
    let mut i = 0usize;
    let mut j = 0usize;
    while i < a.len() && a[i] != 0 {
        let c1 = ascii_lower(a[i]);
        i += 1;
        let c2 = if j < b.len() { ascii_lower(b[j]) } else { 0 };
        j += 1;
        if c1 == b'.' {
            if c2 != c1 {
                return false;
            }
            let ahead = a.get(i + 3).copied().unwrap_or(0);
            if ahead == 0 {
                break;
            }
        } else if c1 != c2 {
            return false;
        }
    }
    true
}

/// 名前ハッシュ (713 バケット)。
pub fn name_hash(name: &[u8]) -> u32 {
    let mut hash: u32 = 0;
    let mut i = 0usize;
    while i < name.len() && name[i] != 0 {
        let c = ascii_lower(name[i]);
        i += 1;
        if c == b'.' {
            let ahead = name.get(i + 3).copied().unwrap_or(0);
            if ahead == 0 {
                break;
            }
        }
        hash = hash.wrapping_mul(33).wrapping_add(c as u32);
    }
    hash % 713
}

/// 引数を除数で割った剰余 (バケット番号)。
pub fn bucket_remainder(value: u32, divisor: u32) -> u32 {
    value % divisor
}


/// 固定サイズの消去対象 (0xb24 バイト + 末尾の整数ワード)。
#[derive(Clone, PartialEq)]
pub struct ClearableBuffer {
    /// 本体バイト列。
    pub bytes: [u8; 0xb24],
    /// +0xb24 の整数。
    pub tail: i32,
}

impl Default for ClearableBuffer {
    fn default() -> Self {
        ClearableBuffer { bytes: [0; 0xb24], tail: 0 }
    }
}

impl std::fmt::Debug for ClearableBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ClearableBuffer {{ tail: {} }}", self.tail)
    }
}

impl ClearableBuffer {
    /// 全バイトを 0 にし、末尾ワードも 0 にして、自分を返す。
    pub fn clear_and_reset(&mut self) -> &mut Self {
        self.bytes = [0; 0xb24];
        self.tail = 0;
        self
    }
}

/// ハッシュ表のエントリ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HashEntry {
    /// キー。
    pub key: u32,
    /// 値ワード。
    pub value: i32,
}

/// ハッシュ表ノード (値への所有権を持つ)。
#[derive(Debug)]
pub struct HashNode {
    /// エントリ。
    pub entry: HashEntry,
    /// 次ノード。
    pub next: Option<Box<HashNode>>,
}

/// 1001 バケットの固定ハッシュ表。
#[derive(Debug)]
pub struct FixedHashTable {
    /// バケット列。
    pub buckets: Vec<Option<Box<HashNode>>>,
    /// 件数。
    pub count: u32,
}

impl Default for FixedHashTable {
    fn default() -> Self {
        Self::new()
    }
}

impl FixedHashTable {
    /// 空の表を作る。
    pub fn new() -> Self {
        let mut buckets = Vec::new();
        for _ in 0..1001 {
            buckets.push(None);
        }
        FixedHashTable { buckets, count: 0 }
    }

    /// バケット番号。
    pub fn bucket_of(key: u32) -> usize {
        ((key >> 4) % 1001) as usize
    }

    /// 挿入: エントリへキーを書き、先頭へつなぎ、件数を増やす。
    pub fn insert(&mut self, key: u32, entry: &mut HashEntry) {
        let bucket = Self::bucket_of(key);
        entry.key = key;
        let node = Box::new(HashNode { entry: *entry, next: self.buckets[bucket].take() });
        self.buckets[bucket] = Some(node);
        self.count += 1;
    }

    /// 削除: 一致ノードを外して値を返す。値のキーは 0 に戻る。
    pub fn remove_by_key(&mut self, key: u32) -> Option<HashEntry> {
        let bucket = Self::bucket_of(key);
        // 先頭が一致する場合。
        let head_match = match &self.buckets[bucket] {
            Some(node) => node.entry.key == key,
            None => false,
        };
        if head_match {
            let mut node = self.buckets[bucket].take().unwrap();
            self.buckets[bucket] = node.next.take();
            self.count = self.count.wrapping_sub(1);
            let mut value = node.entry;
            value.key = 0;
            return Some(value);
        }
        let mut current = &mut self.buckets[bucket];
        loop {
            let next_is_match = match current.as_ref() {
                Some(node) => match &node.next {
                    Some(next) => next.entry.key == key,
                    None => false,
                },
                None => false,
            };
            if next_is_match {
                let node = current.as_mut().unwrap();
                let mut target = node.next.take().unwrap();
                node.next = target.next.take();
                self.count = self.count.wrapping_sub(1);
                let mut value = target.entry;
                value.key = 0;
                return Some(value);
            }
            match current.as_mut() {
                Some(node) => {
                    if node.next.is_none() {
                        return None;
                    }
                    current = &mut node.next;
                }
                None => return None,
            }
        }
    }
}

/// 全域テーブル走査: 7 バケットを 6 から 0 へ逆順に試す。
/// `get_first(bucket, out)` が見つけたかを返し、`out` へ書く。
pub fn table_get_first(
    get_first: &mut dyn FnMut(usize, &mut Option<u32>) -> bool,
    out: &mut Option<u32>,
) -> bool {
    let mut i: i32 = 7;
    let mut found;
    loop {
        i -= 1;
        found = get_first(i as usize, out);
        if !(!found && i != 0) {
            break;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_equals_basic() {
        assert!(name_equals(b"abc\0", b"ABC\0"));
        assert!(!name_equals(b"abc\0", b"abd\0"));
        assert!(name_equals(b"\0", b"zzz\0"));
    }

    #[test]
    fn name_equals_dot_truncates() {
        // "a.tx\0..." — '.' の 4 先 (index 1+3=4... a は "a.tx": '.'位置1,
        // 増分後 i=2, a[5] ではなく a[i+3]=a[5]。末尾に 0 を置いた列で検証:
        // a = ['a','.','t','x',0,...] では a[2+3]=a[5]。
        let a = b"a.t\0\0\0\0";
        // '.' の次々々々 (i=2 -> a[5]=0) が終端なので打ち切り一致。
        assert!(name_equals(a, b"a.tZZZZ\0"));
    }

    #[test]
    fn name_equals_dot_mismatch() {
        assert!(!name_equals(b"a.b\0\0\0\0", b"aXb\0"));
    }

    #[test]
    fn name_hash_empty_and_single() {
        assert_eq!(name_hash(b"\0"), 0);
        // 'a' = 97; 97 % 713 = 97
        assert_eq!(name_hash(b"a\0"), 97);
        // "ab": 97*33 + 98 = 3299; 3299 % 713 = 3299 - 4*713 = 447
        assert_eq!(name_hash(b"ab\0"), 447);
        // 大文字は小文字化される
        assert_eq!(name_hash(b"AB\0"), 447);
    }

    #[test]
    fn name_hash_dot_breaks_before_adding() {
        // "a." + 終端が 4 先: a = "a.t" では '.' の後 i=2, name[5] が 0 の時
        // '.' を積まず打ち切り -> hash は 'a' のみ = 97
        assert_eq!(name_hash(b"a.t\0\0"), 97);
    }

    #[test]
    fn clear_and_reset_zeroes() {
        let mut buf = ClearableBuffer::default();
        buf.bytes[0] = 9;
        buf.bytes[0xb23] = 9;
        buf.tail = -5;
        buf.clear_and_reset();
        assert!(buf.bytes.iter().all(|b| *b == 0));
        assert_eq!(buf.tail, 0);
    }

    #[test]
    fn bucket_remainder_works() {
        assert_eq!(bucket_remainder(10, 3), 1);
        assert_eq!(bucket_remainder(713, 713), 0);
    }

    #[test]
    fn hash_table_insert_remove() {
        let mut table = FixedHashTable::new();
        let mut e1 = HashEntry { key: 0, value: 11 };
        table.insert(0x1234, &mut e1);
        assert_eq!(e1.key, 0x1234);
        assert_eq!(table.count, 1);
        let mut e2 = HashEntry { key: 0, value: 22 };
        // 同じバケット ((0x1234>>4)%1001 == (0x1235>>4)%1001) に 2 件目
        table.insert(0x1235, &mut e2);
        assert_eq!(table.count, 2);
        let removed = table.remove_by_key(0x1234).unwrap();
        assert_eq!(removed.value, 11);
        assert_eq!(removed.key, 0);
        assert_eq!(table.count, 1);
        assert!(table.remove_by_key(0x9999).is_none());
        assert_eq!(table.count, 1);
        let removed2 = table.remove_by_key(0x1235).unwrap();
        assert_eq!(removed2.value, 22);
        assert_eq!(table.count, 0);
    }

    #[test]
    fn table_get_first_scans_down() {
        let mut order = Vec::new();
        let found = table_get_first(
            &mut |bucket, out| {
                order.push(bucket);
                if bucket == 2 {
                    *out = Some(99);
                    true
                } else {
                    false
                }
            },
            &mut None,
        );
        assert!(found);
        assert_eq!(order, vec![6, 5, 4, 3, 2]);
    }

    #[test]
    fn table_get_first_none_found() {
        let mut out = None;
        let found = table_get_first(&mut |_, _| false, &mut out);
        assert!(!found);
    }
}
