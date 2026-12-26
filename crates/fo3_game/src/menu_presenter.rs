//! TextEditMenu (名前入力) のタイル提示。
//!
//! 出荷 `menus/dialog/texteditmenu.xml` を `fo3_render::menu_tile` で
//! 評価し、従来の手描き提示 (480×220 の緑枠) を置き換える。
//! 状態モデル (入力・確定) は `fo3_engine::chargen_menu` が正本で、
//! 本モジュールは提示のみを担う。アセット読み込みは
//! `tile_assets` の共通手順を使う。
//!
//! 出所が原典 (exe / INI) 側にしか無い項目はシームとして明示する:
//! - 文字列 `&-sEnterName;` / `&-sOk;`: 実機写真で確定した値
//!   ("Enter character name." / "OK") を供給する (S-GUI-8)。
//! - フォント ID 対応表・systemcolor・resolutionconverter は
//!   `tile_assets` 側のシーム (S-GUI-9 / 10 / 11)。
//! - キャレットは従来提示と同じ "_" を常時表示する (点滅は S-GUI-13)。
//! - mouseover は入力配線が描画経路に届いていないため 0 固定
//!   (box は hover 時のみ表示されるのが出荷プレハブの規則であり、
//!   静止状態の見た目がこれに一致する)。

use std::collections::HashMap;
use std::time::Instant;

use fo3_render::menu_tile::Value;
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::tile_assets::{eval_env, load_tile_assets, TileAssets};

/// TextEditMenu のタイル提示器。初回表示時に VFS から読み込む。
pub struct TextEditPresenter {
    loaded: Option<TileAssets>,
    load_failed: bool,
    opened_at: Option<Instant>,
    click_zones: Vec<fo3_engine::chargen_menu::ChargenClickZone>,
}

impl Default for TextEditPresenter {
    fn default() -> Self {
        Self::new()
    }
}

impl TextEditPresenter {
    pub fn new() -> Self {
        Self {
            loaded: None,
            load_failed: false,
            opened_at: None,
            click_zones: Vec::new(),
        }
    }

    pub fn click_zones(&self) -> &[fo3_engine::chargen_menu::ChargenClickZone] {
        &self.click_zones
    }

    /// メニューが閉じられたときに呼ぶ (フェード時計をリセット)。
    pub fn deactivate(&mut self) {
        self.opened_at = None;
    }

    fn load(&mut self, vfs: &mut VfsManager) -> bool {
        let mut strings = HashMap::new();
        // 実機写真で確定した値 (S-GUI-8)。
        strings.insert("sEnterName".to_string(), "Enter character name.".to_string());
        strings.insert("sOk".to_string(), "OK".to_string());
        match load_tile_assets(vfs, "menus/dialog/texteditmenu.xml", strings) {
            Some(assets) => {
                self.loaded = Some(assets);
                println!("[MenuTile] TextEditMenu タイル提示を初期化しました");
                true
            }
            None => false,
        }
    }

    /// 名前入力画面をタイルで描く。読み込み失敗時は false を返し、
    /// 呼び出し側が従来の手描き提示へフォールバックする。
    pub fn render(
        &mut self,
        name: &str,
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
        let opened = *self.opened_at.get_or_insert_with(Instant::now);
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
        let fade_secs = menu.root_trait_num(&env, "explorefade");
        let fade = if fade_secs > 0.0 {
            (opened.elapsed().as_secs_f32() / fade_secs).clamp(0.0, 1.0)
        } else {
            1.0
        };
        menu.clear_dynamics();
        // 編集テキスト (id 0 のタイル) へ現在の入力を供給する。
        // キャレットは従来提示と同じ "_" (S-GUI-13)。
        menu.set_dynamic(
            "textedit_text",
            "string",
            Value::Text(format!("{name}_")),
        );
        // OK ボタンのクリック領域を登録する (texteditmenu.xml の textedit_ok_button)。
        self.click_zones.clear();
        for btn_name in ["textedit_ok_button", "ok_button", "textedit_done"] {
            if let Some(b) = menu.tile_box(&env, btn_name) {
                if b.rect[2] > 1.0 && b.rect[3] > 1.0 {
                    self.click_zones.push(fo3_engine::chargen_menu::ChargenClickZone {
                        rect: b.rect,
                        action: fo3_engine::chargen_menu::ChargenClickAction::Next,
                    });
                    break;
                }
            }
        }
        let items = menu.draw(&env, atlas.as_ref(), fade);
        fo3_render::menu_tile::emit_batch(&items, batch);
        true
    }
}
