//! B129 下書き (d): 比較子・型つき読み書き・設定まわり・バッファのモデル。
//!
//! 比較子と型コード分岐は純粋計算としてそのまま移し、文字列定数や
//! 外部表のような未同定要素は名前付きシームとして分離する。

/// ポインタの代替トークン (0 = 無効)。
pub type Token = usize;

/// 原典 0x006c7de0: 値の大小で -1 / 1 / 0 を返す比較子。
pub fn cmp_desc_i32(a: i32, b: i32) -> i32 {
    if a > b {
        return -1;
    }
    if a < b {
        return 1;
    }
    0
}

/// 原典 0x006d6df0: 合計の大小比較 (大→-1、小→1、等→0)。
pub fn cmp_total_desc(a_total: i32, b_total: i32) -> i32 {
    if a_total > b_total {
        return -1;
    }
    if a_total < b_total { 1 } else { 0 }
}

/// 原典 0x006d6e20: 二フィールド合計の大小比較。
pub fn cmp_field_sum_desc(a1: i32, a2: i32, b1: i32, b2: i32) -> i32 {
    let value1 = a1.wrapping_add(a2);
    let value2 = b1.wrapping_add(b2);
    if value1 > value2 {
        return -1;
    }
    if value1 < value2 { 1 } else { 0 }
}

/// 原典 0x006d8280: 件数の大小比較 (大→-1、小→真偽式の結果)。
/// 小さい場合は比較式そのもの (1) が返り、等しい場合は 0 が返る。
pub fn cmp_count_desc(a: u32, b: u32) -> i32 {
    if a > b {
        return -1;
    }
    (a < b) as i32
}

/// 原典 0x006c9f00: マスクの反転でフラグを落とす。特殊種別 59/60 では
/// さらにビット 10 を落とす。
pub fn apply_flag_mask(flags: u32, mask: u32, form_type: i32, special: bool) -> u32 {
    let inv = !mask & 0xFFFFu32;
    let mut r = flags & inv;
    if special {
        match form_type {
            59 | 60 => r &= !0x400u32,
            _ => {}
        }
    }
    r
}

/// 原典 0x006cd8b0: 型番号 65 / 57 の振り分け。振り分けた側へ書き、
/// 振り分けたら true。
pub fn classify_form(form_type: Option<u32>, out65: &mut Token, out57: &mut Token, form: Token) -> bool {
    if let Some(t) = form_type {
        if t == 65 {
            *out65 = form;
            return true;
        }
        if t == 57 {
            *out57 = form;
            return true;
        }
    }
    false
}

/// 原典 0x006cd720: 型コードで幅を変えて読み取る。戻り値は読んだ幅。
/// 対象外の型では何も書かず 0 を返す。
pub fn read_typed(input: &[u8], out: &mut u32, type_code: u32) -> u32 {
    match type_code {
        0 => {
            *out = input[0] as u32;
            1
        }
        1 => {
            *out = u16::from_le_bytes([input[0], input[1]]) as u32;
            2
        }
        2 => {
            *out = u32::from_le_bytes([input[0], input[1], input[2], input[3]]);
            4
        }
        _ => 0,
    }
}

/// 原典 0x006cd660: 型コードで幅を変えて書き出す。
/// 対象外の型では何も書かない。
pub fn write_typed(out: &mut [u8], value: u32, type_code: u32) {
    match type_code {
        0 => {
            out[0] = value as u8;
        }
        1 => {
            out[..2].copy_from_slice(&(value as u16).to_le_bytes());
        }
        2 => {
            out[..4].copy_from_slice(&value.to_le_bytes());
        }
        _ => {}
    }
}

/// 原典 0x006cd600: 16 ビット値を型コードで幅を変えて書き出しシームへ渡す。
pub fn write_typed_u16(value: u16, type_code: i32, write: &mut dyn FnMut(&[u8])) {
    match type_code {
        0 => {
            let b = value as u8;
            write(&b.to_le_bytes());
        }
        1 => {
            let s = value;
            write(&s.to_le_bytes());
        }
        2 => {
            write(&(value as u32).to_le_bytes());
        }
        _ => {}
    }
}

/// 原典 0x006daa00: 版数が 31 以上 90 未満の時だけ true。
pub fn version_in_range(version: u32) -> bool {
    if version >= 31 {
        if version < 90 {
            return true;
        }
    }
    false
}

