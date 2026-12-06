//! B025 ドラフト: 凸ピースメッシュ形状のキー走査・ビット検査と、
//! 単純接触コンストレイントデータの補助関数群。
//!
//! キー範囲計算・ビット検査・バイト配列の置換追加のような純粋計算は
//! トレース通りに写し、アロケータや基底呼び出しは名前付きシームとして
//! 明示する。

// ------------------------------------------------------------ 凸ピースメッシュ

/// 次のキーを返す。原典トレース: 形状の最大キー = 基準値 (+0x24) と
/// 開始値 (+0x18) の和。キー + 1 が最大以上なら -1、そうでなければ
/// キー + 1 を返す。
pub fn convex_piece_next_key(key: i32, shape_base: i32, shape_start: i32) -> i32 {
    let max_key = shape_base + shape_start;
    let mut next_key = key + 1;
    if next_key >= max_key {
        next_key = -1;
    }
    next_key
}

/// ビット配列からの 1 ビット読み取り。原典トレース: ワード番号は
/// ビット番号 / 31、ワード内ビットは ビット番号 % 31。配列の先頭要素が
/// ワード数オフセットとして使われ、対象ワードとマスクの論理積が
/// 非ゼロかどうかを結果バイトへ書く。
pub fn convex_piece_read_bit(bits: &[i32], bit_index: u32) -> bool {
    let word_index = bit_index / 31;
    let bit_within_word = bit_index % 31;
    let mask = 1u32 << bit_within_word;
    (bits[(bits[0] + word_index as i32 + 1) as usize] as u32 & mask) != 0
}

/// 統計収集への登録項目数。原典トレース: 頂点・材質・インデックスの
/// 3 つのストリーム配列と表示メッシュ子オブジェクトを登録し、最後に
/// クラス登録 (シーム) を呼ぶ。戻り値は登録される配列の数。
pub fn convex_piece_statistics_array_count() -> usize {
    3
}

// ------------------------------------------------------------ 接触コンストレイント

/// 真を設定する補助。原典トレース: 対象へ true を書く。
pub fn contact_set_true(target: &mut bool) {
    *target = true;
}

/// 値ペアをゼロ初期化する補助。原典トレース: 2 要素とも 0 を書く。
pub fn contact_zero_pair(values: &mut [i32; 2]) {
    values[0] = 0;
    values[1] = 0;
}

/// 固定の戻り値 11 を返す補助 (種別数クエリ相当)。
pub fn contact_type_count() -> i32 {
    11
}

/// 常に 0 を返す補助 (引数は不使用)。
pub fn contact_always_zero(_arg: i32) -> i32 {
    0
}

/// アトムへの委譲。原典トレース: 保持するアトム (+0x28) と、その
/// アトムの 2 バイト目にある値を引数と共に内部関数 (シーム) へ渡す。
pub fn contact_forward_to_atom(
    atom_id: u64,
    atom_second_field: u16,
    arg: u32,
    forward: impl FnOnce(u64, u16, u32),
) {
    forward(atom_id, atom_second_field, arg);
}

/// 置換または追加 (バイト版)。原典トレース: 末尾から走査して 0xff の
/// スロットがあればそこへ書いてその番号を返す。無ければ、長さが
/// 容量 (上位 2 ビットを除いた値) と等しい場合に拡張 (シーム) してから
/// 末尾へ追加し、新しい長さ - 1 を返す。
pub struct ReplaceAppendArray {
    /// データ列。
    pub data: Vec<u8>,
    /// 容量状態 (上位 2 ビットはフラグ)。
    pub capacity_state: u32,
}

impl ReplaceAppendArray {
    /// 現在の長さ。
    pub fn len(&self) -> usize {
        self.data.len()
    }
    /// 空かどうか。
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
    /// 置換または追加の本体。拡張はシーム。
    pub fn replace_or_append(&mut self, value: u8, grow: impl FnOnce(&mut Self)) -> u32 {
        let mut i = self.data.len() as i32 - 1;
        while i >= 0 {
            if self.data[i as usize] == 0xff {
                self.data[i as usize] = value;
                return i as u32;
            }
            i -= 1;
        }
        if self.data.len() as u32 == (self.capacity_state & 0x3fff_ffff) {
            grow(self);
        }
        self.data.push(value);
        (self.data.len() - 1) as u32
    }
}

/// 接触点追加時のスキーマ最大サイズ。原典トレース: 新規個数を n として
/// 0xa0 + (n >> 1) * 0x70 + (n & 1) * 0x30。
pub fn contact_schema_max_size(new_size: i32) -> i32 {
    0xa0 + (new_size >> 1) * 0x70 + (new_size & 1) * 0x30
}

