//! ターミナル画面 (ComputersMenu) のタイル提示。
//!
//! 出荷 `menus/computers_menu.xml` を `fo3_render::menu_tile` で
//! 評価し、殻の手描き近似 (`ui/terminal.rs` の固定ヘッダー +
//! フォールバックフォント) を置き換える。状態と遷移 (項目の
//! 結果スクリプト実行、ForceTerminalBack の S-TP-2 を含む) は
//! `fo3_engine::ui::terminal` が正本で、本モジュールは提示のみ。
//!
//! コード供給値の根拠 (全て出荷 XML / レコード / exe 実測):
//! - メニュー root の alpha は XML で 0 (menufade 0.25 の
//!   フェードイン前提)。提示器は PauseMenu と同じ規則で
//!   alpha = 255 を供給し、開いた状態を描く。
//! - computers_header1 / header2 (id 3 / 4) の string は exe
//!   内蔵文字列テーブルの sComputersHeader1 / sComputersHeader2
//!   (CreateComputerMenu の Populate が書く 2 行)。
//! - computers_server (id 0) の string は TERM レコード DNAM
//!   第 3 バイト (サーバー番号、0 起点) から
//!   sTerminalServerText{N+1} ("-Server N-") を引く。
//!   `fo3_esm::records::term` の server フィールド doc 参照。
//! - computers_welcome (id 7) の string = TERM の DESC
//!   (TerminalState.welcome_text)。XML 既定は不可視で、
//!   メニュー画面でのみ visible = 1 を供給する。区切り線
//!   (computers_separator, id 15) も同じ条件で表示する。
//! - 項目行は computers_file_template の実体として
//!   computers_file_directory (list_box.xml include) へ複製する。
//!   テンプレートの本文テキストは親 hotrect の user0 を写す
//!   規約のため、行ごとに user0 へ項目文字列を供給する。
//!   行高 = font 5 の実測高 + テンプレートの `_VerticalSpacing`、
//!   `_highlight_y` / `_selected_height` は list_box.xml の
//!   「Automatically set in code」規約で選択行の y と高さを供給。
//! - 本文画面 (TerminalScreen::TextView) では
//!   computers_display_zone と computers_display_zone_text
//!   (id 2 / 14) を表示し、string へ本文を供給する。一覧側
//!   (welcome / separator / file_directory) は隠す。
//! - 導入テキスト (id 9〜12) とカーソル (id 6)、結果表示
//!   (id 8 / 5) は原典ではログイン演出と結果表示のフェーズで
//!   コードが書く。移植側の TerminalState はログイン後の状態
//!   のみをモデル化するため、導入行は空文字列のまま (描画
//!   されない)、結果行は XML 既定の不可視のままにする。
//! - フォントは出荷 8 種の正規表 (S-GUI-10) を FontSet::from_vfs
//!   で読み直す (font 5 = FixedSys が本メニューの全テキスト)。
//!   systemcolor は INI 既定値の正規パレット (S-GUI-9 解消側、
//!   `fo3_engine::menu_strings::load_system_palette`) を使う
//!   (&terminal; が本メニューの色)。

use fo3_engine::ui::terminal::{TerminalScreen, TerminalState};
use fo3_render::menu_tile::{DrawItem, FontSet, StringTable, Value};
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::tile_assets::{eval_env, load_tile_assets, TileAssets};

/// 項目リストの親とテンプレート (出荷 XML の名前)。
const LIST_PARENT: &str = "computers_file_directory";
const FILE_TEMPLATE: &str = "computers_file_template";
/// テンプレート root のタイル名 (トレイト読み用)。
const FILE_TILE: &str = "computers_file_template_item";
/// 本メニューの全テキストのフォント (出荷 XML の font 5)。
const TEXT_FONT: u32 = 5;

/// ターミナル画面のタイル提示器。初回表示時に VFS から読み込む。
pub struct TerminalPresenter {
    loaded: Option<TileAssets>,
    load_failed: bool,
    /// computers_file_template から複製済みの項目実体のルート index。
    item_instances: Vec<usize>,
    /// 直近の描画リスト (測定・検証用)。
    last_items: Vec<DrawItem>,
}

impl Default for TerminalPresenter {
    fn default() -> Self {
        Self::new()
    }
}

impl TerminalPresenter {
    pub fn new() -> Self {
        Self {
            loaded: None,
            load_failed: false,
            item_instances: Vec::new(),
            last_items: Vec::new(),
        }
    }

    fn load(&mut self, vfs: &mut VfsManager) -> bool {
        let strings = StringTable::canonical().as_map().clone();
        let mut assets = match load_tile_assets(vfs, "menus/computers_menu.xml", strings) {
            Some(a) => a,
            None => return false,
        };
        // フォントと systemcolor は正規の供給源へ差し替える
        // (モジュール doc 参照)。フォント読み直しに失敗した場合は
        // load_tile_assets 側の表で継続する (font 5 を欠くため
        // 描画は成立しないが、失敗経路は呼び出し側の判定に委ねる)。
        if let Some(fonts) = FontSet::from_vfs(vfs) {
            assets.fonts = fonts;
        }
        assets.palette = fo3_engine::menu_strings::load_system_palette()
            .as_map()
            .clone();
        self.loaded = Some(assets);
        println!("[MenuTile] ComputersMenu タイル提示を初期化しました");
        true
    }

