//! B129 下書き (c2): 分割配列・遅延実装・保持者委譲のモデル。

/// ポインタの代替トークン (0 = 無効)。
pub use crate::nw_b129_c::Token;

use crate::nw_b129_c::RegEntry;

/// 原典 0x006cae00: 二つの配列をまたぐ添字アクセス。
pub fn split_array_at(first: &[Token], second: &[Token], split: u32, idx: u32) -> Token {
    if idx < split {
        first[idx as usize]
    } else {
        second[(idx - split) as usize]
    }
}

/// 原典 0x006caf40: 件数×8 の確保をバッファシームへ依頼する。
pub fn request_buffer(count: u32, mode: u32, alloc: &mut dyn FnMut(u32, u32)) {
    alloc(count.wrapping_mul(8), mode);
}

/// 遅延生成される実装オブジェクトの保持者 (原典 0x006cbbb0 / 0x006cbac0)。
#[derive(Default)]
pub struct LazyImpls {
    /// 実装 A (引数 6 個版) の有無。
    pub impl_a: bool,
    /// 実装 B (オブジェクト版) の有無。
    pub impl_b: bool,
    /// 呼び出し件数。
    pub count: u32,
}

impl LazyImpls {
    /// 原典 0x006cbbb0: 無ければ生成し、呼んでから件数を増やす。
    pub fn call_six(&mut self, args: [u32; 6], make: &mut dyn FnMut(), call: &mut dyn FnMut([u32; 6])) {
        if !self.impl_a {
            make();
            self.impl_a = true;
        }
        call(args);
        self.count += 1;
    }

    /// 原典 0x006cbac0: オブジェクトのフラグ 1 で実装を振り分ける。
    pub fn dispatch_by_flag(
        &mut self,
        object_flags: u32,
        object: Token,
        args: [u32; 3],
        make_b: &mut dyn FnMut(),
        call_b: &mut dyn FnMut(Token, [u32; 3]),
        make_a: &mut dyn FnMut(),
        call_a: &mut dyn FnMut(Token, [u32; 3]),
    ) {
        if (object_flags & 1) != 0 {
            if !self.impl_b {
                make_b();
                self.impl_b = true;
            }
            call_b(object, args);
        } else {
            if !self.impl_a {
                make_a();
                self.impl_a = true;
            }
            call_a(object, args);
        }
        self.count += 1;
    }
}

/// 原典 0x006cc080: 空き番号シームで要素を配置し、その番号を返す。
pub fn place_new_element<T: Clone>(
    slots: &mut Vec<Option<T>>,
    value: &T,
    alloc_index: &dyn Fn() -> usize,
) -> i32 {
    let index = alloc_index();
    if slots.len() <= index {
        slots.resize(index + 1, None);
    }
    slots[index] = Some(value.clone());
    index as i32
}

/// 原典 0x006cc360: 特殊な型だけ追加シーム、他は配置シームへ回す。
pub fn route_pair(
    form_type: u32,
    is_special: &dyn Fn() -> bool,
    append: &mut dyn FnMut(),
    place: &mut dyn FnMut(),
) {
    if is_special() || form_type == 0x39 || form_type == 0x41 {
        append();
    } else {
        place();
    }
}

/// 原典 0x006ccfb0: 検索シームが要素を返せばその値を out へ書く。
/// 書けなければ out は 0。戻り値は out を書いたか。
pub fn deref_or_zero(
    input: Token,
    out: &mut i32,
    lookup: &dyn Fn(Token, &mut Option<Token>) -> bool,
    read_value: &dyn Fn(Token) -> i32,
) -> bool {
    let mut local: Option<Token> = None;
    if lookup(input, &mut local) {
        if let Some(tok) = local {
            *out = read_value(tok);
            return true;
        }
    }
    *out = 0;
    false
}

/// 原典 0x006cd570: 保持者が居る時だけ書式つき転送シームを呼ぶ。
pub fn log_if_present(present: bool, format: &str, args: Token, forward: &mut dyn FnMut(&str, Token)) {
    if present {
        forward(format, args);
    }
}

