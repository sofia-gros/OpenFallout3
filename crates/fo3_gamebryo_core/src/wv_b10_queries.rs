//! 比較・検索・条件評価・文字列走査などの問い合わせ処理。
//! 未確定の外部呼び出しは継ぎ目（クロージャ）として渡し、本体側の
//! 条件評価・計算・代入の順序は正典どおりに保つ。

/// 値で比較されるエントリ。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ValueEntry {
    /// オフセット 0x00 の語。
    pub word_at_0x00: u32,
    /// オフセット 0x04 の値。
    pub value_at_0x04: u32,
}

/// 2 つのエントリを値で比較する。大きい方が先なら -1、
/// 小さい方が先なら 1、等しければ 0。
pub fn compare_entries_by_value(first: &ValueEntry, second: &ValueEntry) -> i32 {
    if first.value_at_0x04 > second.value_at_0x04 {
        return -1;
    }
    (first.value_at_0x04 < second.value_at_0x04) as i32
}

/// 基底フォームへのリンクを持つ参照。
#[derive(Debug, Clone, Copy, Default)]
pub struct ReferenceWithBase<'a> {
    /// オフセット 0x1c の基底フォーム。
    pub base: Option<&'a BaseFormView>,
}

/// 基底フォームの見え方。
#[derive(Debug, Clone, Copy, Default)]
pub struct BaseFormView {
    /// オフセット 0x04 の種別バイト。
    pub type_at_0x04: u8,
}

/// 参照の基底種別が一覧（13、21、27、28、32、33、37、38、39、44、45）
/// のいずれかなら真を返す。参照や基底がなければ偽。
pub fn reference_base_type_is_listed(reference: Option<&ReferenceWithBase>) -> bool {
    let mut result = false;
    if let Some(reference) = reference {
        if let Some(base) = reference.base {
            match base.type_at_0x04 as u32 {
                13 | 21 | 27 | 28 | 32 | 33 | 37 | 38 | 39 | 44 | 45 => {
                    result = true;
                }
                _ => {}
            }
        }
    }
    result
}

/// 種別の下位バイトが 57 または 68 なら真、それ以外は継ぎ目の判定に委ねる。
pub fn form_type_is_special(kind: u32, fallback: &mut dyn FnMut(u32) -> bool) -> bool {
    if (kind as u8) == 57 {
        return true;
    }
    if (kind as u8) == 68 {
        return true;
    }
    fallback(kind)
}

/// 範囲情報。境界は小数で保持され、使うときに整数へ切り捨ててから
/// 4096 分の 1 単位へ変換する。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CellBounds {
    /// 最小 x。
    pub min_x: f32,
    /// 最小 y。
    pub min_y: f32,
    /// 最大 x。
    pub max_x: f32,
    /// 最大 y。
    pub max_y: f32,
}

/// 供給元から範囲を引き、座標のセル番号を返す。範囲がなければ -1、
/// 範囲外でも -1。
pub fn cell_index_from_bounds(source: usize, x: i32, y: i32, lookup: &mut dyn FnMut(usize) -> Option<CellBounds>) -> i32 {
    let bounds = match lookup(source) {
        Some(bounds) => bounds,
        None => return -1,
    };
    let min_x = (bounds.min_x as i32) >> 12;
    let min_y = (bounds.min_y as i32) >> 12;
    let max_x = (bounds.max_x as i32) >> 12;
    if x > max_x || x < min_x {
        return -1;
    }
    let max_y = (bounds.max_y as i32) >> 12;
    if y > max_y || y < min_y {
        return -1;
    }
    (max_x - min_x + 1) * (y - min_y) - min_x + x
}

/// マップ引きの継ぎ目経由でセルを引く。引き成功時は結果を、
/// 失敗時は空を返す。
pub fn map_lookup_cell(key: u32, lookup: &mut dyn FnMut(u32, &mut Option<u32>) -> bool) -> Option<u32> {
    let mut result: Option<u32> = None;
    if lookup(key, &mut result) {
        result
    } else {
        None
    }
}

/// オフセット 0x30 の語を持つ保持者。
#[derive(Debug, Clone, Copy, Default)]
pub struct WordHolder {
    /// オフセット 0x30 の語。
    pub value_at_0x30: u32,
}

/// 保持者が存在すればその語への参照を、なければ空を返す。
pub fn word_reference_if_present(holder: Option<&WordHolder>) -> Option<&u32> {
    holder.map(|holder| &holder.value_at_0x30)
}

