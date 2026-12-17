//! PipBoyPresenter の測定・検証用アクセサ (直近の動的値で
//! 再評価する)。本番描画経路では使わない。CharGenPresenter の
//! measure と同じ形で、ページ (メニュー) 単位に引けるようにする。

use fo3_render::menu_tile::{DrawItem, TileBox};

use super::{MenuSlot, PipBoyPresenter};
use crate::pipboy::PipPage;
use crate::tile_assets::{eval_env, TileAssets};

impl PipBoyPresenter {
    /// 直近の描画リスト (測定・検証用)。
    pub fn draw_items(&self) -> &[DrawItem] {
        &self.last_items
    }

    fn slot_mut(&mut self, page: PipPage) -> &mut MenuSlot {
        match page {
            PipPage::Stats => &mut self.stats_slot,
            PipPage::Items => &mut self.items_slot,
            PipPage::Data => &mut self.map_slot,
        }
    }

    /// リストコンテナの実体ルート (測定・検証用)。
    pub fn instance_root(&self, page: PipPage, container: &str, i: usize) -> Option<usize> {
        let slot = match page {
            PipPage::Stats => &self.stats_slot,
            PipPage::Items => &self.items_slot,
            PipPage::Data => &self.map_slot,
        };
        slot.instances.get(container)?.get(i).copied()
    }

    /// タブラインのボタン実体ルート (測定・検証用)。
    pub fn tab_root(&self, page: PipPage, i: usize) -> Option<usize> {
        let slot = match page {
            PipPage::Stats => &self.stats_slot,
            PipPage::Items => &self.items_slot,
            PipPage::Data => &self.map_slot,
        };
        slot.tab_instances.get(i).copied()
    }

    /// 名前指定タイルの矩形 (測定・検証用)。
    pub fn tile_box(
        &mut self,
        page: PipPage,
        name: &str,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<TileBox> {
        let assets = self.slot_mut(page).loaded.as_mut()?;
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

    /// インデックス指定タイルの矩形 (測定・検証用)。
    pub fn tile_box_at(
        &mut self,
        page: PipPage,
        idx: usize,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<TileBox> {
        let assets = self.slot_mut(page).loaded.as_mut()?;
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

    /// 名前指定タイルの数値トレイト (測定・検証用)。
    pub fn tile_trait_num(
        &mut self,
        page: PipPage,
        name: &str,
        trait_name: &str,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<f32> {
        let assets = self.slot_mut(page).loaded.as_mut()?;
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

    /// インデックス指定タイルの数値トレイト (測定・検証用)。
    pub fn tile_trait_num_at(
        &mut self,
        page: PipPage,
        idx: usize,
        trait_name: &str,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<f32> {
        let assets = self.slot_mut(page).loaded.as_mut()?;
        let TileAssets {
            menu,
            fonts,
            strings,
            palette,
            io,
            ..
        } = assets;
        let env = eval_env(fonts, strings, palette, io, screen_w, screen_h);
        menu.tile_trait_num_at(&env, idx, trait_name)
    }

    /// 名前指定タイルのインデックス (測定・検証用)。
    pub fn tile_index_of(&mut self, page: PipPage, name: &str) -> usize {
        let assets = self.slot_mut(page).loaded.as_mut().expect("loaded");
        assets.menu.tile_index(name).expect("tile exists")
    }

    /// 名前指定タイルの文字列トレイト (測定・検証用)。
    pub fn tile_trait_string(
        &mut self,
        page: PipPage,
        name: &str,
        trait_name: &str,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<String> {
        let assets = self.slot_mut(page).loaded.as_mut()?;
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

    /// インデックス指定タイルの文字列トレイト (測定・検証用)。
    pub fn tile_trait_string_at(
        &mut self,
        page: PipPage,
        idx: usize,
        trait_name: &str,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<String> {
        let assets = self.slot_mut(page).loaded.as_mut()?;
        let TileAssets {
            menu,
            fonts,
            strings,
            palette,
            io,
            ..
        } = assets;
        let env = eval_env(fonts, strings, palette, io, screen_w, screen_h);
        menu.tile_trait_string_at(&env, idx, trait_name)
    }
}