/// 原典 0x006cd770: 詰め込みサイズシーム + 1。
pub fn packed_size_plus_one(value: u32, packed_size: &dyn Fn(u32) -> u32) -> u32 {
    packed_size(value) + 1
}

/// 原典 0x006ce870 / 0x006dac70: キーをバケット数で割った余り。
pub fn bucket_of(key: u32, count: u32) -> u32 {
    key % count
}

/// 原典 0x006ce880: 要素へ 3 値を順に書いて要素トークンを返す。
pub fn fill_entry(entry: &mut RegEntry, first: u32, second: u32, third: u32) -> &RegEntry {
    entry.first = first;
    entry.second = second;
    entry.value = third as Token;
    entry
}

/// 原典 0x006cf200: 24 バイト確保シーム。
pub fn alloc24(alloc: &dyn Fn(u32) -> Token) -> Token {
    alloc(24)
}

/// 原典 0x006cf210: 要素の値を 0 にしてから解放シームへ渡す。
pub fn clear_and_free(entry: &mut RegEntry, free: &mut dyn FnMut(&RegEntry)) {
    entry.value = 0;
    free(entry);
}

/// 原典 0x006ce5e0: 検査シームが真の時だけ登録シームを呼ぶ。
pub fn register_if_ok(
    item_id: u32,
    value: i32,
    flags: i32,
    check: &dyn Fn(u32, i32) -> bool,
    register: &mut dyn FnMut(u32, i32),
) {
    if check(item_id, flags) {
        register(item_id, value);
    }
}

/// 原典 0x006ce610: 要素 ID で対象のフラグ検査シームを呼ぶ。
pub fn test_item(item_id: u32, mask: u32, test: &dyn Fn(u32, u32) -> bool) -> bool {
    test(item_id, mask)
}

/// 原典 0x006ce630: 対象があれば引数のフィールドをキーとして検査する。
pub fn test_via_arg_field(
    target_present: bool,
    arg_field: Token,
    unused: i32,
    test: &dyn Fn(i32, i32) -> bool,
) -> bool {
    if target_present {
        return test(arg_field as i32, unused);
    }
    false
}

/// 原典 0x006ce6a0: 三つの許可述語が全て真の時だけ転送する。
pub fn forward_if_allowed(
    value: Token,
    arg: i32,
    thread_allowed: &dyn Fn() -> bool,
    allowed: &dyn Fn() -> bool,
    suppressed: &dyn Fn() -> bool,
    forward: &mut dyn FnMut(Token, i32),
) {
    if thread_allowed() && allowed() && !suppressed() {
        forward(value, arg);
    }
}

/// 原典 0x006ce6f0: 要素があり件数が 0 の時だけ除去シームを呼ぶ。
pub fn erase_if_count_zero(
    key: Token,
    lookup: &dyn Fn(Token) -> Option<u32>,
    erase: &mut dyn FnMut(Token),
) {
    if let Some(count) = lookup(key) {
        if count == 0 {
            erase(key);
        }
    }
}

/// 原典 0x006ce730: オブジェクトがあれば破棄シームを (対象, 1) で呼ぶ。
pub fn destroy_if_present(object: Token, destroy: &mut dyn FnMut(Token, i32)) {
    if object != 0 {
        destroy(object, 1);
    }
}

/// 原典 0x006ce750: 検索シーム結果の有無を文字で返す。
pub fn exists_as_char(value: i32, lookup: &dyn Fn(i32) -> Token) -> u8 {
    (lookup(value) != 0) as u8
}

/// 原典 0x006cee40: 子表の検索シーム結果をそのまま返す。
pub fn child_contains(item: Token, contains: &dyn Fn(Token, &mut Token) -> bool) -> bool {
    let mut copy = item;
    contains(item, &mut copy)
}

/// 原典 0x006ceea0: 要素 ID で除去シームを呼ぶ。
pub fn erase_by_id(form_id: u32, erase: &mut dyn FnMut(u32)) {
    erase(form_id);
}

