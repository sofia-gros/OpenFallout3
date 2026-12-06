//! スクロール量の再計算系（OwnerFE 一群と QList62）。

use crate::seam::TileProps;

/// スクロール所有者: 主タイル（任意）、副タイル（任意）、経過量。
pub struct ScrollOwner<T: TileProps> {
    pub primary: Option<T>,
    pub secondary: Option<T>,
    pub elapsed: f32,
}

/// OwnerFE 共通本体。
/// count_src: 件数源シーム（各 VA で異なる集計関数）。round: 丸めシーム。
/// scroll_delta_id / number_of_items_id: 特性名から解決済みの ID。
fn scroll_update<T: TileProps, C: FnMut() -> u32, R: FnMut(f32) -> f32>(
    o: &mut ScrollOwner<T>,
    count_src: &mut C,
    round: &mut R,
    scroll_delta_id: u32,
    number_of_items_id: u32,
) {
    let primary = match &mut o.primary {
        Some(p) => p,
        None => return,
    };
    let remaining = primary.get_f32(0xfb0);
    let mut count: i32 = 1;
    if o.elapsed > 0.0 && remaining > 0.0 && remaining < o.elapsed {
        let progress = count_src() as f32 * (o.elapsed - remaining) / o.elapsed;
        let n = round(progress) as i32 + 1;
        if n > 2 {
            count = n;
        } else {
            count = 2;
        }
        if count > 1 {
            primary.set_f32(scroll_delta_id, (o.elapsed - remaining) / (count - 1) as f32, true);
        }
    }
    if let Some(secondary) = &mut o.secondary {
        secondary.set_f32(number_of_items_id, count as f32, true);
    }
}

/// VA 00629fc0: 件数源は 00629f00、特性名は文字列リテラルから解決。
pub fn scroll_update_9fc0<T: TileProps, C: FnMut() -> u32, R: FnMut(f32) -> f32>(
    o: &mut ScrollOwner<T>, count_src: &mut C, round: &mut R, scroll_delta_id: u32, number_of_items_id: u32,
) {
    scroll_update(o, count_src, round, scroll_delta_id, number_of_items_id)
}

/// VA 0062fc40: 件数源は 0062d8a0。
pub fn scroll_update_fc40<T: TileProps, C: FnMut() -> u32, R: FnMut(f32) -> f32>(
    o: &mut ScrollOwner<T>, count_src: &mut C, round: &mut R, scroll_delta_id: u32, number_of_items_id: u32,
) {
    scroll_update(o, count_src, round, scroll_delta_id, number_of_items_id)
}

/// VA 0062fd60: 件数源は 0062d960。
pub fn scroll_update_fd60<T: TileProps, C: FnMut() -> u32, R: FnMut(f32) -> f32>(
    o: &mut ScrollOwner<T>, count_src: &mut C, round: &mut R, scroll_delta_id: u32, number_of_items_id: u32,
) {
    scroll_update(o, count_src, round, scroll_delta_id, number_of_items_id)
}

/// VA 0062fe80: 件数源は 0062da20。特性名は未特定の文字列定数から解決（呼び出し側で ID 化）。
pub fn scroll_update_fe80<T: TileProps, C: FnMut() -> u32, R: FnMut(f32) -> f32>(
    o: &mut ScrollOwner<T>, count_src: &mut C, round: &mut R, scroll_delta_id: u32, number_of_items_id: u32,
) {
    scroll_update(o, count_src, round, scroll_delta_id, number_of_items_id)
}

/// VA 0062ffa0: 件数源は 0062dae0。
pub fn scroll_update_ffa0<T: TileProps, C: FnMut() -> u32, R: FnMut(f32) -> f32>(
    o: &mut ScrollOwner<T>, count_src: &mut C, round: &mut R, scroll_delta_id: u32, number_of_items_id: u32,
) {
    scroll_update(o, count_src, round, scroll_delta_id, number_of_items_id)
}

/// VA 006375d0: 件数源は 00636ff0。
pub fn scroll_update_75d0<T: TileProps, C: FnMut() -> u32, R: FnMut(f32) -> f32>(
    o: &mut ScrollOwner<T>, count_src: &mut C, round: &mut R, scroll_delta_id: u32, number_of_items_id: u32,
) {
    scroll_update(o, count_src, round, scroll_delta_id, number_of_items_id)
}

/// VA 0062fb20 の所有者状態。
pub struct QListOwner<T: TileProps> {
    pub tile: Option<T>,
    pub items: Option<T>,
    pub total: f32,
}

/// VA 0062fb20: 件数源は 0062d7e0。主タイルへ scroll_delta、項目タイルへ number_of_items を書く。
pub fn qlist_update<T: TileProps, C: FnMut() -> u32, R: FnMut(f32) -> f32>(
    o: &mut QListOwner<T>,
    count_src: &mut C,
    round: &mut R,
    scroll_delta_id: u32,
    number_of_items_id: u32,
) {
    let tile = match &mut o.tile {
        Some(t) => t,
        None => return,
    };
    let cur = tile.get_f32(0xfb0);
    let mut count: i32 = 1;
    if o.total > 0.0 && cur > 0.0 && cur < o.total {
        let f = count_src() as f32 * (o.total - cur) / o.total;
        let n = round(f) as i32 + 1;
        if n > 2 {
            count = n;
        } else {
            count = 2;
        }
        if count > 1 {
            tile.set_f32(scroll_delta_id, (o.total - cur) / (count - 1) as f32, true);
        }
    }
    if let Some(items) = &mut o.items {
        items.set_f32(number_of_items_id, count as f32, true);
    }
}
