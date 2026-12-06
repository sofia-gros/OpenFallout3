//! B033 ドラフト: 凸形状リスト (子形状データ取得、仮想結果の
//! 合計、キー走査、支持点、ノード探索、レイ収集)。
//!
//! 子形状の実処理は名前付きシーム (引数) として明示する。
//! なお本ファイル対象のうち 1 行 (アクセス系の保留行) は
//! named-hold のため本モジュールには含めない。

/// 子形状の出力レコード。
#[derive(Clone, Copy, Debug, Default)]
pub struct ShapeOut {
    /// キー (上位バイトへ種別タグが入る)
    pub key: u32,
}

/// 子形状データを取得する。各キーから子添字 (上位バイト) と
/// 子キー (下位バイト) を取り、子シームを呼んでから出力キーへ
/// 子添字とタグ 0x3f000000 を合成する。
pub fn get_child_shape_data(
    keys: &[u16],
    child_data: &dyn Fn(u8, u8, &mut ShapeOut),
    out: &mut [ShapeOut],
) {
    for i in 0..keys.len() {
        let key = keys[i];
        let child_index = (key >> 8) as u8;
        let child_key = (key & 0xff) as u8;
        child_data(child_index, child_key, &mut out[i]);
        out[i].key = ((out[i].key & 0xc0ff_ffff) + ((child_index as u32) << 8)) | 0x3f00_0000;
    }
}

/// 仮想結果の合計。各要素の値シームを合計する。
pub fn sum_virtual_results(values: &[i32]) -> i32 {
    values.iter().sum()
}

/// 次キーを返す。キーを 1 進め、上限以上なら -1。
pub fn get_next_key(key: i32, limit: i32) -> i32 {
    let next = key + 1;
    if next >= limit {
        -1
    } else {
        next
    }
}

/// 整数表からキー位置の値を返す。
pub fn shape_table_lookup(table: &[i32], key: i32) -> i32 {
    table[key as usize]
}

/// 支持点を求める。全子形状の支持点と方向の内積が最大のものを
/// 選び、w 成分の下位 24 ビットへ子添字を埋め込む。初期最大値は
/// 単精度最小値 (原典の初期定数に対応)。
pub fn convex_list_support_point(
    child_count: usize,
    direction: &[f32; 4],
    support_of: &dyn Fn(usize, &[f32; 4]) -> [f32; 4],
) -> [f32; 4] {
    let mut max_dot = f32::MIN;
    let mut best = [0.0f32; 4];
    let mut sub_shape: i32 = 0;
    for i in 0..child_count {
        let support = support_of(i, direction);
        let dot = support[0] * direction[0] + support[1] * direction[1] + support[2] * direction[2];
        if dot > max_dot {
            max_dot = dot;
            best = support;
            sub_shape = i as i32;
        }
    }
    let bits = best[3].to_bits();
    let mut id = (bits & 0x00ff_ffff) as i32;
    id += sub_shape << 8;
    best[3] = f32::from_bits((bits & 0xff00_0000) | ((id as u32) & 0x00ff_ffff));
    best
}

/// ノード探索の状態 (深さと選択スロット)。
#[derive(Clone, Debug, Default)]
pub struct SearchState {
    /// 現在の深さ
    pub depth: usize,
    /// 深さごとの選択添字
    pub slots: Vec<i32>,
}

/// 探索ツリーの要素。
#[derive(Clone, Debug)]
pub enum SearchEntry {
    /// 子を持つ分岐
    Branch(Vec<SearchEntry>),
    /// 末端 (ID で判定シームへ渡す)
    Leaf(u64),
}

/// ノード探索 (再帰)。子を順に再帰し、真を返した最後の子の
/// 添字を記録する。深さは入る時に増やし、出る時に戻す。
/// 戻り値は 1 つでも見つかれば真。
pub fn search_entry(
    entry: &SearchEntry,
    state: &mut SearchState,
    leaf_matches: &dyn Fn(u64) -> bool,
) -> bool {
    match entry {
        SearchEntry::Leaf(id) => leaf_matches(*id),
        SearchEntry::Branch(children) => {
            state.depth += 1;
            let mut selected: i32 = -1;
            for (id, child) in children.iter().enumerate() {
                if search_entry(child, state, leaf_matches) {
                    selected = id as i32;
                }
            }
            state.depth -= 1;
            if selected != -1 {
                if state.slots.len() <= state.depth {
                    state.slots.resize(state.depth + 1, -1);
                }
                state.slots[state.depth] = selected;
            }
            selected != -1
        }
    }
}

/// レイキャスト収集。キー列 (0xffffffff 終端) を順にたどり、
/// 各キーで子形状を引き当ててキャストシームを呼ぶ。
pub fn convex_list_cast_ray(
    keys: &[u32],
    shape_for_key: &dyn Fn(u32) -> u64,
    cast: &mut dyn FnMut(u64, u32),
) {
    for &key in keys {
        if key == 0xffff_ffff {
            break;
        }
        let shape = shape_for_key(key);
        cast(shape, key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn child_data_key_composition() {
        let mut out = [ShapeOut { key: 0 }, ShapeOut { key: 0x1200_0000 }];
        get_child_shape_data(&[0x0307, 0x01ff], &|_, _, _| {}, &mut out);
        assert_eq!(out[0].key, 0x3f00_0300);
        assert_eq!(out[1].key, 0x3f00_0100 | 0x1200_0000 & 0xc0ff_ffff);
    }

    #[test]
    fn keys_and_sum() {
        assert_eq!(get_next_key(3, 5), 4);
        assert_eq!(get_next_key(4, 5), -1);
        assert_eq!(sum_virtual_results(&[1, 2, 3]), 6);
        assert_eq!(shape_table_lookup(&[10, 20], 1), 20);
    }

    #[test]
    fn support_picks_max_dot() {
        let supports = [[1.0f32, 0.0, 0.0, 0.0], [0.0, 2.0, 0.0, 0.0]];
        let best = convex_list_support_point(2, &[0.0, 1.0, 0.0, 0.0], &|i, _| supports[i]);
        assert_eq!(best[1], 2.0);
        // sub_shape 1 -> id += 1 << 8 in low 24 bits of w (initially 0)
        assert_eq!(best[3].to_bits() & 0x00ff_ffff, 0x100);
    }

    #[test]
    fn search_records_selection() {
        let tree = SearchEntry::Branch(vec![
            SearchEntry::Leaf(1),
            SearchEntry::Branch(vec![SearchEntry::Leaf(2), SearchEntry::Leaf(3)]),
        ]);
        let mut state = SearchState::default();
        assert!(search_entry(&tree, &mut state, &|id| id == 3));
        assert_eq!(state.slots[0], 1);
        assert_eq!(state.depth, 0);
    }

    #[test]
    fn ray_keys_until_terminator() {
        let mut seen: Vec<u32> = Vec::new();
        convex_list_cast_ray(&[5, 9, 0xffff_ffff, 12], &|k| k as u64, &mut |_, k| seen.push(k));
        assert_eq!(seen, vec![5, 9]);
    }
}
