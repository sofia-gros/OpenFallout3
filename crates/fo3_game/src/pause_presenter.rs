//! PauseMenu (ポーズ／システムメニュー) のタイル提示。
//!
//! 出荷 `menus/options/pause_menu.xml` (Fallout - Misc.bsa 実測)
//! を `fo3_render::menu_tile` で評価する。提示のみを担い、開閉と
//! 項目の状態は `crate::pause_menu` が正本を持つ。
//!
//! 出荷 XML の構造 (実測):
//! - ルート `PauseMenu` にクラス供給のフラグ群
//!   (`_FlagIsPlayerDead` 等) が既定値として書かれており、
//!   ボタンの `_enabled` 式がそれを読む。本提示器は
//!   `_FlagIsPlayerDead` だけを実状態 (プレイヤー HP) から
//!   供給し、他は XML 既定のまま使う。
//! - ボタンは `button_basic.xml` を取り込む image で、
//!   `pause_button_layout` (hotrect) の中に `_spacing` 60 で
//!   5 個並ぶ。各ボタンのハイライトは `mouseover` トレイトが
//!   駆動する (枠表示 `_box_visible` と背景フィル alpha が
//!   mouseover 依存)。本提示器は選択中ボタンへ mouseover 1、
//!   他へ 0 を供給する。
//! - ルートの `<alpha> 0 </alpha>` は原典のフェード制御が
//!   コードから書く前提の初期値で、開いた直後からフェードイン
//!   する。本提示器はフェード完了値 255 を供給する (フェード
//!   アニメーション自体は未接続、SEAMS.md S-GUI-24)。
//!
//! 文字列 (`&-s...;`) の供給:
//! - キーは出荷 pause_menu.xml の参照そのまま: sContinue /
//!   sSave / sLoad / sSettings / squit (出荷 XML は小文字の
//!   squit と書く)。
//! - 値は出荷 Fallout3.exe の文字列テーブル領域 (.rdata) の
//!   実測: 値とキーが隣接して並ぶ表で、Continue (0x00DF222C) /
//!   Save (0x00DF6630) / Load / Settings (0x00DF665C) /
//!   Quit を exe バイト列から直接確認した。キー側の綴りは
//!   sQuit (0x00DF668C) で、XML の squit と大文字小文字が
//!   異なるため両綴りを登録する。
//! - キー付き文字列テーブル自体は基盤レーンの所有物で、本表は
//!   その接続点。テーブルが着地したら本提示器の供給はそちらへ
//!   差し替える (SEAMS.md S-GUI-24)。

use std::collections::HashMap;

use fo3_render::menu_tile::{DrawItem, TileBox, Value};
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::pause_menu::{entry_enabled, PauseEntry, PAUSE_ENTRIES};
use crate::tile_assets::{eval_env, load_tile_assets, TileAssets};

/// ボタン名と項目の対応 (出荷 pause_menu.xml のタイル名)。
const BUTTON_NAMES: [&str; 5] = [
    "pause_continue_button",
    "pause_save_button",
    "pause_load_button",
    "pause_settings_button",
    "pause_quit_button",
];

/// ポーズメニューの文字列表 (モジュール冒頭の根拠参照)。
fn pause_strings() -> HashMap<String, String> {
    let mut strings = HashMap::new();
    for (key, value) in [
        ("sContinue", "Continue"),
        ("sSave", "Save"),
        ("sLoad", "Load"),
        ("sSettings", "Settings"),
        // 出荷 XML の参照は小文字 squit、exe のキー綴りは sQuit。
        ("squit", "Quit"),
        ("sQuit", "Quit"),
    ] {
        strings.insert(key.to_string(), value.to_string());
    }
    strings
}

/// PauseMenu のタイル提示器。初回表示時に VFS から読み込む。
pub struct PausePresenter {
    loaded: Option<TileAssets>,
    load_failed: bool,
    /// 直近の描画リスト (測定・検証用)。
    last_items: Vec<DrawItem>,
}

impl Default for PausePresenter {
    fn default() -> Self {
        Self::new()
    }
}

impl PausePresenter {
    pub fn new() -> Self {
        Self {
            loaded: None,
            load_failed: false,
            last_items: Vec::new(),
        }
    }

    fn load(&mut self, vfs: &mut VfsManager) -> bool {
        match load_tile_assets(vfs, "menus/options/pause_menu.xml", pause_strings()) {
            Some(assets) => {
                self.loaded = Some(assets);
                println!("[MenuTile] PauseMenu タイル提示を初期化しました");
                true
            }
            None => false,
        }
    }

    /// ポーズメニューをタイルで描く。読み込み失敗時は false を
    /// 返す (手描きの代替提示は無いため、呼び出し側は描画を
    /// 省略する。開閉と項目操作は提示に依存しない)。
    ///
    /// `selected` は選択中項目の位置、`player_dead` は Continue の
    /// 有効条件 (`_FlagIsPlayerDead`) の供給値。
    pub fn render(
        &mut self,
        selected: usize,
        player_dead: bool,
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
        // フェード完了値 (モジュール冒頭参照)。
        menu.set_dynamic("PauseMenu", "alpha", Value::Num(255.0));
        // Continue の有効条件は実状態から供給する。
        menu.set_dynamic(
            "PauseMenu",
            "_FlagIsPlayerDead",
            Value::Num(if player_dead { 1.0 } else { 0.0 }),
        );
        // ハイライトは mouseover が駆動する (button_basic.xml)。
        for (i, name) in BUTTON_NAMES.iter().enumerate() {
            let entry: PauseEntry = PAUSE_ENTRIES[i];
            let over = if i == selected && entry_enabled(entry, player_dead) {
                1.0
            } else {
                0.0
            };
            menu.set_dynamic(name, "mouseover", Value::Num(over));
        }

        let items = menu.draw(&env, atlas.as_ref(), 1.0);
        fo3_render::menu_tile::emit_batch(&items, batch);
        self.last_items = items;
        true
    }

    /// 直近の描画リスト (測定・検証用)。
    pub fn draw_items(&self) -> &[DrawItem] {
        &self.last_items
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

    /// 点 (x, y) に重なるボタンの `PAUSE_ENTRIES` 上の位置。
    /// マウスのホバー / クリック供給用 (殻のマウス経路が
    /// 消費する)。無効な項目 (entry_enabled が false) も
    /// 位置としては返すため、有効判定は呼び出し側で行う。
    pub fn entry_at(
        &mut self,
        x: f32,
        y: f32,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<usize> {
        for (i, name) in BUTTON_NAMES.iter().enumerate() {
            if let Some(b) = self.tile_box(name, screen_w, screen_h) {
                let [bx, by, bw, bh] = b.rect;
                if x >= bx && x < bx + bw && y >= by && y < by + bh {
                    return Some(i);
                }
            }
        }
        None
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
