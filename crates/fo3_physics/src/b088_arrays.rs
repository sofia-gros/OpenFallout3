//! 容量フラグ付き配列への追加、パックファイル片付け、文字列エントリ登録の下書き。
//!
//! 容量は下位 30 ビット、上位ビットは所有フラグとして扱う原典の規則を写す。

/// 容量フラグから実容量を取り出す。
pub fn capacity_of(capacity_and_flags: u32) -> i32 {
    (capacity_and_flags & 0x3fff_ffff) as i32
}

/// 追加時の新しい容量: 必要量と倍増量の大きい方。
pub fn grown_capacity(capacity: i32, new_size: i32) -> i32 {
    let doubled = capacity * 2;
    if new_size < doubled { doubled } else { new_size }
}

/// ポインタ＋値の組。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct PointerValue {
    /// 参照先を表すオフセット値。
    pub pointer: i32,
    /// 付随値。
    pub value: i32,
}

/// 容量フラグ付き配列（ポインタ＋値）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointerArray {
    /// 要素列。
    pub data: Vec<PointerValue>,
    /// 容量とフラグ（実容量は確保済み要素数として保持する）。
    pub capacity_and_flags: u32,
}
impl PointerArray {
    /// 現在の要素数。
    pub fn size(&self) -> i32 { self.data.len() as i32 }
}

/// ポインタ配列へ count 件追加する（G032:238）。
/// src の各要素位置をポインタとして記録し、value を全件に付ける。
pub fn append_pointer_values(array: &mut PointerArray, src_base: i32, count: i32, value: i32) {
    let old_size = array.size();
    let new_size = old_size + count;
    let capacity = capacity_of(array.capacity_and_flags);
    if capacity < new_size {
        array.capacity_and_flags =
            (array.capacity_and_flags & 0xc000_0000) | (grown_capacity(capacity, new_size) as u32);
    }
    array.data.resize(new_size.max(0) as usize, PointerValue::default());
    for i in 0..count {
        array.data[(old_size + i) as usize] = PointerValue { pointer: src_base + i, value };
    }
}

/// キー参照＋値の組。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct KeyValue {
    /// キー位置を表すオフセット値。
    pub key: i32,
    /// 値。
    pub value: i32,
}

/// 容量フラグ付き配列（キー＋値）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyValueArray {
    /// 要素列。
    pub data: Vec<KeyValue>,
    /// 容量とフラグ。
    pub capacity_and_flags: u32,
}

/// キー配列へ count 件追加する（G032:239）。キーは src の各要素位置、値は src の値。
pub fn append_key_values(array: &mut KeyValueArray, src: &[KeyValue], src_base: i32) {
    let n = src.len() as i32;
    let old_size = array.data.len() as i32;
    let new_size = old_size + n;
    let capacity = capacity_of(array.capacity_and_flags);
    if capacity < new_size {
        array.capacity_and_flags =
            (array.capacity_and_flags & 0xc000_0000) | (grown_capacity(capacity, new_size) as u32);
    }
    array.data.resize(new_size.max(0) as usize, KeyValue::default());
    for i in 0..n {
        array.data[(old_size + i) as usize] =
            KeyValue { key: src_base + i, value: src[i as usize].value };
    }
}

/// 解放シーム: アロケータへの解放呼び出しを担う。
pub trait ReleaseSink {
    /// 単一確保物を解放する。
    fn release_one(&mut self, item: i32);
    /// サイズとカテゴリ付きで塊を解放する。
    fn release_chunk(&mut self, data: i32, bytes: i32, category: i32);
    /// コンテナ自体を解放する。
    fn release_container(&mut self, name: &'static str);
}

/// パックファイルの保持物。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PackfileHoldings {
    /// 個別確保物の列。
    pub allocations: Vec<i32>,
    /// 塊の列 (data, bytes, category)。
    pub chunks: Vec<(i32, i32, i32)>,
    /// 単独で所有する値（0 は無しを表すシーム値ではない生値）。
    pub owned: i32,
}

