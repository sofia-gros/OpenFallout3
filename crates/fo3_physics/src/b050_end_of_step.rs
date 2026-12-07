//! ステップ終了コールバック集約ユーティリティの要素計算。
//!
//! バッチの増減・並べ替え・マージなどの純計算を再現し、タイマや
//! ヒープなどの基盤は名前つきシームとして受ける。

/// オブジェクトを指す識別子。
pub type ObjectId = usize;

pub use super::b050_end_of_step_sort::quick_sort_entries;

/// 3 つの整数を持つヘッダ。要素ごとの入れ替え対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThreeIntHeader {
    /// 要素列
    pub values: [i32; 3],
}

impl ThreeIntHeader {
    /// 相手の 3 要素と 1 つずつ入れ替える。
    pub fn swap_three_ints(&mut self, other: &mut [i32; 3]) {
        for i in 0..3 {
            std::mem::swap(&mut self.values[i], &mut other[i]);
        }
    }
}

/// 対象へオブジェクトをそのまま渡す。
pub fn pass_object_to_target(target: &mut dyn FnMut(ObjectId), object: ObjectId) {
    target(object);
}

/// ワールド側の値消去を呼ぶ。
pub fn clear_value_in_world(clear: &mut dyn FnMut(ObjectId), this_id: ObjectId) {
    clear(this_id);
}

/// 2 ワードと 1 バイトで構成される等価比較対象。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WordTriple {
    /// 先頭ワード
    pub word00: i32,
    /// 第2ワード
    pub word04: i32,
    /// 第3要素
    pub value8: i32,
}

impl WordTriple {
    /// 3 要素すべてが一致する場合だけ真。
    pub fn equals(&self, other: &Self) -> bool {
        other.word00 == self.word00 && other.word04 == self.word04 && other.value8 == self.value8
    }
}

/// 通知プロパティ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NotifyProperty {
    /// フラグ
    pub flags: u32,
    /// +0x14 の追加値
    pub extra_at_14: i32,
}

/// 通知ペイロード。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Notification {
    /// 通知元
    pub source: i32,
    /// 第1値
    pub a: i32,
    /// 第2値
    pub c: i32,
    /// 種別（常に 3）
    pub kind: i32,
    /// リソースフラグ
    pub resource_flag: bool,
    /// 最後の要素か
    pub is_last: bool,
    /// 最初の要素か
    pub is_first: bool,
    /// プロパティの追加値
    pub property_extra: i32,
    /// 要素の添字
    pub index: i32,
}

/// プロパティ列を末尾から先頭へ走査し、フラグ 1 を持つ要素か
/// リソースフラグが立つ場合に通知する。
pub fn notify_properties_reverse(
    properties: &[NotifyProperty],
    source: i32,
    a: i32,
    c: i32,
    resource_flag: bool,
    notify: &mut dyn FnMut(&Notification),
) {
    let count = properties.len() as i32;
    for i in (0..count).rev() {
        let prop = &properties[i as usize];
        if (prop.flags & 1) != 0 || resource_flag {
            notify(&Notification {
                source,
                a,
                c,
                kind: 3,
                resource_flag,
                is_last: i == count - 1,
                is_first: i == 0,
                property_extra: prop.extra_at_14,
                index: i,
            });
        }
    }
}

/// 添字つき値の追記先。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IndexedValueAppender {
    /// 蓄積された (第1, 第2, 第3, 通し番号) の列
    pub items: Vec<[i32; 4]>,
    /// 通し番号カウンタ
    pub counter: i32,
}

impl IndexedValueAppender {
    /// 3 値を現在の通し番号つきで追加し、カウンタを 1 増やす。
    pub fn append_item(&mut self, a: i32, b: i32, c: i32) {
        let entry = [a, b, c, self.counter];
        self.counter += 1;
        self.items.push(entry);
    }
}

/// レコード列の追記先。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecordAppender {
    /// レコード列
    pub records: Vec<[ObjectId; 3]>,
    /// 容量
    pub capacity: usize,
}

impl RecordAppender {
    /// 容量に達していたら拡張シームを呼び、末尾へ 3 つ組を追加する。
    pub fn append_record(&mut self, grow: &mut dyn FnMut(&mut Self), first: ObjectId, second: ObjectId, third: ObjectId) {
        if self.records.len() == (self.capacity & 0x3fff_ffff) {
            grow(self);
        }
        self.records.push([first, second, third]);
    }
}

