//! スクロール位置に合わせた項目選択。
use crate::tile_state::FloatTile;

/// メニューとスクロールタイルがあるとき、スクロール側へ現在値を書き、
/// 別 trait へ 1.0 を書き、位置を項目数の -1 で抑えた番号のタイルを取り、
/// 通知シームと選択シームを呼び、外側選択が抑止されていない場合は
/// 外側選択シーム（タイルがあればその id trait つき）も呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn select_from_scroll(
    menu_present: bool,
    scroll: Option<&mut FloatTile>,
    scroll_value_trait: i32,
    value: f32,
    set_one_trait: i32,
    pos: f32,
    item_count: impl Fn() -> f32,
    get_tile: impl Fn(u32) -> Option<usize>,
    tiles: &[FloatTile],
    notify: impl Fn(Option<usize>),
    mut select: impl FnMut(Option<usize>),
    external_allowed: bool,
    external_select: impl Fn(i32, Option<usize>),
) {
    if menu_present && scroll.is_some() {
        let scroll = scroll.unwrap();
        scroll.set_float(scroll_value_trait, value, false);
        scroll.set_float(set_one_trait, 1.0, true);
        let index = pos.min(item_count() - 1.0) as u32;
        let tile = get_tile(index);
        notify(tile);
        select(tile);
        if external_allowed {
            if let Some(t) = tile {
                external_select(tiles[t].get_float(0xfaa) as i32, tile);
            }
            select(None);
        }
    }
}