/// パックファイルの片付け（G032:233）。
/// 順序: 前処理シーム、個別確保物の解放、塊の解放、単独所有物の解放、
/// imports/exports/chunks/allocations の解放、対応表の片付け。
pub fn cleanup_packfile<S: ReleaseSink>(sink: &mut S, holdings: &PackfileHoldings, pre_cleanup: &mut dyn FnMut()) {
    pre_cleanup();
    for item in &holdings.allocations { sink.release_one(*item); }
    for (data, bytes, category) in &holdings.chunks { sink.release_chunk(*data, *bytes, *category); }
    sink.release_one(holdings.owned);
    sink.release_container("imports");
    sink.release_container("exports");
    sink.release_container("chunks");
    sink.release_container("allocations");
    sink.release_container("map10");
}

/// トークン列を持つパーサ保持物の片付け（G032:257）。
/// トークンを順に破棄し、所有フラグが無いバイト列とトークン列を解放する。
pub fn cleanup_parser_storage<S: ReleaseSink>(
    sink: &mut S,
    tokens: &[Option<i32>],
    byte_capacity_and_flags: u32,
    token_capacity_and_flags: u32,
    token_size: i32,
) {
    for token in tokens {
        if let Some(t) = token { sink.release_one(*t); }
    }
    if byte_capacity_and_flags & 0x8000_0000 == 0 {
        sink.release_chunk(0, capacity_of(byte_capacity_and_flags), 0x17);
    }
    if token_capacity_and_flags & 0x8000_0000 == 0 {
        sink.release_chunk(1, capacity_of(token_capacity_and_flags) * token_size, 0x17);
    }
}

/// 二つの文字列を持つエントリの列の片付け（G032:267）。
/// 各エントリについて second を先に、first を後に解放し、最後に列とバイト列を解放する。
pub fn cleanup_entry_storage<S: ReleaseSink>(sink: &mut S, entries: &[(i32, i32)]) {
    for (first, second) in entries {
        sink.release_one(*second);
        sink.release_one(*first);
    }
    sink.release_container("entries");
    sink.release_container("bytes");
}

/// テキストバッファ: 16 バイト境界へ切り上げながら追記する。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextBuffer {
    /// バイト列。
    pub data: Vec<u8>,
    /// 論理長（切り上げ済み）。
    pub length: i32,
}
impl TextBuffer {
    /// length バイト分の領域を 16 境界で確保し、その開始オフセットを返す。
    pub fn allocate(&mut self, length: i32) -> i32 {
        let offset = self.length;
        if (offset + length) as usize > self.data.len() {
            self.data.resize((offset + length) as usize, 0);
        }
        offset
    }
}

/// 文字列エントリ列。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StringEntries {
    /// (key, offset) の列。
    pub data: Vec<(i32, i32)>,
    /// 容量とフラグ。
    pub capacity_and_flags: u32,
}

/// 文字列をバッファへ書き込みエントリを登録する（G032:293）。
/// 長さ 2 で先頭が 0 の文字列は登録せず 1 を返す。それ以外は 0。
pub fn register_string_entry(
    entries: &mut StringEntries,
    key: i32,
    text: &[u8],
    length: i32,
    buffer: &mut TextBuffer,
) -> i32 {
    if length - 1 == 1 && !text.is_empty() && text[0] == 0 { return 1; }
    let offset = buffer.allocate(length);
    for i in 0..length {
        buffer.data[(offset + i) as usize] = text.get(i as usize).copied().unwrap_or(0);
    }
    if entries.data.len() as i32 == capacity_of(entries.capacity_and_flags) {
        // 容量拡張シーム: 実容量を 8 要素単位の塊として広げる前提で記録する。
        entries.capacity_and_flags = (entries.capacity_and_flags & 0xc000_0000)
            | ((capacity_of(entries.capacity_and_flags) + 8) as u32);
    }
    entries.data.push((key, offset));
    buffer.length = (buffer.length + length + 15) & !15;
    0
}