/// 結果へ 0.0 を書いて真を返す条件。
pub fn condition_write_zero(_first: u32, _second: u32, _third: u32, result: &mut f64) -> bool {
    *result = 0.0;
    true
}

/// 2 つのアドレスが両方とも有効で互いに異なれば結果へ 1.0、
/// そうでなければ 0.0 を書いて真を返す条件。
/// アドレス 0 は空を表す。
pub fn condition_distinct_addresses(first: usize, second: usize, _unused: i32, result: &mut f64) -> bool {
    if first != 0 && first != second {
        *result = 1.0;
    } else {
        *result = 0.0;
    }
    true
}

/// 小数テーブルと件数を持つ保持者。
#[derive(Debug, Clone, Default)]
pub struct ScalarTable {
    /// テーブル本体。
    pub data: Vec<f32>,
    /// 件数。
    pub count: u32,
}

impl ScalarTable {
    /// 添字が件数未満ならその値を倍精度で、そうでなければ 0.0 を返す。
    pub fn value_at(&self, index: u32) -> f64 {
        if index < self.count {
            self.data[index as usize] as f64
        } else {
            0.0
        }
    }
}

/// オフセット 0xb4 のテーブルと 0xb8 の件数を持つ保持者。
#[derive(Debug, Clone, Default)]
pub struct IndexedFloatTable {
    /// テーブル本体。
    pub values: Vec<f32>,
    /// 件数。
    pub count_at_0xb8: u32,
}

impl IndexedFloatTable {
    /// 添字が 0x11 未満かつ件数未満ならその値を、そうでなければ 0.0 を返す。
    pub fn value_at(&self, index: i32) -> f32 {
        if index < 0x11 && (index as u32) < self.count_at_0xb8 {
            self.values[index as usize]
        } else {
            0.0
        }
    }
}

/// 小数へのポインタがあればその値を、なければ 0.0 を返す。
pub fn optional_float_value(value: Option<&f32>) -> f32 {
    let result;
    if let Some(value) = value {
        result = *value;
    } else {
        result = 0.0f32;
    }
    result
}

/// 有効フラグと状態バイトを持つ保持者。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EnabledState {
    /// 有効フラグ。
    pub enabled: bool,
    /// 状態バイト。
    pub state: u8,
}

impl EnabledState {
    /// 有効フラグと入力の両方が真なら 1、そうでなければ 0 を状態へ書き、
    /// その値を返す。
    pub fn update_with_input(&mut self, input: bool) -> i32 {
        let result = if self.enabled && input { 1 } else { 0 };
        self.state = result as u8;
        result
    }
}

/// オフセット 0x2c と 0x30 の両方が空なら 1、そうでなければ 0 を返す。
pub fn both_values_absent(value_at_0x2c: usize, value_at_0x30: usize) -> i32 {
    if value_at_0x30 == 0 && value_at_0x2c == 0 {
        return 1;
    }
    0
}

/// オフセット 0x44、0x48、0x4c、0x50 の 4 語のいずれかが探す値と
/// 一致すれば 1、そうでなければ 0 を返す。
pub fn any_of_four_words_matches(words_at_0x44: [i32; 4], needle: i32) -> i32 {
    if words_at_0x44[0] == needle || words_at_0x44[1] == needle || words_at_0x44[2] == needle || words_at_0x44[3] == needle {
        return 1;
    }
    0
}

/// レコード種別の受理判定。モードが 1 のときだけ、種別
/// 0、1、2、3、9、10 を受理する。
pub fn record_type_accepted(record_type: u32, mode: i32) -> bool {
    let mut accepted = false;
    if mode == 1 {
        match record_type {
            0 | 1 | 2 | 3 | 9 | 10 => {
                accepted = true;
            }
            _ => {}
        }
    }
    accepted
}

/// 文字列中の丸括弧の対応が取れていれば真を返す。
/// 文字列はヌル終端として扱い、開始オフセットから走査する。
pub fn parentheses_balanced(text: &[u8], offset: usize) -> bool {
    let mut index = offset;
    let mut depth: i32 = 0;
    while index < text.len() && text[index] != 0 {
        match text[index] {
            b'(' => depth += 1,
            b')' => depth -= 1,
            _ => {}
        }
        index += 1;
    }
    if depth != 0 {
        return false;
    }
    true
}