/// 原典 0x006cf040: ID を解決シームで変換してから発送シームへ渡す。
pub fn dispatch_resolved(id: u32, resolve: &dyn Fn(u32) -> Token, dispatch: &mut dyn FnMut(Token)) {
    dispatch(resolve(id));
}

/// 原典 0x006cf0b0: 検索シーム成功時だけ結果を返し、他は 0。
pub fn lookup_or_zero(value: i32, lookup: &dyn Fn(i32, &mut i32) -> bool) -> i32 {
    let mut result: i32 = 0;
    let success = lookup(value, &mut result);
    if success { result } else { 0 }
}

/// 原典 0x006d6a10: 基底初期化シームを呼び、表トークンを設定する。
pub fn init_with_table(table_token: Token, base_init: &mut dyn FnMut()) -> Token {
    base_init();
    table_token
}

/// 原典 0x006d6cd0: 3 バイト詰め込み値の復号。最上位ビットが立てば
/// 符号拡張し、他は解決シームへ渡す。
pub fn unpack_value(high: u32, middle: u32, low: u32, resolve: &dyn Fn(u32) -> u32) -> u32 {
    let value = ((high << 8) + middle) << 8;
    let value = value + low;
    if (value & 0x80_0000) != 0 {
        return (value & 0x7f_ffff) | 0xff00_0000;
    }
    resolve(value)
}

/// 原典 0x006d8270: 表取得シームの結果をそのまま返す。
pub fn table_get(this: Token, get: &dyn Fn(Token) -> Token) -> Token {
    get(this)
}


#[cfg(test)]
mod tests {
    use crate::nw_b129_c::*;
    use crate::nw_b129_c2::*;

    #[test]
    fn registry_add_and_lookup() {
        let mut reg = Registry::default();
        assert_eq!(reg.lookup_value(7), 0);
        reg.add_flags(7, 0b010, &|| RegEntry { value: 42, ..Default::default() });
        assert_eq!(reg.lookup_value(7), 42);
        assert_eq!(reg.entries[&7].flags, 0b010);
        reg.add_flags(7, 0b100, &|| RegEntry::default());
        assert_eq!(reg.entries[&7].flags, 0b110);
    }

    #[test]
    fn registry_state_blocks() {
        let mut reg = Registry::default();
        reg.entries.insert(3, RegEntry { flags: 0, state_value: 5, value: 1, first: 0, second: 0 });
        reg.add_flags(3, 0b1, &|| RegEntry::default());
        assert_eq!(reg.entries[&3].flags, 0);
    }

    #[test]
    fn split_and_bucket() {
        assert_eq!(split_array_at(&[1, 2], &[3, 4], 2, 1), 2);
        assert_eq!(split_array_at(&[1, 2], &[3, 4], 2, 3), 4);
        assert_eq!(bucket_of(10, 3), 1);
        assert_eq!(bucket_of(255u32, 256), 255);
    }

    #[test]
    fn lazy_dispatch_counts() {
        let mut l = LazyImpls::default();
        let mut made = 0;
        let mut called = 0;
        l.call_six([1, 2, 3, 4, 5, 6], &mut || made += 1, &mut |_| called += 1);
        l.call_six([1, 2, 3, 4, 5, 6], &mut || made += 1, &mut |_| called += 1);
        assert_eq!((made, called, l.count), (1, 2, 2));
    }

    #[test]
    fn unpack_sign() {
        let resolve = |v: u32| v + 1000;
        assert_eq!(unpack_value(0x80, 0, 0, &resolve), 0xff00_0000);
        assert_eq!(unpack_value(0, 0, 5, &resolve), 1005);
        assert_eq!(unpack_value(0, 1, 0, &resolve), 1256);
    }

    #[test]
    fn place_and_route() {
        let mut slots: Vec<Option<i32>> = Vec::new();
        let idx = place_new_element(&mut slots, &77, &|| 2usize);
        assert_eq!(idx, 2);
        assert_eq!(slots[2], Some(77));
    }
}
