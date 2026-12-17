//! MainMenu (タイトル画面) のタイル提示。
//!
//! 出荷 `menus/options/main_menu.xml` を `fo3_render::menu_tile` で
//! 評価する。ボタンは全て出荷プレハブ `button_basic.xml` の
//! インクルードで、並びと id は出荷 XML の宣言どおり:
//! Continue (id 2) / New (id 3) / Load (id 4) / Settings (id 5) /
//! Crew (id 6) / Quit (id 7)、間隔は親 `main_button_layout` の
//! `_spacing` = 60。
//!
//! コード側が供給する値 (出荷 XML の "set by code" 注記):
//! - io() トレイト `_ShowLogo` / `_ShowButtons` / `_ShowStart` /
//!   `_TitleAlpha`: メニュー表示中はロゴ・ボタン表示、
//!   タイトル不透明度 255 を供給する (Press Start は XML 側の
//!   `&xbox;` 条件で PC では出ない)。
//! - `version` タイル (id 9): XML の文字列は "Version " で、
//!   コードが版番号を足す。原典 exe の版 1.7.0.3 を供給する。
//! - 各ボタンの `_enabled`: プレハブの規則で無効ボタンは減光
//!   される。Continue / Load はクイックセーブの有無で切り替える
//!   (原典はセーブが無ければ Continue を選べない)。
//! - `mouseover`: 選択中ボタンのハイライト枠と背景は
//!   プレハブが mouseover 駆動のため、キーボード選択も
//!   mouseover の供給で表現する (XML の xup/xdown 参照も
//!   mouseover をフォーカス印として使う出荷規則)。
//!
//! 背景画像はタイル側ではなく静止画面機構の担当 (XML の
//! `backdrop` は visible=false でコード制御)。背景の供給は
//! `crate::boot` が INI [Loading] の規則で行う。
//! 文字列テーブル値 (S-GUI-8) は出荷英語版の表示文字列を供給する。

use std::collections::HashMap;

use fo3_render::menu_tile::{DrawItem, TileBox, Value};
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::tile_assets::{eval_env, load_tile_assets, TileAssets};

/// メインメニューの項目 (出荷 XML の宣言順)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MainMenuEntry {
    Continue,
    New,
    Load,
    Settings,
    Crew,
    Quit,
}

impl MainMenuEntry {
    /// 全項目を出荷 XML の宣言順に返す。
    pub fn all() -> [MainMenuEntry; 6] {
        [
            MainMenuEntry::Continue,
            MainMenuEntry::New,
            MainMenuEntry::Load,
            MainMenuEntry::Settings,
            MainMenuEntry::Crew,
            MainMenuEntry::Quit,
        ]
    }

    /// 対応するタイル名 (出荷 XML)。
    pub fn tile_name(self) -> &'static str {
        match self {
            MainMenuEntry::Continue => "main_continue",
            MainMenuEntry::New => "main_new",
            MainMenuEntry::Load => "main_load",
            MainMenuEntry::Settings => "main_settings",
            MainMenuEntry::Crew => "main_crew",
            MainMenuEntry::Quit => "main_quit",
        }
    }
}

/// 項目の有効状態 (呼び出し側がセーブ有無から決める)。
#[derive(Clone, Copy, Debug)]
pub struct MainMenuState {
    /// クイックセーブが存在するか (Continue / Load の有効条件)。
    pub has_save: bool,
}

impl MainMenuState {
    fn enabled(&self, entry: MainMenuEntry) -> bool {
        match entry {
            MainMenuEntry::Continue | MainMenuEntry::Load => self.has_save,
            _ => true,
        }
    }
}

/// MainMenu のタイル提示器。初回表示時に VFS から読み込む。
pub struct MainMenuPresenter {
    loaded: Option<TileAssets>,
    load_failed: bool,
    /// 現在の選択項目 (キーボード・マウス共通)。
    pub selected: MainMenuEntry,
    /// 直近の描画リスト (測定・検証用)。
    last_items: Vec<DrawItem>,
}

impl Default for MainMenuPresenter {
    fn default() -> Self {
        Self::new()
    }
}

impl MainMenuPresenter {
    pub fn new() -> Self {
        Self {
            loaded: None,
            load_failed: false,
            selected: MainMenuEntry::New,
            last_items: Vec::new(),
        }
    }