/// 区切り文字（タブ、空白、コンマ）を読み飛ばし、オフセットを進める。
/// 文字列はヌル終端として扱う。
pub fn skip_separator_bytes(text: &[u8], offset: &mut u32) {
    loop {
        match text[*offset as usize] {
            9 | 0x20 | 0x2c => {
                *offset += 1;
            }
            _ => return,
        }
    }
}

/// 点の平行移動と中心基準の拡縮を行う変換状態。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PointTransform {
    /// 拡縮率。
    pub scale: f32,
    /// x オフセット。
    pub offset_x: f32,
    /// y オフセット。
    pub offset_y: f32,
    /// 最小 x。
    pub min_x: f32,
    /// 最小 y。
    pub min_y: f32,
    /// 最大 x。
    pub max_x: f32,
    /// 最大 y。
    pub max_y: f32,
}

impl PointTransform {
    /// 点へ変換を適用する。逆変換なら先にオフセットを引いてから
    /// 逆率で拡縮し、正変換なら拡縮の後にオフセットを足す。
    pub fn apply_to_point(&self, point: &mut [f32; 3], inverse: bool) {
        if inverse {
            point[0] -= self.offset_x;
            point[1] -= self.offset_y;
        }
        if self.scale != 1.0 && self.scale != 0.0 {
            let mut center = [self.max_x + self.min_x, self.min_y + self.max_y, 0.0f32];
            center[0] *= 0.5;
            center[1] *= 0.5;
            center[2] *= 0.5;
            let mut delta = [point[0] - center[0], point[1] - center[1], point[2] - center[2]];
            let factor = if inverse { 1.0 / self.scale } else { self.scale };
            delta[0] *= factor;
            delta[1] *= factor;
            delta[2] *= factor;
            point[0] = center[0] + delta[0];
            point[1] = center[1] + delta[1];
            point[2] = center[2] + delta[2];
        }
        if !inverse {
            point[0] += self.offset_x;
            point[1] += self.offset_y;
        }
    }
}

/// 16 バイトの項目。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StackItem {
    /// 4 語の内容。
    pub words: [u32; 4],
}

/// 項目 32 個と件数を持つスタック。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ItemStack {
    /// 項目の配列。
    pub items: [StackItem; 32],
    /// 件数。
    pub count: u32,
}

