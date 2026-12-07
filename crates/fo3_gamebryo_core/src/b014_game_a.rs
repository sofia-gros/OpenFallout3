//! B014 下書き: ゲーム側の小物計算群（象限点・種別対応表・配列挿入・
//! ソート挿入・合計値・条件値・テクスチャマップ複写など）。
//!
//! 台帳トレースの分岐・代入順序を写したもの。エンジン接続が必要な箇所は
//! 名前つきシーム（トレイト／クロージャ）として残す。

/// 象限モードから代表点 (0.5 刻み) を返す。
///
/// モード 1 = (0.5, 0)、3 = (0.5, 0.5)、2 = (0, 0)、4 = (0, 0.5)、
/// それ以外 = (0, 0)。
pub fn quadrant_point(mode: i32) -> [f32; 2] {
    let (v, w) = match mode {
        1 => (0.5, 0.0),
        3 => (0.5, 0.5),
        2 => (0.0, 0.0),
        4 => (0.0, 0.5),
        _ => (0.0, 0.0),
    };
    [v, w]
}

/// 種別番号の対応表（元の switch の写し。該当なしは -1）。
pub fn key_type_remap(value: i32) -> i32 {
    match value {
        9 => 10,
        10 => 11,
        11 => 12,
        12 => 13,
        6 => 7,
        5 => 6,
        15 => 15,
        16 => 14,
        1 => 1,
        2 => 2,
        4 => 5,
        3 => 4,
        13 => 16,
        14 => 17,
        17 => 8,
        18 => 9,
        _ => -1,
    }
}

/// 基底初期化を伴う小オブジェクトの構築シーム。
pub trait BaseInitSeam {
    /// 基底部分の初期化。
    fn init_base(&mut self);
}

/// 基底初期化 → テーブル設定印 → 値 0、の順で構築される小オブジェクト。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct SmallObject {
    /// テーブルが設定されたか。
    pub table_set: bool,
    /// 保持値。
    pub value: i32,
}

/// 小オブジェクトのコンストラクタ本体。
pub fn construct_small_object<S: BaseInitSeam>(seam: &mut S) -> SmallObject {
    seam.init_base();
    SmallObject { table_set: true, value: 0 }
}

/// 汎用単語配列（元の挿入操作の対象）。
#[derive(Debug, Clone, PartialEq)]
pub struct WordArray<T> {
    /// 要素列（長さ = 要素数）。
    pub data: Vec<T>,
    /// 容量。
    pub capacity: usize,
}

impl<T: Clone> WordArray<T> {
    /// 位置への挿入。
    ///
    /// index == 要素数 の場合は確保シームが返したスロットへ直接書いて戻る
    /// （要素数は増えない）。容量不足なら容量を
    /// (容量 > 0x400 なら +0x400、そうでなければ 2 倍) にしてからずらし、
    /// そうでなければその場でずらす。最後に要素数を 1 増やして値を書く。
    pub fn insert_at(&mut self, index: usize, item: &T, alloc_slot: &mut dyn FnMut() -> usize) {
        if index == self.data.len() {
            let slot = alloc_slot();
            if slot < self.data.len() {
                self.data[slot] = item.clone();
            } else {
                self.data.push(item.clone());
            }
            return;
        }
        if self.data.len() == self.capacity {
            self.capacity = if self.capacity > 0x400 {
                self.capacity + 0x400
            } else {
                self.capacity * 2
            };
        }
        self.data.insert(index, item.clone());
    }
}

/// 優先度つき項目のソート挿入: 末尾から、優先度が新しい値未満の間だけ
/// 後ろへずらし、空いた位置へ入れて件数を増やす。
pub fn sorted_insert(items: &mut Vec<Option<(f32, usize)>>, item: (f32, usize)) {
    let priority = item.0;
    let mut i = items.len() as i32 - 1;
    while i >= 0 {
        match items[i as usize] {
            Some(existing) if existing.0 < priority => {
                let v = items[i as usize];
                if (i as usize) + 1 == items.len() {
                    items.push(v);
                } else {
                    items[(i as usize) + 1] = v;
                }
                i -= 1;
            }
            _ => break,
        }
    }
    let pos = (i + 1) as usize;
    if pos == items.len() {
        items.push(Some(item));
    } else {
        items[pos] = Some(item);
    }
}