/// 原典 0x006dac80: バイト同士が等しいかを整数で返す。
pub fn byte_equal(first: u8, second: u8) -> i32 {
    (first == second) as i32
}

/// 原典 0x006dac90: 要素へ 2 値を順に書く。
pub fn set_pair_bytes(item: &mut (u8, i32), a: u8, b: i32) {
    item.0 = a;
    item.1 = b;
}

/// 原典 0x006d8580: 参照型でフラグ 6 の時だけ 0x1C を返す。
/// セル型の分岐は空であり、結果は 0 のままである。
pub fn form_flag_code(is_refr: bool, is_cell: bool, flags: u32) -> i16 {
    if !is_refr {
        if is_cell {
            // 原典でもこの分岐は空である。
        }
    } else if (flags & 6) != 0 {
        return 0x1c;
    }
    0
}

/// 原典 0x006d43b0: 接頭辞 (二つの文字列定数の連結) と名前の前方一致。
/// 定数はシーム、比較は大文字小文字を区別しない前方比較シーム。
pub fn name_has_prefix(
    name: Option<&str>,
    prefix_a: &str,
    prefix_b: &str,
    compare_prefix: &dyn Fn(&str, &str, usize) -> i32,
) -> bool {
    let mut buffer = String::with_capacity(260);
    buffer.push_str(prefix_a);
    buffer.push_str(prefix_b);
    match name {
        None => false,
        Some(n) => compare_prefix(n, &buffer, buffer.len()) == 0,
    }
}

/// 原典 0x006d4460: 名前が 8 文字の定数と一致するか。
pub fn name_equals8(name: Option<&str>, constant8: &str, compare: &dyn Fn(&str, &str, usize) -> i32) -> bool {
    match name {
        Some(n) => compare(n, constant8, 8) == 0,
        None => false,
    }
}

/// 原典 0x006d4490: テキストが 9 文字の定数と一致するか。
pub fn text_equals9(text: Option<&str>, constant9: &str, compare: &dyn Fn(&str, &str, usize) -> i32) -> bool {
    match text {
        Some(t) => compare(t, constant9, 9) == 0,
        None => false,
    }
}

/// 原典 0x006d44c0: 予約名でないかを判定する。
/// 接頭辞検査が真なら即 false。名前が無い、または自動/クイック保存の
/// どちらの名前とも異なれば true。
pub fn is_custom_save_name(
    name: Option<&str>,
    has_prefix: &dyn Fn(Option<&str>) -> bool,
    compare: &dyn Fn(&str, &str, usize) -> i32,
) -> bool {
    if !has_prefix(name) {
        match name {
            None => return true,
            Some(n) => {
                if compare(n, "autosave", 8) != 0 && compare(n, "quicksave", 9) != 0 {
                    return true;
                }
            }
        }
    }
    false
}

/// 原典 0x006d4630: 引数解析シームで "-SAVE-" を探し、結果を保持する。
pub fn apply_save_arg(settings_flag: &mut bool, find_arg: &dyn Fn(&str, i32, i32) -> u32) {
    *settings_flag = find_arg("-SAVE-", 0, 0) > 0;
}

/// 原典 0x006d4660: 設定オブジェクトを生成し、保存引数を反映して、
/// 引数解析側へコールバックトークンを登録する。
pub fn create_settings(
    make: &mut dyn FnMut() -> Token,
    find_arg: &dyn Fn(&str, i32, i32) -> u32,
    set_flag: &mut dyn FnMut(Token, bool),
    register_callback: &mut dyn FnMut(Token),
    callback_token: Token,
) -> Token {
    let settings = make();
    let flag = find_arg("-SAVE-", 0, 0) > 0;
    set_flag(settings, flag);
    register_callback(callback_token);
    settings
}

/// 原典 0x006cda70: パス文字列整形シームの結果をそのまま返す。
pub fn copy_path_text(source: &str, format: &dyn Fn(&str) -> i32) -> i32 {
    format(source)
}

/// 原典 0x006cda90: 3 引数の生成シーム結果をそのまま返す。
pub fn make_three(a1: i32, a2: i32, a3: i32, make: &dyn Fn(i32, i32, i32) -> Token) -> Token {
    make(a1, a2, a3)
}