impl ItemStack {
    /// 件数位置の項目を取り出し、件数を 1 減らして返す。
    pub fn pop_at_count(&mut self) -> StackItem {
        let index = self.count;
        let item = self.items[index as usize];
        self.count = index - 1;
        item
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_entries() {
        let a = ValueEntry { word_at_0x00: 0, value_at_0x04: 5 };
        let b = ValueEntry { word_at_0x00: 0, value_at_0x04: 3 };
        assert_eq!(compare_entries_by_value(&a, &b), -1);
        assert_eq!(compare_entries_by_value(&b, &a), 1);
        assert_eq!(compare_entries_by_value(&a, &a), 0);
    }

    #[test]
    fn listed_base_types() {
        let base = BaseFormView { type_at_0x04: 27 };
        let reference = ReferenceWithBase { base: Some(&base) };
        assert!(reference_base_type_is_listed(Some(&reference)));
        let base2 = BaseFormView { type_at_0x04: 26 };
        let reference2 = ReferenceWithBase { base: Some(&base2) };
        assert!(!reference_base_type_is_listed(Some(&reference2)));
        assert!(!reference_base_type_is_listed(None));
        assert!(!reference_base_type_is_listed(Some(&ReferenceWithBase { base: None })));
    }

    #[test]
    fn special_type_short_circuit() {
        let mut calls = 0;
        {
            let mut fallback = |kind: u32| { calls += 1; kind == 999 };
            assert!(form_type_is_special(57, &mut fallback));
            assert!(form_type_is_special(68 + 256, &mut fallback));
            assert!(form_type_is_special(999, &mut fallback));
            assert!(!form_type_is_special(1, &mut fallback));
        }
        assert_eq!(calls, 2);
    }

    #[test]
    fn cell_index_bounds() {
        let mut lookup = |_: usize| Some(CellBounds { min_x: 0.0, min_y: 0.0, max_x: 8192.0, max_y: 4096.0 });
        assert_eq!(cell_index_from_bounds(0, 0, 0, &mut lookup), 0);
        assert_eq!(cell_index_from_bounds(0, 2, 1, &mut lookup), (2 + 1) * 1 - 0 + 2);
        assert_eq!(cell_index_from_bounds(0, 3, 0, &mut lookup), -1);
        assert_eq!(cell_index_from_bounds(0, 0, 2, &mut lookup), -1);
        let mut none_lookup = |_: usize| None;
        assert_eq!(cell_index_from_bounds(0, 0, 0, &mut none_lookup), -1);
    }

    #[test]
    fn map_lookup_and_holder() {
        let mut ok = |_: u32, out: &mut Option<u32>| { *out = Some(77); true };
        assert_eq!(map_lookup_cell(5, &mut ok), Some(77));
        let mut ng = |_: u32, _: &mut Option<u32>| false;
        assert_eq!(map_lookup_cell(5, &mut ng), None);
        let holder = WordHolder { value_at_0x30: 12 };
        assert_eq!(word_reference_if_present(Some(&holder)), Some(&12));
        assert_eq!(word_reference_if_present(None), None);
    }

    #[test]
    fn condition_writers() {
        let mut result = 9.0;
        assert!(condition_write_zero(1, 2, 3, &mut result));
        assert_eq!(result, 0.0);
        assert!(condition_distinct_addresses(10, 20, 0, &mut result));
        assert_eq!(result, 1.0);
        assert!(condition_distinct_addresses(0, 20, 0, &mut result));
        assert_eq!(result, 0.0);
        assert!(condition_distinct_addresses(10, 10, 0, &mut result));
        assert_eq!(result, 0.0);
    }

    #[test]
    fn tables_and_optional_values() {
        let table = ScalarTable { data: vec![1.5, 2.5], count: 2 };
        assert_eq!(table.value_at(1), 2.5);
        assert_eq!(table.value_at(2), 0.0);
        let indexed = IndexedFloatTable { values: vec![3.0; 20], count_at_0xb8: 20 };
        assert_eq!(indexed.value_at(16), 3.0);
        assert_eq!(indexed.value_at(17), 0.0);
        assert_eq!(indexed.value_at(-1), 0.0);
        assert_eq!(optional_float_value(Some(&4.5)), 4.5);
        assert_eq!(optional_float_value(None), 0.0);
    }

    #[test]
    fn state_and_word_queries() {
        let mut state = EnabledState { enabled: true, state: 9 };
        assert_eq!(state.update_with_input(true), 1);
        assert_eq!(state.state, 1);
        assert_eq!(state.update_with_input(false), 0);
        assert_eq!(both_values_absent(0, 0), 1);
        assert_eq!(both_values_absent(1, 0), 0);
        assert_eq!(any_of_four_words_matches([1, 2, 3, 4], 3), 1);
        assert_eq!(any_of_four_words_matches([1, 2, 3, 4], 9), 0);
        assert!(record_type_accepted(9, 1));
        assert!(!record_type_accepted(4, 1));
        assert!(!record_type_accepted(9, 0));
    }

    #[test]
    fn text_scans() {
        assert!(parentheses_balanced(b"a(b(c)d)e\0", 0));
        assert!(!parentheses_balanced(b"a(b\0", 0));
        assert!(parentheses_balanced(b")(\0", 2));
        let text = b"\t ,x\0";
        let mut offset = 0u32;
        skip_separator_bytes(text, &mut offset);
        assert_eq!(offset, 3);
    }

    #[test]
    fn point_transform_paths() {
        let transform = PointTransform { scale: 2.0, offset_x: 10.0, offset_y: 20.0, min_x: 0.0, min_y: 0.0, max_x: 100.0, max_y: 50.0 };
        let mut point = [50.0, 25.0, 7.0];
        transform.apply_to_point(&mut point, false);
        assert_eq!(point, [60.0, 45.0, 14.0]);
        let mut back = [60.0, 45.0, 14.0];
        transform.apply_to_point(&mut back, true);
        assert_eq!(back, [50.0, 25.0, 7.0]);
        let identity = PointTransform { scale: 1.0, offset_x: 1.0, offset_y: 2.0, ..Default::default() };
        let mut p2 = [0.0, 0.0, 0.0];
        identity.apply_to_point(&mut p2, false);
        assert_eq!(p2, [1.0, 2.0, 0.0]);
    }

    #[test]
    fn stack_pop_at_count() {
        let mut stack = ItemStack::default();
        stack.items[2] = StackItem { words: [9, 8, 7, 6] };
        stack.count = 2;
        let item = stack.pop_at_count();
        assert_eq!(item.words, [9, 8, 7, 6]);
        assert_eq!(stack.count, 1);
    }
}
