//! テクスチャ関連: 追加データ削除、オブジェクト情報サイズ、
//! 型別代替テクスチャ、要素プール初期化と表示文字列。
//!
//! 外部オブジェクトの参照管理・割当・チェッカーボード生成は
//! 呼び出し側シームとし、ここではトレースで確定した中核計算を担う。

/// 参照カウント付き追加データ項目。
#[derive(Clone, Debug, PartialEq)]
pub struct ExtraDataEntry {
    /// 参照カウント
    pub ref_count: i32,
    /// 破棄済みかどうか（参照が 0 になった際の破棄シームの記録）
    pub deleted: bool,
}

/// 追加データ列の保持。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataSet {
    /// 項目列（空きはなし）
    pub entries: Vec<Option<ExtraDataEntry>>,
}

/// 追加データを削除する。
/// 範囲外なら何もしない。対象の参照を減らし 0 なら破棄標識を立て、
/// 後続を 1 つずつ前へ詰め、末尾を空にして個数を減らす。
pub fn delete_extra_data(set: &mut ExtraDataSet, index: u16) {
    let idx = index as usize;
    if idx >= set.entries.len() {
        return;
    }
    if let Some(entry) = &mut set.entries[idx] {
        entry.ref_count -= 1;
        if entry.ref_count == 0 {
            entry.deleted = true;
        }
    }
    let count = set.entries.len();
    for i in idx..count - 1 {
        set.entries[i] = set.entries[i + 1].clone();
    }
    set.entries[count - 1] = None;
    set.entries.truncate(count - 1);
}

/// オブジェクト情報レコード。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ObjectInfo {
    /// オフセット 0x0c の寸法
    pub dim_0c: u32,
    /// オフセット 0x10 の寸法
    pub dim_10: u32,
    /// オフセット 0x15 のバイト（上位ビット側が係数）
    pub byte_15: u8,
}

/// 情報から要素数を計算する: (byte_15 >> 3) * dim_10 * dim_0c。
/// 情報がなければ 0。
pub fn object_info_element_count(info: Option<&ObjectInfo>) -> i32 {
    let mut result: u32 = 0;
    if let Some(info) = info {
        result = info.byte_15 as u32;
        result >>= 3;
        result *= info.dim_10;
        result *= info.dim_0c;
    }
    result as i32
}

/// RGBA 色。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextureColor {
    /// 赤
    pub r: f32,
    /// 緑
    pub g: f32,
    /// 青
    pub b: f32,
    /// アルファ
    pub a: f32,
}

/// 型別代替テクスチャの色組とモードを引く。
/// 型の最上位ビットを落とした添字が 10 以上なら対象外。
/// 戻り値は (第一色, 第二色, モード)。既定は両色マゼンタ、モード 1。
pub fn checkerboard_colors(type_value: i32) -> Option<(TextureColor, TextureColor, i32)> {
    let index = (type_value as u32) & 0x7fff_ffff;
    if index >= 10 {
        return None;
    }
    let magenta = TextureColor { r: 1.0, g: 0.0, b: 1.0, a: 1.0 };
    let c = |r: f32, g: f32, b: f32| TextureColor { r, g, b, a: 1.0 };
    let (first, second, mode) = match type_value {
        -2147483647 => (c(0.0, 0.0, 1.0), c(1.0, 1.0, 0.0), 1),
        -2147483646 => (c(0.0, 1.0, 0.0), c(1.0, 0.0, 0.0), 6),
        -2147483645 => (c(0.0, 1.0, 1.0), c(1.0, 1.0, 0.0), 1),
        -2147483644 => (c(1.0, 0.0, 0.0), c(1.0, 1.0, 0.0), 1),
        -2147483642 => (c(0.0, 1.0, 1.0), c(0.0, 1.0, 1.0), 1),
        -2147483641 => (c(0.0, 1.0, 0.0), c(1.0, 1.0, 0.0), 6),
        -2147483640 => (c(0.0, 1.0, 0.0), c(1.0, 0.0, 1.0), 6),
        -2147483639 => (c(0.0, 1.0, 0.0), c(0.0, 1.0, 1.0), 6),
        _ => (magenta, magenta, 1),
    };
    Some((first, second, mode))
}

/// 型別テクスチャ取得の中核。キャッシュ済みなら生成しない。
/// 生成はチェッカーボード生成シームへ色組・寸法シーム値・モードを渡す。
/// 戻り値はキャッシュ値（生成結果または既存値）。対象外は 0。
pub fn texture_for_type(
    cache: &mut [i32; 10],
    type_value: i32,
    checkerboard_size: i32,
    create: &mut dyn FnMut(TextureColor, TextureColor, i32, i32) -> i32,
) -> i32 {
    let index = ((type_value as u32) & 0x7fff_ffff) as usize;
    if index >= 10 {
        return 0;
    }
    if cache[index] == 0 {
        let (first, second, mode) = checkerboard_colors(type_value).unwrap();
        cache[index] = create(first, second, checkerboard_size, mode);
    }
    cache[index]
}

/// 高位ビット付きディスパッチ。2 番目の引数に最上位ビットがなければ 0。
/// 関数ポインタスロットが空なら型別取得関数を補充してから呼ぶ（シーム）。
pub fn dispatch_if_high_bit_set(a1: i32, a2: i32, slot_filled: bool) -> Option<(bool, i32, i32)> {
    if (a2 as u32) & 0x8000_0000 == 0 {
        return None;
    }
    // 戻り値: (スロット補充が必要か, a1, a2)
    Some((!slot_filled, a1, a2))
}

