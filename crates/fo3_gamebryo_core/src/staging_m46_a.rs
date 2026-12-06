//! 分類・変換マップ系の下書き群。
//! 各関数は正典本文の分岐・定数・評価順序をそのまま写す。

/// 種別コードが「フラグで抑制されない限り対象」かどうかを判定する。
/// 種別 2/3/4 はフラグが立っていると対象外へ落ち、5/6 は常に対象。
pub fn item_kind_is_target(kind: Option<u8>, flag: bool) -> bool {
    let kind = match kind {
        Some(k) => k,
        None => return false,
    };
    match kind {
        2 | 3 | 4 => {
            if flag {
                return false;
            }
            true
        }
        5 | 6 => true,
        _ => false,
    }
}

/// 種別コードを大分類番号へ変換する（既定値は 4）。
pub fn form_type_class(type_code: u32) -> u32 {
    let mut result = 4u32;
    match type_code {
        0 | 10 | 19 => result = 0,
        2 | 18 => result = 1,
        4 => result = 2,
        3 | 24 => result = 3,
        16 | 17 | 22 | 23 | 25 | 28 | 29 => result = 9,
        9 | 12 | 30 | 31 => result = 5,
        6 | 7 => result = 6,
        8 => result = 8,
        1 => result = 7,
        5 | 11 | 13 | 14 | 15 | 20 | 21 | 26 | 27 => result = 4,
        _ => {}
    }
    result
}

/// 番号を小さな分類値へ変換する（該当なしは -1）。
pub fn small_category_of(n: i32) -> i32 {
    match n {
        1 | 2 => 0,
        3 => 1,
        5 => 2,
        4 => 3,
        6 => 4,
        7 => 13,
        _ => -1,
    }
}

/// 種別コードを圧縮コードへ変換する（13 以上は既定の 16、12 は変換表に無く 16 のまま）。
pub fn compressed_type_code(type_code: u32) -> u32 {
    let mut result = 16u32;
    if type_code <= 12 {
        match type_code {
            0 => result = 0,
            1 => result = 1,
            2 => result = 2,
            3 | 4 => result = 3,
            5 | 6 | 7 => result = 4,
            8 => result = 5,
            9 => result = 6,
            10 => result = 7,
            11 => result = 8,
            _ => {}
        }
    }
    result
}

/// 値が特定のコード集合に含まれるかどうか。
pub fn value_is_listed_code(value: u32) -> bool {
    let mut result = false;
    match value {
        18 | 19 | 20 | 52 | 58 | 59 | 60 | 61 => result = true,
        _ => {}
    }
    result
}

/// コード別の加算オフセットを文字コードへ適用する（対象外コードは 0）。
/// 正典の文字型は符号付きとして読み、結果は整数で返す。
pub fn offset_char_code(code: i32, ch: i32) -> i32 {
    match code {
        0 => ch + 5,
        1 => ch + 12,
        2 => ch + 32,
        3 => ch,
        4 => ch + 25,
        5 => ch + 46,
        _ => 0,
    }
}

/// コード別の減算オフセットを適用し、結果を 1 バイト文字へ切り詰める。
pub fn unoffset_char_code(code: i32, value: i32) -> i8 {
    match code {
        0 => (value - 5) as i8,
        1 => (value - 12) as i8,
        2 => (value - 32) as i8,
        3 => value as i8,
        4 => (value - 25) as i8,
        5 => (value - 46) as i8,
        _ => 0,
    }
}

/// 符号付きバイト種別が対象集合に含まれるかどうか。
pub fn signed_kind_is_listed(kind: i8) -> bool {
    let mut result = false;
    match kind {
        18 | 19 | 20 | 21 | 22 | 23 | 24 | 25 | 27 | 28 | 29 | 31 | 32 | 33 | 34 | 35 | 36 => {
            result = true
        }
        _ => {}
    }
    result
}

/// 種別コードを順序番号へ変換する（既定は 0）。
pub fn kind_order_index(type_code: i32) -> i32 {
    match type_code {
        26 => 0,
        27 => 1,
        29 => 2,
        28 => 3,
        30 => 4,
        25 => 5,
        -1 => 6,
        _ => 0,
    }
}

/// モードに応じてタイル表示更新コールバックを呼ぶ。
/// モード 4 はフォールスルーで 2 回呼ぶ点が正典どおり。
pub fn apply_tile_mode<F: FnMut(u32, f32, i32)>(mode: u32, mut apply: F) {
    match mode {
        2 => apply(0xff5, 255.0, 1),
        1 | 3 => apply(0xff5, 175.0, 1),
        4 => {
            apply(0xff5, 44.0, 1);
            apply(0xff5, 100.0, 1);
        }
        5 => apply(0xff5, 100.0, 1),
        _ => apply(0xff5, 255.0, 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_match() {
        assert_eq!(form_type_class(0), 0);
        assert_eq!(form_type_class(16), 9);
        assert_eq!(form_type_class(99), 4);
        assert_eq!(compressed_type_code(12), 16);
        assert_eq!(compressed_type_code(3), 3);
        assert_eq!(compressed_type_code(13), 16);
        assert!(value_is_listed_code(52));
        assert!(!value_is_listed_code(51));
        assert_eq!(offset_char_code(2, 10), 42);
        assert_eq!(unoffset_char_code(2, 42), 10);
        assert_eq!(small_category_of(7), 13);
        assert_eq!(small_category_of(0), -1);
        assert_eq!(kind_order_index(-1), 6);
        assert_eq!(kind_order_index(28), 3);
        assert!(item_kind_is_target(Some(2), false));
        assert!(!item_kind_is_target(Some(2), true));
        assert!(item_kind_is_target(Some(5), true));
        assert!(!item_kind_is_target(None, false));
        let mut calls = Vec::new();
        apply_tile_mode(4, |a, b, c| calls.push((a, b, c)));
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].1, 44.0);
        assert_eq!(calls[1].1, 100.0);
    }
}