/// 保留バッチと到来バッチの増減統合。
/// 到来要素のうち宛先に無いものは一時列へ残し、あるものは宛先から取り除く。
/// 最後に一時列の長さを調整し、ヘッダ入れ替えシームを呼び、一時列を消す。
pub fn merge_pending_batch(
    destination: &mut Vec<i32>,
    incoming: &[i32],
    swap_headers: &mut dyn FnMut(),
) {
    let initial_count = destination.len();
    let source_count = incoming.len();
    if initial_count != 0 {
        let mut temporary: Vec<i32> = vec![0; source_count];
        let mut written = 0usize;
        for &item in incoming {
            if let Some(pos) = destination.iter().position(|&d| d == item) {
                // 正典の remove は末尾要素を空きへ移す方式（順序を保持しない）。
                destination.swap_remove(pos);
            } else {
                temporary[written] = item;
                written += 1;
            }
        }
        temporary.resize(source_count.wrapping_sub(initial_count).wrapping_add(destination.len()), 0);
        swap_headers();
        temporary.clear();
        // 一時列の内容はヘッダ入れ替えシーム側へ移る前提で、ここでは保持しない。
        let _ = written;
    }
}

/// 2 つの要素配列の整形。第2配列の要素のうち第1配列に無いものだけを残し、
/// 見つかった要素は第1配列から末尾要素を移して取り除く。最後に残った列を
/// 第2配列へ移し替える（ヘッダ入れ替えはシームで観測できる）。
pub fn strip_collision_arrays(
    first: &mut Vec<WordTriple>,
    second: &mut Vec<WordTriple>,
    swap_headers: &mut dyn FnMut(),
) {
    if first.is_empty() {
        return;
    }
    let mut kept: Vec<WordTriple> = Vec::with_capacity(second.len());
    for item in second.iter() {
        if let Some(pos) = first.iter().position(|e| e.equals(item)) {
            first.swap_remove(pos);
        } else {
            kept.push(*item);
        }
    }
    swap_headers();
    *second = kept;
}

/// コールバック集約器の初期フィールド列。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CallbackUtilFields {
    /// フィールド列（+0x0c から +0x34）
    pub fields: [i32; 11],
}

impl Default for CallbackUtilFields {
    fn default() -> Self {
        Self {
            fields: [0, 0, 0, 0, i32::MIN, 0, 0, i32::MIN, 0, 0, i32::MIN],
        }
    }
}

/// キーつき要素の整列済みマージ。2 つの昇順列を 1 つにまとめ、
/// 新規列の論理サイズを 0 にする。
pub fn merge_sorted_values(new_values: &mut Vec<i32>, out_values: &mut Vec<i32>) {
    if new_values.is_empty() {
        return;
    }
    let total = out_values.len() + new_values.len();
    let mut merged: Vec<i32> = Vec::with_capacity(total);
    let mut a = new_values.iter().peekable();
    let mut b = out_values.iter().peekable();
    loop {
        match (a.peek(), b.peek()) {
            (Some(&&av), Some(&&bv)) => {
                if av < bv {
                    merged.push(av);
                    a.next();
                } else {
                    merged.push(bv);
                    b.next();
                }
            }
            (Some(&&av), None) => {
                merged.push(av);
                a.next();
            }
            (None, Some(&&bv)) => {
                merged.push(bv);
                b.next();
            }
            (None, None) => break,
        }
    }
    *out_values = merged;
    new_values.clear();
}

/// ステップ終了エントリ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EndOfStepEntry {
    /// オブジェクト
    pub object: ObjectId,
    /// 第1値
    pub a: i32,
    /// 第2値
    pub b: i32,
    /// 情報フラグ（0xc との論理積で通知対象を決める）
    pub info_flags: u32,
}

/// ステップ終了処理のシーム群。
pub struct EndOfStepSeams<'a> {
    /// タイマ記録シーム（名前を受ける）
    pub timer: &'a mut dyn FnMut(&str),
    /// バッチ統合シーム
    pub merge_batch: &'a mut dyn FnMut(),
    /// 配列整形シーム
    pub strip: &'a mut dyn FnMut(),
    /// エントリ通知シーム
    pub notify_entry: &'a mut dyn FnMut(&EndOfStepEntry),
}

/// エントリ列同士のキー順マージ。キーはオブジェクト識別子で代用し、
/// キーが小さい側を取り、同キーでは既存エントリ列側を先に取る。
/// 統合後に新規列は空になる。
pub fn merge_entries_by_object(new_entries: &mut Vec<EndOfStepEntry>, out_entries: &mut Vec<EndOfStepEntry>) {
    if new_entries.is_empty() {
        return;
    }
    let total = out_entries.len() + new_entries.len();
    let mut merged: Vec<EndOfStepEntry> = Vec::with_capacity(total);
    let mut a = new_entries.iter().peekable();
    let mut b = out_entries.iter().peekable();
    loop {
        match (a.peek(), b.peek()) {
            (Some(&&av), Some(&&bv)) => {
                if av.object < bv.object {
                    merged.push(av);
                    a.next();
                } else {
                    merged.push(bv);
                    b.next();
                }
            }
            (Some(&&av), None) => {
                merged.push(av);
                a.next();
            }
            (None, Some(&&bv)) => {
                merged.push(bv);
                b.next();
            }
            (None, None) => break,
        }
    }
    *out_entries = merged;
    new_entries.clear();
}

