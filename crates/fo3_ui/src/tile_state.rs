//! タイルの trait 値モデルと有効判定。
use std::collections::HashMap;

/// trait 番号をキーに float / bool 値を保持するタイルのモデル。
#[derive(Default, Clone, Debug)]
pub struct FloatTile {
    /// float trait 値。
    pub floats: HashMap<i32, f32>,
    /// bool trait 値。
    pub bools: HashMap<i32, bool>,
}

impl FloatTile {
    /// float trait を読む（未設定は 0.0）。
    pub fn get_float(&self, trait_id: i32) -> f32 {
        self.floats.get(&trait_id).copied().unwrap_or(0.0)
    }
    /// float trait を書く（第3引数は原典の「即時反映」フラグで、値の計算には影響しない）。
    pub fn set_float(&mut self, trait_id: i32, value: f32, _immediate: bool) {
        self.floats.insert(trait_id, value);
    }
    /// bool trait を読む（未設定は false）。
    pub fn get_bool(&self, trait_id: i32) -> bool {
        self.bools.get(&trait_id).copied().unwrap_or(false)
    }
    /// bool trait を書く。
    pub fn set_bool(&mut self, trait_id: i32, value: bool) {
        self.bools.insert(trait_id, value);
    }
}

/// 項目の並び番号を保持する trait 番号。
pub const INDEX_TRAIT: i32 = 0xfac;
/// スクロール量を保持する trait 番号。
pub const SCROLL_POS_TRAIT: i32 = 0xfb0;
/// 項目 id を保持する trait 番号。
pub const ITEM_ID_TRAIT: i32 = 0xfaa;

/// タイルが存在し、有効 trait が真であるか。
pub fn tile_enabled(tile: Option<&FloatTile>, enabled_trait: i32) -> bool {
    tile.is_some() && tile.unwrap().get_bool(enabled_trait)
}

/// リスト系の有効判定（バリアント A）。
pub fn list_enabled_a(tile: Option<&FloatTile>, enabled_trait: i32) -> bool {
    tile_enabled(tile, enabled_trait)
}
/// リストビューの有効判定（バリアント A）。
pub fn list_view_enabled_a(tile: Option<&FloatTile>, enabled_trait: i32) -> bool {
    tile_enabled(tile, enabled_trait)
}
/// リストボックスの有効判定（バリアント A）。
pub fn list_box_enabled_a(tile: Option<&FloatTile>, enabled_trait: i32) -> bool {
    tile_enabled(tile, enabled_trait)
}
/// リストボックスの有効判定（バリアント B）。
pub fn list_box_enabled_b(tile: Option<&FloatTile>, enabled_trait: i32) -> bool {
    tile_enabled(tile, enabled_trait)
}
/// リストビューの有効判定（バリアント B）。
pub fn list_view_enabled_b(tile: Option<&FloatTile>, enabled_trait: i32) -> bool {
    tile_enabled(tile, enabled_trait)
}
/// リストビューの有効判定（バリアント C）。
pub fn list_view_enabled_c(tile: Option<&FloatTile>, enabled_trait: i32) -> bool {
    tile_enabled(tile, enabled_trait)
}