    fn load(&mut self, vfs: &mut VfsManager) -> bool {
        let mut strings = HashMap::new();
        // 文字列テーブル供給 (S-GUI-8): 出荷英語版の表示文字列。
        strings.insert("sContinue".to_string(), "Continue".to_string());
        strings.insert("sNew".to_string(), "New".to_string());
        strings.insert("sLoad".to_string(), "Load".to_string());
        strings.insert("sSettings".to_string(), "Settings".to_string());
        strings.insert("sCrew".to_string(), "Extras".to_string());
        strings.insert("sQuit".to_string(), "Quit".to_string());
        match load_tile_assets(vfs, "menus/options/main_menu.xml", strings) {
            Some(mut assets) => {
                // io() 供給 (モジュール冒頭の注記参照)。
                assets.io.insert("_ShowLogo".to_string(), Value::Num(1.0));
                assets.io.insert("_ShowButtons".to_string(), Value::Num(1.0));
                assets.io.insert("_ShowStart".to_string(), Value::Num(1.0));
                assets.io.insert("_TitleAlpha".to_string(), Value::Num(255.0));
                self.loaded = Some(assets);
                println!("[MenuTile] MainMenu タイル提示を初期化しました");
                true
            }
            None => false,
        }
    }

    /// 選択を上下へ移す (無効項目は飛ばす。出荷 XML の
    /// xup/xdown 連鎖と同じ環状移動)。
    pub fn move_selection(&mut self, state: &MainMenuState, delta: i32) {
        let all = MainMenuEntry::all();
        let cur = all.iter().position(|e| *e == self.selected).unwrap_or(1);
        for step in 1..=all.len() {
            let idx = (cur as i32 + delta * step as i32).rem_euclid(all.len() as i32) as usize;
            if state.enabled(all[idx]) {
                self.selected = all[idx];
                return;
            }
        }
    }

    /// 座標が当たる項目を返す (マウスホバー・クリック用)。
    /// 描画済みレイアウトが必要なため render 後に呼ぶこと。
    pub fn entry_at(&mut self, x: f32, y: f32, screen_w: f32, screen_h: f32) -> Option<MainMenuEntry> {
        for entry in MainMenuEntry::all() {
            if let Some(b) = self.entry_box(entry, screen_w, screen_h) {
                let [bx, by, bw, bh] = b.rect;
                if x >= bx && x < bx + bw && y >= by && y < by + bh {
                    return Some(entry);
                }
            }
        }
        None
    }

    /// 項目タイルの矩形 (測定・検証用)。
    pub fn entry_box(
        &mut self,
        entry: MainMenuEntry,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<TileBox> {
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
        menu.tile_box(&env, entry.tile_name())
    }

    /// メインメニューをタイルで描く。読み込み失敗時は false。
    pub fn render(
        &mut self,
        state: &MainMenuState,
        batch: &mut TextBatch,
        vfs: &mut VfsManager,
        screen_w: f32,
        screen_h: f32,
    ) -> bool {
        if self.load_failed {
            return false;
        }
        if self.loaded.is_none() && !self.load(vfs) {
            self.load_failed = true;
            return false;
        }
        // 無効な項目が選択されていたら New へ戻す。
        if !state.enabled(self.selected) {
            self.selected = MainMenuEntry::New;
        }
        let assets = self.loaded.as_mut().expect("loaded");
        let TileAssets {
            menu,
            fonts,
            atlas,
            strings,
            palette,
            io,
        } = assets;
        let env = eval_env(fonts, strings, palette, io, screen_w, screen_h);
        menu.clear_dynamics();
        for entry in MainMenuEntry::all() {
            menu.set_dynamic(
                entry.tile_name(),
                "_enabled",
                Value::Num(if state.enabled(entry) { 1.0 } else { 0.0 }),
            );
            menu.set_dynamic(
                entry.tile_name(),
                "mouseover",
                Value::Num(if entry == self.selected { 1.0 } else { 0.0 }),
            );
        }
        // 版表示 (id 9): コード側が版番号を足す出荷規則。
        menu.set_dynamic(
            "version",
            "string",
            Value::Text("Version 1.7.0.3".to_string()),
        );
        let items = menu.draw(&env, atlas.as_ref(), 1.0);
        self.last_items = items.clone();
        fo3_render::menu_tile::emit_batch(&items, batch);
        true
    }

    /// 直近の描画リスト (測定・検証用)。
    pub fn draw_items(&self) -> &[DrawItem] {
        &self.last_items
    }
}
