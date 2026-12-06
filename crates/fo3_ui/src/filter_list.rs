//! 一覧のフィルタ適用。
use crate::tile_state::{FloatTile, INDEX_TRAIT};

/// フィルタ対象項目。
#[derive(Clone, Copy, Debug)]
pub struct FilterItem {
    /// 判定シームへ渡すデータ。
    pub data: i32,
    /// 対象タイルの添字。
    pub tile: usize,
    /// 除外されたか。
    pub filtered: bool,
}

/// フィルタを全項目へ適用する。除外項目は番号 trait を -1 にして数え、
/// 残った項目へ 0 からの連番を振り直す。選択中項目が除外されたら
/// その元の番号を覚え、走査後にその番号の項目→末尾項目の順で選択を取り直す。
/// 最後にコンテナへ除外数を書き、後処理シームを呼ぶ。
pub fn apply_filter(
    items: &mut [FilterItem],
    tiles: &mut [FloatTile],
    filter: Option<&dyn Fn(i32) -> bool>,
    selected: &mut Option<usize>,
    container: &mut FloatTile,
    num_filtered_trait: i32,
    get_at: impl Fn(i32) -> Option<usize>,
    count_items: impl Fn() -> i32,
    tail: impl FnOnce(),
) {
    let mut num_filtered: i32 = 0;
    let mut sel_index: i32 = -1;
    let mut count: i32 = 0;
    for item in items.iter_mut() {
        item.filtered = matches!(filter, Some(f) if f(item.data));
        if item.filtered {
            if *selected == Some(item.tile) {
                sel_index = tiles[item.tile].get_float(INDEX_TRAIT) as i32;
                *selected = None;
            }
            tiles[item.tile].set_float(INDEX_TRAIT, -1.0, true);
            num_filtered += 1;
        } else {
            if sel_index >= 0 && count == sel_index {
                *selected = Some(item.tile);
            }
            let index = count;
            count += 1;
            tiles[item.tile].set_float(INDEX_TRAIT, index as f32, true);
        }
    }
    container.set_float(num_filtered_trait, num_filtered as f32, true);
    if selected.is_none() {
        if sel_index >= 0 {
            *selected = get_at(sel_index);
        }
        if selected.is_none() && sel_index >= 0 {
            *selected = get_at(count_items() - 1);
        }
    }
    tail();
}

/// フィルタバリアント B〜D（後処理が異なるだけで本体は同一）。
pub fn apply_filter_b(items: &mut [FilterItem], tiles: &mut [FloatTile], filter: Option<&dyn Fn(i32) -> bool>, selected: &mut Option<usize>, container: &mut FloatTile, trait_id: i32, get_at: impl Fn(i32) -> Option<usize>, count_items: impl Fn() -> i32, tail: impl FnOnce()) {
    apply_filter(items, tiles, filter, selected, container, trait_id, get_at, count_items, tail)
}
/// フィルタバリアント C。
pub fn apply_filter_c(items: &mut [FilterItem], tiles: &mut [FloatTile], filter: Option<&dyn Fn(i32) -> bool>, selected: &mut Option<usize>, container: &mut FloatTile, trait_id: i32, get_at: impl Fn(i32) -> Option<usize>, count_items: impl Fn() -> i32, tail: impl FnOnce()) {
    apply_filter(items, tiles, filter, selected, container, trait_id, get_at, count_items, tail)
}
/// フィルタバリアント D。
pub fn apply_filter_d(items: &mut [FilterItem], tiles: &mut [FloatTile], filter: Option<&dyn Fn(i32) -> bool>, selected: &mut Option<usize>, container: &mut FloatTile, trait_id: i32, get_at: impl Fn(i32) -> Option<usize>, count_items: impl Fn() -> i32, tail: impl FnOnce()) {
    apply_filter(items, tiles, filter, selected, container, trait_id, get_at, count_items, tail)
}
