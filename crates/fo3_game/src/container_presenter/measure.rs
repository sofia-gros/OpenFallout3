//! ContainerPresenter の測定・検証用アクセサ (直近の動的値で
//! 再評価する)。本番描画経路では使わない。

use fo3_render::menu_tile::{DrawItem, TileBox};

use super::ContainerPresenter;
use crate::tile_assets::{eval_env, TileAssets};

impl ContainerPresenter {
    /// 直近の描画リスト (測定・検証用)。
    pub fn draw_items(&self) -> &[DrawItem] {
        &self.last_items
    }

    /// 行実体のルート (測定・検証用)。`container_side` が真なら
    /// コンテナ側リスト、偽ならプレイヤー側リスト。
    pub fn row_root(&self, container_side: bool, i: usize) -> Option<usize> {
        let key = if container_side {
            "CM_Container_InventoryList"
        } else {
            "CM_Items_InventoryList"
        };
        self.instances.get(key).and_then(|v| v.get(i)).copied()
    }

    /// コンテナメニュー側の名前指定タイルの矩形 (測定・検証用)。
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

    /// コンテナメニュー側のインデックス指定タイルの矩形。
    pub fn tile_box_at(&mut self, idx: usize, screen_w: f32, screen_h: f32) -> Option<TileBox> {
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
        menu.tile_box_at(&env, idx)
    }

    /// コンテナメニュー側の名前指定タイルの文字列トレイト。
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

    /// 個数指定メニュー側の名前指定タイルの矩形 (測定・検証用)。
    pub fn quantity_tile_box(
        &mut self,
        name: &str,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<TileBox> {
        let assets = self.quantity_loaded.as_mut()?;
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

    /// 個数指定メニュー側の名前指定タイルの文字列トレイト。
    pub fn quantity_trait_string(
        &mut self,
        name: &str,
        trait_name: &str,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<String> {
        let assets = self.quantity_loaded.as_mut()?;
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

    /// 個数指定メニュー側の名前指定タイルの数値トレイト。
    pub fn quantity_trait_num(
        &mut self,
        name: &str,
        trait_name: &str,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<f32> {
        let assets = self.quantity_loaded.as_mut()?;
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