    /// ターミナル画面をタイルで描く。読み込み失敗時は false を
    /// 返し、呼び出し側が従来の手描き提示へフォールバックする。
    pub fn render(
        &mut self,
        state: &TerminalState,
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

        let Some(font) = fonts.get(TEXT_FONT) else {
            return false;
        };
        let in_text_view = matches!(state.screen, TerminalScreen::TextView { .. });

        // 行高の実測 (借用分離のため数値だけ先に確定)。
        let vspace = menu
            .tile_trait_num(&env, FILE_TILE, "_VerticalSpacing")
            .unwrap_or(20.0);
        let wrap = menu
            .tile_trait_num(&env, LIST_PARENT, "width")
            .unwrap_or(700.0);
        let heights: Vec<f32> = state
            .menu_items
            .iter()
            .map(|it| font.layout(&it.item_text, wrap).height + vspace)
            .collect();
        let mut prefix: Vec<f32> = Vec::with_capacity(heights.len() + 1);
        prefix.push(0.0);
        for h in &heights {
            prefix.push(prefix.last().copied().unwrap_or(0.0) + h);
        }
        let count = heights.len();
        let selected = state.selected_index.min(count.saturating_sub(1));
        let list_h = prefix[count];
        let (hl_y, hl_h) = if count > 0 {
            (prefix[selected], heights[selected])
        } else {
            (-1.0, 0.0)
        };

        // 項目実体の確保 (不足分だけ複製)。
        while self.item_instances.len() < count {
            let roots = menu.instantiate(FILE_TEMPLATE, LIST_PARENT);
            if roots.is_empty() {
                return false;
            }
            self.item_instances.extend(roots);
        }

        menu.clear_dynamics();
        // フェードイン前提の root alpha を開いた状態にする。
        menu.set_dynamic("ComputersMenu", "alpha", Value::Num(255.0));
        // ヘッダー 2 行とサーバー行 (文字列テーブルから供給)。
        if let Some(s) = strings.get("sComputersHeader1") {
            menu.set_dynamic(
                "computers_header1",
                "string",
                Value::Text(s.clone()),
            );
        }
        if let Some(s) = strings.get("sComputersHeader2") {
            menu.set_dynamic(
                "computers_header2",
                "string",
                Value::Text(s.clone()),
            );
        }
        let server_key = format!("sTerminalServerText{}", state.server + 1);
        if let Some(s) = strings.get(&server_key) {
            menu.set_dynamic("computers_server", "string", Value::Text(s.clone()));
        }

        if in_text_view {
            let body = match &state.screen {
                TerminalScreen::TextView { body, .. } => body.clone(),
                TerminalScreen::Menu => String::new(),
            };
            menu.set_dynamic("computers_welcome", "visible", Value::Num(0.0));
            menu.set_dynamic("computers_separator", "visible", Value::Num(0.0));
            menu.set_dynamic(LIST_PARENT, "visible", Value::Num(0.0));
            menu.set_dynamic("computers_display_zone", "visible", Value::Num(1.0));
            menu.set_dynamic(
                "computers_display_zone_text",
                "string",
                Value::Text(body),
            );
            menu.set_dynamic(
                "computers_display_zone_text",
                "visible",
                Value::Num(1.0),
            );
        } else {
            menu.set_dynamic(
                "computers_welcome",
                "string",
                Value::Text(state.welcome_text.clone()),
            );
            menu.set_dynamic("computers_welcome", "visible", Value::Num(1.0));
            menu.set_dynamic("computers_separator", "visible", Value::Num(1.0));
            menu.set_dynamic(LIST_PARENT, "visible", Value::Num(1.0));
            menu.set_dynamic(LIST_PARENT, "height", Value::Num(list_h));
            menu.set_dynamic(LIST_PARENT, "_highlight_y", Value::Num(hl_y));
            menu.set_dynamic(LIST_PARENT, "_selected_height", Value::Num(hl_h));
            menu.set_dynamic("computers_display_zone", "visible", Value::Num(0.0));
        }
        for (i, &root) in self.item_instances.iter().enumerate() {
            if !in_text_view && i < count {
                menu.set_dynamic_at(
                    root,
                    "user0",
                    Value::Text(state.menu_items[i].item_text.clone()),
                );
                menu.set_dynamic_at(root, "_y", Value::Num(prefix[i]));
                menu.set_dynamic_at(root, "height", Value::Num(heights[i]));
                menu.set_dynamic_at(root, "listindex", Value::Num(i as f32));
            } else {
                menu.set_dynamic_at(root, "listindex", Value::Num(-1.0));
            }
        }

        let items = menu.draw(&env, atlas.as_ref(), 1.0);
        fo3_render::menu_tile::emit_batch(&items, batch);
        self.last_items = items;
        true
    }
}

impl TerminalPresenter {
    /// 直近の描画リスト (測定・検証用)。
    pub fn draw_items(&self) -> &[DrawItem] {
        &self.last_items
    }

    /// 項目実体のルート index 群 (測定・検証用)。
    pub fn item_roots(&self) -> &[usize] {
        &self.item_instances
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

    /// インデックス指定タイルの文字列トレイト (測定・検証用)。
    pub fn tile_trait_string_at(
        &mut self,
        idx: usize,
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
        menu.tile_trait_string_at(&env, idx, trait_name)
    }
}
