//! B033 ドラフト: 変換畳み込みユーティリティ (形状の置換処理、
//! 衝突形状のリマップ、参照ペア表の後始末)。
//!
//! 形状処理は部分着地: リスト/変換の置換アルゴリズムが中核で、
//! 変換形状の追加畳み込みは名前付きシームとして明示する。

use std::collections::HashMap;

/// 形状の種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeKind {
    /// リスト形状
    List,
    /// 変換形状
    Transform,
    /// 凸変換形状
    ConvexTransform,
    /// その他 (そのまま返す)
    Other,
}

/// 形状アリーナ (ID = 添字)。
#[derive(Clone, Debug, Default)]
pub struct ShapeArena {
    /// 種別
    pub kinds: Vec<ShapeKind>,
    /// 子 ID 列
    pub children: Vec<Vec<usize>>,
    /// 参照数
    pub ref_counts: Vec<i32>,
    /// 置換キャッシュ (元 ID -> 新 ID)
    pub replacements: HashMap<usize, usize>,
}

impl ShapeArena {
    /// 形状を追加して ID を返す (参照数は 1)。
    pub fn add_shape(&mut self, kind: ShapeKind, children: Vec<usize>) -> usize {
        self.kinds.push(kind);
        self.children.push(children);
        self.ref_counts.push(1);
        self.kinds.len() - 1
    }

    /// 参照を増やす。
    pub fn add_ref(&mut self, id: usize) {
        self.ref_counts[id] += 1;
    }

    /// 参照を減らす。
    pub fn remove_ref(&mut self, id: usize) {
        self.ref_counts[id] -= 1;
    }
}

/// 形状を処理する。置換キャッシュにあれば参照を増やして返す。
/// リストは子を再帰処理し、全て同一なら元の形状を、違えば
/// 新しいリストを作って置換登録する。変換/凸変換は子を処理し、
/// 同一なら元の形状、違えば新しい変換形状を作って置換登録し、
/// 追加畳み込みシームの結果を返す。その他は参照を増やして
/// そのまま返す。
pub fn process_shape(
    arena: &mut ShapeArena,
    shape: usize,
    collapse_extra: &dyn Fn(&mut ShapeArena, usize) -> usize,
) -> usize {
    if let Some(&replacement) = arena.replacements.get(&shape) {
        arena.add_ref(replacement);
        return replacement;
    }
    match arena.kinds[shape] {
        ShapeKind::List => {
            let children = arena.children[shape].clone();
            let mut new_children: Vec<usize> = Vec::with_capacity(children.len());
            let mut unchanged = true;
            for &child in &children {
                let new_child = process_shape(arena, child, collapse_extra);
                if new_child != child {
                    unchanged = false;
                }
                new_children.push(new_child);
            }
            if unchanged {
                for &new_child in &new_children {
                    arena.remove_ref(new_child);
                }
                arena.add_ref(shape);
                shape
            } else {
                let new_list = arena.add_shape(ShapeKind::List, new_children.clone());
                for &new_child in &new_children {
                    arena.remove_ref(new_child);
                }
                arena.replacements.insert(shape, new_list);
                new_list
            }
        }
        ShapeKind::Transform | ShapeKind::ConvexTransform => {
            let kind = arena.kinds[shape];
            let child = arena.children[shape][0];
            let new_child = process_shape(arena, child, collapse_extra);
            if child == new_child {
                arena.remove_ref(new_child);
                arena.add_ref(shape);
                shape
            } else {
                let new_shape = arena.add_shape(kind, vec![new_child]);
                arena.remove_ref(new_child);
                arena.replacements.insert(shape, new_shape);
                let result = collapse_extra(arena, new_shape);
                arena.remove_ref(new_shape);
                result
            }
        }
        ShapeKind::Other => {
            arena.add_ref(shape);
            shape
        }
    }
}

/// 形状収集の呼び出しラッパ。収集シームへそのまま渡す。
pub fn collect_shape(shape: usize, out: &mut Vec<usize>, collect: &mut dyn FnMut(usize, &mut Vec<usize>)) {
    collect(shape, out);
}

