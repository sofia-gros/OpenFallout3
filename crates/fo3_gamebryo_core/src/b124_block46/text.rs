//! 文字列検証・部分文字列検索・コード表の下書き群。

/// 整数文字列か。先頭が数字か '-' で、残りが全て数字なら 1。
/// 先頭が '-' で次が終端なら 0（トレースの分岐通り）。
pub fn is_integer_text(text: &str) -> i32 {
    let bytes = text.as_bytes();
    if bytes.is_empty() {
        return 0;
    }
    let first = bytes[0];
    if (first.is_ascii_digit() || first == b'-') {
        let c = if bytes.len() > 1 { bytes[1] } else { 0 };
        if c != 0 || first != b'-' {
            for &ch in &bytes[1..] {
                if ch.wrapping_sub(b'0') > 9 {
                    return 0;
                }
            }
            return 1;
        }
    }
    0
}

/// 数値文字列か。数字・'-'・'.' のみで構成され、'.' は最大 1 つ、
/// 1 文字だけの '-' や '.' は不可、空文字列は不可なら 1。
pub fn is_number_text(s: &str) -> i32 {
    let bytes = s.as_bytes();
    if bytes.is_empty() {
        return 0;
    }
    let c = bytes[0];
    if c == 0 {
        return 0;
    }
    if !((c.is_ascii_digit()) || c == b'-' || c == b'.') {
        return 0;
    }
    if bytes.len() == 1 && (c == b'-' || c == b'.') {
        return 0;
    }
    let mut dot = false;
    if c == b'.' {
        dot = true;
    }
    for &ch in &bytes[1..] {
        if ch == 0 {
            break;
        }
        if (!ch.is_ascii_digit()) && (ch != b'.' || dot) {
            return 0;
        }
        if ch == b'.' {
            dot = true;
        }
    }
    1
}

/// 文字コードの写像表（switch の写し）。該当なしは -1。
pub fn map_code(code: u8) -> i32 {
    match code {
        21 => 0,
        24 => 1,
        25 => 2,
        27 => 3,
        28 => 4,
        29 => 5,
        30 => 6,
        31 => 7,
        50 => 66,
        46 => 20,
        32 => 8,
        33 => 72,
        34 => 43,
        35 => 45,
        36 => 9,
        37 => 10,
        40 => 11,
        41 => 21,
        42 => 12,
        43 => 13,
        44 => 14,
        45 => 15,
        20 => 16,
        19 => 17,
        47 => 18,
        52 => 19,
        18 => 25,
        91 => 46,
        13 => 24,
        39 => 23,
        38 => 22,
        74 => 26,
        75 => 27,
        76 => 28,
        77 => 29,
        78 => 30,
        48 => 31,
        79 => 32,
        51 => 33,
        81 => 35,
        22 => 34,
        23 => 44,
        4 => 36,
        82 => 37,
        5 => 38,
        85 => 39,
        86 => 40,
        87 => 41,
        97 => 64,
        88 => 42,
        94 => 47,
        95 => 48,
        71 => 49,
        73 => 50,
        93 => 51,
        7 => 52,
        12 => 53,
        11 => 54,
        9 => 55,
        8 => 56,
        49 => 57,
        53 => 58,
        54 => 59,
        14 => 67,
        102 => 71,
        16 => 70,
        _ => -1,
    }
}

/// 大小無視の部分文字列検索。文字の折り畳みは名前つきシーム（引数）。
/// 見つかれば開始位置、なければ None。
pub fn find_substring_folded(
    text: &[u8],
    pattern: &[u8],
    fold: impl Fn(u8) -> u8,
) -> Option<usize> {
    let text_len = text.len() as i32;
    let pat_len = pattern.len() as i32;
    let mut i = 0i32;
    while i < text_len - pat_len + 1 {
        let mut j = 0i32;
        while j < pat_len {
            if fold(text[(i + j) as usize]) != fold(pattern[j as usize]) {
                break;
            }
            j += 1;
        }
        if j == pat_len {
            return Some(i as usize);
        }
        i += 1;
    }
    None
}
