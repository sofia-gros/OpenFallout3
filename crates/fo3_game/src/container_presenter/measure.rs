//! ContainerPresenter の測定・検証用アクセサ (直近の動的値で
//! 再評価する)。本番描画経路では使わない。

use fo3_render::menu_tile::{DrawItem, TileBox};

use super::{ContainerFeed, ContainerPresenter};
use crate::tile_assets::{eval_env, TileAssets};

/// ContainerMenu / QuantityMenu 上のマウスヒット判定結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContainerHit {
    /// プレイヤー所持品ペインの行。
    PlayerRow(usize),
    /// コンテナペインの行。
    ContainerRow(usize),
    /// 全取りボタン (CM_TakeAllButton)。
    TakeAll,
    /// 終了ボタン (CM_ExitButton)。
    Exit,
    /// 個数指定: 減らす矢印 (QM_DecreaseArrow)。
    QuantityDecrease,
    /// 個数指定: 増やす矢印 (QM_IncreaseArrow)。
    QuantityIncrease,
    /// 個数指定: 確定ボタン (QM_OKButton)。
    QuantityOk,
    /// 個数指定: 取消ボタン (QM_CancelButton)。
    QuantityCancel,
}

fn point_in_box(b: &TileBox, x: f32, y: f32) -> bool {
    let [rx, ry, rw, rh] = b.rect;
    rw > 0.0 && rh > 0.0 && x >= rx && x <= rx + rw && y >= ry && y <= ry + rh
}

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

    /// マウス座標 `(x, y)` にあるコンテナメニューの行・ボタンを判定する。
    pub fn hit_test(
        &mut self,
        feed: &ContainerFeed,
        x: f32,
        y: f32,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<ContainerHit> {
        // 個数指定メニュー表示中は QuantityMenu のボタンのみ判定
        if feed.pending.is_some() {
            for (name, hit) in [
                ("QM_DecreaseArrow", ContainerHit::QuantityDecrease),
                ("QM_IncreaseArrow", ContainerHit::QuantityIncrease),
                ("QM_OKButton", ContainerHit::QuantityOk),
                ("QM_CancelButton", ContainerHit::QuantityCancel),
            ] {
                if let Some(b) = self.quantity_tile_box(name, screen_w, screen_h) {
                    if point_in_box(&b, x, y) {
                        return Some(hit);
                    }
                }
            }
            return None;
        }

        // 全取り・終了ボタン
        for (name, hit) in [
            ("CM_TakeAllButton", ContainerHit::TakeAll),
            ("CM_ExitButton", ContainerHit::Exit),
        ] {
            if let Some(b) = self.tile_box(name, screen_w, screen_h) {
                if point_in_box(&b, x, y) {
                    return Some(hit);
                }
            }
        }

        // プレイヤー側リスト行
        let in_player = self
            .tile_box("CM_Items_InventoryList", screen_w, screen_h)
            .is_none_or(|cb| point_in_box(&cb, x, y));
        if in_player {
            for i in 0..feed.player_rows.len() {
                if let Some(root) = self.row_root(false, i) {
                    if let Some(b) = self.tile_box_at(root, screen_w, screen_h) {
                        if point_in_box(&b, x, y) {
                            return Some(ContainerHit::PlayerRow(i));
                        }
                    }
                }
            }
        }

        // コンテナ側リスト行
        let in_container = self
            .tile_box("CM_Container_InventoryList", screen_w, screen_h)
            .is_none_or(|cb| point_in_box(&cb, x, y));
        if in_container {
            for i in 0..feed.container_rows.len() {
                if let Some(root) = self.row_root(true, i) {
                    if let Some(b) = self.tile_box_at(root, screen_w, screen_h) {
                        if point_in_box(&b, x, y) {
                            return Some(ContainerHit::ContainerRow(i));
                        }
                    }
                }
            }
        }

        None
    }
}