/// 衝突形状のリマップ (部分着地)。出力初期化シームを呼び、
/// 参照列から対応表を作り、各エントリの形状を処理して差し
/// 替える。元の形状の参照数が 0 へ落ちたらエントリへ新形状を
/// 設定し、対応表の後始末シームを呼んで 0 を返す。末尾の戻り
/// 値は原典トレースで未確定のため、完走時も 0 を返す。
pub fn remap_collision_shapes(
    arena: &mut ShapeArena,
    entries: &mut [Option<usize>],
    allocated: &[bool],
    init_out: &mut dyn FnMut(),
    collapse_extra: &dyn Fn(&mut ShapeArena, usize) -> usize,
    cleanup_map: &mut dyn FnMut(),
) -> i32 {
    init_out();
    for i in 0..entries.len() {
        if let Some(old) = entries[i] {
            let new_shape = process_shape(arena, old, collapse_extra);
            if allocated[i] {
                arena.remove_ref(old);
                if arena.ref_counts[old] == 0 {
                    entries[i] = Some(new_shape);
                    cleanup_map();
                    return 0;
                }
            }
        }
    }
    0
}

/// 後始末対象エントリ。
#[derive(Clone, Copy, Debug)]
pub struct CleanupEntry {
    /// 要素数
    pub item_count: u32,
    /// 点 A の参照 ID
    pub point_a: Option<usize>,
    /// 点 B の参照 ID
    pub point_b: Option<usize>,
}

/// 形状データの後始末。末尾から走査し、要素数 2 未満のエントリ
/// の参照を解放して末尾要素で詰める。
pub fn cleanup_shape_data(entries: &mut Vec<CleanupEntry>, release: &mut dyn FnMut(usize)) {
    let mut index = entries.len() as i32 - 1;
    while index >= 0 {
        let i = index as usize;
        if entries[i].item_count < 2 {
            if let Some(a) = entries[i].point_a {
                release(a);
            }
            if let Some(b) = entries[i].point_b {
                release(b);
            }
            let last = entries.len() - 1;
            entries[i] = entries[last];
            entries.truncate(last);
        }
        index -= 1;
    }
}

/// 対応値の検索。3 つ組列を走査し、先頭 2 つのどちらかが値に
/// 一致したら 3 つ目を返し、無ければ 0。
pub fn find_mapped_value(triples: &[i32], value: i32) -> i32 {
    let count = triples.len() / 3;
    for i in 0..count {
        if triples[i * 3] == value || triples[i * 3 + 1] == value {
            return triples[i * 3 + 2];
        }
    }
    0
}

/// エントリ値 (参照数つきかどうかを持つ)。
#[derive(Clone, Copy, Debug)]
pub struct EntryValue {
    /// 値 ID
    pub id: i32,
    /// 参照数表への添字 (参照数つきの場合)
    pub ref_index: Option<usize>,
}

/// 対応表エントリ。
#[derive(Clone, Copy, Debug)]
pub struct MapEntry {
    /// キー 0
    pub key0: i32,
    /// 現在の値
    pub value: EntryValue,
}

/// 対応表へ値を設定する。キー (key0 または現在の値 ID) が一致
/// するエントリがあれば、新値の参照を増やし旧値の参照を減らし
/// て差し替え 0 を返す。無ければ 1。
pub fn set_entry_value(
    entries: &mut [MapEntry],
    ref_counts: &mut [i32],
    key: i32,
    value: EntryValue,
) -> i32 {
    for entry in entries.iter_mut() {
        if entry.key0 == key || entry.value.id == key {
            if let Some(idx) = value.ref_index {
                ref_counts[idx] += 1;
            }
            if let Some(idx) = entry.value.ref_index {
                ref_counts[idx] -= 1;
            }
            entry.value = value;
            return 0;
        }
    }
    1
}