/// ステップ終了処理の中核手順。
/// タイマ開始記録、バッチ統合、整形、並べ替えまたは追記、通知走査、
/// 状態消去、タイマ終了記録の順で進む。
pub fn run_end_of_step(
    seams: &mut EndOfStepSeams,
    sort: bool,
    source: &mut Vec<EndOfStepEntry>,
    entries: &mut Vec<EndOfStepEntry>,
    less: &dyn Fn(&EndOfStepEntry, &EndOfStepEntry) -> bool,
    state_flag: &mut i32,
) {
    (seams.timer)("TtEndOfStepCbs");
    (seams.merge_batch)();
    (seams.strip)();
    if sort {
        if source.len() > 1 {
            let high = source.len() as i32 - 1;
            quick_sort_entries(source, 0, high, less);
        }
        // 正典は整列済みソースをキー順マージでエントリ列へ統合し、
        // ソースの論理サイズを 0 にする（追記ではない）。
        merge_entries_by_object(source, entries);
    } else {
        entries.extend_from_slice(source);
        source.clear();
    }
    for entry in entries.iter() {
        if entry.info_flags & 0xc != 0 {
            (seams.notify_entry)(entry);
        }
    }
    *state_flag = 0;
    (seams.timer)("Et");
}

/// 削除デストラクタ相当。基底処理を呼び、フラグ 1 があれば解放シームを呼ぶ。
pub fn deleting_destructor(
    base: &mut dyn FnMut(),
    free: &mut dyn FnMut(ObjectId, usize),
    this_id: ObjectId,
    size: usize,
    flags: u8,
) -> ObjectId {
    base();
    if flags & 1 != 0 {
        free(this_id, size);
    }
    this_id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swap_three() {
        let mut h = ThreeIntHeader { values: [1, 2, 3] };
        let mut other = [4, 5, 6];
        h.swap_three_ints(&mut other);
        assert_eq!(h.values, [4, 5, 6]);
        assert_eq!(other, [1, 2, 3]);
    }

    #[test]
    fn append_item_counter() {
        let mut app = IndexedValueAppender::default();
        app.append_item(10, 20, 30);
        app.append_item(11, 21, 31);
        assert_eq!(app.items, vec![[10, 20, 30, 0], [11, 21, 31, 1]]);
    }

    #[test]
    fn merge_sorted() {
        let mut new_values = vec![1, 4];
        let mut out_values = vec![2, 3];
        merge_sorted_values(&mut new_values, &mut out_values);
        assert_eq!(out_values, vec![1, 2, 3, 4]);
        assert!(new_values.is_empty());
    }

    #[test]
    fn quick_sort_orders() {
        let mut values = vec![5, 1, 4, 2, 3];
        quick_sort_entries(&mut values, 0, 4, &|a, b| a < b);
        assert_eq!(values, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn pending_batch_removes_matches() {
        let mut dest = vec![1, 2, 3];
        let mut swapped = false;
        merge_pending_batch(&mut dest, &[2, 9], &mut || swapped = true);
        assert_eq!(dest, vec![1, 3]);
        assert!(swapped);
    }

    #[test]
    fn pending_batch_swap_remove_order() {
        // 正典の remove は末尾要素を空きへ移す: [1,2,3] から 1 を除くと [3,2]。
        let mut dest = vec![1, 2, 3];
        merge_pending_batch(&mut dest, &[1], &mut || {});
        assert_eq!(dest, vec![3, 2]);
    }

    #[test]
    fn strip_collision_arrays_keeps_unmatched() {
        let w = |a: i32, b: i32, c: i32| WordTriple { word00: a, word04: b, value8: c };
        let mut first = vec![w(1, 1, 1), w(2, 2, 2), w(3, 3, 3)];
        let mut second = vec![w(2, 2, 2), w(9, 9, 9)];
        let mut swapped = false;
        strip_collision_arrays(&mut first, &mut second, &mut || swapped = true);
        assert_eq!(first, vec![w(1, 1, 1), w(3, 3, 3)]);
        assert_eq!(second, vec![w(9, 9, 9)]);
        assert!(swapped);
    }

    #[test]
    fn merge_entries_by_object_interleaves() {
        let e = |o: usize| EndOfStepEntry { object: o, a: 0, b: 0, info_flags: 0 };
        let mut new_entries = vec![e(1), e(4)];
        let mut out_entries = vec![e(2), e(3)];
        merge_entries_by_object(&mut new_entries, &mut out_entries);
        assert_eq!(out_entries.iter().map(|x| x.object).collect::<Vec<_>>(), vec![1, 2, 3, 4]);
        assert!(new_entries.is_empty());
    }

    #[test]
    fn callback_fields_pattern() {
        let f = CallbackUtilFields::default();
        assert_eq!(f.fields[4], i32::MIN);
        assert_eq!(f.fields[7], i32::MIN);
        assert_eq!(f.fields[10], i32::MIN);
    }
}
