//! 一覧内移動（前後・ページ単位）の移動先決定。
use crate::tile_state::FloatTile;

/// 移動対象タイルのモデル。
#[derive(Clone, Copy, Debug)]
pub struct NavTile {
    /// 並び番号 trait の値。
    pub index_value: f32,
    /// 有効 trait。
    pub enabled: bool,
}

/// 操作コードから移動量を決める。2 = +1、1 = -1、
/// 15 / 16 はコンテナのスクロール量 / 刻み trait の比を丸めシームで整数化（15 は負）。
pub fn navigation_delta(
    action: u32,
    container: Option<(f32, f32)>,
    round_to_step: impl Fn(f32) -> i32,
) -> i32 {
    match action {
        2 => 1,
        1 => -1,
        15 => container.map_or(0, |(pos, step)| round_to_step(-pos / step)),
        16 => container.map_or(0, |(pos, step)| round_to_step(pos / step)),
        _ => 0,
    }
}

/// 移動先を探す。本体が有効で移動量があり項目があれば、現在位置 + 移動量を
/// [0, 末尾] に収め、その番号のタイルを探す。見つけたタイルが無効なら
/// 方向へ進み続け、端を超えたら逆方向へ末尾側から探し直す。
/// 選択中と同じタイルしか得られない場合は None（原典の 0 返しに対応）。
pub fn navigation_move(
    list_enabled: bool,
    delta: i32,
    count: i32,
    selected: Option<usize>,
    tiles: &[NavTile],
    get_at: impl Fn(i32) -> Option<usize>,
) -> Option<usize> {
    if !list_enabled || delta == 0 || count == 0 {
        return None;
    }
    let last = count - 1;
    let mut current: i32 = if let Some(sel) = selected {
        let mut cur = tiles[sel].index_value as i32 + delta;
        if cur < 0 {
            cur = 0;
        } else if cur > last {
            cur = last;
        }
        cur
    } else if delta > 0 {
        0
    } else {
        last
    };
    let mut result: Option<usize>;
    loop {
        result = tiles.iter().position(|t| t.index_value == current as f32);
        match result {
            Some(pos) if !tiles[pos].enabled => {
                result = None;
                if delta > 0 {
                    current += 1;
                    if current > last {
                        let mut i = last - 1;
                        loop {
                            if result.is_some() && tiles[result.unwrap()].enabled {
                                break;
                            }
                            if i < 0 {
                                break;
                            }
                            result = get_at(i);
                            i -= 1;
                        }
                        break;
                    }
                } else if delta < 0 {
                    current -= 1;
                    if current < 0 {
                        let mut i = 1;
                        loop {
                            if result.is_some() && tiles[result.unwrap()].enabled {
                                break;
                            }
                            if i > last {
                                break;
                            }
                            result = get_at(i);
                            i += 1;
                        }
                        break;
                    }
                }
            }
            _ => break,
        }
    }
    match result {
        Some(pos) if Some(pos) != selected => Some(pos),
        _ => None,
    }
}

/// 移動バリアント A〜C（有効判定の出所が異なるだけで本体は同一）。
pub fn navigation_move_a(list_enabled: bool, delta: i32, count: i32, selected: Option<usize>, tiles: &[NavTile], get_at: impl Fn(i32) -> Option<usize>) -> Option<usize> {
    navigation_move(list_enabled, delta, count, selected, tiles, get_at)
}
/// 移動バリアント B。
pub fn navigation_move_b(list_enabled: bool, delta: i32, count: i32, selected: Option<usize>, tiles: &[NavTile], get_at: impl Fn(i32) -> Option<usize>) -> Option<usize> {
    navigation_move(list_enabled, delta, count, selected, tiles, get_at)
}
/// 移動バリアント C。
pub fn navigation_move_c(list_enabled: bool, delta: i32, count: i32, selected: Option<usize>, tiles: &[NavTile], get_at: impl Fn(i32) -> Option<usize>) -> Option<usize> {
    navigation_move(list_enabled, delta, count, selected, tiles, get_at)
}

/// FloatTile 列から NavTile を作る補助（検証用）。
pub fn nav_tiles_from(tiles: &[FloatTile], index_trait: i32, enabled_trait: i32) -> Vec<NavTile> {
    tiles
        .iter()
        .map(|t| NavTile { index_value: t.get_float(index_trait), enabled: t.get_bool(enabled_trait) })
        .collect()
}