/// 形状データ (対応表の土台)。
#[derive(Clone, Debug)]
pub struct ShapeDataTable {
    /// 点 A (初期値 0)
    pub point_a: i32,
    /// 点 B (初期値 0)
    pub point_b: i32,
    /// 第 3 値 (初期値 i32 最小値)
    pub third: i32,
    /// 後始末対象エントリ列
    pub entries: Vec<CleanupEntry>,
}

impl Default for ShapeDataTable {
    fn default() -> Self {
        ShapeDataTable {
            point_a: 0,
            point_b: 0,
            third: i32::MIN,
            entries: Vec::new(),
        }
    }
}

/// 形状データ表を構築する。各参照の登録シームを呼ぶたびに
/// 後始末も実行する。
pub fn build_shape_data_table(
    refs: &[i32],
    register: &mut dyn FnMut(&mut ShapeDataTable, i32),
    release: &mut dyn FnMut(usize),
) -> ShapeDataTable {
    let mut table = ShapeDataTable::default();
    for &r in refs {
        register(&mut table, r);
        cleanup_shape_data(&mut table.entries, release);
    }
    table
}

/// 参照ペア列の後始末。各ペアを処理シームへ渡してから要素の
/// 後始末シームを呼び、容量の最上位ビットが立っていなければ
/// 解放シームを呼ぶ。
pub fn cleanup_ref_pairs(
    pairs: &mut [(i32, u64)],
    capacity: u32,
    process_pair: &mut dyn FnMut(i32, &mut u64),
    release_capacity: &mut dyn FnMut(u32),
) {
    for (key, member) in pairs.iter_mut() {
        process_pair(*key, member);
    }
    if capacity & 0x8000_0000 == 0 {
        release_capacity(capacity);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_list_unchanged_and_changed() {
        let mut arena = ShapeArena::default();
        let leaf = arena.add_shape(ShapeKind::Other, vec![]);
        let list = arena.add_shape(ShapeKind::List, vec![leaf]);
        let result = process_shape(&mut arena, list, &mut |_, s| s);
        assert_eq!(result, list);
        // transform child changes (via pre-seeded replacement) -> new list
        let replacement = arena.add_shape(ShapeKind::Other, vec![]);
        arena.replacements.insert(leaf, replacement);
        let trans = arena.add_shape(ShapeKind::Transform, vec![leaf]);
        let list2 = arena.add_shape(ShapeKind::List, vec![trans]);
        let result2 = process_shape(&mut arena, list2, &mut |_, s| s);
        assert_ne!(result2, list2);
        assert_eq!(arena.replacements.get(&list2), Some(&result2));
    }

    #[test]
    fn cleanup_and_mapping() {
        let mut entries = vec![
            CleanupEntry { item_count: 1, point_a: Some(7), point_b: None },
            CleanupEntry { item_count: 5, point_a: None, point_b: None },
            CleanupEntry { item_count: 0, point_a: None, point_b: Some(8) },
        ];
        let mut released: Vec<usize> = Vec::new();
        cleanup_shape_data(&mut entries, &mut |id| released.push(id));
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].item_count, 5);
        assert_eq!(released, vec![8, 7]);
        assert_eq!(find_mapped_value(&[1, 2, 3, 4, 5, 6], 5), 6);
        assert_eq!(find_mapped_value(&[1, 2, 3], 9), 0);
    }

    #[test]
    fn set_value_refcounts() {
        let mut entries = [MapEntry {
            key0: 10,
            value: EntryValue { id: 20, ref_index: Some(0) },
        }];
        let mut refs = [1i32, 0];
        let result = set_entry_value(
            &mut entries,
            &mut refs,
            10,
            EntryValue { id: 30, ref_index: Some(1) },
        );
        assert_eq!(result, 0);
        assert_eq!(refs, [0, 1]);
        assert_eq!(entries[0].value.id, 30);
        assert_eq!(
            set_entry_value(&mut entries, &mut refs, 999, EntryValue { id: 1, ref_index: None }),
            1
        );
    }
}
