//! RaceSexPresenter の測定・検証用アクセサ (本体は mod.rs)。

use fo3_render::menu_tile::{DrawItem, TileBox};

use super::RaceSexPresenter;
use crate::tile_assets::{eval_env, TileAssets};

impl RaceSexPresenter {
    /// 直近の描画リスト (測定・検証用)。
    pub fn draw_items(&self) -> &[DrawItem] {
        &self.last_items
    }

    /// 直近の描画で登録したマウスクリック領域。
    pub fn click_zones(&self) -> &[fo3_engine::chargen_menu::ChargenClickZone] {
        &self.zones
    }

    /// 項目テンプレートの実体一覧 (測定・検証用)。
    pub fn item_instances(&self) -> &[usize] {
        &self.item_instances
    }

    /// スライダー実体のルート一覧 (測定・検証用)。
    pub fn slider_instances(&self) -> &[usize] {
        &self.slider_instances
    }

    /// 名前指定タイルの矩形 (測定・検証用)。
    pub fn tile_box(&mut self, name: &str, screen_w: f32, screen_h: f32) -> Option<TileBox> {
        let assets = self.loaded.as_mut()?;
        let TileAssets {
            menu,
            fonts,
            strings,
            palette,
            io,
            ..
        } = assets;
        let env = eval_env(fonts, strings, palette, io, screen_w, screen_h);
        menu.tile_box(&env, name)
    }

    /// インデックス指定タイルの数値トレイト (測定・検証用)。
    pub fn tile_trait_num_at(
        &mut self,
        tile: usize,
        trait_name: &str,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<f32> {
        let assets = self.loaded.as_mut()?;
        let TileAssets {
            menu,
            fonts,
            strings,
            palette,
            io,
            ..
        } = assets;
        let env = eval_env(fonts, strings, palette, io, screen_w, screen_h);
        menu.tile_trait_num_at(&env, tile, trait_name)
    }

    /// インデックス指定タイルの矩形 (測定・検証用)。
    pub fn tile_box_at(&mut self, tile: usize, screen_w: f32, screen_h: f32) -> Option<TileBox> {
        let assets = self.loaded.as_mut()?;
        let TileAssets {
            menu,
            fonts,
            strings,
            palette,
            io,
            ..
        } = assets;
        let env = eval_env(fonts, strings, palette, io, screen_w, screen_h);
        menu.tile_box_at(&env, tile)
    }

    /// インデックス指定タイルの文字列トレイト (測定・検証用)。
    pub fn tile_trait_string_at(
        &mut self,
        tile: usize,
        trait_name: &str,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<String> {
        let assets = self.loaded.as_mut()?;
        let TileAssets {
            menu,
            fonts,
            strings,
            palette,
            io,
            ..
        } = assets;
        let env = eval_env(fonts, strings, palette, io, screen_w, screen_h);
        menu.tile_trait_string_at(&env, tile, trait_name)
    }

    /// 名前指定タイルの文字列トレイト (測定・検証用)。
    pub fn tile_trait_string(
        &mut self,
        name: &str,
        trait_name: &str,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<String> {
        let assets = self.loaded.as_mut()?;
        let TileAssets {
            menu,
            fonts,
            strings,
            palette,
            io,
            ..
        } = assets;
        let env = eval_env(fonts, strings, palette, io, screen_w, screen_h);
        menu.tile_trait_string(&env, name, trait_name)
    }

    /// 名前指定タイルの数値トレイト (測定・検証用)。
    pub fn tile_trait_num(
        &mut self,
        name: &str,
        trait_name: &str,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<f32> {
        let assets = self.loaded.as_mut()?;
        let TileAssets {
            menu,
            fonts,
            strings,
            palette,
            io,
            ..
        } = assets;
        let env = eval_env(fonts, strings, palette, io, screen_w, screen_h);
        menu.tile_trait_num(&env, name, trait_name)
    }
}
