//! PipBoyPresenter の測定・検証用アクセサ (直近の動的値で
//! 再評価する)。本番描画経路では使わない。CharGenPresenter の
//! measure と同じ形で、ページ (メニュー) 単位に引けるようにする。

use fo3_render::menu_tile::{DrawItem, TileBox};

use super::{MenuSlot, PipBoyPresenter};
use crate::pipboy::{DataTab, PipBoyState, PipPage, StatsTab};
use crate::tile_assets::{eval_env, TileAssets};

/// Pip-Boy タイル上のマウスヒット判定結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PipBoyHit {
    /// リスト内の行インデックス (装備/使用/選択)。
    Row(usize),
    /// 下部サブタブのインデックス (0..5)。
    Tab(usize),
    /// メインページ見出しクリック (Stats → Items → Data 循環)。
    PageCycle,
}

fn point_in_box(b: &TileBox, x: f32, y: f32) -> bool {
    let [rx, ry, rw, rh] = b.rect;
    rw > 0.0 && rh > 0.0 && x >= rx && x <= rx + rw && y >= ry && y <= ry + rh
}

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

    /// マウス座標 `(x, y)` にある Pip-Boy の行・タブ・ページ見出しを判定する。
    pub fn hit_test(
        &mut self,
        state: &PipBoyState,
        x: f32,
        y: f32,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<PipBoyHit> {
        let (bx, by, scale) = super::pipboy_viewport(screen_w, screen_h);
        let x = (x - bx) / scale;
        let y = (y - by) / scale;
        let screen_w = super::PIPBOY_LOGICAL_W;
        let screen_h = super::PIPBOY_LOGICAL_H;
        let page = state.page;
        // 1. 現在アクティブなリストコンテナの行を判定
        let (container, row_count): (Option<&str>, usize) = match page {
            PipPage::Stats => match state.stats_tab {
                StatsTab::Special => (Some("stats_special_container"), state.stats.special_names.len()),
                StatsTab::Skills => (Some("stats_skills_container"), state.stats.skill_names.len()),
                StatsTab::Perks => (Some("stats_perks_container"), state.stats.perks.len()),
                StatsTab::General => (Some("stats_general_container"), state.stats.derived_rows.len()),
                StatsTab::Status => (None, 0),
            },
            PipPage::Items => {
                let n = state
                    .item_rows
                    .iter()
                    .filter(|r| r.category == state.items_tab)
                    .count();
                (Some("IM_InventoryList"), n)
            }
            PipPage::Data => match state.data_tab {
                DataTab::Quests => (Some("MM_QuestsList"), state.quest_rows.len()),
                DataTab::Notes => (Some("MM_NotesList"), state.notes.len()),
                DataTab::Radio => (Some("MM_RadioStationList"), state.radio_stations.len()),
                DataTab::LocalMap | DataTab::WorldMap => (None, 0),
            },
        };
        if let Some(cname) = container {
            // リストコンテナのクリップ領域内にカーソルがある場合のみ行を判定
            let in_container = self
                .tile_box(page, cname, screen_w, screen_h)
                .is_none_or(|cb| point_in_box(&cb, x, y));
            if in_container {
                for i in 0..row_count {
                    if let Some(root) = self.instance_root(page, cname, i) {
                        if let Some(b) = self.tile_box_at(page, root, screen_w, screen_h) {
                            if point_in_box(&b, x, y) {
                                return Some(PipBoyHit::Row(i));
                            }
                        }
                    }
                }
            }
        }

        // 2. 下部サブタブの判定
        match page {
            PipPage::Items | PipPage::Data => {
                for i in 0..5 {
                    if let Some(root) = self.tab_root(page, i) {
                        if let Some(b) = self.tile_box_at(page, root, screen_w, screen_h) {
                            if point_in_box(&b, x, y) {
                                return Some(PipBoyHit::Tab(i));
                            }
                        }
                    }
                }
            }
            PipPage::Stats => {
                const STATS_TABS: [&str; 5] = [
                    "stats_status_button",
                    "stats_special_button",
                    "stats_skills_button",
                    "stats_perks_button",
                    "stats_general_button",
                ];
                for (i, name) in STATS_TABS.iter().enumerate() {
                    if let Some(b) = self.tile_box(page, name, screen_w, screen_h) {
                        if point_in_box(&b, x, y) {
                            return Some(PipBoyHit::Tab(i));
                        }
                    }
                }
            }
        }

        // 3. 左上のメインページ見出しクリックで Stats -> Items -> Data 切替
        let headline = match page {
            PipPage::Stats => "stats_headline",
            PipPage::Items => "IM_Headline_Title",
            PipPage::Data => "MM_Headline_Title",
        };
        if let Some(b) = self.tile_box(page, headline, screen_w, screen_h) {
            if point_in_box(&b, x, y) {
                return Some(PipBoyHit::PageCycle);
            }
        }
        None
    }
}
