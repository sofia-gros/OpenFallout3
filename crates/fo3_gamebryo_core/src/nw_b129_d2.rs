//! B129 下書き (d2): 範囲処理・書式転送・バッファ操作のモデル。

/// ポインタの代替トークン (0 = 無効)。
pub use crate::nw_b129_d::Token;

/// 原典 0x006d24a0: 二つの範囲について処理シームを順に呼ぶ。
pub fn process_two_ranges(flag: u8, process: &mut dyn FnMut(u32, u32, u8)) {
    process(0, 0xC, flag);
    process(1000, 1001, flag);
}

/// 原典 0x006d1930: 範囲内の各番号へ処理シームを呼ぶ。
pub fn process_range(first: u32, last: u32, process: &mut dyn FnMut(u32)) {
    let mut t = first;
    while t < last {
        process(t);
        t += 1;
    }
}

/// 原典 0x006d2410: 範囲内の各番号へ旗つき処理シームを呼ぶ。
pub fn process_range_flag(start: u32, end: u32, flag: u8, process: &mut dyn FnMut(u32, u8)) {
    let mut index = start;
    while index < end {
        process(index, flag);
        index += 1;
    }
}

/// 原典 0x006d4010: 可変引数つき書式シームの結果を返す。
/// 引数並びは不透明トークンとして渡す。
pub fn format_varargs(format: &str, args: Token, format_seam: &dyn Fn(&str, Token) -> i32) -> i32 {
    format_seam(format, args)
}

/// 原典 0x006d2fa0: 書式つき出力シームへの転送。
pub fn print_varargs(printer: Token, format: &str, args: Token, print: &dyn Fn(Token, &str, Token) -> i32) -> i32 {
    print(printer, format, args)
}

/// 原典 0x006d4090: 検査シームが 1 の時だけ登録シームを呼ぶ。
pub fn register_if_check_one(
    check: &dyn Fn() -> i32,
    register: &mut dyn FnMut(Token, Token, Token, i32),
    id_token: Token,
    name_token: Token,
    field_token: Token,
) {
    if check() == 1 {
        register(id_token, name_token, field_token, 1);
    }
}

/// 原典 0x006d4ad0: 名前からパスを作り、読み込みシームへ渡す。
pub fn load_by_name(
    name: &str,
    build_path: &dyn Fn(&str, i32) -> String,
    load: &mut dyn FnMut(&str),
) {
    let path = build_path(name, 0);
    load(&path);
}

/// 原典 0x006d5960: 値が空でなければ登録シームを呼び結果を返す。
pub fn register_value(value: Token, arg: Token, register: &dyn Fn(Token, Token, i32, i32) -> bool) -> bool {
    if value == 0 {
        return false;
    }
    register(value, arg, 0, 1)
}

/// 原典 0x006d5d20: 名前取得シームの結果を出力へコピーする。
/// 名前が無ければ空文字列をコピーする。コピーはシーム。
pub fn copy_current_name(
    out: &mut [u8; 260],
    get_name: &dyn Fn() -> Option<String>,
    copy_into: &dyn Fn(&mut [u8; 260], &str),
) {
    match get_name() {
        Some(name) => copy_into(out, &name),
        None => copy_into(out, ""),
    }
}

/// 原典 0x006d0870 / 0x006d5ea0 / 0x006c94e0: 保持者が居れば破棄して空にする。
pub fn delete_global(slot: &mut Token, dispose: &mut dyn FnMut(Token)) {
    if *slot != 0 {
        let taken = *slot;
        dispose(taken);
        *slot = 0;
    }
}

/// 原典 0x006cfe80: 保持者を生成シームで作り、初期化シームを呼ぶ。
pub fn create_global(slot: &mut Token, make: &dyn Fn() -> Token, init: &mut dyn FnMut()) {
    *slot = make();
    init();
}

/// 原典 0x006ce650: 二つの否定ビットと引数ビット 14 の組合せ述語。
pub fn tls_predicate(flag_a: u32, flag_b: u32, arg_flags: u32) -> bool {
    if ((!(flag_a as u8) & 1) != 0) && ((!(flag_b as u8) & 1) != 0) && (((arg_flags >> 14) & 1) == 0) {
        return true;
    }
    false
}

/// 原典 0x006d2d70: 配列要素を全て解放シームへ渡し、配列があれば件数を 0 にする。
pub fn free_all(values: Option<&[Token]>, count: &mut u32, free: &mut dyn FnMut(Token)) {
    if let Some(vals) = values {
        let n = *count;
        for i in 0..n {
            free(vals[i as usize]);
        }
    }
    if values.is_some() {
        *count = 0;
    }
}

/// 原典 0x006ce290: 保持要素を解放シームへ渡し、3 フィールドを 0 にする。
pub fn clear_three_fields(fields: &mut [u32; 3], held: Token, free: &mut dyn FnMut(Token)) {
    free(held);
    fields[0] = 0;
    fields[1] = 0;
    fields[2] = 0;
}

/// 原典 0x006db460: バイト列をカーソル位置へ複写しカーソルを進める。
pub fn buffer_write(cursor: &mut Vec<u8>, bytes: &[u8]) {
    cursor.extend_from_slice(bytes);
}

/// 原典 0x006db490: カーソルから出力へ複写しカーソルを進める。
pub struct ReadCursor {
    /// バイト列。
    pub bytes: Vec<u8>,
    /// 現在位置。
    pub pos: usize,
}