/// 合計値を持つ項目のシーム。
pub trait TotalValueItem {
    /// 項目の値。
    fn item_total(&self) -> u32;
}

/// 合計値: 種別 0 なら第 0 値 << 16、種別 2 なら第 2 値 << 16 を起点に、
/// 全項目の値を加算する。
pub fn total_value(
    kind: i32,
    value0: u16,
    value2: u16,
    items: &[Option<&dyn TotalValueItem>],
) -> u32 {
    let mut result: u32 = match kind {
        0 => (value0 as u32) << 16,
        2 => (value2 as u32) << 16,
        _ => 0,
    };
    for item in items {
        if let Some(item) = item {
            result += item.item_total();
        }
    }
    result
}

/// フィールド参照を返す小オブジェクト（元の &field 返却）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct FieldHolder {
    /// 0x0c のフィールド。
    pub field_0c: i32,
    /// 単一保持値。
    pub value: i32,
}

impl FieldHolder {
    /// フィールドへの可変参照を返す。
    pub fn field_ref(&mut self) -> &mut i32 {
        &mut self.field_0c
    }

    /// 保持値へ代入する。
    pub fn set_value(&mut self, value: i32) {
        self.value = value;
    }
}

/// 4 つのリストからの除去シーム（クリティカルセクション付き）。
pub trait RemoveFromListsSeam {
    /// ロック取得。
    fn lock(&mut self);
    /// ロック解放。
    fn unlock(&mut self);
    /// リスト (添字 0..4) から項目を外す。
    fn remove_from(&mut self, list: usize, item: usize);
}

/// 除去本体: 項目がある場合のみ、ロック → 4 リストを順に除去 → 解放。
pub fn remove_from_all_lists<S: RemoveFromListsSeam>(seam: &mut S, item: Option<usize>) {
    if let Some(item) = item {
        seam.lock();
        for list in 0..4 {
            seam.remove_from(list, item);
        }
        seam.unlock();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quadrant_points() {
        assert_eq!(quadrant_point(1), [0.5, 0.0]);
        assert_eq!(quadrant_point(3), [0.5, 0.5]);
        assert_eq!(quadrant_point(2), [0.0, 0.0]);
        assert_eq!(quadrant_point(4), [0.0, 0.5]);
        assert_eq!(quadrant_point(99), [0.0, 0.0]);
    }

    #[test]
    fn key_remap_table() {
        assert_eq!(key_type_remap(9), 10);
        assert_eq!(key_type_remap(15), 15);
        assert_eq!(key_type_remap(16), 14);
        assert_eq!(key_type_remap(17), 8);
        assert_eq!(key_type_remap(0), -1);
    }

    #[test]
    fn word_array_insert_grows() {
        let mut arr = WordArray { data: vec![1, 2, 3], capacity: 3 };
        arr.insert_at(1, &9, &mut || 0);
        assert_eq!(arr.data, vec![1, 9, 2, 3]);
        assert_eq!(arr.capacity, 6);
    }

    #[test]
    fn word_array_insert_at_end_uses_slot() {
        let mut arr = WordArray { data: vec![1, 2, 3], capacity: 8 };
        arr.insert_at(3, &9, &mut || 1);
        assert_eq!(arr.data, vec![1, 9, 3]);
    }

    #[test]
    fn sorted_insert_orders() {
        // 一覧は優先度降順: 小さい要素を後ろへずらして間に挿入する。
        let mut items: Vec<Option<(f32, usize)>> = vec![Some((3.0, 30)), Some((1.0, 10))];
        sorted_insert(&mut items, (2.0, 20));
        assert_eq!(items, vec![Some((3.0, 30)), Some((2.0, 20)), Some((1.0, 10))]);
    }

    #[test]
    fn total_value_sums() {
        struct Item(u32);
        impl TotalValueItem for Item {
            fn item_total(&self) -> u32 { self.0 }
        }
        let a = Item(5);
        let b = Item(7);
        let items: [Option<&dyn TotalValueItem>; 3] = [Some(&a), None, Some(&b)];
        assert_eq!(total_value(0, 0x1234, 0, &items), (0x1234 << 16) + 12);
        assert_eq!(total_value(1, 0x1234, 0x5678, &items), 12);
        assert_eq!(total_value(2, 0, 0x5678, &items), (0x5678 << 16) + 12);
    }


}
