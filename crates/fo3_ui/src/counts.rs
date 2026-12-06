//! 件数集計系: リスト内の有効要素数からタイル特性値を差し引く一群。
//! presence は各ノードの対象フィールドが非 null かを表す真偽列（開始点の番兵含むかは呼び出し側）。

use crate::seam::TileProps;

/// 共通形: 有効要素数 - (unsigned)tile特性値。
fn count_minus_prop<T: TileProps>(presence: &[bool], tile: &mut T, trait_id: u32) -> u32 {
    let mut count: u32 = 0;
    for p in presence {
        if *p {
            count += 1;
        }
    }
    count - (tile.get_f32(trait_id) as u32)
}

/// VA 00629ee0: 値が非 null のノード数を数える（差し引きなし）。
pub fn count_values(presence: &[bool]) -> i32 {
    let mut result: i32 = 0;
    for p in presence {
        if *p {
            result += 1;
        }
    }
    result
}

/// VA 00629f00: 番兵を含むリストの item 件数 - タイル特性（ID は文字列定数から解決済み）。
pub fn count_items_minus_prop<T: TileProps>(presence: &[bool], tile: &mut T, trait_id: u32) -> u32 {
    count_minus_prop(presence, tile, trait_id)
}

/// VA 0062d7e0: data 件数 - タイル特性 "_num_filtered"。
pub fn count_data_minus_filtered<T: TileProps>(presence: &[bool], tile: &mut T, trait_id: u32) -> u32 {
    count_minus_prop(presence, tile, trait_id)
}

/// VA 0062d8a0: object 件数 - タイル特性 "_num_filtered"。
pub fn count_objects_minus_filtered<T: TileProps>(presence: &[bool], tile: &mut T, trait_id: u32) -> u32 {
    count_minus_prop(presence, tile, trait_id)
}

/// VA 0062d960: 番兵から辿る unk0 件数 - 統計タイル特性（ID は文字列定数から解決済み）。
pub fn count_unk0_minus_prop<T: TileProps>(presence: &[bool], tile: &mut T, trait_id: u32) -> u32 {
    count_minus_prop(presence, tile, trait_id)
}

/// VA 0062da20: 番兵から辿る item 件数 - タイル特性（ID は文字列定数から解決済み）。
pub fn count_list_items_minus_prop<T: TileProps>(presence: &[bool], tile: &mut T, trait_id: u32) -> u32 {
    count_minus_prop(presence, tile, trait_id)
}

/// VA 0062dae0: data 件数 - タイル特性（シンボル定数から解決済み）。
pub fn count_data_minus_prop<T: TileProps>(presence: &[bool], tile: &mut T, trait_id: u32) -> u32 {
    count_minus_prop(presence, tile, trait_id)
}

/// VA 00636ff0: value 件数 - タイル特性（ID は文字列定数から解決済み）。
pub fn count_values_minus_prop<T: TileProps>(presence: &[bool], tile: &mut T, trait_id: u32) -> u32 {
    count_minus_prop(presence, tile, trait_id)
}

/// VA 0063d720: data 件数 - タイル特性 "_num_filtered"。
pub fn count_data_minus_filtered2<T: TileProps>(presence: &[bool], tile: &mut T, trait_id: u32) -> u32 {
    count_minus_prop(presence, tile, trait_id)
}