impl ReadCursor {
    /// 原典 0x006db490: 現在位置から count バイトを out へ複写する。
    pub fn read_into(&mut self, out: &mut [u8], count: usize) {
        out[..count].copy_from_slice(&self.bytes[self.pos..self.pos + count]);
        self.pos += count;
    }
}

/// 原典 0x006db4c0: バッファ追加シームの戻りを累積へ足す。
pub fn accumulate_added(
    accumulated: &mut u32,
    second: Token,
    third: u32,
    add: &mut dyn FnMut(Token, u32, &mut u8, i32) -> u32,
) {
    let mut flag: u8 = 1;
    let added = add(second, third, &mut flag, 1);
    *accumulated += added;
}

/// 原典 0x006db790: 文脈シーム (0x11) を作り、確保シーム結果を返す。
pub fn alloc_with_ctx(size: u32, make_ctx: &dyn Fn(u32) -> Token, alloc: &dyn Fn(Token, u32) -> Token) -> Token {
    let ctx = make_ctx(0x11);
    alloc(ctx, size)
}

/// 原典 0x006df790: バッファを全て 0 で埋めて false を返す。
pub fn zero_and_false(buffer: &mut [u8]) -> bool {
    for b in buffer.iter_mut() {
        *b = 0;
    }
    false
}

/// 原典 0x006ca290: 対象へ 3 値を順に書く。
pub fn set_three_fields(target: &mut [i32; 3], v2: i32, v3: i32, v4: i32) {
    target[0] = v2;
    target[1] = v3;
    target[2] = v4;
}

/// 原典 0x006c7990: 二つの文字列長の合算サイズ。
/// 各長は先に 8 ビットへ切り捨てられ、合計は 16 ビット幅で返る。
pub fn combined_text_size(first_len: usize, second_len: usize) -> u16 {
    let first_size = (first_len as u8) as u16 + 1;
    let mut second_size = (second_len as u8) as u16;
    second_size = second_size.wrapping_add(first_size);
    second_size = second_size.wrapping_add(9);
    second_size
}


#[cfg(test)]
mod tests {
    use crate::nw_b129_d::*;
    use crate::nw_b129_d2::*;

    #[test]
    fn comparators() {
        assert_eq!(cmp_desc_i32(5, 3), -1);
        assert_eq!(cmp_desc_i32(3, 5), 1);
        assert_eq!(cmp_desc_i32(4, 4), 0);
        assert_eq!(cmp_count_desc(2, 5), 1);
        assert_eq!(cmp_count_desc(5, 5), 0);
        assert_eq!(cmp_count_desc(7, 5), -1);
    }

    #[test]
    fn flag_mask() {
        assert_eq!(apply_flag_mask(0xFFFF, 0x0F0F, 0, false), 0xF0F0);
        assert_eq!(apply_flag_mask(0xFFFF, 0, 59, true), 0xFBFF);
        assert_eq!(apply_flag_mask(0xFFFF, 0, 58, true), 0xFFFF);
    }

    #[test]
    fn typed_io() {
        let data = [0x78, 0x56, 0x34, 0x12];
        let mut out = 0;
        assert_eq!(read_typed(&data, &mut out, 0), 1);
        assert_eq!(out, 0x78);
        assert_eq!(read_typed(&data, &mut out, 1), 2);
        assert_eq!(out, 0x5678);
        assert_eq!(read_typed(&data, &mut out, 2), 4);
        assert_eq!(out, 0x12345678);
        assert_eq!(read_typed(&data, &mut out, 9), 0);
        let mut buf = [0u8; 4];
        write_typed(&mut buf, 0x12345678, 1);
        assert_eq!(buf, [0x78, 0x56, 0, 0]);
    }

    #[test]
    fn version_and_form() {
        assert!(!version_in_range(30));
        assert!(version_in_range(31));
        assert!(version_in_range(89));
        assert!(!version_in_range(90));
        assert_eq!(form_flag_code(true, false, 6), 0x1c);
        assert_eq!(form_flag_code(true, false, 1), 0);
        assert_eq!(form_flag_code(false, true, 6), 0);
    }

    #[test]
    fn save_name() {
        let cmp = |a: &str, b: &str, _n: usize| if a == b { 0 } else { 1 };
        let no_prefix = |_: Option<&str>| false;
        assert!(is_custom_save_name(None, &no_prefix, &cmp));
        assert!(is_custom_save_name(Some("mysave"), &no_prefix, &cmp));
        assert!(!is_custom_save_name(Some("autosave"), &no_prefix, &cmp));
        assert!(!is_custom_save_name(Some("quicksave"), &no_prefix, &cmp));
        let yes_prefix = |_: Option<&str>| true;
        assert!(!is_custom_save_name(Some("mysave"), &yes_prefix, &cmp));
    }

    #[test]
    fn misc_small() {
        assert_eq!(combined_text_size(3, 4), 4 + 4 + 9 - 0);
        assert_eq!(combined_text_size(300, 0), (44u16) + 1 + 0 + 9);
        let mut buf = [9u8; 4];
        assert!(!zero_and_false(&mut buf));
        assert_eq!(buf, [0, 0, 0, 0]);
        assert!(tls_predicate(0, 0, 0));
        assert!(!tls_predicate(1, 0, 0));
        assert!(!tls_predicate(0, 0, 1 << 14));
    }
}