/// 接触点プロパティの初期フラグ。原典トレース: 新規プロパティは
/// 累積インパルス 0・インパルス制限 0・フラグ 1 で初期化され、既存の
/// 直前プロパティがあり (個数 > 0)、そのフラグに 2 が無く補助フラグが
/// 0 の場合はフラグ 3 になる。
pub fn contact_initial_property_flags(
    size: i32,
    previous_flags: Option<(u8, u16)>,
) -> u8 {
    let mut flags = 1u8;
    if size > 0 {
        if let Some((prev_flags, prev_aux)) = previous_flags {
            if (prev_flags & 2) == 0 && prev_aux == 0 {
                flags = 3;
            }
        }
    }
    flags
}

/// スキーマへ追加される要素の種別。原典トレース: 個数がちょうど 1 の
/// とき 0x20 を 1 個、新規個数が奇数のとき 0x30 を 1 個、そうでなければ
/// 0x40 を 1 個追加する。
pub fn contact_schema_element_kind(size: i32, new_size: i32) -> u32 {
    if size == 1 {
        0x20
    } else if new_size & 1 != 0 {
        0x30
    } else {
        0x40
    }
}

/// 接触コンストレイント関連のレイアウト定数 (データ行トレース由来)。
pub mod contact_layout {
    /// 接触アトム内の接触点プロパティのストライドは可変 (アトム保持)。
    /// プロパティ構造: 累積インパルスとインパルス制限は各 4 バイト浮動小数。
    pub const PROPERTY_FLOAT_FIELDS: usize = 2;
    /// 接触点は位置と分離法線の 2 つの 4 成分ベクトルで構成される。
    pub const CONTACT_POINT_VECTORS: usize = 2;
    /// 既定の無効化距離などの定数はデータ行に注記されるのみで値の
    /// 一部 (0.3、1/128 など) が判明しているため、ここでは注記値のみ置く。
    pub const ANNOTATED_SLIP_VALUE: f32 = 0.3;
    /// 注記された逆数定数 1/128。
    pub const ANNOTATED_RECIPROCAL_128: f64 = 0.0078125;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_key_wraps_at_max() {
        // 最大 = 10 + 5 = 15。14 の次は -1、13 の次は 14
        assert_eq!(convex_piece_next_key(13, 10, 5), 14);
        assert_eq!(convex_piece_next_key(14, 10, 5), -1);
        assert_eq!(convex_piece_next_key(0, 10, 5), 1);
    }

    #[test]
    fn read_bit_uses_31_bit_words() {
        // 先頭要素 1 がオフセット。ビット 31 はワード番号 1 のビット 0 で、
        // 参照先は bits[1 + 1 + 1] = bits[3]。
        let bits = [1i32, 0, 0, 1];
        assert!(convex_piece_read_bit(&bits, 31));
        assert!(!convex_piece_read_bit(&bits, 0));
    }

    #[test]
    fn replace_or_append_finds_sentinel_first() {
        let mut array = ReplaceAppendArray { data: vec![5, 0xff, 7], capacity_state: 3 };
        let index = array.replace_or_append(9, |_| panic!("grow must not run"));
        assert_eq!(index, 1);
        assert_eq!(array.data, vec![5, 9, 7]);
    }

    #[test]
    fn replace_or_append_appends_and_grows() {
        let mut array = ReplaceAppendArray { data: vec![5], capacity_state: 1 };
        let mut grew = false;
        let index = array.replace_or_append(9, |_| grew = true);
        assert!(grew);
        assert_eq!(index, 1);
        assert_eq!(array.data, vec![5, 9]);
    }

    #[test]
    fn schema_size_and_flags_literals() {
        // n=3: 0xa0 + 1*0x70 + 1*0x30 = 160+112+48 = 320
        assert_eq!(contact_schema_max_size(3), 320);
        // n=2: 160 + 112 + 0 = 272
        assert_eq!(contact_schema_max_size(2), 272);
        assert_eq!(contact_initial_property_flags(0, None), 1);
        assert_eq!(contact_initial_property_flags(2, Some((0, 0))), 3);
        assert_eq!(contact_initial_property_flags(2, Some((2, 0))), 1);
        assert_eq!(contact_schema_element_kind(1, 2), 0x20);
        assert_eq!(contact_schema_element_kind(0, 3), 0x30);
        assert_eq!(contact_schema_element_kind(0, 4), 0x40);
    }

    #[test]
    fn trivial_helpers_match_trace() {
        let mut flag = false;
        contact_set_true(&mut flag);
        assert!(flag);
        let mut pair = [5, -3];
        contact_zero_pair(&mut pair);
        assert_eq!(pair, [0, 0]);
        assert_eq!(contact_type_count(), 11);
        assert_eq!(contact_always_zero(123), 0);
    }
}