/// 型付き値への参照を持つオブジェクト（G032:294 の対象）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TypedValue {
    /// 型番号。3 が文字列型、2 が別処理型。
    pub type_tag: i32,
    /// 文字列本体。
    pub text: String,
}

/// 文字列化シーム。
pub trait StringProvider {
    /// 引数から型付き値を生成する（所有権は呼び出し側へ移る）。
    fn produce(&mut self, arg: i32) -> TypedValue;
    /// 型 2 の値に対する後処理シーム。
    fn consume_type2(&mut self, value: &TypedValue);
}

/// オブジェクトを文字列化して出力文字列へ写す（G032:294）。
/// 型 3 のときだけ写し、flag があれば区切り "()," を先に付け足す。
/// 型 2 のときは後処理シームを呼ぶ。
pub fn stringify_into<P: StringProvider>(provider: &mut P, out: &mut String, arg: i32, flag: bool) {
    out.clear();
    let mut value = provider.produce(arg);
    if value.type_tag == 3 {
        if flag { value.text.push_str("(),"); }
        let need = value.text.len();
        // 容量拡張は Vec が担う。原典の倍増規則は grown_capacity に記録済み。
        out.push_str(&value.text[..need.min(value.text.len())]);
    } else if value.type_tag == 2 {
        provider.consume_type2(&value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn append_pointer_values_grows_and_fills() {
        let mut a = PointerArray { data: vec![], capacity_and_flags: 2 };
        append_pointer_values(&mut a, 100, 3, 7);
        assert_eq!(capacity_of(a.capacity_and_flags), 4);
        assert_eq!(a.data, vec![
            PointerValue { pointer: 100, value: 7 },
            PointerValue { pointer: 101, value: 7 },
            PointerValue { pointer: 102, value: 7 }]);
    }
    #[test]
    fn append_key_values_copies_values_only() {
        let mut a = KeyValueArray::default();
        append_key_values(&mut a, &[KeyValue { key: 9, value: 5 }, KeyValue { key: 8, value: 6 }], 40);
        assert_eq!(a.data, vec![KeyValue { key: 40, value: 5 }, KeyValue { key: 41, value: 6 }]);
    }
    #[test]
    fn register_string_entry_special_case() {
        let mut e = StringEntries { data: vec![], capacity_and_flags: 4 };
        let mut b = TextBuffer::default();
        assert_eq!(register_string_entry(&mut e, 1, &[0, 65], 2, &mut b), 1);
        assert!(e.data.is_empty());
        assert_eq!(register_string_entry(&mut e, 2, b"abc\0", 4, &mut b), 0);
        assert_eq!(e.data, vec![(2, 0)]);
        assert_eq!(b.length, 16);
    }
    #[test]
    fn cleanup_order_is_recorded() {
        #[derive(Default)]
        struct Log(Vec<String>);
        impl ReleaseSink for Log {
            fn release_one(&mut self, item: i32) { self.0.push(format!("one:{item}")); }
            fn release_chunk(&mut self, data: i32, bytes: i32, category: i32) { self.0.push(format!("chunk:{data}:{bytes}:{category}")); }
            fn release_container(&mut self, name: &'static str) { self.0.push(name.to_string()); }
        }
        let mut log = Log::default();
        let h = PackfileHoldings { allocations: vec![1, 2], chunks: vec![(3, 40, 5)], owned: 9 };
        let mut pre_called = false;
        cleanup_packfile(&mut log, &h, &mut || pre_called = true);
        assert!(pre_called);
        assert_eq!(log.0, vec!["one:1", "one:2", "chunk:3:40:5", "one:9", "imports", "exports", "chunks", "allocations", "map10"]);
    }
}
