//! 一覧の再索引付け。
use crate::tile_state::{FloatTile, INDEX_TRAIT};

/// 再索引の対象項目。
#[derive(Clone, Copy, Debug)]
pub struct ReindexItem {
    /// 抑制／非表示なら番号を付けない。
    pub suppressed: bool,
    /// 対象タイルの添字。
    pub tile: usize,
}

/// 先頭から走査し、抑制されていない項目へ 0 からの連番を trait へ書き、
/// その都度タイル更新シームを呼び、最後に後処理シームを 1 回呼ぶ。
/// 戻り値は (合計 float 値 = 常に 0.0 で初期化される内部変数, 付けた個数)。
pub fn reindex_core(
    items: &[ReindexItem],
    tiles: &mut [FloatTile],
    mut refresh_tile: impl FnMut(usize),
    tail: impl FnOnce(),
) -> (f32, usize) {
    let total = 0.0f32;
    let mut count = 0usize;
    for item in items {
        if !item.suppressed {
            let index = count;
            count += 1;
            tiles[item.tile].set_float(INDEX_TRAIT, index as f32, true);
            refresh_tile(item.tile);
        }
    }
    tail();
    (total, count)
}

/// 再索引バリアント A〜D（抑制フィールドと後処理が異なるだけで本体は同一）。
pub fn reindex_a(items: &[ReindexItem], tiles: &mut [FloatTile], r: impl FnMut(usize), t: impl FnOnce()) -> (f32, usize) {
    reindex_core(items, tiles, r, t)
}
/// 再索引バリアント B。
pub fn reindex_b(items: &[ReindexItem], tiles: &mut [FloatTile], r: impl FnMut(usize), t: impl FnOnce()) -> (f32, usize) {
    reindex_core(items, tiles, r, t)
}
/// 再索引バリアント C。
pub fn reindex_c(items: &[ReindexItem], tiles: &mut [FloatTile], r: impl FnMut(usize), t: impl FnOnce()) -> (f32, usize) {
    reindex_core(items, tiles, r, t)
}
/// 再索引バリアント D。
pub fn reindex_d(items: &[ReindexItem], tiles: &mut [FloatTile], r: impl FnMut(usize), t: impl FnOnce()) -> (f32, usize) {
    reindex_core(items, tiles, r, t)
}
