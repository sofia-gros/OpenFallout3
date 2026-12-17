//! CharGenMenu (SPECIAL ページ / タグページ) のタイル提示。
//!
//! 出荷 `menus/chargen/char_gen_menu.xml` を `fo3_render::menu_tile`
//! で評価し、殻の手描き提示 (540×460 / 540×560 の緑枠) を置き換える。
//! 状態と遷移は `fo3_engine::chargen_points` が正本で、本モジュール
//! は提示のみを担う。SPECIAL ブック (SPECIALBookMenu) は XML が
//! 操作子の骨格のみで本の見開きレイアウトを持たないため対象外
//! (シーム S-GUI-18)。RaceSexMenu は描画メニュー (シーム S-GUI-4 (d))。
//!
//! コード供給値の根拠 (全て出荷 XML / レコードから読む):
//! - io() の `_CurrPoints` / `_MaxPoints` / `_OnlyAdd` は XML 冒頭の
//!   ユーザートレイト (「このページで配分済みの点数」等、コメント
//!   が意味を定義)。SPECIAL ページでは配分済み = 現在合計 − 開始
//!   合計、上限 = 目標 − 開始合計とし、Done の eq 条件が状態モデル
//!   の `is_complete()` と一致する。タグページでは指定数 / 必要数。
//! - リスト行は CGM_AttributeTemplate / CGM_SelectItemTemplate の
//!   実体として CGM_ItemList へ複製する。行高 = 項目名の実測高 +
//!   `_VerticalSpacing` (list_box_template.xml の規約: height 0 の
//!   項目はテキスト高 + 余白)。`_y` は累積、listindex は行番号、
//!   隠す行は listindex −1 (list_box_template の visible 式)。
//! - CGM_ItemList の height と `_scroll_delta` はコードが書く
//!   (list_box.xml のコメント: `_number_of_visible_items` が設定
//!   されたら height と _scroll_delta はコードが上書きする)。
//!   height = 表示可能行数 × 行高で供給する。
//! - ハイライト: `_highlight_y` / `_selected_height` は
//!   「Automatically set in code」(list_box.xml)。カーソル行の
//!   `_y` と行高を供給し、[DONE] 行では高さ 0 で隠す。
//! - 属性行の `_BaseValue` = ページ開始時の値、`_AddedValue` =
//!   現在値 − 開始値、`_ValueString` = 現在値。`_ExtraValue`
//!   (パーク・薬物等の修正) は配分モデルに修正層が無いため 0 を
//!   供給し、合計 (base + extra + added) が状態モデルの現在値と
//!   一致する。矢印の visible 式はこの 3 値と io() から XML 側が
//!   判定し、状態モデルの increase / decrease の可否と一致する。
//! - スキル行の `_ValueString` は VM の AV ストアの現在値
//!   (Pip-Boy ステータスページと同じ読み方。未記録は 0)。
//!   タグボーナス (+15) を表示値へ含めるかは原典側の規則が
//!   未到達のため含めない (シーム S-GUI-19)。
//! - CGM_SelectionText = 選択中 AV の AVIF DESC、
//!   CGM_SelectionIcon = AVIF ICON (レコードに無ければ隠す)。
//!   項目名は AVIF FULL (無ければ AV インデックス表の名前) で、
//!   Pip-Boy 側 `pipboy_wiring::av_display_name` と同じ引き方。
//!
//! 原典 (exe) 側にしか無い項目はシームとして明示する:
//! - 題字 (CGM_Headline_Title)・ボタンラベル (`&-sDone;` /
//!   `&-sReset;` / PC ヒント)・ポイントカウンタの書式は exe の
//!   文字列テーブル依存 (S-GUI-8 と同根、S-GUI-19)。提示器は
//!   題字を空、ボタンラベルは空文字列で解決し、カウンタは
//!   残点数の数字のみを供給する (書式は未確定の暫定)。
//! - フォント ID 対応表・systemcolor・resolutionconverter は
//!   `tile_assets` 側のシーム (S-GUI-9 / 10 / 11)。
//! - mouseover は入力配線が描画経路に届いていないため 0 固定
//!   (パイロットと同じ。矢印の over 画像は hover 時のみ切替)。

mod feed;
mod measure;

use std::collections::HashMap;

use fo3_engine::chargen_points::{SpecialDistribution, TagSelection};
use fo3_esm::actor_values::SPECIAL_AV_INDICES;
use fo3_esm::EsmMasterContext;
use fo3_render::menu_tile::{DrawItem, Value};
use fo3_render::TextBatch;
use fo3_script::ScriptVm;
use fo3_vfs::VfsManager;

use crate::tile_assets::{eval_env, load_tile_assets, TileAssets};

/// リストの親タイルと行テンプレート (出荷 XML の名前)。
const LIST_PARENT: &str = "CGM_ItemList";
const ATTR_TEMPLATE: &str = "CGM_AttributeTemplate";
const SELECT_TEMPLATE: &str = "CGM_SelectItemTemplate";
/// SPECIAL は 7 項目 (状態モデルの行数)。
const ATTR_ROWS: usize = 7;

