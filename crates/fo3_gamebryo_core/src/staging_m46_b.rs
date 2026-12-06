//! レコード操作・小計算系の下書き群。

/// コピー元レコードの種別に応じて 2 フィールドの入れ替え・零クリアを行う変換コピー。
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct TypedPair {
    pub kind: i8,
    pub first: i32,
    pub second: i32,
}

pub fn convert_typed_pair(dest: &mut TypedPair, src: &TypedPair) {
    dest.kind = src.kind;
    dest.first = src.second;
    match dest.kind {
        1 => {
            dest.second = src.first;
            dest.first = 0;
        }
        0 | 5 => {
            dest.second = src.first;
        }
        4 => {
            dest.second = src.first;
        }
        2 | 3 => {
            dest.second = 0;
        }
        _ => {}
    }
}

/// 種別セッタ: 値が変わったときだけ反映し、種別に応じて補助フィールドを零クリアする。
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct ModeRecord {
    pub kind: i8,
    pub aux: i32,
    pub state: i32,
}

pub fn set_mode_record_kind(record: &mut ModeRecord, new_kind: i32) {
    if new_kind as i8 != record.kind {
        record.kind = new_kind as i8;
        match record.kind {
            0 | 2 | 3 | 4 | 5 | 6 => {
                record.state = 0;
            }
            1 => {
                record.state = 0;
                record.aux = 0;
            }
            _ => {}
        }
    }
}

/// 2 つのフィールドからオフセット量を計算する（32 ビット折り返し演算）。
pub fn record_span(field_at_20: u32, field_at_30: u32) -> u32 {
    let mut result = field_at_30;
    let ecx = field_at_20;
    result = ecx.wrapping_add(result.wrapping_mul(2));
    result = result.wrapping_add(result.wrapping_mul(2));
    result = result.wrapping_add(result).wrapping_add(0x1c);
    result
}

/// 画面座標へスケールとオフセットを適用する。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct ScaledPoint {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct CoordinateScaler {
    pub scale_x: f32,
    pub scale_y: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub z: f32,
}

pub fn scale_coordinate(scaler: &CoordinateScaler, x: u32, y: u32) -> ScaledPoint {
    ScaledPoint {
        x: scaler.scale_x * x as f32 + scaler.offset_x,
        y: scaler.scale_y * y as f32 + scaler.offset_y,
        z: scaler.z,
    }
}

/// 短整数配列の先頭 count 件に目標値が含まれるか。
/// データが無い場合は count 回の走査の末に「なし」になる正典の動きを写す。
pub fn short_array_contains(data: Option<&[i16]>, count: u32, target: i16) -> u8 {
    let n = count;
    let mut i: u32 = 0;
    let found: u32;
    if n > 0 {
        loop {
            if let Some(arr) = data {
                if arr[i as usize] == target {
                    break;
                }
            }
            i += 1;
            if i >= n {
                i = 0xFFFF_FFFF;
                break;
            }
        }
        found = i;
    } else {
        found = 0xFFFF_FFFF;
    }
    if found != 0xFFFF_FFFF {
        1
    } else {
        0
    }
}

/// 短整数キー配列内を線形探索する（見つからなければ u32 の -1）。
pub fn find_short_key(data: Option<&[u16]>, size: u32, key: u16) -> u32 {
    for i in 0..size {
        if let Some(arr) = data {
            if arr[i as usize] == key {
                return i;
            }
        }
    }
    u32::MAX
}

/// 複数配列のうち index 番目の配列にキーが存在するか。
pub fn key_exists_in_array(arrays: &[Option<&[u16]>], sizes: &[u32], key: u16, index: usize) -> bool {
    find_short_key(arrays[index], sizes[index], key) != u32::MAX
}

/// 有効フラグと番兵値から有効性を返す。
pub fn record_is_active(flag: i32, sentinel: u16) -> u8 {
    if flag == 0 {
        return 0;
    }
    (sentinel != 0xffff) as u8
}

