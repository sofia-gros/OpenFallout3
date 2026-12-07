//! 値スロットへの添え字付き書き込み、型述語、比較関数の下書き群。

/// 18 要素の値スロット: 添え字が 17 以下なら書き込む。
pub fn set_indexed_value_18(values: &mut [i32; 18], index: u32, value: i32) {
    if index <= 17 {
        values[index as usize] = value;
    }
}

/// 6 要素の値スロット: 添え字が 5 以下なら書き込む。
pub fn set_indexed_value_6(values: &mut [i32; 6], index: u32, value: i32) {
    if index <= 5 {
        values[index as usize] = value;
    }
}

/// 5 要素の値スロット: 添え字が 4 以下なら書き込む。
pub fn set_indexed_value_5(values: &mut [i32; 5], index: u32, value: i32) {
    if index <= 4 {
        values[index as usize] = value;
    }
}

/// 16 要素の値スロット: 添え字が 15 以下なら書き込む。
pub fn set_indexed_value_16(values: &mut [i32; 16], index: u32, value: i32) {
    if index <= 15 {
        values[index as usize] = value;
    }
}

/// 21 要素の値スロット: 添え字が 20 以下なら書き込む。
pub fn set_indexed_value_21(values: &mut [i32; 21], index: u32, value: i32) {
    if index <= 20 {
        values[index as usize] = value;
    }
}

/// 13 要素の値スロット: 添え字が 12 以下なら書き込む。
pub fn set_indexed_value_13(values: &mut [i32; 13], index: u32, value: i32) {
    if index <= 12 {
        values[index as usize] = value;
    }
}

/// 6 要素のスロット群（構造体中ほどのフィールド）: 添え字が 5 以下なら書き込む。
pub fn set_indexed_slot_6(slots: &mut [i32; 6], index: u32, value: i32) {
    if index <= 5 {
        slots[index as usize] = value;
    }
}

/// 型番号の述語: 0..=16 と 25, 26, 27 が真。
pub fn is_known_item_type(kind: i32) -> i32 {
    if kind == 0
        || kind == 1
        || kind == 2
        || kind == 3
        || kind == 4
        || kind == 5
        || kind == 6
        || kind == 7
        || kind == 8
        || kind == 9
        || kind == 10
        || kind == 11
        || kind == 12
        || kind == 13
        || kind == 14
        || kind == 15
        || kind == 25
        || kind == 26
        || kind == 16
        || kind == 27
    {
        return 1;
    }
    0
}

/// 修理リストの並び替え比較: タイルの有効フラグ（反転）→ 数値の大小 → 特殊フラグ。
/// 両側とも無効なら最後に結果を反転する。
pub fn compare_repair_entries(
    a_tile_enabled: &mut dyn FnMut(u32) -> bool,
    b_tile_enabled: &mut dyn FnMut(u32) -> bool,
    a_value: &mut dyn FnMut(i32) -> f64,
    b_value: &mut dyn FnMut(i32) -> f64,
    a_flagged: &mut dyn FnMut(i32) -> bool,
    b_flagged: &mut dyn FnMut(i32) -> bool,
    trait_id: u32,
) -> i32 {
    let mut result = 0;
    let left = !a_tile_enabled(trait_id);
    let right = !b_tile_enabled(trait_id);
    if left && !right {
        result = 1;
    } else if !left && right {
        return -1;
    } else {
        let value = a_value(0);
        if b_value(0) > value {
            result = 1;
        } else {
            let value = a_value(0);
            if b_value(0) < value {
                result = -1;
            } else if a_flagged(0) {
                result = -1;
            } else if b_flagged(0) {
                result = 1;
            }
        }
    }
    if left && right {
        result = -result;
    }
    result
}

/// ソートエントリ比較（別の並び替え）: フラグ有無 → 低値フラグ → 数値 → 特殊フラグ。
/// 低値フラグが両方立つ場合は数値比較の結果を反転する。
pub fn compare_sort_entries(
    a_has: bool,
    b_has: bool,
    a_low: bool,
    b_low: bool,
    a_value: &mut dyn FnMut(bool) -> f32,
    b_value: &mut dyn FnMut(bool) -> f32,
    a_flagged: &mut dyn FnMut(bool) -> bool,
    b_flagged: &mut dyn FnMut(bool) -> bool,
) -> i32 {
    let mut result;
    if a_has && !b_has {
        result = -1;
    } else if !a_has && b_has {
        result = 1;
    } else if a_low && !b_low {
        result = 1;
    } else if !a_low && b_low {
        result = -1;
    } else {
        result = if a_value(true) < b_value(true) {
            1
        } else if a_value(true) > b_value(true) {
            -1
        } else {
            0
        };
        if a_low && b_low {
            result = -result;
        }
        if result == 0 {
            if a_flagged(false) {
                result = -1;
            } else if b_flagged(false) {
                result = 1;
            }
        }
    }
    result
}

/// 修理可否の述語: 対象が使えない状態なら真を返す一連の早期判定。
#[allow(clippy::too_many_arguments)]
pub fn repair_blocked(
    has_item: bool,
    check_present: bool,
    check_ok: bool,
    item_veto: bool,
    item_blocked_call: bool,
    has_extra: bool,
    value: f64,
    threshold: f32,
    scale: f64,
    item_type: u8,
    type_value: f32,
) -> bool {
    // 正典の述語は6項: !item || (check && !check の述語) || 別チェック ||
    // item の blocked() || !追加データ取得。余分な項は置かない。
    if !has_item
        || (check_present && !check_ok)
        || item_veto
        || item_blocked_call
        || !has_extra
    {
        return true;
    }
    if value >= threshold as f64 * scale {
        return true;
    }
    if item_type == 24 && type_value <= 0.0 {
        return true;
    }
    false
}