/// 提示する CharGenMenu ページ (状態モデルへの参照)。
pub enum CharGenPage<'a> {
    /// SPECIAL ページ (SetSPECIALPoints / AddSpecialPoints)。
    Special(&'a SpecialDistribution),
    /// タグページ (SetTagSkills)。
    Tags(&'a TagSelection),
}

/// CharGenMenu のタイル提示器。初回表示時に VFS から読み込む。
pub struct CharGenPresenter {
    loaded: Option<TileAssets>,
    load_failed: bool,
    /// CGM_AttributeTemplate の実体ルート (最大 7)。
    attr_instances: Vec<usize>,
    /// CGM_SelectItemTemplate の実体ルート (スキル行数分)。
    select_instances: Vec<usize>,
    /// AV インデックス → 表示情報 (マスターから初回に構築)。
    av_info: HashMap<u32, feed::AvInfo>,
    /// 直近の描画リスト (測定・検証用)。
    last_items: Vec<DrawItem>,
}

impl Default for CharGenPresenter {
    fn default() -> Self {
        Self::new()
    }
}

impl CharGenPresenter {
    pub fn new() -> Self {
        Self {
            loaded: None,
            load_failed: false,
            attr_instances: Vec::new(),
            select_instances: Vec::new(),
            av_info: HashMap::new(),
            last_items: Vec::new(),
        }
    }

    fn load(&mut self, vfs: &mut VfsManager) -> bool {
        // ボタンラベル等の文字列は exe の文字列テーブル依存で
        // 未確定 (S-GUI-19)。未解決の参照文字列がそのまま描画
        // されないよう、空文字列で解決しておく。
        let mut strings = HashMap::new();
        for key in ["sDone", "sReset", "sPCMenuHintA", "sPCMenuHintR"] {
            strings.insert(key.to_string(), String::new());
        }
        match load_tile_assets(vfs, "menus/chargen/char_gen_menu.xml", strings) {
            Some(assets) => {
                self.loaded = Some(assets);
                println!("[MenuTile] CharGenMenu タイル提示を初期化しました");
                true
            }
            None => false,
        }
    }

    /// ページをタイルで描く。読み込み失敗時は false を返し、
    /// 呼び出し側が従来の手描き提示へフォールバックする。
    pub fn render(
        &mut self,
        page: CharGenPage<'_>,
        vm: &ScriptVm,
        ctx: &EsmMasterContext,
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
        if self.av_info.is_empty() {
            self.build_av_info(ctx);
        }
        // ページ共通の派生量 (doc コメントの io 供給規則)。
        let (curr, max, only_add, remaining, cursor_row, selected_av) = match &page {
            CharGenPage::Special(d) => {
                let base_total: i32 = d.base_values.iter().sum();
                (
                    d.assigned() - base_total,
                    d.target_total - base_total,
                    d.only_add,
                    d.remaining(),
                    Some(d.selected),
                    Some(SPECIAL_AV_INDICES[d.selected]),
                )
            }
            CharGenPage::Tags(t) => (
                t.selected.len() as i32,
                t.required as i32,
                false,
                t.required as i32 - t.selected.len() as i32,
                if t.cursor_on_done() {
                    None
                } else {
                    Some(t.cursor)
                },
                if t.cursor_on_done() {
                    None
                } else {
                    Some(t.skills[t.cursor])
                },
            ),
        };
        let row_count = match &page {
            CharGenPage::Special(_) => ATTR_ROWS,
            CharGenPage::Tags(t) => t.skills.len(),
        };
        // 表示文字列はアセット借用前に確定させる (借用の分離)。
        let row_names: Vec<String> = (0..row_count)
            .map(|i| {
                let av = match &page {
                    CharGenPage::Special(_) => SPECIAL_AV_INDICES[i],
                    CharGenPage::Tags(t) => t.skills[i],
                };
                self.av_name(av)
            })
            .collect();
        let sel_info = selected_av.and_then(|av| self.av_info.get(&av));
        let sel_desc = sel_info
            .and_then(|i| i.description.clone())
            .unwrap_or_default();
        let sel_icon = sel_info.and_then(|i| i.icon.clone());

        let assets = self.loaded.as_mut().expect("loaded");
        assets.io.insert("_CurrPoints".to_string(), Value::Num(curr as f32));
        assets.io.insert("_MaxPoints".to_string(), Value::Num(max as f32));
        assets
            .io
            .insert("_OnlyAdd".to_string(), Value::Num(only_add as i32 as f32));
        let TileAssets {
            menu,
            fonts,
            atlas,
            strings,
            palette,
            io,
        } = assets;
        let env = eval_env(fonts, strings, palette, io, screen_w, screen_h);

        // 行テンプレートの実体を確保する (不足分だけ複製)。
        while self.attr_instances.len() < ATTR_ROWS {
            let roots = menu.instantiate(ATTR_TEMPLATE, LIST_PARENT);
            if roots.is_empty() {
                return false;
            }
            self.attr_instances.extend(roots);
        }
        while matches!(page, CharGenPage::Tags(_)) && self.select_instances.len() < row_count {
            let roots = menu.instantiate(SELECT_TEMPLATE, LIST_PARENT);
            if roots.is_empty() {
                return false;
            }
            self.select_instances.extend(roots);
        }

        menu.clear_dynamics();
        let fed = feed::feed_rows(
            menu,
            &env,
            fonts,
            &self.attr_instances,
            &self.select_instances,
            &feed::RowFeed {
                page: &page,
                vm,
                row_names: &row_names,
                cursor_row,
            },
        );
        if !fed {
            return false;
        }
        feed::feed_selection(menu, sel_desc, sel_icon, remaining);

        let items = menu.draw(&env, atlas.as_ref(), 1.0);
        fo3_render::menu_tile::emit_batch(&items, batch);
        self.last_items = items;
        true
    }
}