/// 2 次元点の象限順序での比較（小さい方を「前」とする）。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct QuadrantPoint {
    pub x: f32,
    pub y: f32,
}

fn quadrant_of(p: &QuadrantPoint) -> i32 {
    let mut result = 0;
    if p.y < 0.0 {
        result = 3;
    }
    if p.x < 0.0 {
        result ^= 1;
    }
    result
}

pub fn quadrant_point_precedes(own: &QuadrantPoint, other: &QuadrantPoint) -> bool {
    let own_q = quadrant_of(own);
    let theirs_q = quadrant_of(other);
    if own_q < theirs_q {
        return true;
    }
    if own_q > theirs_q {
        return false;
    }
    if own_q == 0 || own_q == 3 {
        return own.y <= other.y;
    }
    own.y >= other.y
}

/// 配列要素それぞれへリセットコールバックを順に適用する。
pub fn reset_items<T, F: FnMut(&mut T)>(items: &mut [T], mut reset: F) {
    for item in items.iter_mut() {
        reset(item);
    }
}

/// 二重間接先の整数が 4 と等しいか（間接先はデータモデル化して値を直接受ける）。
pub fn pointed_int_equals_four(pointed_value: i32) -> bool {
    pointed_value == 4
}

/// 二重間接先の整数が 3 と等しいか。
pub fn pointed_int_equals_three(pointed_value: i32) -> bool {
    pointed_value == 3
}

/// 2 成分の合計を基準値でクランプ／換算する。
pub fn scaled_sum_level(base: f32, x: f32, y: f32) -> u32 {
    let total = x + y;
    if total >= base {
        return 19;
    }
    (total * 19.0 / base) as u32
}

/// キーから添字を引き、-1 でなければ添字セッタへ委ねる。
pub fn set_value_by_key<FLookup, FSet>(key: i32, value: i32, lookup: FLookup, set: FSet) -> bool
where
    FLookup: FnOnce(i32) -> i32,
    FSet: FnOnce(i32, i32) -> bool,
{
    let index = lookup(key);
    if index == -1 {
        return false;
    }
    set(index, value)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pair_conversion() {
        let src = TypedPair { kind: 1, first: 10, second: 20 };
        let mut d = TypedPair::default();
        convert_typed_pair(&mut d, &src);
        assert_eq!(d, TypedPair { kind: 1, first: 0, second: 10 });
        let src2 = TypedPair { kind: 2, first: 10, second: 20 };
        convert_typed_pair(&mut d, &src2);
        assert_eq!(d, TypedPair { kind: 2, first: 20, second: 0 });
        let src3 = TypedPair { kind: 0, first: 7, second: 8 };
        convert_typed_pair(&mut d, &src3);
        assert_eq!(d, TypedPair { kind: 0, first: 8, second: 7 });
    }
    #[test]
    fn span_and_scale() {
        assert_eq!(record_span(1, 1), 46);
    }
    #[test]
    fn misc_checks() {
        assert_eq!(short_array_contains(Some(&[1, 2, 3]), 3, 2), 1);
        assert_eq!(short_array_contains(Some(&[1, 2, 3]), 3, 9), 0);
        assert_eq!(short_array_contains(None, 3, 1), 0);
        assert_eq!(find_short_key(Some(&[5, 6]), 2, 6), 1);
        assert_eq!(find_short_key(Some(&[5, 6]), 2, 7), u32::MAX);
        assert_eq!(record_is_active(0, 1), 0);
        assert_eq!(record_is_active(1, 0xffff), 0);
        assert_eq!(record_is_active(1, 3), 1);
        assert_eq!(scaled_sum_level(10.0, 3.0, 2.0), 9);
        assert_eq!(scaled_sum_level(10.0, 30.0, 2.0), 19);
        let p = QuadrantPoint { x: 1.0, y: 1.0 };
        let q = QuadrantPoint { x: -1.0, y: 1.0 };
        assert!(quadrant_point_precedes(&p, &q));
        assert!(pointed_int_equals_four(4));
        assert!(!pointed_int_equals_three(4));
    }
}
