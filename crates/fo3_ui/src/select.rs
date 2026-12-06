//! 有効判定系と選択系、およびハイライト再描画系。

use crate::seam::{HighlightTile, TileProps};

/// 有効判定の共通形: タイルが存在し、特性が真であること。
/// trait_id は特性名（文字列リテラルまたは未特定の文字列定数）から解決済みの ID。
pub fn tile_enabled<T: TileProps>(tile: Option<&mut T>, trait_id: u32) -> bool {
    match tile {
        Some(t) => t.get_bool(trait_id),
        None => false,
    }
}

/// VA 0062e2d0: "_enabled" 特性による有効判定。
pub fn enabled_e2d0<T: TileProps>(tile: Option<&mut T>, trait_id: u32) -> bool {
    tile_enabled(tile, trait_id)
}

/// VA 0062e7a0: "_enabled" 特性による有効判定。
pub fn enabled_e7a0<T: TileProps>(tile: Option<&mut T>, trait_id: u32) -> bool {
    tile_enabled(tile, trait_id)
}

/// VA 0062ebe0: "_enabled" 特性による有効判定。
pub fn enabled_ebe0<T: TileProps>(tile: Option<&mut T>, trait_id: u32) -> bool {
    tile_enabled(tile, trait_id)
}

/// VA 0062f250: 未特定文字列定数の特性による有効判定。
pub fn enabled_f250<T: TileProps>(tile: Option<&mut T>, trait_id: u32) -> bool {
    tile_enabled(tile, trait_id)
}

/// VA 0062f690: "_enabled" 特性による有効判定。
pub fn enabled_f690<T: TileProps>(tile: Option<&mut T>, trait_id: u32) -> bool {
    tile_enabled(tile, trait_id)
}

/// VA 006321b0: "_enabled" 特性による有効判定。
pub fn enabled_21b0<T: TileProps>(tile: Option<&mut T>, trait_id: u32) -> bool {
    tile_enabled(tile, trait_id)
}

/// VA 00637240: "_enabled" 特性による有効判定。
pub fn enabled_7240<T: TileProps>(tile: Option<&mut T>, trait_id: u32) -> bool {
    tile_enabled(tile, trait_id)
}

/// VA 0063d890: "_enabled" 特性による有効判定。
pub fn enabled_d890<T: TileProps>(tile: Option<&mut T>, trait_id: u32) -> bool {
    tile_enabled(tile, trait_id)
}

/// 選択候補: 型チェック結果と特性の真偽を事前解決したもの。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Candidate {
    pub kind_ok: bool,
    pub trait_on: bool,
}

/// 選択系の共通形: 有効なら、候補なしでも、型チェックと特性が通れば選択して再描画する。
fn select_core<R: FnMut()>(
    enabled: bool,
    object: Option<Candidate>,
    selected: &mut Option<Candidate>,
    refresh: &mut R,
) -> bool {
    if enabled && (object.is_none() || (object.unwrap().kind_ok && object.unwrap().trait_on)) {
        *selected = object;
        refresh();
        return true;
    }
    false
}

/// VA 0062e690: ガードは 0062e2d0、再描画は 0062cff0。
pub fn select_e690<R: FnMut()>(enabled: bool, object: Option<Candidate>, selected: &mut Option<Candidate>, refresh: &mut R) -> bool {
    select_core(enabled, object, selected, refresh)
}

/// VA 0062ead0: ガードは 0062e7a0、再描画は 0062d140。選択先は tile スロット。
pub fn select_ead0<R: FnMut()>(enabled: bool, object: Option<Candidate>, tile_slot: &mut Option<Candidate>, refresh: &mut R) -> bool {
    select_core(enabled, object, tile_slot, refresh)
}

/// VA 0062ef10: ガードは 0062ebe0、再描画は 0062d290。
pub fn select_ef10<R: FnMut()>(enabled: bool, object: Option<Candidate>, selected: &mut Option<Candidate>, refresh: &mut R) -> bool {
    select_core(enabled, object, selected, refresh)
}

/// VA 0062f580: ガードは 0062f250、再描画は 0062d3e0。
pub fn select_f580<R: FnMut()>(enabled: bool, object: Option<Candidate>, selected: &mut Option<Candidate>, refresh: &mut R) -> bool {
    select_core(enabled, object, selected, refresh)
}

/// VA 0062f9c0: ガードは 0062f690、再描画は 0062d530。
pub fn select_f9c0<R: FnMut()>(enabled: bool, object: Option<Candidate>, selected: &mut Option<Candidate>, refresh: &mut R) -> bool {
    select_core(enabled, object, selected, refresh)
}

/// VA 00632e50: ガードは 006321b0、再描画は 00629d90。
pub fn select_2e50<R: FnMut()>(enabled: bool, object: Option<Candidate>, selected: &mut Option<Candidate>, refresh: &mut R) -> bool {
    select_core(enabled, object, selected, refresh)
}

/// VA 006372e0: ガードは 00637240、再描画は 00636d70。
pub fn select_72e0<R: FnMut()>(enabled: bool, object: Option<Candidate>, selected: &mut Option<Candidate>, refresh: &mut R) -> bool {
    select_core(enabled, object, selected, refresh)
}

/// VA 0063d930: ガードは 0063d890、再描画は 0063d4a0。
pub fn select_d930<R: FnMut()>(enabled: bool, object: Option<Candidate>, selected: &mut Option<Candidate>, refresh: &mut R) -> bool {
    select_core(enabled, object, selected, refresh)
}

/// ハイライト再描画の共通形（00629d90 / 0063d4a0 と同一構造）。
/// container: 対象タイル（任意）。target: 対象ハンドル（任意）。
/// highlight_id / selected_height_id: "_highlight_y" / "_selected_height" から解決済みの ID。
fn highlight_refresh<T: HighlightTile>(
    container: Option<&mut T>,
    target: Option<usize>,
    highlight_id: u32,
    selected_height_id: u32,
) {
    if let Some(mc) = container {
        if let Some(m10) = target {
            let a = mc.child(highlight_id);
            a.set_pair(0x7d0, m10, 0xfa2);
            a.refresh(0);
            let b = mc.child(selected_height_id);
            b.set_pair(0x7d0, m10, 0xfb0);
            b.refresh(0);
        } else {
            mc.set_f32(highlight_id, -1.0, true);
            mc.set_f32(selected_height_id, 0.0, true);
        }
    }
}

/// VA 00629d90: ハイライト再描画。
pub fn highlight_9d90<T: HighlightTile>(
    container: Option<&mut T>, target: Option<usize>, highlight_id: u32, selected_height_id: u32,
) {
    highlight_refresh(container, target, highlight_id, selected_height_id)
}

/// VA 0063d4a0: ハイライト再描画。
pub fn highlight_d4a0<T: HighlightTile>(
    container: Option<&mut T>, target: Option<usize>, highlight_id: u32, selected_height_id: u32,
) {
    highlight_refresh(container, target, highlight_id, selected_height_id)
}