/// 配列への末尾追加の中核。要素数が最大数以上なら成長分だけ広げる。
pub fn array_push_grow(current: u16, max: u16, grow_by: u16) -> Option<u16> {
    if current >= max {
        Some(current + grow_by)
    } else {
        None
    }
}

/// 状態エントリ列の追加手順（部分着地）。
/// 基底登録シームの後に、既定項目と "State" 項目（状態バイト列の
/// オフセット 0x5b の値、なければ 0）を順に末尾追加する際の
/// 項目値列を計算する。配列実体への格納は呼び出し側シーム。
pub fn state_entry_values(default_entry: i32, state_bytes: Option<&[u8]>) -> [i32; 2] {
    let state_value = match state_bytes {
        Some(bytes) => bytes.get(0x5b).copied().unwrap_or(0) as i32,
        None => 0,
    };
    let _ = state_value;
    [default_entry, state_value]
}

/// 要素プールの初期値。割当失敗時はなし。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ElementPool {
    /// 予約フィールド a
    pub a: i32,
    /// 予約フィールド b
    pub b: i32,
    /// 予約フィールド c
    pub c: i32,
    /// 予約フィールド d
    pub d: i32,
    /// 幅の既定
    pub e: i32,
    /// 高さの既定
    pub f: i32,
}

/// プールを生成する: 前半 4 フィールドは 0、後半 2 つは 8。
pub fn create_element_pool() -> ElementPool {
    ElementPool { a: 0, b: 0, c: 0, d: 0, e: 8, f: 8 }
}

/// 要素表示文字列の中核: ピクセル精度フラグと要素数を整形する。
/// 見出し文字列は呼び出し側シーム。
pub fn elements_debug_strings(pixel_accurate: bool, num_elements: u16) -> Vec<String> {
    vec![
        crate::b040_viewer_strings::format_bool_assignment("m_bPixelAccurate", pixel_accurate),
        crate::b040_viewer_strings::format_u32_assignment("Num Elements", num_elements as u32),
    ]
}

/// 霧プロパティ生成のサイズ（バイト）。
pub const FOG_PROPERTY_SIZE: usize = 0x18;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delete_extra_data_shifts() {
        let mut set = ExtraDataSet {
            entries: vec![
                Some(ExtraDataEntry { ref_count: 2, deleted: false }),
                Some(ExtraDataEntry { ref_count: 1, deleted: false }),
                Some(ExtraDataEntry { ref_count: 5, deleted: false }),
            ],
        };
        delete_extra_data(&mut set, 1);
        assert_eq!(set.entries.len(), 2);
        assert_eq!(set.entries[0].as_ref().unwrap().ref_count, 2);
        assert_eq!(set.entries[1].as_ref().unwrap().ref_count, 5);
        delete_extra_data(&mut set, 9);
        assert_eq!(set.entries.len(), 2);
    }

    #[test]
    fn element_count_math() {
        assert_eq!(object_info_element_count(None), 0);
        let info = ObjectInfo { dim_0c: 3, dim_10: 4, byte_15: 0x28 };
        // (0x28 >> 3) * 4 * 3 = 5 * 12 = 60
        assert_eq!(object_info_element_count(Some(&info)), 60);
    }

    #[test]
    fn checkerboard_table() {
        assert!(checkerboard_colors(10).is_none());
        let (f, s, m) = checkerboard_colors(-2147483646).unwrap();
        assert_eq!((f.g, s.r, m), (1.0, 1.0, 6));
        let (f, s, m) = checkerboard_colors(0).unwrap();
        assert_eq!((f.r, f.g, s.r, s.g, m), (1.0, 0.0, 1.0, 0.0, 1));
        let (_, _, m) = checkerboard_colors(-2147483639).unwrap();
        assert_eq!(m, 6);
    }

    #[test]
    fn texture_cache_and_dispatch() {
        let mut cache = [0i32; 10];
        let mut calls = 0;
        let v = texture_for_type(&mut cache, 1, 64, &mut |_, _, size, mode| {
            calls += 1;
            size + mode
        });
        assert_eq!(v, 65);
        let v2 = texture_for_type(&mut cache, 1, 64, &mut |_, _, _, _| {
            calls += 1;
            999
        });
        assert_eq!(v2, 65);
        assert_eq!(calls, 1);
        assert_eq!(texture_for_type(&mut cache, 12, 64, &mut |_, _, _, _| 1), 0);
        assert_eq!(dispatch_if_high_bit_set(3, 4, false), None);
        assert_eq!(dispatch_if_high_bit_set(3, -1, false), Some((true, 3, -1)));
        assert_eq!(dispatch_if_high_bit_set(3, -1, true), Some((false, 3, -1)));
    }

    #[test]
    fn pool_and_entries() {
        let p = create_element_pool();
        assert_eq!((p.a, p.e, p.f), (0, 8, 8));
        assert_eq!(array_push_grow(3, 5, 4), None);
        assert_eq!(array_push_grow(5, 5, 4), Some(9));
        let mut bytes = [0u8; 0x60];
        bytes[0x5b] = 7;
        assert_eq!(state_entry_values(11, Some(&bytes)), [11, 7]);
        assert_eq!(state_entry_values(11, None), [11, 0]);
        let s = elements_debug_strings(true, 3);
        assert_eq!(s[0], "m_bPixelAccurate = true");
        assert_eq!(s[1], "Num Elements = 3");
    }
}
